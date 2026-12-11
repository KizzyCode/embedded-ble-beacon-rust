//! EasyDMA raw packet layouts

use core::mem::offset_of;

/// A low-level, DMA-compatible discovery PDU with ADI and AuxPtr
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(4))]
pub struct AdvExtInd {
    /// The physical channel header stored in S0
    pub header: u8,
    /// The number of bytes used in the PDU payload
    pub len: u8,
    /// AdvMode and extended header length
    pub format: u8,
    /// Extended header flags
    pub flags: u8,
    /// SID and DID in little-endian order
    pub adi: [u8; 2],
    /// Channel, clock accuracy, offset unit, offset count, and PHY
    pub aux_ptr: [u8; 3],
    /// Remaining capacity for receiving any PDU length the radio can write
    pub unused: [u8; Self::UNUSED_LEN],
    /// Channel to send this packet over, not used by the radio DMA, and not set during RX
    pub _channel: u8,
    /// PHY mode to send this packet with, not used by the radio DMA, and not set during RX
    pub _coded_phy_s8: bool,
}
impl AdvExtInd {
    /// The fixed discovery PDU payload length in bytes
    pub const PDU_LEN: u8 = 7;
    /// Trailing bytes reserved to reach the maximum RADIO payload length
    pub const UNUSED_LEN: usize = u8::MAX as usize - Self::PDU_LEN as usize;
    /// AdvMode 0 and extended header length 6
    pub const FORMAT: u8 = 0b00_000110;
    /// **Exactly** ADI and AuxPtr are present
    pub const FLAGS: u8 = 0b0001_1000;
    /// The six AuxPtr bits that encode the secondary channel
    pub const AUX_CHANNEL_MASK: u8 = 0x3f;
    /// The AuxPtr bit that selects 300 µs units when set and 30 µs units when clear
    pub const AUX_OFFSET_UNIT_BIT: u8 = 0x80;
    /// PHY mode in the upper three bits of the final AuxPtr byte
    pub const AUX_CODED_MASK: u8 = 0b111_00000;
    /// LE Coded in the upper three bits of the final AuxPtr byte
    pub const AUX_CODED_PHY: u8 = 0b010_00000;
    /// The PDU type shared by ADV_EXT_IND and AUX_ADV_IND
    pub const EXT_ADV_PDU: u8 = 0x07;

    /// Initial storage with the fixed discovery fields
    pub const EMPTY: Self = Self {
        header: Self::EXT_ADV_PDU,
        len: Self::PDU_LEN,
        format: Self::FORMAT,
        flags: Self::FLAGS,
        adi: [0; 2],
        aux_ptr: [0; 3],
        unused: [0; Self::UNUSED_LEN],
        _channel: 0,
        _coded_phy_s8: false,
    };

    /// Validates the adv packet and returns the semantically sound aux pointer
    pub fn valid_aux_ptr(&self) -> Option<[u8; 3]> {
        // Check the fixed fields of a discovery PDU carrying ADI and AuxPtr
        let adv_config = (self.header, self.len, self.format, self.flags);
        let (Self::EXT_ADV_PDU, Self::PDU_LEN, Self::FORMAT, Self::FLAGS) = adv_config else {
            return None;
        };

        // Follow only secondary channels on LE 1M or LE Coded
        let [channel_and_unit, low, high] = self.aux_ptr;
        let channel = channel_and_unit & Self::AUX_CHANNEL_MASK;
        let (0..=36, 0 | Self::AUX_CODED_PHY) = (channel, high & Self::AUX_CODED_MASK) else {
            return None;
        };

        // A zero offset means there is no auxiliary packet to follow
        let offset_count = u16::from_le_bytes([low, high & 0x1f]);
        let 1.. = offset_count else {
            return None;
        };

        // Return the entire aux pointer
        Some(self.aux_ptr)
    }
}
/// Compile-time assertion that `AdvExtInd` matches the required memory layout
const _ASSERT_ADVEXTIND_LAYOUT: () = {
    // Validate DMA alignment
    assert!(align_of::<AdvExtInd>() == 4);
    assert!(offset_of!(AdvExtInd, header) == 0);
    assert!(offset_of!(AdvExtInd, len) == 1);
    assert!(offset_of!(AdvExtInd, format) == 2);
    assert!(offset_of!(AdvExtInd, flags) == 3);
    assert!(offset_of!(AdvExtInd, adi) == 4);
    assert!(offset_of!(AdvExtInd, aux_ptr) == 6);
    assert!(offset_of!(AdvExtInd, unused) == 9);
    // Validate that the metadata fields start after the required DMA block
    assert!(offset_of!(AdvExtInd, _channel) >= 257);
};

