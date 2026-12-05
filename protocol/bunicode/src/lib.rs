//! A mapping of Unicode code points that permits ASCII text and binary data to coexist.

mod ranges;

use std::{ops, range};

pub use ranges::RANGES;

/// A consecutive range of Unicode code points.
///
/// The size of the range is defined by the `BITS` parameter, which ensures the size is a power of
/// 2.
///
/// The start of the range is guaranteed to be a valid Unicode code point and it's aligned to the
/// its own length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CodeRange<const BITS: u32> {
    start: u32,
}

impl<const BITS: u32> CodeRange<BITS> {
    /// Number of code-points this range covers.
    pub const LENGTH: u32 = 1 << BITS;

    /// Mask to check whether a code-point is aligned to the range length.
    pub const ALIGNMENT_MASK: u32 = Self::LENGTH - 1;

    /// Mask to check if a code-point is within this range.
    pub const RANGE_MASK: u32 = !Self::ALIGNMENT_MASK;

    /// Create a new code range from an index.
    ///
    /// The index specifies the number of the range if the entire code-space was split into ranges
    /// of this length.
    ///
    /// If the resulting start code-point would be too big to fit into the code range, it will be
    /// truncated.
    #[must_use]
    #[inline]
    pub const fn from_index(index: u32) -> Option<Self> {
        let start = index.wrapping_shl(BITS);
        Some(Self { start })
    }

    /// Create a new code range from a starting code-point.
    ///
    /// # Returns
    ///
    /// `Some(CodeRange)` if the starting code-point is aligned to the range length, `None`
    /// otherwise.
    #[must_use]
    #[inline]
    pub const fn new(start: u32) -> Option<Self> {
        if start & Self::ALIGNMENT_MASK != 0 {
            return None;
        }
        Some(Self { start })
    }

    /// Get the range of code-points this range covers.
    #[must_use]
    #[inline]
    pub const fn range(self) -> range::Range<u32> {
        range::Range {
            start: self.start,
            end: self.start + Self::LENGTH,
        }
    }

    /// Check if a code-point is within this range.
    #[must_use]
    #[inline]
    pub const fn contains(self, code_point: u32) -> bool {
        code_point & Self::RANGE_MASK == self.start
    }
}

impl<const BITS: u32> IntoIterator for CodeRange<BITS> {
    type Item = u32;
    type IntoIter = ops::Range<u32>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.range().into()
    }
}

pub struct CodeRanges {
    ranges: Vec<range::Range<u32>>,
}

impl CodeRanges {
    pub fn new() -> Self {
        Self { ranges: Vec::new() }
    }

    pub fn add_range<const N: u32>(&mut self, range: CodeRange<N>) {
        self.ranges.push(range.range());
    }

    #[must_use]
    pub fn contains(&self, code_point: u32) -> bool {
        self.ranges.iter().any(|range| range.contains(&code_point))
    }
}

/// Describes the number of consecutive code-points in a chunk.
///
/// The number in the variants is a hex-representation of its size and the ordinal value is the
/// number of bits required to address all code-points therein.
///
/// The layout of the Unicode tables guarantee that there will never be larger chunks than 15 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum ChunkSize {
    /// A chunk containing 1 code-point.
    S0001 = 0,
    /// A chunk containing 2 consecutive code-points.
    S0002 = 1,
    /// A chunk containing 4 consecutive code-points.
    S0004 = 2,
    /// A chunk containing 8 consecutive code-points.
    S0008 = 3,
    /// A chunk containing 10 consecutive code-points.
    S0010 = 4,
    /// A chunk containing 20 consecutive code-points.
    S0020 = 5,
    /// A chunk containing 40 consecutive code-points.
    S0040 = 6,
    /// A chunk containing 80 consecutive code-points.
    S0080 = 7,
    /// A chunk containing 100 consecutive code-points.
    S0100 = 8,
    /// A chunk containing 200 consecutive code-points.
    S0200 = 9,
    /// A chunk containing 400 consecutive code-points.
    S0400 = 10,
    /// A chunk containing 800 consecutive code-points.
    S0800 = 11,
    /// A chunk containing 1000 consecutive code-points.
    S1000 = 12,
    /// A chunk containing 2000 consecutive code-points.
    S2000 = 13,
    /// A chunk containing 4000 consecutive code-points.
    S4000 = 14,
    /// A chunk containing 8000 consecutive code-points.
    S8000 = 15,
}

