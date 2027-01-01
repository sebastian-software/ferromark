//! HTML text and attribute escaping.
//! URL-specific replacement and authority rules live in `url`.
//!
//! These routines are on the renderer's hottest path, and the strings they
//! get are short: half the text nodes of the bundled corpora are under
//! sixteen bytes. `one_pass` holds the loops, which classify and copy each
//! block in one step; the needle sets here say what each escaper replaces.

mod js_string;
mod nibble;
mod one_pass;
mod url;

use nibble::NeedleSet;
#[cfg(target_arch = "aarch64")]
use nibble::NibbleTables;
use one_pass::{Replacement, escape};

pub(in crate::renderer) use js_string::write_js_string_into;
pub(super) use url::write_url_escaped_into;

const ONES: u64 = 0x0101_0101_0101_0101;
const HIGH: u64 = 0x8080_8080_8080_8080;

const fn splat(byte: u8) -> u64 {
    (byte as u64) * ONES
}

/// Sets `0x80` in every byte lane of `word` that is zero.
///
/// The classic bit-twiddling zero test. It can also light up a lane holding
/// `0x01` when a lower lane borrowed into it, which is why every caller below
/// only ever consumes the *lowest* set bit: a spurious lane can only sit
/// above a genuine zero lane that produced the borrow, so the lowest set bit
/// is always a true match.
#[inline]
const fn has_zero(word: u64) -> u64 {
    word.wrapping_sub(ONES) & !word & HIGH
}

/// Nonzero iff `word` holds any of `&`, `<`, `>`, `"`, `'`.
///
/// Five needles fold into three zero tests: `&`(0x26)/`'`(0x27) differ only in
/// bit 0 and `<`(0x3C)/`>`(0x3E) only in bit 1, so forcing that bit on maps
/// each pair onto a single value. `y | 0x01 == 0x27` holds for exactly
/// {0x26, 0x27} and `y | 0x02 == 0x3E` for exactly {0x3C, 0x3E}, so the fold
/// admits no bytes beyond the five.
#[inline]
const fn text_mask(word: u64) -> u64 {
    has_zero((word | splat(0x01)) ^ splat(b'\''))
        | has_zero((word | splat(0x02)) ^ splat(b'>'))
        | has_zero(word ^ splat(b'"'))
}

const TEXT_REPLACEMENTS: [Replacement; 256] = {
    let mut table = [Replacement::NONE; 256];
    table[b'&' as usize] = Replacement::new("&amp;");
    table[b'<' as usize] = Replacement::new("&lt;");
    table[b'>' as usize] = Replacement::new("&gt;");
    table[b'"' as usize] = Replacement::new("&quot;");
    table[b'\'' as usize] = Replacement::new("&#39;");
    table
};

/// The HTML text set: `&`, `<`, `>`, `"`, `'`.
struct Text;

impl NeedleSet for Text {
    const REPLACEMENTS: &'static [Replacement; 256] = {
        static TABLE: [Replacement; 256] = TEXT_REPLACEMENTS;
        &TABLE
    };

    #[inline]
    fn word_mask(word: u64) -> u64 {
        text_mask(word)
    }

    #[cfg(target_arch = "aarch64")]
    const NIBBLES: &'static NibbleTables = &NibbleTables {
        //          0     1     2     3  4  5     6     7  8  9  A  B     C  D     E  F
        low: [
            0, 0, 0x01, 0, 0, 0, 0x01, 0x01, 0, 0, 0, 0, 0x02, 0, 0x02, 0,
        ],
        high: [0, 0, 0x01, 0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    };

    /// The fold of [`text_mask`], sixteen lanes at a time. Every compare
    /// needs its lane to equal an ASCII value, so bytes at or above `0x80`
    /// never match.
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    #[allow(unsafe_code)]
    #[inline]
    fn flag_lanes(v: nibble::Vector) -> nibble::Vector {
        use std::arch::x86_64::*;
        // SAFETY: the `cfg` above admits only builds with SSE2 enabled, and
        // these intrinsics compute on registers only.
        unsafe {
            let amp_apos =
                _mm_cmpeq_epi8(_mm_or_si128(v, _mm_set1_epi8(0x01)), _mm_set1_epi8(0x27));
            let angle = _mm_cmpeq_epi8(_mm_or_si128(v, _mm_set1_epi8(0x02)), _mm_set1_epi8(0x3E));
            let quote = _mm_cmpeq_epi8(v, _mm_set1_epi8(0x22));
            _mm_or_si128(_mm_or_si128(amp_apos, angle), quote)
        }
    }
}

