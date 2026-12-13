//! A beacon represented by its discovery and auxiliary radio packets

use crate::packet::adv::{AdvExtInd, AdvExtInd24};
use crate::packet::aux::{AuxAdvInd, AuxAdvInd9};

pub mod adv;
pub mod aux;

/// Shared, static configuration for the offered beacon service
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceConfig {
    /// The sender MAC address
    pub(crate) mac: [u8; 6],
    /// Whether the MAC address is random
    pub(crate) mac_is_random: bool,
    /// The advertisement **set** ID to classify the set of data we are transmitting
    pub(crate) adv_set_id: u8,
    /// The UUID of our service
    pub(crate) service_uuid: u128,
}
impl ServiceConfig {
    /// Creates a new service config
    pub const fn new(mac: [u8; 6], adv_set_id: u8, service_uuid: u128) -> Self {
        assert!(adv_set_id <= 0x0f, "advertising set identifier exceeds 4 bits");

        Self { mac, mac_is_random: false, adv_set_id, service_uuid }
    }

    /// Sets whether the configured MAC address is random
    pub fn set_mac_is_random(mut self, mac_is_random: bool) -> Self {
        self.mac_is_random = mac_is_random;
        self
    }
}

/// Dynamic, per-TX configuration for a specific transmission itself
#[derive(Debug, Clone, Copy)]
pub struct TxConfig<Data> {
    /// Whether to use BLE Coded PHY S=8, or BLE 1M for the adv packet
    pub(crate) adv_coded_phy_s8: bool,
    /// The primary channel to send the ADV_EXT_IND over
    pub(crate) adv_channel: u8,
    /// Whether to use BLE Coded PHY S=8, or BLE 1M for the aux packet
    pub(crate) aux_coded_phy_s8: bool,
    /// The secondary channel to send the AUX_ADV_IND over
    pub(crate) aux_channel: u8,
    /// The offset for the AUX_ADV_IND packet after the ADV_EXT_IND packet
    pub(crate) aux_offset_us: u32,
    /// The data ID for detection of same-data packets (useful to skip retransmissions of known data)
    pub(crate) adv_data_id: u16,
    /// The data payload to transmit
    pub(crate) data: Data,
}
impl<Data> TxConfig<Data>
where
    Data: AsRef<[u8]>,
{
    /// Creates a new TX config with the given channels, data ID, and payload data
    ///
    /// # Panics
    /// Panics if an identifier or the payload is larger than 227 bytes, the advertisement channel is outside `37..=39`,
    /// or the auxiliary channel is outside `0..=36`.
    pub fn new(adv_channel: u8, aux_channel: u8, adv_data_id: u16, payload: Data) -> Self {
        assert!(payload.as_ref().len() <= BeaconPacket::MAX_PAYLOAD_LEN, "payload is too large");
        assert!(adv_data_id <= 0x0fff, "data identifier exceeds 12 bits");
        assert!(matches!(adv_channel, 37..=39), "invalid adv channel");
        assert!(aux_channel <= 36, "invalid aux data channel");

        let adv_coded_phy_s8 = false;
        let aux_coded_phy_s8 = false;
        let aux_offset_us = BeaconPacket::MIN_AUX_OFFSET_US;
        Self { adv_coded_phy_s8, adv_channel, adv_data_id, aux_coded_phy_s8, aux_channel, aux_offset_us, data: payload }
    }

    /// Sets a custom offset for the AUX_ADV_IND packet
    ///
    /// # Panics
    /// Panics if the AUX_ADV_IND offset is outside `450..=2_457_599` us for 1M, or outside `1_470..=2_457_599` us for
    /// ADV_EXT_IND Coded PHY S=8.
    pub fn set_aux_offset_us(mut self, aux_offset_us: u32) -> Self {
        assert!(aux_offset_us <= BeaconPacket::MAX_AUX_OFFSET_US, "aux offset is too large");
        match self.adv_coded_phy_s8 {
            false => assert!(aux_offset_us >= BeaconPacket::MIN_AUX_OFFSET_US, "aux offset is too small"),
            true => assert!(aux_offset_us >= BeaconPacket::MIN_AUX_OFFSET_US_PHYS8, "aux offset is too small"),
        }

        self.aux_offset_us = aux_offset_us;
        self
    }

    /// Enables or disable BLE Coded PHY S=8
    ///
    /// # Panics
    /// Panics if the AUX_ADV_IND offset is outside `450..=2_457_599` us for 1M, or outside `1_470..=2_457_599` us for
    /// ADV_EXT_IND Coded PHY S=8.
    pub fn set_coded_phy_s8(mut self, adv_coded_phy_s8: bool, aux_coded_phy_s8: bool) -> Self {
        match adv_coded_phy_s8 {
            false => assert!(self.aux_offset_us >= BeaconPacket::MIN_AUX_OFFSET_US, "aux offset is too small"),
            true => assert!(self.aux_offset_us >= BeaconPacket::MIN_AUX_OFFSET_US_PHYS8, "aux offset is too small"),
        }

        self.adv_coded_phy_s8 = adv_coded_phy_s8;
        self.aux_coded_phy_s8 = aux_coded_phy_s8;
        self
    }
}

