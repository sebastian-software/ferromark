//! JavaScript string contents for the JSX renderer.
//!
//! Uses the shared escape loops. Every escape sequence stands for one
//! character of the source, so a string literal never spans two lines.

use super::nibble::NeedleSet;
#[cfg(target_arch = "aarch64")]
use super::nibble::NibbleTables;
use super::one_pass::{Replacement, escape};
use super::{HIGH, has_zero, splat};

/// `"`, `\`, DEL, and the control characters except NUL, plus the first bytes
/// of the characters above ASCII that need an escape sequence. These are the
/// other controls, U+0080 to U+009F, and the line separators U+2028 and U+2029.
///
/// A pass ends in front of such a character. In front of all others with the
/// same first byte it goes on.
struct JsString;

impl NeedleSet for JsString {
    const REPLACEMENTS: &'static [Replacement; 256] = {
        static TABLE: [Replacement; 256] = {
            let mut table = [Replacement::NONE; 256];
            let mut byte = 1;
            while byte < 0x20 {
                table[byte] = Replacement::js_unicode(byte as u8);
                byte += 1;
            }
            table[0x7F] = Replacement::js_unicode(0x7F);
            table[0x08] = Replacement::new("\\b");
            table[b'\t' as usize] = Replacement::new("\\t");
            table[b'\n' as usize] = Replacement::new("\\n");
            table[0x0C] = Replacement::new("\\f");
            table[b'\r' as usize] = Replacement::new("\\r");
            table[b'"' as usize] = Replacement::new("\\\"");
            table[b'\\' as usize] = Replacement::new("\\\\");
            table[0xC2] = Replacement::verbatim(0xC2);
            table[0xE2] = Replacement::verbatim(0xE2);
            table
        };
        &TABLE
    };

    #[inline]
    fn word_mask(word: u64) -> u64 {
        // Neither sum leaves its lane, so these two tests are exact.
        let low = word & !HIGH;
        let printable = low + splat(0x60);
        let nonzero = low + splat(0x7F);
        (!(printable | word) & nonzero & HIGH)
            | has_zero(word ^ splat(b'"'))
            | has_zero(word ^ splat(b'\\'))
            | has_zero(word ^ splat(0x7F))
            | has_zero((word | splat(0x20)) ^ splat(0xE2))
    }

    #[cfg(target_arch = "aarch64")]
    const NIBBLES: &'static NibbleTables = &NibbleTables {
        // 0x01 and 0x02: the two rows of controls, the first without NUL;
        // 0x04: quote, 0xC2 and 0xE2; 0x08: backslash; 0x10: DEL.
        low: [
            0x02, 0x03, 0x07, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x0B, 0x03,
            0x03, 0x13,
        ],
        high: [
            0x01, 0x02, 0x04, 0, 0, 0x08, 0, 0x10, 0, 0, 0, 0, 0x04, 0, 0x04, 0,
        ],
    };

    /// Unsigned `v <= 0x1F` is `min(v, 0x1F) == v`. NUL passes that test and
    /// is taken out again.
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    #[allow(unsafe_code)]
    #[inline]
    fn flag_lanes(v: super::nibble::Vector) -> super::nibble::Vector {
        use std::arch::x86_64::*;
        // SAFETY: the `cfg` above admits only builds with SSE2 enabled, and
        // these intrinsics compute on registers only.
        unsafe {
            let equals = |byte: u8| _mm_cmpeq_epi8(v, _mm_set1_epi8(byte.cast_signed()));
            let below_space = _mm_cmpeq_epi8(_mm_min_epu8(v, _mm_set1_epi8(0x1F)), v);
            let control = _mm_andnot_si128(equals(0), below_space);
            let folded = _mm_or_si128(v, _mm_set1_epi8(0x20));
            let lead = _mm_cmpeq_epi8(folded, _mm_set1_epi8(0xE2_u8.cast_signed()));
            _mm_or_si128(
                _mm_or_si128(control, lead),
                _mm_or_si128(_mm_or_si128(equals(b'"'), equals(b'\\')), equals(0x7F)),
            )
        }
    }

    #[inline]
    fn stops_at(bytes: &[u8], at: usize) -> bool {
        match bytes[at] {
            0xC2 => bytes.get(at + 1).is_some_and(|&next| next < 0xA0),
            0xE2 => matches!(bytes.get(at + 1..at + 3), Some([0x80, 0xA8 | 0xA9])),
            _ => false,
        }
    }
}

/// Appends `s` as the contents of a double-quoted JavaScript string, and
/// returns how many UTF-16 code units that added.
pub(in crate::renderer) fn write_js_string_into(out: &mut String, s: &str) -> usize {
    let start = out.len();
    let mut from = escape::<JsString>(out, s);
    while let Some(ch) = s[from..].chars().next() {
        write_unicode_escape(out, ch);
        from += ch.len_utf8();
        from += escape::<JsString>(out, &s[from..]);
    }
    if is_ascii_without_nul(out.as_bytes(), start) {
        return out.len() - start;
    }
    if memchr::memchr(0, s.as_bytes()).is_some() {
        out.truncate(start);
        return write_with_nul(out, s);
    }
    utf16_len(&out[start..])
}

/// Like [`write_js_string_into`] for a text with a NUL, which the escape loops
/// copy. The parser replaces NUL, so only text from elsewhere has one.
#[cold]
fn write_with_nul(out: &mut String, s: &str) -> usize {
    let mut units = 0;
    for (index, part) in s.split('\0').enumerate() {
        if index > 0 {
            write_unicode_escape(out, '\0');
            units += "\\u0000".len();
        }
        units += write_js_string_into(out, part);
    }
    units
}

