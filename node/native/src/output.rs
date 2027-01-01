//! Conversion of rendered HTML and other long texts to JavaScript strings.
//!
//! V8 stores a string as Latin-1 if every character fits, and as UTF-16
//! otherwise. `napi_create_string_utf8` leaves both the choice and the
//! decoding to V8, whose decoder is slow from the first non-ASCII character
//! on and can cost more than parsing and rendering together. So the HTML is
//! decoded here, and N-API only copies the units V8 stores anyway:
//!
//! - ASCII is Latin-1 already.
//! - Characters up to U+00FF become one Latin-1 byte each.
//! - Everything else becomes UTF-16.

use napi::bindgen_prelude::{Error, Result, ToNapiValue, TypeName};
use napi::{Env, JsString, JsValue, ValueType, sys};

/// The largest lead byte of a character up to U+00FF.
const LAST_LATIN1_LEAD: u8 = 0xC3;

/// HTML above this many bytes is left to V8's decoder. That bounds the
/// encoded copy, and keeps V8's limit for strings, which it applies to the
/// UTF-8 length.
const MAX_ENCODED_LEN: usize = 16 * 1024 * 1024;

/// A text in a result object, which becomes a JavaScript string through
/// [`js_string`]. Fields and functions of this type need `string` as their
/// declared TypeScript type.
#[derive(Clone)]
pub struct OutputText(String);

impl From<String> for OutputText {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl TypeName for OutputText {
    fn type_name() -> &'static str {
        "String"
    }

    fn value_type() -> ValueType {
        ValueType::String
    }
}

#[allow(
    unsafe_code,
    reason = "napi-rs declares the conversion of a field as an unsafe function"
)]
impl ToNapiValue for OutputText {
    unsafe fn to_napi_value(env: sys::napi_env, text: Self) -> Result<sys::napi_value> {
        let env = Env::from_raw(env);
        let string = js_string(&env, &text.0).map_err(|error| {
            Error::new(
                error.status,
                "Failed to convert rust `String` into napi `string`",
            )
        })?;
        Ok(string.raw())
    }
}

/// Copies HTML into a JavaScript string.
pub fn js_string<'env>(env: &'env Env, html: &str) -> Result<JsString<'env>> {
    let result = if html.is_ascii() {
        env.create_string_latin1(html.as_bytes())
    } else if html.len() > MAX_ENCODED_LEN {
        env.create_string(html)
    } else if html.bytes().fold(0, u8::max) <= LAST_LATIN1_LEAD {
        env.create_string_latin1(latin1(html))
    } else {
        env.create_string_utf16(utf16(html))
    };
    result.map_err(|error| {
        Error::new(
            error.status,
            "Failed to convert rust `&str` into napi `string`",
        )
    })
}

/// Encodes text without a character above U+00FF as Latin-1.
fn latin1(text: &str) -> Vec<u8> {
    let mut encoded = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    loop {
        let (ascii, after) = rest.split_at(ascii_run_len(rest));
        encoded.extend_from_slice(ascii);
        // The lead byte is 0xC2 or 0xC3, and its last two bits are the first
        // two of the character.
        let [lead, trail, after @ ..] = after else {
            return encoded;
        };
        encoded.push((lead << 6) | (trail & 0x3F));
        rest = after;
    }
}

/// Encodes text as UTF-16, copying ASCII runs in one go.
fn utf16(text: &str) -> Vec<u16> {
    // No character has more UTF-16 units than UTF-8 bytes.
    let mut encoded = Vec::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let (ascii, after) = rest.split_at(ascii_run_len(rest.as_bytes()));
        encoded.extend(ascii.bytes().map(u16::from));
        // Text in other scripts has many such characters in a row.
        rest = after.trim_start_matches(|ch: char| {
            if ch.is_ascii() {
                return false;
            }
            encoded.extend_from_slice(ch.encode_utf16(&mut [0; 2]));
            true
        });
    }
    encoded
}

/// Length of the ASCII prefix of `bytes`.
fn ascii_run_len(bytes: &[u8]) -> usize {
    const CHUNK: usize = 16;
    let whole = bytes
        .chunks_exact(CHUNK)
        .take_while(|chunk| chunk.is_ascii())
        .count()
        * CHUNK;
    bytes[whole..]
        .iter()
        .position(|byte| !byte.is_ascii())
        .map_or(bytes.len(), |offset| whole + offset)
}

#[cfg(test)]
mod tests {
    use super::{latin1, utf16};

    #[test]
    fn encodings_match_the_standard_library_at_every_offset() {
        let characters = [
            '\0',
            'a',
            '\u{7f}',
            '\u{80}',
            'ü',
            '\u{ff}',
            '\u{100}',
            '\u{7ff}',
            '\u{800}',
            '“',
            '日',
            '\u{ffff}',
            '\u{10000}',
            '🧪',
            '\u{10ffff}',
        ];
        for first in characters {
            for second in characters {
                for before in 0..34 {
                    for between in [0, 1, 15, 16, 17] {
                        let text = format!(
                            "{}{first}{}{second}{second}z",
                            "x".repeat(before),
                            "y".repeat(between)
                        );
                        assert_eq!(utf16(&text), text.encode_utf16().collect::<Vec<_>>());
                        if text.chars().all(|ch| ch <= '\u{ff}') {
                            let expected: Vec<_> = text.chars().map(|ch| ch as u8).collect();
                            assert_eq!(latin1(&text), expected);
                        }
                    }
                }
            }
        }
        assert!(utf16("").is_empty());
        assert!(latin1("").is_empty());
    }
}