/// A low-level, DMA-compatible, single auxiliary PDU with AdvA, ADI, and one 128-bit Service Data element
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(4))]
pub struct AuxAdvInd {
    /// The physical channel header stored in S0
    pub header: u8,
    /// The number of bytes used in the PDU payload
    pub len: u8,
    /// AdvMode and extended header length
    pub format: u8,
    /// Extended header flags
    pub flags: u8,
    /// AdvA in on-air byte order
    pub mac: [u8; 6],
    /// SID and DID in little-endian order
    pub adi: [u8; 2],
    /// The number of bytes after the Advertising Data length byte
    pub ad_len: u8,
    /// The Advertising Data type
    pub ad_type: u8,
    /// The 128-bit Service Data UUID in little-endian order
    pub service_uuid: [u8; 16],
    /// Application payload followed by unused EasyDMA storage
    pub payload: [u8; Self::MAX_PAYLOAD_LEN],
}
impl AuxAdvInd {
    /// AdvMode 0 and extended header length 9
    pub const FORMAT: u8 = 0b00_001001;
    /// Exactly AdvA and ADI are present
    pub const FLAGS: u8 = 0b0000_1001;
    /// Advertising Data type for Service Data with a 128-bit UUID
    pub const SERVICE_DATA_128: u8 = 0x21;
    /// One AD type byte followed by the 128-bit UUID
    pub const AD_OVERHEAD: u8 = 17;
    /// Ten extended header bytes, the AD length, and the Service Data prefix
    pub const PDU_OVERHEAD: u8 = 11 + Self::AD_OVERHEAD;
    /// Maximum application payload length in bytes after the PDU overhead
    pub const MAX_PAYLOAD_LEN: usize = u8::MAX as usize - Self::PDU_OVERHEAD as usize;
    /// The PDU type shared by ADV_EXT_IND and AUX_ADV_IND
    pub const EXT_ADV_PDU: u8 = AdvExtInd::EXT_ADV_PDU;
    /// The TxAdd bit that marks AdvA as a random address
    pub const RANDOM_ADDRESS: u8 = 0x40;

    /// Initial storage for an empty 128-bit Service Data element
    pub const EMPTY: Self = Self {
        header: Self::EXT_ADV_PDU,
        len: Self::PDU_OVERHEAD,
        format: Self::FORMAT,
        flags: Self::FLAGS,
        mac: [0; 6],
        adi: [0; 2],
        ad_len: Self::AD_OVERHEAD,
        ad_type: Self::SERVICE_DATA_128,
        service_uuid: [0; 16],
        payload: [0; Self::MAX_PAYLOAD_LEN],
    };

    /// Validates the auxiliary packet and returns the payload
    pub fn valid_payload(&self) -> Option<&[u8]> {
        // Check the fixed fields of an auxiliary PDU carrying 128-bit Service Data
        let aux_config = (self.header & !Self::RANDOM_ADDRESS, self.format, self.flags, self.ad_type);
        let (Self::EXT_ADV_PDU, Self::FORMAT, Self::FLAGS, Self::SERVICE_DATA_128) = aux_config else {
            return None;
        };

        // The Service Data element must account for the entire PDU payload after the headers
        let pdu_payload_len = self.len.checked_sub(AuxAdvInd::PDU_OVERHEAD)?;
        let service_payload_len = self.ad_len.checked_sub(AuxAdvInd::AD_OVERHEAD)?;
        let true = service_payload_len == pdu_payload_len else {
            return None;
        };

        #[allow(clippy::indexing_slicing, reason = "the length can never overflow the buffer")]
        Some(&self.payload[..service_payload_len as usize])
    }
}
/// Compile-time assertion that `AuxAdvInd` matches the required memory layout
const _ASSERT_AUXADVIND_LAYOUT: () = {
    // Validate DMA alignment
    assert!(align_of::<AuxAdvInd>() == 4);
    assert!(offset_of!(AuxAdvInd, header) == 0);
    assert!(offset_of!(AuxAdvInd, len) == 1);
    assert!(offset_of!(AuxAdvInd, format) == 2);
    assert!(offset_of!(AuxAdvInd, flags) == 3);
    assert!(offset_of!(AuxAdvInd, mac) == 4);
    assert!(offset_of!(AuxAdvInd, adi) == 10);
    assert!(offset_of!(AuxAdvInd, ad_len) == 12);
    assert!(offset_of!(AuxAdvInd, ad_type) == 13);
    assert!(offset_of!(AuxAdvInd, service_uuid) == 14);
    assert!(offset_of!(AuxAdvInd, payload) == 30);
};
