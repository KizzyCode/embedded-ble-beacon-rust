//! Receives BLE beacons and prints them through semihosting

#![no_std]
#![no_main]

use core::future::Future;
use core::panic::PanicInfo;
use core::pin::pin;
use core::str;
use core::task::{Context, Waker};
use cortex_m_rt::entry;
use nrf52840_ble_beacon::BleRadio;
use nrf52840_ble_beacon::hal::{HfClock, Ppi, RawTimer};
use nrf52840_ble_beacon::packet::RxConfig;
use nrf52840_pac::Peripherals;

const SERVICE_UUID: u128 = 0x38109E50_92BF_4FA7_BAAA_6767CE0B8421;

#[entry]
fn main() -> ! {
    let mut app = pin!(receive());
    let mut context = Context::from_waker(Waker::noop());
    loop {
        let _ = app.as_mut().poll(&mut context);
    }
}

async fn receive() -> ! {
    let peripherals = Peripherals::take().expect("peripherals already taken");
    let clock = HfClock::start(peripherals.CLOCK);
    let (ppi0, ppi1) = Ppi::new(peripherals.PPI).channels();
    let mut radio = BleRadio::new(peripherals.RADIO, RawTimer::Timer0(peripherals.TIMER0), ppi0, ppi1, clock);

    let rxconfig = RxConfig::new(37);
    let mut rxnum = 0u16;
    'recv_loop: loop {
        let Some(packet) = radio.receive(&rxconfig).await else {
            continue 'recv_loop;
        };

        if packet.service_uuid() == SERVICE_UUID {
            let mac = packet.mac();
            let Ok(payload) = str::from_utf8(packet.payload()) else {
                continue 'recv_loop;
            };

            #[cfg(debug_assertions)]
            cortex_m_semihosting::hprintln!("RX 0x{rxnum:04X}: {mac:02X?} {payload}");
            rxnum = rxnum.wrapping_add(1);
        }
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
