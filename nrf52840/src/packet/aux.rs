//! EasyDMA raw packet layouts

use core::mem::offset_of;

/// Untyped aux packet
#[derive(Clone, Copy)]
#[repr(C, align(4))]
pub struct AuxAdvIndUntyped {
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
    /// End-of-struct marker
    pub _endofstruct: (),
}
impl AuxAdvIndUntyped {
    /// Opaque storage size
    pub const OPAQUE_LEN: usize = 253;
}
/// Compile-time checks for the layout of `AuxAdvInd8`
const _ASSERT_AUXADVINDUNTYPED_LAYOUT: () = {
    assert!(align_of::<AuxAdvIndUntyped>() == 4);
    assert!(offset_of!(AuxAdvIndUntyped, header) == 0);
    assert!(offset_of!(AuxAdvIndUntyped, len) == 1);
    assert!(offset_of!(AuxAdvIndUntyped, format) == 2);
    assert!(offset_of!(AuxAdvIndUntyped, flags) == 3);
    assert!(offset_of!(AuxAdvIndUntyped, opaque) == 4);
    assert!(offset_of!(AuxAdvIndUntyped, _endofstruct) == 257);
};

/// Auxiliary PDU carrying ADI and Service Data
#[derive(Clone, Copy)]
#[repr(C, align(4))]
pub struct AuxAdvInd8 {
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
    /// The number of bytes after the Advertising Data length byte
    pub ad_len: u8,
    /// The Advertising Data type
    pub ad_type: u8,
    /// The 128-bit Service Data UUID in little-endian order
    pub service_uuid: [u8; 16],
    /// Application payload followed by unused EasyDMA storage
    pub payload: [u8; Self::MAX_PAYLOAD_LEN],
    /// End-of-struct marker
    pub _endofstruct: (),
}
impl AuxAdvInd8 {
    /// AdvMode 0 and 3 extended-header bytes
    pub const FORMAT: u8 = 0b00_000011;
    /// Format byte, extended header, AD length byte, and Service Data prefix
    pub const PDU_OVERHEAD: u8 = 1 + Self::FORMAT + 1 + AuxAdvInd::AD_OVERHEAD;
    /// Maximum application payload in a single auxiliary PDU
    pub const MAX_PAYLOAD_LEN: usize = u8::MAX as usize - Self::PDU_OVERHEAD as usize;

    /// Initial storage for this packet layout
    pub const EMPTY: Self = Self {
        header: AuxAdvInd::EXT_ADV_PDU,
        len: Self::PDU_OVERHEAD,
        format: Self::FORMAT,
        flags: AuxAdvInd::FLAGS_8,
        adi: [0; _],
        ad_len: AuxAdvInd::AD_OVERHEAD,
        ad_type: AuxAdvInd::SERVICE_DATA_128,
        service_uuid: [0; _],
        payload: [0; _],
        _endofstruct: (/* marker */),
    };
}
/// Compile-time checks for the layout of `AuxAdvInd8`
const _ASSERT_AUXADVIND8_LAYOUT: () = {
    assert!(align_of::<AuxAdvInd8>() == 4);
    assert!(offset_of!(AuxAdvInd8, header) == 0);
    assert!(offset_of!(AuxAdvInd8, len) == 1);
    assert!(offset_of!(AuxAdvInd8, format) == 2);
    assert!(offset_of!(AuxAdvInd8, flags) == 3);
    assert!(offset_of!(AuxAdvInd8, adi) == 4);
    assert!(offset_of!(AuxAdvInd8, ad_len) == 6);
    assert!(offset_of!(AuxAdvInd8, ad_type) == 7);
    assert!(offset_of!(AuxAdvInd8, service_uuid) == 8);
    assert!(offset_of!(AuxAdvInd8, payload) == 24);
    assert!(offset_of!(AuxAdvInd8, _endofstruct) == 257);
};

/// Auxiliary PDU carrying AdvA, ADI and Service Data
#[derive(Clone, Copy)]
#[repr(C, align(4))]
pub struct AuxAdvInd9 {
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
    /// End-of-struct marker
    pub _endofstruct: (),
}
impl AuxAdvInd9 {
    /// AdvMode 0 and 9 extended-header bytes
    pub const FORMAT: u8 = 0b00_001001;
    /// Format byte, extended header, AD length byte, and Service Data prefix
    pub const PDU_OVERHEAD: u8 = 1 + Self::FORMAT + 1 + AuxAdvInd::AD_OVERHEAD;
    /// Maximum application payload in a single auxiliary PDU
    pub const MAX_PAYLOAD_LEN: usize = u8::MAX as usize - Self::PDU_OVERHEAD as usize;

    /// Initial storage for this packet layout
    pub const EMPTY: Self = Self {
        header: AuxAdvInd::EXT_ADV_PDU,
        len: Self::PDU_OVERHEAD,
        format: Self::FORMAT,
        flags: AuxAdvInd::FLAGS_9,
        mac: [0; _],
        adi: [0; _],
        ad_len: AuxAdvInd::AD_OVERHEAD,
        ad_type: AuxAdvInd::SERVICE_DATA_128,
        service_uuid: [0; _],
        payload: [0; _],
        _endofstruct: (/* marker */),
    };
}
/// Compile-time checks for the layout of `AuxAdvInd9`
const _ASSERT_AUXADVIND9_LAYOUT: () = {
    assert!(align_of::<AuxAdvInd9>() == 4);
    assert!(offset_of!(AuxAdvInd9, header) == 0);
    assert!(offset_of!(AuxAdvInd9, len) == 1);
    assert!(offset_of!(AuxAdvInd9, format) == 2);
    assert!(offset_of!(AuxAdvInd9, flags) == 3);
    assert!(offset_of!(AuxAdvInd9, mac) == 4);
    assert!(offset_of!(AuxAdvInd9, adi) == 10);
    assert!(offset_of!(AuxAdvInd9, ad_len) == 12);
    assert!(offset_of!(AuxAdvInd9, ad_type) == 13);
    assert!(offset_of!(AuxAdvInd9, service_uuid) == 14);
    assert!(offset_of!(AuxAdvInd9, payload) == 30);
    assert!(offset_of!(AuxAdvInd9, _endofstruct) == 257);
};

