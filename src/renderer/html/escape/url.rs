//! URL attribute escaping, percent encoding and IPv6 authority preservation.
//!
//! Uses the shared escape loops without mixing URL policy into HTML text
//! escaping. Existing percent escapes and reserved URL delimiters stay intact.

use super::nibble::NeedleSet;
#[cfg(target_arch = "aarch64")]
use super::nibble::NibbleTables;
use super::one_pass::{Replacement, escape, replace_each};
use super::{HIGH, has_zero, splat};

/// What to write for every byte of a URL, including the clean ones, which
/// [`replace_each`] asks for too.
static URL_REPLACEMENTS: [Replacement; 256] = {
    let mut table = [Replacement::NONE; 256];
    let mut byte = 0;
    while byte < 0x80 {
        table[byte] = Replacement::verbatim(byte as u8);
        byte += 1;
    }
    table[b'&' as usize] = Replacement::new("&amp;");
    let percent = *b"<>\" \\[]`";
    let mut i = 0;
    while i < percent.len() {
        table[percent[i] as usize] = Replacement::percent(percent[i]);
        i += 1;
    }
    // Percent encoding works on the UTF-8 bytes, as in cmark's URI renderer.
    let mut byte = 0x80;
    while byte < 256 {
        table[byte] = Replacement::percent(byte as u8);
        byte += 1;
    }
    table
};

/// The URL attribute set: space, `"`, `&`, `<`, `>`, `[`, `\`, `]`, backtick,
/// and every byte at or above `0x80`. Existing `%HH` sequences and reserved
/// delimiters such as `?`, `#`, and `:` stay as they are.
///
/// A pass ends at the first non-ASCII byte, where [`write_encoded`] takes
/// over, and with `STOP_AT_BRACKET` also at the first `[`, which an IPv6
/// authority keeps.
struct Url<const STOP_AT_BRACKET: bool>;

impl<const STOP_AT_BRACKET: bool> NeedleSet for Url<STOP_AT_BRACKET> {
    const REPLACEMENTS: &'static [Replacement; 256] = &URL_REPLACEMENTS;

    /// The first two tests are the compact folds of text escaping; the
    /// other bytes use exact one-needle tests. The high bit of every lane
    /// flags UTF-8 bytes.
    #[inline]
    fn word_mask(word: u64) -> u64 {
        (word & HIGH)
            | has_zero((word | splat(0x02)) ^ splat(b'>'))
            | has_zero((word | splat(0x02)) ^ splat(b'"'))
            | has_zero(word ^ splat(b'&'))
            | has_zero(word ^ splat(b'\\'))
            | has_zero(word ^ splat(b'['))
            | has_zero(word ^ splat(b']'))
            | has_zero(word ^ splat(b'`'))
    }

    #[cfg(target_arch = "aarch64")]
    const NIBBLES: &'static NibbleTables = &NibbleTables {
        // 0x01: space/quote/&; 0x02: angle brackets; 0x04: brackets/backslash;
        // 0x08: backtick; 0x10: any low nibble in a high row >= 8 (non-ASCII).
        // The separate bits prevent overlap between high-nibble rows.
        low: [
            0x19, 0x10, 0x11, 0x10, 0x10, 0x10, 0x11, 0x10, 0x10, 0x10, 0x10, 0x14, 0x16, 0x14,
            0x12, 0x10,
        ],
        high: [
            0, 0, 0x01, 0x02, 0, 0x04, 0x08, 0, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x10,
        ],
    };

    /// Five tests and the sign bit:
    ///
    /// - forcing bit 1 on maps space/`"` onto `0x22` and `<`/`>` onto
    ///   `0x3E`, admitting nothing else, so one OR serves two compares
    ///   (the same folds as `word_mask`);
    /// - `&` and backtick are exact compares;
    /// - `[`, `\` and `]` are the consecutive bytes `0x5B..=0x5D`: adding
    ///   `0x25` moves exactly them onto `0x80..=0x82`, the three smallest
    ///   signed bytes, which one signed compare below `i8::MIN + 3` picks
    ///   out (the add wraps, so every other byte lands elsewhere);
    /// - every compare leaves `0xFF` or `0x00` in its lane, so ORing `v`
    ///   itself in adds exactly the lanes whose top bit is set: the
    ///   non-ASCII bytes.
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    #[allow(unsafe_code)]
    #[inline]
    fn flag_lanes(v: super::nibble::Vector) -> super::nibble::Vector {
        use std::arch::x86_64::*;
        // SAFETY: the `cfg` above admits only builds with SSE2 enabled, and
        // these intrinsics compute on registers only.
        unsafe {
            let folded = _mm_or_si128(v, _mm_set1_epi8(0x02));
            let space_quote = _mm_cmpeq_epi8(folded, _mm_set1_epi8(0x22));
            let angle = _mm_cmpeq_epi8(folded, _mm_set1_epi8(0x3E));
            let amp = _mm_cmpeq_epi8(v, _mm_set1_epi8(0x26));
            let backtick = _mm_cmpeq_epi8(v, _mm_set1_epi8(0x60));
            let brackets = _mm_cmplt_epi8(
                _mm_add_epi8(v, _mm_set1_epi8(0x25)),
                _mm_set1_epi8(i8::MIN + 3),
            );
            _mm_or_si128(
                _mm_or_si128(
                    _mm_or_si128(space_quote, angle),
                    _mm_or_si128(amp, backtick),
                ),
                _mm_or_si128(brackets, v),
            )
        }
    }

    #[inline]
    fn stops_at(bytes: &[u8], at: usize) -> bool {
        !bytes[at].is_ascii() || (STOP_AT_BRACKET && bytes[at] == b'[')
    }
}

