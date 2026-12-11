//! The raw radio interrupt runloop

use crate::cell::MutexCell;
use crate::hal::{HfClock, PpiCh, RawTimer};
use crate::packet::BeaconPacket;
use crate::packet::adv::AdvExtInd;
use crate::packet::aux::AuxAdvInd;
use core::mem;
use core::sync::atomic::{self, Ordering};
use core::task::{Context, Waker};
use nrf52840_pac::{Interrupt, NVIC, RADIO, interrupt};

/// Interrupt-to-task handoff for RADIO completion
static RADIO_STATE: MutexCell<RadioStatemachine> = MutexCell::zeroized();

/// Shared RX and TX EasyDMA storage for ADV_EXT_IND packets
static ADV_EXT_IND: MutexCell<AdvExtInd> = MutexCell::new(AdvExtInd::EMPTY);
/// Shared RX and TX EasyDMA storage for AUX_ADV_IND packets
static AUX_ADV_IND: MutexCell<AuxAdvInd> = MutexCell::new(AuxAdvInd::EMPTY);

/// A filter to conditionally filter/retain subsequent incoming `AuxAdvInd` packets
static AUX_ADV_IND_FILTER: MutexCell<fn(AdvExtInd) -> bool> = MutexCell::new(|_| true);

/// The transition performed by the RADIO interrupt
#[derive(Default)]
enum ScheduledOperation {
    /// No internal transition is pending
    #[default]
    None,
    /// A subsequent AUX_ADV_IND TX operation is scheduled
    AuxTxScheduled,
    /// A subsequent AUX_ADV_IND RX operation is expected
    AuxRxScheduled,
}

/// Shared peripheral and asynchronous state accessed by `BleRadio` and its interrupt
pub struct RadioStatemachine {
    /// The RADIO peripheral
    radio: RADIO,
    /// The timer scheduling the payload packet
    timer: RawTimer,
    /// The PPI channel scheduling delayed radio tasks
    ppi0: PpiCh,
    /// The PPI channel starting TX timers or scheduling receive timeouts
    ppi1: PpiCh,
    /// Whether RADIO has fired its externally visible completion event
    has_completion_event: bool,
    /// The internal transition consumed by the next RADIO interrupt
    scheduled: ScheduledOperation,
    /// The task waiting for RADIO completion
    waker: Option<Waker>,
    /// The radio requires the HF clock to stay running
    _clk: HfClock,
}
impl RadioStatemachine {
    /// Initializes the RADIO for BLE extended advertising
    pub fn init(radio: RADIO, timer: RawTimer, ppi0: PpiCh, ppi1: PpiCh, clk: HfClock) -> &'static MutexCell<Self> {
        let scheduled = ScheduledOperation::None;
        let mut this =
            Self { radio, timer, ppi0, ppi1, has_completion_event: false, scheduled, waker: None, _clk: clk };

