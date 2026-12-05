//! A mapping of Unicode code points that permits ASCII text and binary data to coexist.

use std::{ops, range};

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