impl ChunkSize {
    /// Get the number of code-points in this chunk.
    #[must_use]
    #[inline]
    pub const fn size(self) -> u16 {
        1 << (self as u16)
    }

    /// Get the mask to obtain the offset of a code-point in this chunk.
    #[must_use]
    #[inline]
    pub const fn mask(self) -> u16 {
        self.size() - 1
    }
}

/// Describes the number of bytes required to store a code-point and the number of bits available
/// for the actual value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
// TODO decide whether to use 0-based or 1-based ordinal values. 0-based would fit into 2 bits.
pub enum CodePointSize {
    /// A code-point that can be stored in 1 byte.
    ///
    /// These are all ASCII-compatible code-points.
    One = 1,
    /// A code-point that can be stored in 2 bytes.
    Two = 2,
    /// A code-point that can be stored in 3 bytes.
    Three = 3,
    /// A code-point that can be stored in 4 bytes.
    Four = 4,
}

impl CodePointSize {
    /// Get the number of bits available for the actual value.
    #[must_use]
    #[inline]
    pub const fn bits(self) -> u32 {
        match self {
            Self::One => 7,
            Self::Two => 5 + 6,
            Self::Three => 4 + 6 + 6,
            Self::Four => 3 + 6 + 6 + 6,
        }
    }
}

/// Index of a chunk of an unspecified [`ChunkSize`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct ChunkIndex(u32);

/// Unique identifier of a chunk of a certain [`ChunkSize`] and [`CodePointSize`].
///
/// The internal representation is:
///
/// ```text
/// 00000000 00000000 00000000 00000000
/// bb__cccc ___xxxxx xxxxxxxx xxxxxxxx
/// -----------------------------------
/// 00__0000 ________ ________ _iiiiiii
/// 00__0001 ________ ________ _iiiiiio
/// 00__0010 ________ ________ _iiiiioo
/// 00__0011 ________ ________ _iiiiooo
/// 00__0100 ________ ________ _iiioooo
/// 00__0101 ________ ________ _iiooooo
/// 00__0110 ________ ________ _ioooooo
/// 00__0111 ________ ________ _ooooooo
/// 00__1000 ________ ________ _ooooooo ← maybe these should be forbidden
/// 00__1001 ________ ________ _ooooooo ← maybe these should be forbidden
/// 00__1010 ________ ________ _ooooooo ← maybe these should be forbidden
/// 00__1011 ________ ________ _ooooooo ← maybe these should be forbidden
/// 00__1100 ________ ________ _ooooooo ← maybe these should be forbidden
/// 00__1101 ________ ________ _ooooooo ← maybe these should be forbidden
/// 00__1110 ________ ________ _ooooooo ← maybe these should be forbidden
/// 00__1111 ________ ________ _ooooooo ← maybe these should be forbidden
/// -----------------------------------
/// 01__0000 ________ _____iii iiiiiiii
/// 01__0001 ________ _____iii iiiiiiio
/// 01__0010 ________ _____iii iiiiiioo
/// 01__0011 ________ _____iii iiiiiooo
/// 01__0100 ________ _____iii iiiioooo
/// 01__0101 ________ _____iii iiiooooo
/// 01__0110 ________ _____iii iioooooo
/// 01__0111 ________ _____iii iooooooo
/// 01__1000 ________ _____iii oooooooo
/// 01__1001 ________ _____iio oooooooo
/// 01__1010 ________ _____ioo oooooooo
/// 01__1011 ________ _____ooo oooooooo
/// 01__1100 ________ _____ooo oooooooo ← maybe these should be forbidden
/// 01__1101 ________ _____ooo oooooooo ← maybe these should be forbidden
/// 01__1110 ________ _____ooo oooooooo ← maybe these should be forbidden
/// 01__1111 ________ _____ooo oooooooo ← maybe these should be forbidden
/// -----------------------------------
/// 10__0000 ________ iiiiiiii iiiiiiii
/// 10__0001 ________ iiiiiiii iiiiiiio
/// 10__0010 ________ iiiiiiii iiiiiioo
/// 10__0011 ________ iiiiiiii iiiiiooo
/// 10__0100 ________ iiiiiiii iiiioooo
/// 10__0101 ________ iiiiiiii iiiooooo
/// 10__0110 ________ iiiiiiii iioooooo
/// 10__0111 ________ iiiiiiii iooooooo
/// 10__1000 ________ iiiiiiii oooooooo
/// 10__1001 ________ iiiiiiio oooooooo
/// 10__1010 ________ iiiiiioo oooooooo
/// 10__1011 ________ iiiiiooo oooooooo
/// 10__1100 ________ iiiioooo oooooooo
/// 10__1101 ________ iiiooooo oooooooo
/// 10__1110 ________ iioooooo oooooooo
/// 10__1111 ________ iooooooo oooooooo
/// -----------------------------------
/// 00__0000 ___iiiii iiiiiiii iiiiiiii
/// 11__0001 ___iiiii iiiiiiii iiiiiiio
/// 11__0010 ___iiiii iiiiiiii iiiiiioo
/// 11__0011 ___iiiii iiiiiiii iiiiiooo
/// 11__0100 ___iiiii iiiiiiii iiiioooo
/// 11__0101 ___iiiii iiiiiiii iiiooooo
/// 11__0110 ___iiiii iiiiiiii iioooooo
/// 11__0111 ___iiiii iiiiiiii iooooooo
/// 11__1000 ___iiiii iiiiiiii oooooooo
/// 11__1001 ___iiiii iiiiiiio oooooooo
/// 11__1010 ___iiiii iiiiiioo oooooooo
/// 11__1011 ___iiiii iiiiiooo oooooooo
/// 11__1100 ___iiiii iiiioooo oooooooo
/// 11__1101 ___iiiii iiiooooo oooooooo
/// 11__1110 ___iiiii iioooooo oooooooo
/// 11__1111 ___iiiii iooooooo oooooooo
/// ```
// TODO consider placing the code-point bits into the MSBs to make them sortable - but only if that makes sense at all!
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ChunkId(u32);

