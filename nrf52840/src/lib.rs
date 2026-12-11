#![no_std]
#![doc = include_str!("../README.md")]
// Clippy lints
#![warn(clippy::large_stack_arrays)]
#![warn(clippy::arithmetic_side_effects)]
#![warn(clippy::unwrap_used)]
#![warn(clippy::indexing_slicing)]
#![warn(clippy::todo)]
#![warn(clippy::unimplemented)]
#![warn(clippy::allow_attributes_without_reason)]
#![warn(clippy::cognitive_complexity)]

mod cell;

pub mod hal;
pub mod packet;
pub mod radio;

pub use crate::packet::{BeaconPacket, RxConfig, ServiceConfig, TxConfig};
pub use crate::radio::{BleRadio, BleRadioRx, BleRadioTx};