/// Dynamic, per-RX configuration for a specific transmission itself
#[derive(Debug, Clone, Copy)]
pub struct RxConfig {
    /// Whether to use BLE Coded PHY S=8, or BLE 1M for the adv packet
    pub(crate) adv_coded_phy_s8: bool,
    /// The primary channel to send the ADV_EXT_IND over
    pub(crate) adv_channel: u8,
    /// A filter to conditionally skip follow-up `AuxAdvInd` packets to save radio time
    pub(crate) filter: fn(AdvExtInd) -> bool,
}
impl RxConfig {
    /// Creates a new RX config with the given channel
    ///
    /// # Panics
    /// Panics if the advertisement channel is outside `37..=39`.
    pub fn new(adv_channel: u8) -> Self {
        assert!(matches!(adv_channel, 37..=39), "invalid adv channel");

        let adv_coded_phy_s8 = false;
        let filter = |_| true;
        Self { adv_coded_phy_s8, adv_channel, filter }
    }

    /// Enables or disable BLE Coded PHY S=8
    pub fn set_coded_phy_s8(mut self, adv_coded_phy_s8: bool) -> Self {
        self.adv_coded_phy_s8 = adv_coded_phy_s8;
        self
    }

    /// Sets filter to conditionally skip follow-up `AuxAdvInd` packets to save radio time
    ///
    /// # Semantics
    /// The callback follows the same semantics as [`Iterator::filter`], where the element is retained if the callback
    /// returns `true`, and dropped if the callback returns `false`.
    pub fn set_filter(mut self, predicate: fn(AdvExtInd) -> bool) -> Self {
        self.filter = predicate;
        self
    }
}

/// A beacon with one auxiliary PDU carrying a 128-bit Service Data element
#[derive(Clone, Copy)]
pub struct BeaconPacket {
    /// The discovery packet
    adv: AdvExtInd,
    /// The auxiliary data packet
    aux: AuxAdvInd,
}
impl BeaconPacket {
    /// The maximum length of the application payload in bytes
    pub const MAX_PAYLOAD_LEN: usize = AuxAdvInd9::MAX_PAYLOAD_LEN;

    /// First 30 µs boundary after 136 µs of discovery airtime and 300 µs of auxiliary frame space for 1M
    pub const MIN_AUX_OFFSET_US: u32 = 450;
    /// First 30 µs boundary after 1168 µs of discovery airtime and 300 µs of auxiliary frame space for Coded PHY S=8
    pub const MIN_AUX_OFFSET_US_PHYS8: u32 = 1_470;
    /// Last microsecond in the final 13-bit window in 300 µs units
    pub const MAX_AUX_OFFSET_US: u32 = 8192 * 300 - 1;

    /// Creates a new beacon packet from the given config and payload
    pub fn new<Data>(service: ServiceConfig, tx: TxConfig<Data>) -> Self
    where
        Data: AsRef<[u8]>,
    {
        // Leave at least 300 µs after the coded discovery packet before starting the auxiliary packet
        let (offset_count, unit_bit) = match tx.aux_offset_us < 245_700 {
            true => (tx.aux_offset_us / 30, 0),
            false => (tx.aux_offset_us / 300, AdvExtInd::AUX_OFFSET_UNIT_BIT),
        };

        // Convert MAC and assemble advertisement identifiers
        let [low, high] = (offset_count as u16).to_le_bytes();
        let [m0, m1, m2, m3, m4, m5] = service.mac;
        let adi = ((service.adv_set_id as u16) << 12) | tx.adv_data_id;
        let aux_ptr_phy_s8 = match tx.aux_coded_phy_s8 {
            true => AdvExtInd::AUX_CODED_PHY,
            false => 0,
        };

        // Create ADV_EXT_IND type 24 packet
        let adv24 = AdvExtInd24 {
            aux_ptr: [tx.aux_channel | unit_bit, low, high | aux_ptr_phy_s8],
            adi: adi.to_le_bytes(),
            _channel: tx.adv_channel,
            _coded_phy_s8: tx.adv_coded_phy_s8 as u8,
            ..AdvExtInd24::EMPTY
        };

        // Create AUX_ADV_IND type 9 packet
        let data = tx.data.as_ref();
        #[allow(clippy::arithmetic_side_effects, reason = "the validated payload and headers fit in one PDU")]
        let mut aux9 = AuxAdvInd9 {
            header: AuxAdvInd::EXT_ADV_PDU | ((service.mac_is_random as u8) << 6),
            len: AuxAdvInd9::PDU_OVERHEAD + data.len() as u8,
            mac: [m5, m4, m3, m2, m1, m0],
            adi: adi.to_le_bytes(),
            ad_len: AuxAdvInd::AD_OVERHEAD + data.len() as u8,
            service_uuid: service.service_uuid.to_le_bytes(),
            payload: [0; _],
            ..AuxAdvInd9::EMPTY
        };

        // Create AUX_ADV_IND packet
        #[allow(clippy::indexing_slicing, reason = "the TX config validates the payload length")]
        aux9.payload[..data.len()].copy_from_slice(data);

        // Init self
        Self { adv: AdvExtInd { adv24 }, aux: AuxAdvInd { aux9 } }
    }

