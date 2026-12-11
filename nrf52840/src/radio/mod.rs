//! The underlying radio driver

mod statemachine;

use crate::cell::MutexCell;
use crate::hal::{HfClock, PpiCh, RawTimer};
use crate::packet::{BeaconPacket, RxConfig};
use crate::radio::statemachine::RadioStatemachine;
use core::future::{self, Future};
use core::task::{Context, Poll};
use nrf52840_pac::RADIO;

/// The raw radio peripheral configured for BLE beacon transmission
pub struct BleRadio {
    /// The underlying radio statemachine
    statemachine: &'static MutexCell<RadioStatemachine>,
}
impl BleRadio {
    /// Initializes the RADIO for BLE extended advertising
    pub fn new(radio: RADIO, timer: RawTimer, ppi0: PpiCh, ppi1: PpiCh, clk: HfClock) -> Self {
        let statemachine = RadioStatemachine::init(radio, timer, ppi0, ppi1, clk);
        Self { statemachine }
    }

    /// Configures the shared BLE PHY and packet format
    pub fn startup(&mut self) {
        self.statemachine.with_mut(RadioStatemachine::startup);
    }

    /// Returns RADIO and its scheduling resources to a clean inactive state
    pub fn shutdown(&mut self) {
        self.statemachine.with_mut(RadioStatemachine::shutdown);
    }

    /// The radio as RX radio instance
    pub fn as_rx(&mut self) -> BleRadioRx<'_> {
        BleRadioRx { radio: self }
    }

    /// The radio as TX radio instance
    pub fn as_tx(&mut self) -> BleRadioTx<'_> {
        BleRadioTx { radio: self }
    }

    /// Polls the RADIO completion state
    fn poll_event(&mut self, context: &mut Context<'_>) -> bool {
        self.statemachine.with_mut(|state| state.poll_event(context))
    }
}
impl Drop for BleRadio {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// An exclusive view of the radio for receiving BLE beacons
pub struct BleRadioRx<'a> {
    /// The underlying radio
    radio: &'a mut BleRadio,
}
impl<'a> BleRadioRx<'a> {
    /// Starts listening on a primary advertising channel and waits for a complete beacon
    pub fn receive(&mut self, rx_config: RxConfig) -> impl Future<Output = BeaconPacket> {
        self.radio.statemachine.with_mut(|state| state.set_filter_rx(rx_config.filter));
        self.radio.statemachine.with_mut(|state| state.start_rx(rx_config.adv_channel, rx_config.adv_coded_phy_s8));

        future::poll_fn(move |cx| {
            // Yield if the radio has not made any progress yet
            let true = self.radio.poll_event(cx) else {
                return Poll::Pending;
            };

            // Attempt to finalize the RX operation or retry
            if let Some((adv, aux)) = self.radio.statemachine.with_mut(RadioStatemachine::complete_rx)
                && let Some(packet) = BeaconPacket::from_radio(adv, aux)
            {
                // We have received a valid packet
                self.radio.shutdown();
                Poll::Ready(packet)
            } else {
                // Whatever we received was not what we expected, so try again
                (self.radio.statemachine)
                    .with_mut(|state| state.start_rx(rx_config.adv_channel, rx_config.adv_coded_phy_s8));
                Poll::Pending
            }
        })
    }
}
impl Drop for BleRadioRx<'_> {
    fn drop(&mut self) {
        // Drop any existing filter by setting a retain-all "filter"
        self.radio.statemachine.with_mut(|state| state.set_filter_rx(|_| true));
    }
}

/// An exclusive view of the radio for transmitting BLE beacons
pub struct BleRadioTx<'a> {
    /// The underlying radio
    radio: &'a mut BleRadio,
}
impl<'a> BleRadioTx<'a> {
    /// Starts one advertising event
    ///
    pub fn send(&mut self, packet: &BeaconPacket) -> impl Future<Output = ()> {
        let (adv, aux) = packet.tx_radio();
        self.radio.statemachine.with_mut(|state| state.start_tx(adv, aux));

        future::poll_fn(|cx| match self.radio.poll_event(cx) {
            true => Poll::Ready(()),
            false => Poll::Pending,
        })
    }
}