/// TODO Same as [`ChunkId`], but includes the offset of an actual code-point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct CodePointId(u32);

impl CodePointId {
    const fn size(self) -> CodePointSize {
        match self.0 >> (32 - 2) {
            0 => CodePointSize::One,
            1 => CodePointSize::Two,
            2 => CodePointSize::Three,
            3 => CodePointSize::Four,
            _ => panic!("unreachable: Code-point size is guaranteed to be within 0…3"),
        }
    }

    const fn chunk_size(self) -> ChunkSize {
        match (self.0 >> 24) & 0b1111 {
            0 => ChunkSize::S0001,
            1 => ChunkSize::S0002,
            2 => ChunkSize::S0004,
            3 => ChunkSize::S0008,
            4 => ChunkSize::S0010,
            5 => ChunkSize::S0020,
            6 => ChunkSize::S0040,
            7 => ChunkSize::S0080,
            8 => ChunkSize::S0100,
            9 => ChunkSize::S0200,
            10 => ChunkSize::S0400,
            11 => ChunkSize::S0800,
            12 => ChunkSize::S1000,
            13 => ChunkSize::S2000,
            14 => ChunkSize::S4000,
            15 => ChunkSize::S8000,
            _ => panic!("unreachable: Chunk size is guaranteed to be within 0…15"),
        }
    }

    const fn char(self) -> char {
        // In theory we could use self.code_point_bits() here, but it's more efficient to use a
        // fixed mask. The bits in this region are guaranteed to be zeroed anyway.
        let code_point = self.0 & 0x001f_ffff;
        char::from_u32(code_point).expect(
            "unreachable: Code-point is guaranteed to be a valid UTF-8 code-point by construction",
        )
    }

    const fn chunk_id(self) -> ChunkId {
        ChunkId(self.0 & !self.code_point_mask())
    }

    const fn code_point_bits(self) -> u32 {
        self.size().bits()
    }

    const fn code_point_mask(self) -> u32 {
        (1 << self.code_point_bits()) - 1
    }
}