    /// Validates a received pair and adopts both radio buffers
    pub fn from_radio(adv: AdvExtInd, aux: AuxAdvInd) -> Option<Self> {
        // Ensure the `AdvExtInd` packet has a valid aux pointer, and that the aux packet is valid
        let _valid_aux_windows = adv.valid_aux_ptr()?;
        let _valid_aux_payload = aux.valid_payload()?;

        // Exactly one PDU carries AdvA. Both must identify the same advertising set and data.
        // SAFETY: Each flag pair selects the corresponding on-air bodies.
        let (adv_adi, aux_adi) = match (adv.as_untyped().flags, unsafe { aux.aux9.flags }) {
            (AdvExtInd::FLAGS_24, AuxAdvInd::FLAGS_8) => unsafe { (adv.adv24.adi, aux.aux8.adi) },
            (AdvExtInd::FLAGS_24, AuxAdvInd::FLAGS_9) => unsafe { (adv.adv24.adi, aux.aux9.adi) },
            (AdvExtInd::FLAGS_25, AuxAdvInd::FLAGS_8) => unsafe { (adv.adv25.adi, aux.aux8.adi) },
            _ => return None,
        };

        // See if adv and aux match
        if adv_adi != aux_adi {
            return None;
        }

        // Init self
        Some(Self { adv, aux })
    }

    /// Copies the two packets for TX using the stored auxiliary pointer
    pub fn tx_radio(&self) -> (AdvExtInd, AuxAdvInd) {
        (self.adv, self.aux)
    }

    /// The advertiser MAC in display order as `(mac, mac_is_random)`
    pub fn mac(&self) -> Option<([u8; 6], bool)> {
        // Take the MAC either from the adv or aux packet
        let ([m5, m4, m3, m2, m1, m0], header) = match (self.adv.as_25(), self.aux.as_9()) {
            (Some(adv), None) => (adv.mac, adv.header),
            (None, Some(aux)) => (aux.mac, aux.header),
            _ => return None,
        };

        // Return MAC address and randomness flag
        Some(([m0, m1, m2, m3, m4, m5], header & AuxAdvInd::RANDOM_ADDRESS != 0))
    }

    /// The four-bit advertising set ID from ADI
    pub fn advertising_set_id(&self) -> u8 {
        // SAFETY: The validated primary flags select the body containing ADI
        let adi = match self.adv.as_untyped().flags {
            AdvExtInd::FLAGS_24 => unsafe { self.adv.adv24.adi },
            AdvExtInd::FLAGS_25 => unsafe { self.adv.adv25.adi },
            _ => unreachable!("invalid adv packet flags"),
        };

        // Decode advertising set ID
        (u16::from_le_bytes(adi) >> 12) as u8
    }

    /// The twelve-bit advertising data ID from ADI
    pub fn data_id(&self) -> u16 {
        // SAFETY: The validated primary flags select the body containing ADI
        let adi = match self.adv.as_untyped().flags {
            AdvExtInd::FLAGS_24 => unsafe { self.adv.adv24.adi },
            AdvExtInd::FLAGS_25 => unsafe { self.adv.adv25.adi },
            _ => unreachable!("invalid adv packet flags"),
        };

        // Decode data ID
        u16::from_le_bytes(adi) & 0x0fff
    }

    /// The 128-bit UUID identifying the advertised service
    pub fn service_uuid(&self) -> u128 {
        // SAFETY: The validated auxiliary flags select the body containing Service Data.
        let uuid = match unsafe { self.aux.aux9.flags } {
            AuxAdvInd::FLAGS_8 => unsafe { self.aux.aux8.service_uuid },
            AuxAdvInd::FLAGS_9 => unsafe { self.aux.aux9.service_uuid },
            _ => unreachable!("invalid aux packet flags"),
        };

        // Represent the UUID as u128
        u128::from_le_bytes(uuid)
    }

    /// Borrows the application bytes from the Service Data element
    pub fn payload(&self) -> &[u8] {
        self.aux.valid_payload().expect("aux packet is invalid")
    }
}