/// [`Text`] plus `:`, ending the pass in front of the first `://`.
///
/// The default autolink patterns need `://`, so the escaper that reads every
/// text node anyway can also answer whether a URL scan is due.
struct TextUntilScheme;

impl NeedleSet for TextUntilScheme {
    const REPLACEMENTS: &'static [Replacement; 256] = {
        static TABLE: [Replacement; 256] = {
            let mut table = TEXT_REPLACEMENTS;
            // Every other `:` is copied like the text around it.
            table[b':' as usize] = Replacement::verbatim(b':');
            table
        };
        &TABLE
    };

    #[inline]
    fn word_mask(word: u64) -> u64 {
        text_mask(word) | has_zero(word ^ splat(b':'))
    }

    #[cfg(target_arch = "aarch64")]
    const NIBBLES: &'static NibbleTables = &NibbleTables {
        // `:` is in the row of `<` and `>` and adds its own low nibble.
        low: [
            0, 0, 0x01, 0, 0, 0, 0x01, 0x01, 0, 0, 0x02, 0, 0x02, 0, 0x02, 0,
        ],
        high: Text::NIBBLES.high,
    };

    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    #[allow(unsafe_code)]
    #[inline]
    fn flag_lanes(v: nibble::Vector) -> nibble::Vector {
        use std::arch::x86_64::*;
        // SAFETY: as for `Text`.
        unsafe { _mm_or_si128(Text::flag_lanes(v), _mm_cmpeq_epi8(v, _mm_set1_epi8(0x3A))) }
    }

    #[inline]
    fn stops_at(bytes: &[u8], at: usize) -> bool {
        bytes[at] == b':' && bytes.get(at + 1..at + 3) == Some(b"//")
    }
}

/// [`Text`] plus the line endings, which attribute values keep as references.
struct Attribute;

impl NeedleSet for Attribute {
    const REPLACEMENTS: &'static [Replacement; 256] = {
        static TABLE: [Replacement; 256] = {
            let mut table = TEXT_REPLACEMENTS;
            table[b'\n' as usize] = Replacement::new("&#10;");
            table[b'\r' as usize] = Replacement::new("&#13;");
            table
        };
        &TABLE
    };

    #[inline]
    fn word_mask(word: u64) -> u64 {
        text_mask(word) | has_zero(word ^ splat(b'\n')) | has_zero(word ^ splat(b'\r'))
    }

    #[cfg(target_arch = "aarch64")]
    const NIBBLES: &'static NibbleTables = &NibbleTables {
        // 0x04: the line endings' row, which shares no low nibble bit with
        // the other two.
        low: [
            0, 0, 0x01, 0, 0, 0, 0x01, 0x01, 0, 0, 0x04, 0, 0x02, 0x04, 0x02, 0,
        ],
        high: [0x04, 0, 0x01, 0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    };

    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    #[allow(unsafe_code)]
    #[inline]
    fn flag_lanes(v: nibble::Vector) -> nibble::Vector {
        use std::arch::x86_64::*;
        // SAFETY: as for `Text`.
        unsafe {
            let line_feed = _mm_cmpeq_epi8(v, _mm_set1_epi8(0x0A));
            let carriage_return = _mm_cmpeq_epi8(v, _mm_set1_epi8(0x0D));
            _mm_or_si128(
                Text::flag_lanes(v),
                _mm_or_si128(line_feed, carriage_return),
            )
        }
    }
}

#[inline]
pub(super) fn write_escaped_into(out: &mut String, s: &str) {
    escape::<Text>(out, s);
}

/// Escapes `s` up to its first `://`, and returns that position or the length
/// of `s` if it has none.
#[inline]
pub(super) fn write_escaped_until_scheme(out: &mut String, s: &str) -> usize {
    escape::<TextUntilScheme>(out, s)
}

/// Escapes attribute values, including line endings, directly into the output.
/// Separate field borrows let heading IDs stay in their reusable scratch buffer.
pub(super) fn write_attribute_escaped_into(out: &mut String, s: &str) {
    escape::<Attribute>(out, s);
}

#[cfg(test)]
mod tests;
