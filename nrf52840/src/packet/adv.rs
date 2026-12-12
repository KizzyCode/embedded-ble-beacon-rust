//! EasyDMA raw packet layouts

use core::mem::offset_of;

/// Untyped adv packet
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(4))]
pub struct AdvExtIndUntyped {
    /// The physical channel header stored in S0
    pub header: u8,
    /// The number of bytes used in the PDU payload
    pub len: u8,
    /// AdvMode and extended header length
    pub format: u8,
    /// Extended header flags
    pub flags: u8,
    /// Opaque bytes used by other representations
    pub opaque: [u8; Self::OPAQUE_LEN],
    /// Channel to send this packet over, not used by the radio DMA, and not set during RX
    pub _channel: u8,
    /// PHY mode to send this packet with, not used by the radio DMA, and not set during RX
    pub _coded_phy_s8: u8,
}
impl AdvExtIndUntyped {
    /// Opaque storage size
    pub const OPAQUE_LEN: usize = 253;
}
/// Compile-time checks for the layout of `AdvExtInd24`
const _ASSERT_ADVEXTINDANY_LAYOUT: () = {
    assert!(align_of::<AdvExtIndUntyped>() == 4);
    assert!(offset_of!(AdvExtIndUntyped, header) == 0);
    assert!(offset_of!(AdvExtIndUntyped, len) == 1);
    assert!(offset_of!(AdvExtIndUntyped, format) == 2);
    assert!(offset_of!(AdvExtIndUntyped, flags) == 3);
    assert!(offset_of!(AdvExtIndUntyped, opaque) == 4);
    assert!(offset_of!(AdvExtIndUntyped, _channel) == 257);
};

/// Discovery PDU carrying ADI and AuxPtr
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(4))]
pub struct AdvExtInd24 {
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
    pub _coded_phy_s8: u8,
}
impl AdvExtInd24 {
    /// AdvMode 0 and 6 extended-header bytes
    pub const FORMAT: u8 = 0b00_000110;
    /// Format byte followed by the extended header
    pub const PDU_LEN: u8 = 1 + Self::FORMAT;
    /// Storage available to EasyDMA after the discovery payload
    pub const UNUSED_LEN: usize = u8::MAX as usize - Self::PDU_LEN as usize;

    /// Initial storage for this packet layout
    pub const EMPTY: Self = Self {
        header: AdvExtInd::EXT_ADV_PDU,
        len: Self::PDU_LEN,
        format: Self::FORMAT,
        flags: AdvExtInd::FLAGS_24,
        adi: [0; _],
        aux_ptr: [0; _],
        unused: [0; _],
        _channel: 0,
        _coded_phy_s8: 0,
    };
}
/// Compile-time checks for the layout of `AdvExtInd24`
const _ASSERT_ADVEXTIND24_LAYOUT: () = {
    assert!(align_of::<AdvExtInd24>() == 4);
    assert!(offset_of!(AdvExtInd24, header) == 0);
    assert!(offset_of!(AdvExtInd24, len) == 1);
    assert!(offset_of!(AdvExtInd24, format) == 2);
    assert!(offset_of!(AdvExtInd24, flags) == 3);
    assert!(offset_of!(AdvExtInd24, adi) == 4);
    assert!(offset_of!(AdvExtInd24, aux_ptr) == 6);
    assert!(offset_of!(AdvExtInd24, unused) == 9);
    assert!(offset_of!(AdvExtInd24, _channel) == 257);
    assert!(offset_of!(AdvExtInd24, _coded_phy_s8) == 258);
};

/// Discovery PDU carrying AdvA, ADI and AuxPtr
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(4))]
pub struct AdvExtInd25 {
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
    /// Channel, clock accuracy, offset unit, offset count, and PHY
    pub aux_ptr: [u8; 3],
    /// Remaining capacity for receiving any PDU length the radio can write
    pub unused: [u8; Self::UNUSED_LEN],
    /// Channel to send this packet over, not used by the radio DMA, and not set during RX
    pub _channel: u8,
    /// PHY mode to send this packet with, not used by the radio DMA, and not set during RX
    pub _coded_phy_s8: u8,
}
impl AdvExtInd25 {
    /// AdvMode 0 and 12 extended-header bytes
    pub const FORMAT: u8 = 0b00_001100;
    /// Format byte followed by the extended header
    pub const PDU_LEN: u8 = 1 + Self::FORMAT;
    /// Storage available to EasyDMA after the discovery payload
    pub const UNUSED_LEN: usize = u8::MAX as usize - Self::PDU_LEN as usize;

    /// Initial storage for this packet layout
    pub const EMPTY: Self = Self {
        header: AdvExtInd::EXT_ADV_PDU,
        len: Self::PDU_LEN,
        format: Self::FORMAT,
        flags: AdvExtInd::FLAGS_25,
        mac: [0; _],
        adi: [0; _],
        aux_ptr: [0; _],
        unused: [0; _],
        _channel: 0,
        _coded_phy_s8: 0,
    };
}
/// Compile-time checks for the layout of `AdvExtInd25`
const _ASSERT_ADVEXTIND25_LAYOUT: () = {
    assert!(align_of::<AdvExtInd25>() == 4);
    assert!(offset_of!(AdvExtInd25, header) == 0);
    assert!(offset_of!(AdvExtInd25, len) == 1);
    assert!(offset_of!(AdvExtInd25, format) == 2);
    assert!(offset_of!(AdvExtInd25, flags) == 3);
    assert!(offset_of!(AdvExtInd25, mac) == 4);
    assert!(offset_of!(AdvExtInd25, adi) == 10);
    assert!(offset_of!(AdvExtInd25, aux_ptr) == 12);
    assert!(offset_of!(AdvExtInd25, unused) == 15);
    assert!(offset_of!(AdvExtInd25, _channel) == 257);
    assert!(offset_of!(AdvExtInd25, _coded_phy_s8) == 258);
};

