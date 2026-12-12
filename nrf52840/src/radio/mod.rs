//! The underlying radio driver

mod statemachine;

use crate::cell::MutexCell;
use crate::hal::{HfClock, PpiCh, RawTimer};
use crate::packet::{BeaconPacket, RxConfig};
use crate::radio::statemachine::RadioStatemachine;
use core::future::Future;
use core::pin::Pin;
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

    /// The radio as RX radio instance
    pub fn receive(&mut self, rx: &RxConfig) -> RxTask<'_> {
        self.statemachine.with_mut(|state| state.set_filter_rx(rx.filter));
        self.statemachine.with_mut(|state| state.start_rx(rx.adv_channel, rx.adv_coded_phy_s8));
        RxTask { radio: self }
    }

    /// The radio as TX radio instance
    pub fn send(&mut self, packet: &BeaconPacket) -> TxTask<'_> {
        let (adv, aux) = packet.tx_radio();
        self.statemachine.with_mut(|state| state.start_tx(adv, aux));
        TxTask { radio: self }
    }
}
impl Drop for BleRadio {
    fn drop(&mut self) {
        self.statemachine.with_mut(RadioStatemachine::stop);
    }
}

/// An RX task
pub struct RxTask<'a> {
    /// The underlying radio
    radio: &'a mut BleRadio,
}
impl Future for RxTask<'_> {
    type Output = Option<BeaconPacket>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        // Yield if the radio has not made any progress yet
        let true = self.radio.statemachine.with_mut(|state| state.poll_event(cx)) else {
            return Poll::Pending;
        };

        // Attempt to finalize the RX operation or retry
        let Some((adv, aux)) = self.radio.statemachine.with_mut(RadioStatemachine::complete_rx) else {
            return Poll::Ready(None);
        };

        // Parse the received packet
        Poll::Ready(BeaconPacket::from_radio(adv, aux))
    }
}
impl Drop for RxTask<'_> {
    fn drop(&mut self) {
        // Drop any existing filter by setting a retain-all "filter"
        self.radio.statemachine.with_mut(|state| state.set_filter_rx(|_| true));
        self.radio.statemachine.with_mut(RadioStatemachine::stop);
    }
}

/// A TX task
pub struct TxTask<'a> {
    /// The underlying radio
    radio: &'a mut BleRadio,
}
impl Future for TxTask<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        match self.radio.statemachine.with_mut(|state| state.poll_event(cx)) {
            true => Poll::Ready(()),
            false => Poll::Pending,
        }
    }
}
impl Drop for TxTask<'_> {
    fn drop(&mut self) {
        self.radio.statemachine.with_mut(RadioStatemachine::stop);
    }
}