        // Configure the peripheral before publishing state to the interrupt handler
        this.startup();
        RADIO_STATE.set(this);
        &RADIO_STATE
    }

    /// Initializes the RADIO for BLE extended advertising
    pub fn startup(&mut self) {
        /// The BLE advertising access address shifted for a three-byte RADIO base
        const ADVERTISING_ACCESS_ADDRESS_BASE: u32 = 0x89BE_D600;
        /// The prefix byte completing the BLE advertising access address
        const ADVERTISING_ACCESS_ADDRESS_PREFIX: u8 = 0x8E;
        /// The polynomial used by the BLE advertising CRC
        const BLUETOOTH_CRC_POLYNOMIAL: u32 = 0x0000_065B;
        /// The initial value used by the BLE advertising CRC
        const ADVERTISING_CRC_INITIAL_VALUE: u32 = 0x55_55_55;

        // Keep inherited RADIO interrupts from running while we configure the peripheral
        NVIC::mask(Interrupt::RADIO);

        // Ensure the peripheral is powered, and configure the transmit power and the empty symbol emitted when no
        // packet bits are available
        self.radio.power.write(|writer| writer.power().enabled());
        self.radio.modecnf0.write(|writer| writer.ru().fast().dtx().center());
        self.radio.txpower.write(|writer| writer.txpower().pos8d_bm());

        // `PCNF1 = 0b0000_00WE_0000_0BBB_SSSS_SSSS_MMMM_MMMM` encodes whitening W, endianness E, base length B, static
        // length S, and maximum length M; W = 1 enables whitening, E = 0 selects little-endian processing, B = 3
        // selects a three-byte base, S = 0 adds no static bytes, and M = 255 permits the full payload
        self.radio.pcnf1.write(|writer| {
            // SAFETY: The values fit their fields and describe the BLE packet layout
            writer.maxlen().variant(255).statlen().variant(0).balen().variant(3).endian().little().whiteen().enabled()
        });

        // Prefix P = 0x8E and three-byte base B = 0x89BE_D6 select numeric access address 0x8E89_BED6; the RADIO
        // transmits this multi-octet BLE field least-significant octet first as `[0xD6, 0xBE, 0x89, 0x8E]`
        // SAFETY: Every bit is valid in the base address field
        self.radio.base0.write(|writer| writer.base0().variant(ADVERTISING_ACCESS_ADDRESS_BASE));
        // SAFETY: Every bit is valid in the address prefix field
        self.radio.prefix0.write(|writer| writer.ap0().variant(ADVERTISING_ACCESS_ADDRESS_PREFIX));
        // Select logical address zero, which combines BASE0 with PREFIX0.AP0 for the advertising access address
        self.radio.txaddress.write(|writer| writer.txaddress().variant(0));
        // Generate a three-byte CRC over the PDU while excluding the radio access address
        self.radio.crccnf.write(|writer| writer.len().three().skipaddr().skip());
        // SAFETY: The BLE polynomial fits the `0x00XX_XXXX` field
        self.radio.crcpoly.write(|writer| writer.crcpoly().variant(BLUETOOTH_CRC_POLYNOMIAL));
        // SAFETY: The BLE advertising value fits the `0x00XX_XXXX` field
        self.radio.crcinit.write(|writer| writer.crcinit().variant(ADVERTISING_CRC_INITIAL_VALUE));

        // Disable inherited interrupt sources and discard any pending completion
        let enabled = self.radio.intenset.read().bits();
        // SAFETY: Only bits for currently enabled interrupt sources are written to INTENCLR
        self.radio.intenclr.write(|writer| unsafe { writer.bits(enabled) });
        self.radio.events_disabled.reset();
        NVIC::unpend(Interrupt::RADIO);
    }

    /// Stages both packets and starts a complete timed extended-advertising transmission
    pub fn start_tx(&mut self, adv: AdvExtInd, aux: AuxAdvInd) {
        /// Fast TX ramp-up takes 40 µs, with the packet starting 10 µs inside the advertised window
        const TXEN_LEAD_US: u32 = 40 - 10;

        // Decode the aux pointer
        let aux_ptr = adv.valid_aux_ptr().expect("invalid discovery packet");
        let aux_offset_count = u16::from_le_bytes([aux_ptr[1], aux_ptr[2] & 0x1f]) as u32;
        let aux_offset_unit_us = match aux_ptr[0] & AdvExtInd::AUX_OFFSET_UNIT_BIT == 0 {
            true => 30u32,
            false => 300u32,
        };

        // Compute and validate the aux offset
        #[allow(clippy::arithmetic_side_effects, reason = "can never overflow")]
        let aux_offset_us = aux_offset_count * aux_offset_unit_us;
        // SAFETY: All discovery views store TX metadata at identical offsets
        let (coded_phy_s8, channel) = unsafe { (adv.adv._coded_phy_s8 != 0, adv.adv._channel) };
        match coded_phy_s8 {
            false => assert!(aux_offset_us >= BeaconPacket::MIN_AUX_OFFSET_US, "aux offset is too small"),
            true => assert!(aux_offset_us >= BeaconPacket::MIN_AUX_OFFSET_US_PHYS8, "aux offset is too small"),
        }

        // Reset radio and setup the state before the hardware or the interrupt handler can observe them
        self.shutdown();
        ADV_EXT_IND.set(adv);
        AUX_ADV_IND.set(aux);

        // Route compare one to TXEN and the first READY event to the timer start task
        self.timer.configure_oneshot_1mhz();
        self.ppi0.set_event_timer_compare1(&self.timer);
        self.ppi0.set_task_radio_txen(&self.radio);
        self.ppi1.set_event_radio_ready(&self.radio);
        self.ppi1.set_task_timer_start(&self.timer);

        // CC[0] stops the timer at the auxiliary TXEN deadline. CC[1] = 0 cannot match an increment before that stop
        #[expect(clippy::arithmetic_side_effects, reason = "the validated offset exceeds the TXEN lead time")]
        self.timer.prepare(aux_offset_us - TXEN_LEAD_US);
        self.timer.set_compare1(0);

        // Set the PHY mode and tune into the target channel
        self.set_phy(coded_phy_s8, true);
        self.enter_channel(channel);
        // SAFETY: Static storage keeps the aligned packet alive for the complete EasyDMA transaction
        self.radio.packetptr.write(|writer| writer.packetptr().variant(ADV_EXT_IND.raw_ptr_dma() as u32));

        // Schedule follow-up TX
        self.scheduled = ScheduledOperation::AuxTxScheduled;

        // Publish the complete operation state and arm the interrupt
        atomic::compiler_fence(Ordering::Release);
        self.radio.intenset.write(|writer| writer.disabled().set());
        // SAFETY: RADIO has exactly one handler and the peripheral event is cleared before unmasking
        unsafe { NVIC::unmask(Interrupt::RADIO) };

        // Start the hardware tasks
        self.ppi1.enable();
        self.radio.tasks_txen.write(|writer| writer.tasks_txen().set_bit());
    }

    /// Arms the AUX_ADV_IND transmission and returns false if its deadline has passed
    fn start_next_tx(&mut self) -> bool {
        // Stop payload READY from restarting the one-shot timer after its comparison
        self.ppi1.disable();
        atomic::compiler_fence(Ordering::Acquire);

        // Decode the aux pointer
        let aux_ptr = ADV_EXT_IND.with_mut(|adv| adv.valid_aux_ptr()).expect("validated discovery packet");
        let aux_channel = aux_ptr[0] & AdvExtInd::AUX_CHANNEL_MASK;
        let aux_coded_phy_s8 = aux_ptr[2] & AdvExtInd::AUX_CODED_PHY > 0;

        // Set the next packet
        self.set_phy(aux_coded_phy_s8, true);
        self.enter_channel(aux_channel);
        // SAFETY: Static storage keeps the aligned packet alive for the complete EasyDMA transaction
        self.radio.packetptr.write(|writer| writer.packetptr().variant(AUX_ADV_IND.raw_ptr_dma() as u32));

        // Publish the packet and enable its route before writing the TXEN comparison
        atomic::compiler_fence(Ordering::Release);
        self.ppi0.enable();
        self.timer.set_compare1(self.timer.compare0());

        // Abort the operation if we missed our TX window
        if self.timer.missed_compare1() {
            self.ppi0.disable();
            return false;
        }

        // TX is hardware scheduled
        true
    }

    /// Starts an immediate reception whose ADDRESS event starts the scheduling timer
    pub fn start_rx(&mut self, channel: u8, adv_coded_phy_s8: bool) {
        // Reset radio
        self.shutdown();

        // Setup the timer and route the received address to its start task
        self.timer.configure_1mhz();
        self.timer.prepare(u32::MAX);
        self.ppi0.set_event_radio_address(&self.radio);
        self.ppi0.set_task_timer_start(&self.timer);

        // Set the PHY mode and enter the channel
        self.set_phy(adv_coded_phy_s8, false);
        self.enter_channel(channel);

        // Accept logical address zero, which combines BASE0 with PREFIX0.AP0 for the advertising access address
        self.radio.rxaddresses.write(|writer| writer.addr0().enabled());
        // Prepare the permanent EasyDMA buffer before RADIO can access it
        // SAFETY: Static storage keeps the aligned writable packet alive for every RX transaction
        self.radio.packetptr.write(|writer| writer.packetptr().variant(ADV_EXT_IND.raw_ptr_dma() as u32));
        self.scheduled = ScheduledOperation::AuxRxScheduled;

        // Publish the discovery operation before RADIO can complete it
        atomic::compiler_fence(Ordering::Release);
        self.ppi0.enable();

        self.radio.intenset.write(|writer| writer.disabled().set());
        // SAFETY: RADIO has exactly one handler and the peripheral event is cleared before unmasking
        unsafe { NVIC::unmask(Interrupt::RADIO) };
        self.radio.tasks_rxen.write(|writer| writer.tasks_rxen().set_bit());
    }

    /// Starts a scheduled payload follow-up reception from the RADIO interrupt
    #[expect(clippy::arithmetic_side_effects, reason = "the largest intermediate, 8192 * 300 * 550, fits in u32")]
    fn start_next_rx(&mut self) -> bool {
        /// Minimum time reserved for publishing software state and enabling PPI
        const GUARD_US: u32 = 50;
        /// Worst-case 500 ppm advertiser plus conservative 50 ppm receiver accuracy
        const COMBINED_CLOCK_ACCURACY_PPM: u32 = 550;
        /// Active-clock jitter included in BLE window widening
        const ACTIVE_CLOCK_JITTER_US: u32 = 2;

        // Consume the discovery END before any rejection so complete_rx only sees an auxiliary END
        let rx_valid = self.radio.events_end.read().bits() != 0 && self.radio.crcstatus.read().crcstatus().is_crcok();
        self.radio.events_end.reset();
        let true = rx_valid else {
            return false;
        };

        // Get the AUX info
        // Order the discovery buffer read after DMA completion
        atomic::compiler_fence(Ordering::Acquire);
        let adv_ext_ind = ADV_EXT_IND.get();
        let Some(aux_ptr) = adv_ext_ind.valid_aux_ptr() else {
            return false;
        };
        let true = (AUX_ADV_IND_FILTER.get())(adv_ext_ind) else {
            return false;
        };

        // Decode the aux pointer
        let aux_channel = aux_ptr[0] & AdvExtInd::AUX_CHANNEL_MASK;
        let aux_coded_phy_s8 = aux_ptr[2] & AdvExtInd::AUX_CODED_PHY > 0;
        let aux_offset_count = u16::from_le_bytes([aux_ptr[1], aux_ptr[2] & 0x1f]) as u32;
        let aux_offset_unit_us = match aux_ptr[0] & AdvExtInd::AUX_OFFSET_UNIT_BIT == 0 {
            true => 30u32,
            false => 300u32,
        };

        // Allow for fast RX ramp-up and the delay from packet start to ADDRESS, then a full 255-byte packet
        let adv_coded_phy_s8 = self.radio.mode.read().mode().is_ble_lr125kbit();
        let rx_lead_us = match adv_coded_phy_s8 {
            true => 440,
            false => 90,
        };
        let max_packet_airtime_us = match aux_coded_phy_s8 {
            true => 17_040,
            false => 2_120,
        };

        // Widen the advertised start window by the worst-case clock drift and active-clock jitter and enable RX before
        //  the earliest start and allow a maximum-length packet after the latest start
        let window_end_us = (aux_offset_count * aux_offset_unit_us) + aux_offset_unit_us;
        let widening_us = (window_end_us * COMBINED_CLOCK_ACCURACY_PPM).div_ceil(1_000_000) + ACTIVE_CLOCK_JITTER_US;
        let Some(rxen_us) = (aux_offset_count * aux_offset_unit_us).checked_sub(rx_lead_us + widening_us) else {
            return false;
        };

        // Disconnect ADDRESS from the timer before replacing the discovery route
        self.ppi0.disable();
        self.timer.set_compare0(rxen_us);
        self.timer.set_compare1(window_end_us + widening_us + max_packet_airtime_us);

        // Route compare zero to RXEN and compare one to DISABLE
        self.ppi0.set_event_timer_compare0(&self.timer);
        self.ppi0.set_task_radio_rxen(&self.radio);
        self.ppi1.set_event_timer_compare1(&self.timer);
        self.ppi1.set_task_radio_disable(&self.radio);

        // Set the PHY mode and enter the channel
        self.set_phy(aux_coded_phy_s8, false);
        self.enter_channel(aux_channel);

        // Prepare the permanent payload buffer
        // SAFETY: Static storage keeps the aligned writable packet alive for the complete EasyDMA operation
        self.radio.packetptr.write(|writer| writer.packetptr().variant(AUX_ADV_IND.raw_ptr_dma() as u32));

        // Reject a schedule whose enable comparison is too close or has already passed
        atomic::compiler_fence(Ordering::Release);
        if rxen_us.saturating_sub(self.timer.counter()) <= GUARD_US {
            return false;
        }

        // Enable the timeout before the guarded RXEN route
        atomic::compiler_fence(Ordering::Release);
        self.ppi1.enable();
        self.ppi0.enable();
        true
    }

    /// Completes an RX operation and returns `(ADV_EXT_IND, AUX_ADV_IND)` on success
    pub fn complete_rx(&mut self) -> Option<(AdvExtInd, AuxAdvInd)> {
        // Validate packet and release the EasyDMA pointer before exposing the completed buffer to CPU code
        let valid = self.radio.events_end.read().bits() != 0 && self.radio.crcstatus.read().crcstatus().is_crcok();
        self.radio.packetptr.reset();

        // Get the packets from the DMA memory
        atomic::compiler_fence(Ordering::Acquire);
        match valid {
            true => Some((ADV_EXT_IND.get(), AUX_ADV_IND.get())),
            false => None,
        }
    }

    /// Sets a filter to conditionally retain follow-up `AuxAdvInd` packets, skipping all others
    ///
    /// # Rationale
    /// This function serves as an early abort to not waste RX time on unwanted `AdvExtInd` packets.
    pub fn set_filter_rx(&mut self, filter_retain: fn(AdvExtInd) -> bool) {
        AUX_ADV_IND_FILTER.set(filter_retain);
    }

    /// Returns RADIO and its scheduling resources to a clean inactive state
    pub fn shutdown(&mut self) {
        // Prevent the completion handler and PPI from observing teardown
        NVIC::mask(Interrupt::RADIO);
        self.radio.intenclr.write(|writer| writer.disabled().clear().framestart().clear());

        // Tear down PPI
        self.ppi0.disable();
        self.ppi1.disable();
        self.timer.stop();
        self.radio.shorts.reset();

        // Wait until EasyDMA has released its packet storage
        let state = self.radio.state.read().state();
        if !state.is_disabled() && !state.is_rx_disable() && !state.is_tx_disable() {
            self.radio.tasks_disable.write(|writer| writer.tasks_disable().set_bit());
        }
        while !self.radio.state.read().state().is_disabled() {
            core::hint::spin_loop();
        }

        // Remove every transient timer, packet, and role-specific configuration
        self.timer.reset_compare_event();
        self.timer.reset_compare1_event();
        self.timer.reset_shortcuts();
        self.radio.packetptr.reset();

        // Reset the radio events
        atomic::compiler_fence(Ordering::Acquire);
        self.radio.rxaddresses.reset();
        self.clear_radio_events();

        // Discard pending completion state before the next action installs its own waker
        self.has_completion_event = false;
        self.scheduled = ScheduledOperation::None;
    }

    /// Polls the shared RADIO completion interrupt
    pub fn poll_event(&mut self, context: &mut Context<'_>) -> bool {
        // Reset and return the event after retaining the latest task waker
        self.waker = Some(context.waker().clone());
        mem::take(&mut self.has_completion_event)
    }

    /// Clears the RADIO events used by a BLE operation
    fn clear_radio_events(&mut self) {
        // Clear pending event registers
        self.radio.events_ready.reset();
        self.radio.events_address.reset();
        self.radio.events_end.reset();
        self.radio.events_disabled.reset();

        // Discard a stale pending invocation after clearing its peripheral event source
        NVIC::unpend(Interrupt::RADIO);
    }

    /// Converts a BLE channel to its MHz offset from 2400 MHz
    fn channel_frequency(&self, channel: u8) -> u8 {
        // Primary channels 37, 38, and 39 use 2402, 2426, and 2480 MHz respectively; data channels 0 through 10 use
        // `2404 + 2C` MHz and channels 11 through 36 use `2406 + 2C` MHz to leave 2426 MHz for primary channel 38
        #[allow(clippy::arithmetic_side_effects, reason = "can never overflow")]
        match channel {
            37 => 2,
            38 => 26,
            39 => 80,
            idx @ 0..=10 => (idx * 2) + 4,
            idx @ 11..=36 => (idx * 2) + 6,
            _ => panic!("invalid channel index"),
        }
    }

    /// Configures the RF frequency and whitening state for a BLE channel
    fn enter_channel(&mut self, channel: u8) {
        // Convert the channel index before applying its frequency and whitening seed
        let frequency = self.channel_frequency(channel);
        // SAFETY: Every BLE frequency offset fits the `0b0XXX_XXXX` field
        self.radio.frequency.write(|writer| writer.frequency().variant(frequency).map().default());
        // SAFETY: BLE channel indices fit the writable `0b00XX_XXXX` field
        self.radio.datawhiteiv.write(|writer| writer.datawhiteiv().variant(channel));
    }

    /// Configures the PHY and the start and disable shortcuts for the next packet
    fn set_phy(&mut self, coded_phy_s8: bool, is_tx: bool) {
        // nRF52840 anomaly 191: enable the long-range override for coded PHY and clear it for LE 1M
        // SAFETY: Nordic specifies this aligned RADIO register for anomaly 191, and we exclusively own RADIO
        #[cfg(feature = "anomaly191")]
        cortex_m::interrupt::free(|_cs| unsafe {
            let radio_override = 0x4000_1740 as *mut u32;
            let value = radio_override.read_volatile();
            radio_override.write_volatile(match coded_phy_s8 {
                true => (value & 0x7fff_00ff) | 0x8000_0000 | (196 << 8),
                false => value & 0x7fff_ffff,
            });
        });

        // Configure Coded PHY datarate
        self.radio.mode.write(|writer| match coded_phy_s8 {
            true => writer.mode().ble_lr125kbit(),
            false => writer.mode().ble_1mbit(),
        });

        // Both PHYs use a one-byte header and length. LE Coded adds a two-bit CI and three-bit TERM fields
        self.radio.pcnf0.write(|writer| {
            writer.lflen().variant(8).s0len().set_bit().s1len().variant(0).crcinc().exclude();
            match coded_phy_s8 {
                true => writer.plen().long_range().cilen().variant(2).termlen().variant(3),
                false => writer.plen()._8bit(),
            }
        });

        // A reserved coding indicator can leave RADIO decoding at the wrong rate and delay END
        #[cfg(feature = "anomaly279")]
        {
            // Enable this interrupt for coded RX so the handler can abort the packet early if the indicator is reserved
            self.radio.events_framestart.reset();
            match coded_phy_s8 && !is_tx {
                true => self.radio.intenset.write(|writer| writer.framestart().set()),
                false => self.radio.intenclr.write(|writer| writer.framestart().clear()),
            }
        }

        // Coded TX must wait until the last bit is on air before disabling the radio
        self.radio.shorts.write(|writer| {
            writer.ready_start().enabled();
            match is_tx && coded_phy_s8 {
                true => writer.phyend_disable().enabled(),
                false => writer.end_disable().enabled(),
            }
        });
    }
}