/// A low-level, DMA-compatible discovery PDU with ADI and AuxPtr
#[derive(Clone, Copy)]
#[repr(C, align(4))]
pub union AdvExtInd {
    /// Untyped adv packet
    pub adv: AdvExtIndUntyped,
    /// Discovery view with ADI and AuxPtr
    pub adv24: AdvExtInd24,
    /// Discovery view with AdvA, ADI and AuxPtr
    pub adv25: AdvExtInd25,
}
impl AdvExtInd {
    /// Initial discovery packet for EasyDMA
    pub const EMPTY: Self = Self { adv24: AdvExtInd24::EMPTY };
    /// **Exactly** ADI and AuxPtr are present
    pub const FLAGS_24: u8 = 0b0001_1000;
    /// **Exactly** AdvA, ADI and AuxPtr are present
    pub const FLAGS_25: u8 = 0b0001_1001;
    /// The PDU type shared by ADV_EXT_IND and AUX_ADV_IND
    pub const EXT_ADV_PDU: u8 = 0b0000_0111;
    /// TxAdd marks AdvA as a random address
    pub const RANDOM_ADDRESS: u8 = 0b0_1000000;

    /// The six AuxPtr bits that encode the secondary channel
    pub const AUX_CHANNEL_MASK: u8 = 0b00_111111;
    /// The AuxPtr bit that selects 300 µs units when set and 30 µs units when clear
    pub const AUX_OFFSET_UNIT_BIT: u8 = 0b1000_0000;
    /// PHY mode in the upper three bits of the final AuxPtr byte
    pub const AUX_PHY_MASK: u8 = 0b111_00000;
    /// LE Coded in the upper three bits of the final AuxPtr byte
    pub const AUX_CODED_PHY: u8 = 0b010_00000;

    /// Gets `self` as [`AdvExtIndUntyped`]
    pub fn as_untyped(&self) -> &AdvExtIndUntyped {
        // SAFETY: `AdvExtIndAny` carries only unaligned `u8` sequences where any in-memory representation is sound
        unsafe { &self.adv }
    }

    /// Gets `self` as [`AdvExtInd24`]
    pub fn as_24(&self) -> Option<&AdvExtInd24> {
        // SAFETY: `AdvExtInd24` carries only unaligned `u8` sequences where any in-memory representation is sound.
        // Furthermore, we have validated the `flags`, so `AdvExtInd24` shoud be the correct representation.
        match self.as_untyped().flags {
            Self::FLAGS_24 => Some(unsafe { &self.adv24 }),
            _ => None,
        }
    }

    /// Gets `self` as [`AdvExtInd25`]
    pub fn as_25(&self) -> Option<&AdvExtInd25> {
        // SAFETY: `AdvExtInd25` carries only unaligned `u8` sequences where any in-memory representation is sound.
        // Furthermore, we have validated the `flags`, so `AdvExtInd25` shoud be the correct representation.
        match self.as_untyped().flags {
            Self::FLAGS_25 => Some(unsafe { &self.adv25 }),
            _ => None,
        }
    }

    /// Validates the adv packet and returns the semantically sound aux pointer
    pub fn valid_aux_ptr(&self) -> Option<[u8; 3]> {
        // Get the correct packet representation
        let (flags, header, len, format, aux_ptr) = match (self.as_24(), self.as_25()) {
            (Some(adv), None) => (adv.flags, adv.header, adv.len, adv.format, adv.aux_ptr),
            (None, Some(adv)) => (adv.flags, adv.header & !Self::RANDOM_ADDRESS, adv.len, adv.format, adv.aux_ptr),
            _ => return None,
        };

        // Validate the expected packet format
        match (flags, header, len, format) {
            (Self::FLAGS_24, Self::EXT_ADV_PDU, AdvExtInd24::PDU_LEN, AdvExtInd24::FORMAT) => (/* valid */),
            (Self::FLAGS_25, Self::EXT_ADV_PDU, AdvExtInd25::PDU_LEN, AdvExtInd25::FORMAT) => (/* valid */),
            _ => return None,
        }

        // Follow only secondary channels on LE 1M or LE Coded
        let [channel_and_unit, low, high] = aux_ptr;
        let channel = channel_and_unit & Self::AUX_CHANNEL_MASK;
        let (0..=36, 0 | Self::AUX_CODED_PHY) = (channel, high & Self::AUX_PHY_MASK) else {
            return None;
        };

        // A zero offset means there is no auxiliary packet to follow
        let offset_count = u16::from_le_bytes([low, high & 0x1f]);
        let 1.. = offset_count else {
            return None;
        };

        // Return the entire aux pointer
        Some(aux_ptr)
    }
}
/// Compile-time checks for the layout of `AdvExtInd`
const _ASSERT_ADVEXTIND_LAYOUT: () = {
    assert!(align_of::<AdvExtInd>() == 4);
    assert!(size_of::<AdvExtIndUntyped>() == size_of::<AdvExtInd24>());
    assert!(size_of::<AdvExtIndUntyped>() == size_of::<AdvExtInd25>());
    assert!(offset_of!(AdvExtIndUntyped, _channel) == offset_of!(AdvExtInd24, _channel));
    assert!(offset_of!(AdvExtIndUntyped, _channel) == offset_of!(AdvExtInd25, _channel));
};
