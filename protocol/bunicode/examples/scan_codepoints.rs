//! Scan the Unicode code points for consecutive ranges that can be used for encoding binary data.

#![expect(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    reason = "this is just a helper tool"
)]

use std::fmt;

use icu_properties::{
    CodePointMapData, CodePointMapDataBorrowed, CodePointSetData, CodePointSetDataBorrowed,
    props::{
        BidiClass, CanonicalCombiningClass, DefaultIgnorableCodePoint, FullCompositionExclusion,
        GeneralCategory, GeneralCategoryGroup, GraphemeClusterBreak, IndicConjunctBreak,
        JoiningType,
    },
};

// Snapshot from `cargo run --example scan_codepoints`:
// bytes >= 2 && chunk >=     1 → 302682 code points
// bytes >= 2 && chunk >=    64 → 289664
// bytes >= 2 && chunk >=   256 → 280832
// bytes >= 2 && chunk >=  1024 → 264192
// bytes >= 2 && chunk >=  4096 → 225280
// bytes >= 2 && chunk >= 16384 → 147456  (includes the continuous block U+4000..=U+7FFF)

fn main() {
    let classifier = Classifier::new();
    assert_contract(&classifier);

    let mut accepted = Vec::new();
    let mut accept_count = 0_u64;
    for code_point in char::MIN as u32..(char::MAX as u32).next_power_of_two() {
        let is_binary_candidate = classifier.is_binary_candidate(code_point);
        accept_count += u64::from(is_binary_candidate);
        accepted.push(is_binary_candidate);
    }

    println!("total number of usable code-points: {accept_count}");

    let mut ranges = Vec::new();

    {
        let mut chunk_size = 1_u32;
        while accepted.len() > 1 {
            let (pairs, remainder) = accepted.as_chunks::<2>();
            assert!(remainder.is_empty(), "");

            let mut compacted = Vec::new();
            for (i, &[left, right]) in pairs.iter().enumerate() {
                let all_good = left && right;
                compacted.push(all_good);
                if left != right {
                    let offset = chunk_size * (i as u32 * 2 + u32::from(right));
                    let first_char = char::try_from(offset).unwrap();
                    let last_char = char::try_from(offset + chunk_size - 1).unwrap();
                    let byte_size = first_char.len_utf8() as u8;
                    assert_eq!(
                        byte_size,
                        last_char.len_utf8() as u8,
                        "UTF-8 length mismatch within same chunk: {first_char}…{last_char} == {offset}…{}",
                        offset + chunk_size - 1,
                    );
                    println!(
                        "{offset:05x}, len = {chunk_size}, {first_char}…{last_char}, UTF:{byte_size}"
                    );
                    ranges.push((first_char, chunk_size, byte_size));
                }
            }

            accepted = compacted;
            chunk_size <<= 1;
        }
    }

    println!();
    println!("Statistics about number of code-point ranges with certain properties:");
    println!();

    for byte_cmp in [Cmp::Equal, Cmp::AtLeast] {
        for chunk_cmp in [Cmp::Equal, Cmp::AtLeast] {
            for byte_size in 2..=4 {
                if byte_cmp == Cmp::AtLeast && byte_size == 4 {
                    continue;
                }
                for chunk_size in (0..22).map(|i| 1 << i) {
                    let chunk_filter = ChunkFilter::new(chunk_size, chunk_cmp, byte_size, byte_cmp);
                    let count = count_matches(&ranges, &chunk_filter);

                    if count > 0 {
                        println!("- {chunk_filter} → {count} code-points");
                    }
                }
            }
            println!();
        }
    }

    println!("total number of usable code-points: {accept_count}");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cmp {
    Equal,
    AtLeast,
}

struct ChunkFilter {
    chunk_size: u32,
    chunk_cmp: Cmp,
    byte_size: u8,
    byte_cmp: Cmp,
}

impl fmt::Display for Cmp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Equal => "==",
            Self::AtLeast => ">=",
        })
    }
}

impl ChunkFilter {
    const fn new(chunk_size: u32, chunk_cmp: Cmp, byte_size: u8, byte_cmp: Cmp) -> Self {
        Self {
            chunk_size,
            chunk_cmp,
            byte_size,
            byte_cmp,
        }
    }

    const fn matches(&self, chunk_size: u32, byte_size: u8) -> bool {
        (match self.chunk_cmp {
            Cmp::Equal => chunk_size == self.chunk_size,
            Cmp::AtLeast => chunk_size >= self.chunk_size,
        }) && (match self.byte_cmp {
            Cmp::Equal => byte_size == self.byte_size,
            Cmp::AtLeast => byte_size >= self.byte_size,
        })
    }
}