/// DMA-compatible auxiliary packet carrying one 128-bit Service Data element.
#[derive(Clone, Copy)]
#[repr(C, align(4))]
pub union AuxAdvInd {
    /// Untyped aux packet
    pub aux: AuxAdvIndUntyped,
    /// Auxiliary view without AdvA
    pub aux8: AuxAdvInd8,
    /// Auxiliary view with AdvA
    pub aux9: AuxAdvInd9,
}
impl AuxAdvInd {
    /// Initial auxiliary packet for EasyDMA
    pub const EMPTY: Self = Self { aux9: AuxAdvInd9::EMPTY };
    /// Only ADI is present
    pub const FLAGS_8: u8 = 0b0000_1000;
    /// AdvA and ADI are present
    pub const FLAGS_9: u8 = 0b0000_1001;
    /// The PDU type shared by ADV_EXT_IND and AUX_ADV_IND
    pub const EXT_ADV_PDU: u8 = 0b0000_0111;
    /// TxAdd marks AdvA as a random address
    pub const RANDOM_ADDRESS: u8 = 0b0_1000000;
    /// Advertising Data type for 128-bit UUID Service Data
    pub const SERVICE_DATA_128: u8 = 0x21;
    /// One AD type byte followed by the 128-bit UUID
    pub const AD_OVERHEAD: u8 = 1 + size_of::<u128>() as u8;

    /// Gets `self` as [`AdvExtIndUntyped`]
    pub fn as_untyped(&self) -> &AuxAdvIndUntyped {
        // SAFETY: `AdvExtIndAny` carries only unaligned `u8` sequences where any in-memory representation is sound
        unsafe { &self.aux }
    }

    /// Gets `self` as [`AuxAdvInd8`]
    pub fn as_8(&self) -> Option<&AuxAdvInd8> {
        // SAFETY: `AuxAdvInd8` carries only unaligned `u8` sequences where any in-memory representation is sound.
        // Furthermore, we have validated the `flags`, so `AuxAdvInd8` shoud be the correct representation.
        match self.as_untyped().flags {
            Self::FLAGS_8 => Some(unsafe { &self.aux8 }),
            _ => None,
        }
    }

    /// Gets `self` as [`AuxAdvInd9`]
    pub fn as_9(&self) -> Option<&AuxAdvInd9> {
        // SAFETY: `AuxAdvInd9` carries only unaligned `u8` sequences where any in-memory representation is sound.
        // Furthermore, we have validated the `flags`, so `AuxAdvInd9` shoud be the correct representation.
        match self.as_untyped().flags {
            Self::FLAGS_9 => Some(unsafe { &self.aux9 }),
            _ => None,
        }
    }

    /// Validates the auxiliary packet and returns the payload
    pub fn valid_payload(&self) -> Option<&[u8]> {
        // Get the correct packet representation
        let (flags, header, payload_len, ad_type, ad_len, format, payload) = match (self.as_8(), self.as_9()) {
            (Some(ax), None) => (ax.flags, ax.header, ax.len, ax.ad_type, ax.ad_len, ax.format, ax.payload.as_slice()),
            (None, Some(ax)) => (ax.flags, ax.header, ax.len, ax.ad_type, ax.ad_len, ax.format, ax.payload.as_slice()),
            _ => return None,
        };

        // Validate the expected packet format
        let (header, pdu_overhead) = match (flags, format) {
            (Self::FLAGS_8, AuxAdvInd8::FORMAT) => (header, AuxAdvInd8::PDU_OVERHEAD),
            (Self::FLAGS_9, AuxAdvInd9::FORMAT) => (header & !Self::RANDOM_ADDRESS, AuxAdvInd9::PDU_OVERHEAD),
            _ => return None,
        };

        // Validate PDU header
        let payload_len = payload_len.checked_sub(pdu_overhead);
        let (Self::EXT_ADV_PDU, Some(payload_len)) = (header, payload_len) else {
            return None;
        };

        // One Service Data element fills the auxiliary payload
        if ad_type != Self::SERVICE_DATA_128 || ad_len.checked_sub(Self::AD_OVERHEAD)? != payload_len {
            return None;
        }

        // Return the payload
        payload.get(..payload_len as usize)
    }
}
/// Compile-time checks for the layout of `AuxAdvInd`
const _ASSERT_AUXADVIND_LAYOUT: () = {
    assert!(align_of::<AuxAdvInd>() == 4);
    assert!(size_of::<AuxAdvIndUntyped>() == size_of::<AuxAdvInd8>());
    assert!(size_of::<AuxAdvIndUntyped>() == size_of::<AuxAdvInd9>());
    assert!(offset_of!(AuxAdvIndUntyped, _endofstruct) == offset_of!(AuxAdvInd8, _endofstruct));
    assert!(offset_of!(AuxAdvIndUntyped, _endofstruct) == offset_of!(AuxAdvInd9, _endofstruct));
};