#[interrupt]
#[allow(non_snake_case, reason = "interrupt handler name is well-defined")]
fn RADIO() {
    // Early-abort if the radio is not initialized yet
    let false = RADIO_STATE.is_empty() else {
        NVIC::mask(Interrupt::RADIO);
        return;
    };

    // Handle follow-ups or completions
    let waker = RADIO_STATE.with_mut(|state| {
        // A reserved coding indicator can leave RADIO decoding at the wrong rate and delay END
        #[cfg(feature = "anomaly279")]
        if state.radio.intenset.read().framestart().is_enabled() && state.radio.events_framestart.read().bits() != 0 {
            state.radio.events_framestart.reset();
            if state.radio.pdustat.read().cistat().variant().is_none() {
                // Abort an active receive so the DISABLED handler can run promptly
                if state.radio.state.read().state().is_rx() {
                    state.radio.tasks_disable.write(|writer| writer.tasks_disable().set_bit());
                }

                // Clear any pending END so the receive is discarded and retried
                state.radio.events_end.reset();
            }
        }

        // Only DISABLED completes a packet
        if state.radio.events_disabled.read().bits() == 0 {
            return None;
        }

        // Schedule follow-up operation if required
        state.radio.events_disabled.reset();
        state.has_completion_event = match mem::take(&mut state.scheduled) {
            // We have an AUX_ADV_IND follow-up TX
            ScheduledOperation::AuxTxScheduled => !state.start_next_tx(),
            // An ADV_EXT_IND RX has been completed, and a subsequent AUX_ADV_IND is expected
            ScheduledOperation::AuxRxScheduled => !state.start_next_rx(),
            // No follow-up is pending, wake the waker
            ScheduledOperation::None => true,
        };

        // Check if we have an event or are still in progress
        if !state.has_completion_event {
            return None;
        }

        // Stop the RX counter before publishing completion so its PPI comparisons cannot repeat on wrap
        state.timer.stop();

        // No follow-up pending, mask the interrupt and take the waker
        NVIC::mask(Interrupt::RADIO);
        state.waker.take()
    });

    // Wake the waker if any
    if let Some(waker) = waker {
        waker.wake();
    }
}