impl fmt::Display for ChunkFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "bytes {} {} && chunk {} {}",
            self.byte_cmp, self.byte_size, self.chunk_cmp, self.chunk_size
        )
    }
}

fn count_matches<'item>(
    ranges: impl IntoIterator<Item = &'item (char, u32, u8)>,
    filter: &ChunkFilter,
) -> u32 {
    ranges
        .into_iter()
        .filter_map(|&(_start_char, chunk_size, byte_size)| {
            filter.matches(chunk_size, byte_size).then_some(chunk_size)
        })
        .sum()
}

struct Classifier {
    general_category: CodePointMapDataBorrowed<'static, GeneralCategory>,
    canonical_combining_class: CodePointMapDataBorrowed<'static, CanonicalCombiningClass>,
    bidi_class: CodePointMapDataBorrowed<'static, BidiClass>,
    grapheme_cluster_break: CodePointMapDataBorrowed<'static, GraphemeClusterBreak>,
    joining_type: CodePointMapDataBorrowed<'static, JoiningType>,
    indic_conjunct_break: CodePointMapDataBorrowed<'static, IndicConjunctBreak>,
    default_ignorable_code_point: CodePointSetDataBorrowed<'static>,
    full_composition_exclusion: CodePointSetDataBorrowed<'static>,
}

impl Classifier {
    const fn new() -> Self {
        let general_category = CodePointMapData::<GeneralCategory>::new();
        let canonical_combining_class = CodePointMapData::<CanonicalCombiningClass>::new();
        let bidi_class = CodePointMapData::<BidiClass>::new();
        let grapheme_cluster_break = CodePointMapData::<GraphemeClusterBreak>::new();
        let joining_type = CodePointMapData::<JoiningType>::new();
        let indic_conjunct_break = CodePointMapData::<IndicConjunctBreak>::new();
        let default_ignorable_code_point = CodePointSetData::new::<DefaultIgnorableCodePoint>();
        let full_composition_exclusion = CodePointSetData::new::<FullCompositionExclusion>();

        Self {
            general_category,
            canonical_combining_class,
            bidi_class,
            grapheme_cluster_break,
            joining_type,
            indic_conjunct_break,
            default_ignorable_code_point,
            full_composition_exclusion,
        }
    }

    /// Letters, numbers, punctuation, symbols, and private use.
    ///
    /// Marks, separators, controls, format characters, surrogates, and unassigned scalars are
    /// excluded. Unassigned scalars include the noncharacters. Private use stays in: those ranges
    /// are permanently reserved, and a missing glyph is acceptable.
    const ALLOWED_CATEGORY: GeneralCategoryGroup = GeneralCategoryGroup::Letter
        .union(GeneralCategoryGroup::Number)
        .union(GeneralCategoryGroup::Punctuation)
        .union(GeneralCategoryGroup::Symbol)
        .union(GeneralCategoryGroup::PrivateUse);

