[![License BSD-2-Clause](https://img.shields.io/badge/License-BSD--2--Clause-blue.svg)](https://opensource.org/licenses/BSD-2-Clause)
[![License MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![AppVeyor CI](https://ci.appveyor.com/api/projects/status/github/KizzyCode/nrf52840-ble-beacon-rust?svg=true)](https://ci.appveyor.com/project/KizzyCode/nrf52840-ble-beacon-rust)
[![docs.rs](https://docs.rs/nrf52840-ble-beacon/badge.svg)](https://docs.rs/nrf52840-ble-beacon)
[![crates.io](https://img.shields.io/crates/v/nrf52840-ble-beacon.svg)](https://crates.io/crates/nrf52840-ble-beacon)
[![Download numbers](https://img.shields.io/crates/d/nrf52840-ble-beacon.svg)](https://crates.io/crates/nrf52840-ble-beacon)
[![dependency status](https://deps.rs/crate/nrf52840-ble-beacon/latest/status.svg)](https://deps.rs/crate/nrf52840-ble-beacon)

# `nrf52840-ble-beacon`
Welcome to `nrf52840-ble-beacon` 🎉

`nrf52840-ble-beacon` is a minimal crate to send and receive BLE beacons by driving the radio peripheral directly and
without utilizing a firmware blob, radio SDK or protocol stack. The default build accesses peripherals directly through
`nrf52840-pac`.


## Here Be Dragons
This crate aims at providing a minimal implementation with simple best-effort interoperability for service-data beacons.
This also means it is _intentionally_ not a full protocol stack, and it _intentionally_ prioritizes simplicity over full
correctness and edge-case considerations.


## Example
```rust,no_run
use nrf52840_ble_beacon::hal::DeviceInfo;
use nrf52840_ble_beacon::packet::{BeaconPacket, RxConfig, ServiceConfig, TxConfig};
use nrf52840_ble_beacon::BleRadio;

const SERVICE_UUID: u128 = 0x89535270_64A1_4CC9_A1B5_D990B0ABA07A;
const PAYLOAD: &str = "testolope";

async fn send(radio: &mut BleRadio, device_info: DeviceInfo) {
    // Send the payload on advertisement channel 37 and secondary channel 0
    let service = ServiceConfig::new(device_info.mac_address(), 0, SERVICE_UUID);
    let txconfig = TxConfig::new(37, 0, 0, PAYLOAD.as_bytes());
    
    // Advertise packet
    let packet = BeaconPacket::new(service, txconfig);
    radio.as_tx().send(&packet).await;
}

async fn receive(radio: &mut BleRadio) {
    let rxconfig = RxConfig::new(37);
    let packet = radio.as_rx().receive(rxconfig).await;

    if packet.service_uuid() == SERVICE_UUID {
        let (mac, mac_is_random) = packet.mac();
        let payload = packet.payload();
        todo!("do something with the incoming data here");
    }
}
```

## TODO
- [ ] Support for Coded PHY