/// Escapes a URL for an HTML attribute.
///
/// Ampersand stays HTML-escaped because the result is written inside an HTML
/// attribute, while spaces and tag delimiters are percent encoded to keep the
/// URL value itself stable.
pub(in crate::renderer::html) fn write_url_escaped_into(out: &mut String, s: &str) {
    let written = escape::<Url<true>>(out, s);
    if written < s.len() {
        write_rest(out, s, written);
    }
}

/// Escapes `s[from..]`, where `from` is the first `[` or non-ASCII byte of
/// `s`.
///
/// Brackets in an IPv6 authority are URL syntax and must remain delimiters;
/// brackets in a path or query are encoded.
#[inline(never)]
fn write_rest(out: &mut String, s: &str, from: usize) {
    let Some((open, close)) = ipv6_authority_brackets(s) else {
        write_encoded(out, &s[from..]);
        return;
    };
    // Only user information can hold an earlier stop than the host's `[`.
    write_encoded(out, &s[from..open]);
    out.push_str(&s[open..=close]);
    write_encoded(out, &s[close + 1..]);
}

/// Escapes `s` with every bracket encoded.
///
/// URLs with unencoded non-ASCII text mix it with short ASCII runs, and the
/// ends of both are unpredictable. Once such text starts, every byte takes one
/// table step until sixteen in a row are ASCII.
fn write_encoded(out: &mut String, s: &str) {
    let mut from = 0;
    while from < s.len() {
        from += escape::<Url<false>>(out, &s[from..]);
        for chunk in s.as_bytes()[from..].chunks(16) {
            replace_each(out, chunk, &URL_REPLACEMENTS);
            from += chunk.len();
            if chunk.is_ascii() {
                break;
            }
        }
    }
}

/// Returns the bracket pair delimiting an IPv6 host in a URL authority.
/// Brackets elsewhere are data and remain subject to URL escaping.
pub(super) fn ipv6_authority_brackets(s: &str) -> Option<(usize, usize)> {
    let bytes = s.as_bytes();
    memchr::memchr(b'[', bytes)?;
    let authority_start = if bytes.starts_with(b"//") {
        2
    } else {
        let first = *bytes.first()?;
        if !first.is_ascii_alphabetic() {
            return None;
        }
        let mut scheme_end = 1;
        while let Some(&byte) = bytes.get(scheme_end) {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.') {
                scheme_end += 1;
            } else {
                break;
            }
        }
        (bytes.get(scheme_end..scheme_end + 3) == Some(b"://")).then_some(scheme_end + 3)?
    };
    let authority_end = bytes[authority_start..]
        .iter()
        .position(|&byte| matches!(byte, b'/' | b'?' | b'#'))
        .map_or(bytes.len(), |offset| authority_start + offset);
    let userinfo_end = bytes[authority_start..authority_end]
        .iter()
        .rposition(|&byte| byte == b'@')
        .map_or(authority_start, |offset| authority_start + offset + 1);
    let open = userinfo_end;
    if bytes.get(open) != Some(&b'[') {
        return None;
    }
    let close = bytes[open + 1..authority_end]
        .iter()
        .position(|&byte| byte == b']')?
        + open
        + 1;
    let host = std::str::from_utf8(&bytes[open + 1..close]).ok()?;
    host.parse::<std::net::Ipv6Addr>().ok()?;
    match bytes.get(close + 1..authority_end)? {
        [] => Some((open, close)),
        [b':', port @ ..] if port.iter().all(u8::is_ascii_digit) => Some((open, close)),
        _ => None,
    }
}

#[cfg(test)]
pub(super) mod tests;