    /// Reports whether `code_point` can carry one unit of a binary payload inside text.
    ///
    /// A payload is a string of these scalars, none of them ASCII, so ordinary ASCII can sit
    /// beside it. Copying that string out of an editor or an online forum and pasting it back
    /// must return the same scalars in the same order, and the cursor must advance one scalar at
    /// a time. The checks below are exactly that contract. A font glyph is not required: a box or
    /// the replacement glyph is fine, and so is a width that differs from neighboring scalars.
    ///
    /// The contract is for a left-to-right paragraph and for NFC, which is what forums apply.
    /// NFD may still split a precomposed character or a Hangul syllable, and NFKC may still split
    /// a compatibility character such as a ligature or a fullwidth form. Both sets are kept.
    /// Deprecated scalars are kept too: deprecation does not change their encoding. A character
    /// that is not itself a candidate can still attach at the boundary (a combining mark, a
    /// joiner, or a variation selector), the same way one can attach to any ordinary letter.
    fn is_binary_candidate(&self, code_point: u32) -> bool {
        // Not a Unicode scalar value, so it has no UTF-8 encoding. Surrogates fail here.
        let Ok(ch) = char::try_from(code_point) else {
            return false;
        };

        // ASCII is reserved for the surrounding text.
        if ch.is_ascii() {
            return false;
        }
        assert!(
            ch.len_utf8() > 1,
            "Non-ASCII has multi-byte-encoding 1: {ch}"
        );

        // Marks attach to a neighbor, separators are whitespace, and controls and format
        // characters act on the text stream. Unassigned scalars are rejected because a later
        // Unicode version may give them combining or right-to-left behavior.
        if !Self::ALLOWED_CATEGORY.contains(self.general_category.get(ch)) {
            return false;
        }

        // A nonzero combining class lets canonical ordering reshuffle this scalar among its
        // neighbors. No character in the allowed categories currently has one; the check stays
        // so a later Unicode version cannot add one silently.
        if self.canonical_combining_class.get(ch) != CanonicalCombiningClass::NotReordered {
            return false;
        }

        // NFC rewrites composition exclusions and canonical singletons, for example U+212B
        // ANGSTROM SIGN and U+0958 DEVANAGARI LETTER QA. Precomposed letters and Hangul syllables
        // are not in this set: NFC recomposes them.
        if self.full_composition_exclusion.contains(ch) {
            return false;
        }

        // In a left-to-right paragraph, strong right-to-left classes reverse. Neutrals and the
        // numeric weak classes do not: neutrals take the paragraph direction, and a number run is
        // reversed twice and ends up in storage order. Rejecting neutrals would also drop box
        // drawing and the Yijing hexagrams U+4DC0..=U+4DFF, which are the only holes in the
        // otherwise continuous block U+4000..=U+7FFF. In a right-to-left paragraph, neutrals can
        // still reverse.
        if !matches!(
            self.bidi_class.get(ch),
            BidiClass::LeftToRight
                | BidiClass::OtherNeutral
                | BidiClass::EuropeanNumber
                | BidiClass::EuropeanSeparator
                | BidiClass::EuropeanTerminator
                | BidiClass::ArabicNumber
                | BidiClass::CommonSeparator
        ) {
            return false;
        }

        // Each candidate must be one grapheme cluster. Extend, ZWJ, SpacingMark, and Prepend
        // attach to a neighbor; Hangul jamo L/V/T compose with each other; regional indicators
        // pair into flags. Precomposed Hangul syllables (LV, LVT) stay: each is one cluster, and
        // they do not absorb another candidate. Spacing marks such as U+0E33 THAI CHARACTER SARA
        // AM are letters, so only this check keeps them out.
        if !matches!(
            self.grapheme_cluster_break.get(ch),
            GraphemeClusterBreak::Other | GraphemeClusterBreak::LV | GraphemeClusterBreak::LVT
        ) {
            return false;
        }

        // Joining scripts pick a positional glyph from their neighbors, so the same scalar draws
        // differently in different surroundings. Mongolian is left-to-right and still joins, which
        // is why the bidi check does not cover this.
        if self.joining_type.get(ch) != JoiningType::NonJoining {
            return false;
        }

        // An Indic conjunct linker pulls the consonants on either side into one grapheme cluster
        // (U+1CF5 VEDIC SIGN JIHVAMULIYA, U+1CF6, U+11A3A). The consonants themselves stay.
        if self.indic_conjunct_break.get(ch) == IndicConjunctBreak::Linker {
            return false;
        }

        // Renderers are allowed to draw a default-ignorable scalar as nothing, so it disappears
        // and position counting lies. U+3164 HANGUL FILLER is a letter, so the category check
        // does not catch it.
        if self.default_ignorable_code_point.contains(ch) {
            return false;
        }

        true
    }
}

/// Locks the contract against a few scalars whose classification is easy to regress.
fn assert_contract(classifier: &Classifier) {
    let check = |ch: char, expected: bool| {
        let actual = classifier.is_binary_candidate(u32::from(ch));
        assert_eq!(
            actual,
            expected,
            "U+{cp:04X} expected candidate={expected}",
            cp = u32::from(ch),
        );
    };

    check('\u{2500}', true); // box drawings light horizontal, bidi Other_Neutral
    check('\u{4DC0}', true); // yijing hexagram, the hole in U+4000..=U+7FFF
    check('\u{00E9}', true); // precomposed letter, NFC-stable, NFD-unstable
    check('\u{AC00}', true); // hangul syllable
    check('\u{FB01}', true); // ligature, NFC-stable, NFKC-unstable
    check('\u{FF10}', true); // fullwidth digit, bidi European_Number
    check('\u{1F600}', true); // emoji that is one grapheme cluster
    check('\u{0E40}', true); // thai sara e; storage order already matches display order
    check('\u{E000}', true); // private use

    check('A', false);
    check('\u{212B}', false); // angstrom sign, NFC rewrites it
    check('\u{0958}', false); // devanagari qa, composition exclusion
    check('\u{1CF5}', false); // indic conjunct linker
    check('\u{3164}', false); // hangul filler, default ignorable
    check('\u{05D0}', false); // hebrew letter alef, strong right-to-left
    check('\u{0627}', false); // arabic letter alef, strong right-to-left and joining
    check('\u{0301}', false); // combining acute accent
    check('\u{1100}', false); // hangul choseong jamo, merges with a following jamo
    check('\u{0E33}', false); // thai sara am, spacing mark that extends the previous cluster
    check('\u{1F1E6}', false); // regional indicator, pairs into a flag
    check('\u{200D}', false); // zero-width joiner
}