fn write_unicode_escape(out: &mut String, ch: char) {
    use std::fmt::Write as _;
    let _ = write!(out, "\\u{:04x}", u32::from(ch));
}

/// Whether `bytes[start..]` is ASCII and has no NUL.
///
/// It reads whole words, so it may also answer `false` because of one of the
/// seven bytes in front of `start`.
fn is_ascii_without_nul(bytes: &[u8], start: usize) -> bool {
    // A lane keeps its high bit only if it is neither zero nor above `0x7F`.
    let plain = |word: u64| !word & ((word & !HIGH) + splat(0x7F));
    let (words, rest) = bytes[start..].as_chunks::<8>();
    let mut all = words
        .iter()
        .fold(HIGH, |all, word| all & plain(u64::from_le_bytes(*word)));
    if !rest.is_empty() {
        let Some(last) = bytes.last_chunk::<8>() else {
            return false;
        };
        all &= plain(u64::from_le_bytes(*last));
    }
    all == HIGH
}

/// UTF-16 code units of `text`: one for the first byte of each character, and
/// a second one for characters with four bytes.
fn utf16_len(text: &str) -> usize {
    // Two per byte at most, so the sum of a chunk fits a byte.
    text.as_bytes()
        .chunks(127)
        .map(|chunk| {
            usize::from(chunk.iter().fold(0u8, |sum, &byte| {
                sum + u8::from(byte & 0xC0 != 0x80) + u8::from(byte >= 0xF0)
            }))
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::super::tests::assert_classifiers_match;
    use super::{JsString, is_ascii_without_nul, utf16_len, write_js_string_into};

    #[test]
    fn classifier_matches_its_needles_in_every_lane() {
        assert_classifiers_match::<JsString>(|byte| {
            matches!(byte, 1..0x20 | b'"' | b'\\' | 0x7F | 0xC2 | 0xE2)
        });
    }

    /// The escaping rule, one character at a time.
    fn escaped(text: &str) -> String {
        text.chars()
            .map(|ch| match ch {
                '"' => "\\\"".to_owned(),
                '\\' => "\\\\".to_owned(),
                '\n' => "\\n".to_owned(),
                '\r' => "\\r".to_owned(),
                '\t' => "\\t".to_owned(),
                '\u{8}' => "\\b".to_owned(),
                '\u{c}' => "\\f".to_owned(),
                ch if ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}') => {
                    format!("\\u{:04x}", u32::from(ch))
                }
                ch => ch.to_string(),
            })
            .collect()
    }

    fn check(text: &str) {
        for before in ["", "ü", "already written: "] {
            let mut out = String::from(before);
            let units = write_js_string_into(&mut out, text);
            let expected = escaped(text);
            assert_eq!(out.strip_prefix(before), Some(&*expected), "{text:?}");
            assert_eq!(units, expected.encode_utf16().count(), "{text:?}");
        }
    }

    #[test]
    fn every_character_is_escaped_by_the_rule() {
        for ch in '\0'..=char::MAX {
            let mut out = String::new();
            let units = write_js_string_into(&mut out, ch.encode_utf8(&mut [0; 4]));
            let expected = escaped(ch.encode_utf8(&mut [0; 4]));
            assert_eq!(out, expected);
            assert_eq!(units, expected.encode_utf16().count());
        }
    }

    #[test]
    fn escapes_meet_every_block_edge() {
        // Two escapes at every distance around the word, vector, and wide
        // steps, with texts in between that are ASCII or not.
        let specials = [
            "\"", "\\", "\n", "\0", "\u{1f}", "\u{7f}", "\u{85}", "\u{a0}", "\u{2028}", "’", "é",
            "🙂",
        ];
        for special in specials {
            for filler in ["a", "é", "日"] {
                for run in (0..40).chain([63, 64, 65, 130, 260, 300]) {
                    let run = filler.repeat(run);
                    check(&format!("{special}{run}"));
                    check(&format!("{run}{special}"));
                    check(&format!("{run}{special}{run}{special}x"));
                }
            }
        }
    }

    #[test]
    fn dense_escapes_grow_the_output() {
        for len in 0..200 {
            check(&"\u{1}".repeat(len));
            check(&"\n\0\u{2029}\"".repeat(len));
        }
    }

    #[test]
    fn plain_text_is_found_from_every_start() {
        for bytes in [
            &b"plain ASCII text"[..],
            b"\xC3\xA4 and ASCII text",
            b"short",
        ] {
            for start in 0..=bytes.len() {
                let plain = bytes[start..].is_ascii();
                // Bytes in front of the start can only turn the answer to no.
                assert!(plain || !is_ascii_without_nul(bytes, start));
                if bytes.is_ascii() && bytes.len() >= 8 {
                    assert!(is_ascii_without_nul(bytes, start));
                }
            }
        }
        for at in 0..16 {
            for byte in [0, 0x80, 0xFF] {
                let mut bytes = [b'x'; 16];
                bytes[at] = byte;
                assert!(!is_ascii_without_nul(&bytes, 0), "{byte:#x} at {at}");
            }
        }
    }

    #[test]
    fn utf16_length_is_exact_across_chunks() {
        for text in ["a", "é", "日", "🙂", "a🙂é"] {
            for count in [0, 1, 2, 42, 63, 64, 127, 128, 500] {
                let text = text.repeat(count);
                assert_eq!(utf16_len(&text), text.encode_utf16().count());
            }
        }
    }
}
