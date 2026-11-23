//! Broadcasts a BLE beacon about once per second

#![no_std]
#![no_main]

use core::future::Future;
use core::panic::PanicInfo;
use core::pin::pin;
use core::task::{Context, Waker};
use cortex_m::delay::Delay;
use cortex_m_rt::entry;
use nrf52840_ble_beacon::ble::tx::TxPacket;
use nrf52840_ble_beacon::hal::{DeviceInfo, HfClock, Ppi, RawTimer};
use nrf52840_ble_beacon::{BleBeaconTxRadio, BleRadio};
use nrf52840_pac::{CorePeripherals, Peripherals};

const SERVICE_UUID: u128 = 0x38109E50_92BF_4FA7_BAAA_6767CE0B8421;

#[entry]
fn main() -> ! {
    let mut app = pin!(send());
    let mut context = Context::from_waker(Waker::noop());
    loop {
        let _ = app.as_mut().poll(&mut context);
    }
}

async fn send() -> ! {
    let peripherals = Peripherals::take().expect("peripherals already taken");
    let core = CorePeripherals::take().expect("core peripherals already taken");
    let mut delay = Delay::new(core.SYST, 64_000_000);
    let device = DeviceInfo::new(&peripherals.FICR);
    let clock = HfClock::start(peripherals.CLOCK);
    let (ppi0, ppi1) = Ppi::new(peripherals.PPI).channels();
    let mut radio = BleRadio::new(peripherals.RADIO, RawTimer::Timer0(peripherals.TIMER0), ppi0, ppi1, clock);
    let mut transmitter = BleBeaconTxRadio::new(&mut radio, device);

    let packet = TxPacket::new(0, 1, SERVICE_UUID, b"::ble beacon test message");
    loop {
        transmitter.send(&packet, (37, 0)).await;
        delay.delay_ms(1_000);
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    // Disable all interrupts
    cortex_m::interrupt::disable();

    // Print the panic info via semihosting
    // Note: This will crash if no debugger is attached
    #[cfg(debug_assertions)]
    cortex_m_semihosting::hprintln!("Device panicked: {}", _info);

    // Crash and wait forever or until a watchdog kills us
    cortex_m::asm::bkpt();
    cortex_m::asm::udf();
}
