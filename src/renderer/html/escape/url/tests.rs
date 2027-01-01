//! URL-specific regression cases and the existing scalar reference.

use std::fmt::Write as _;

use super::super::tests::assert_classifiers_match;
use super::super::write_url_escaped_into;
use super::*;

/// Byte-at-a-time URL escaper for input without an IPv6 authority.
pub(in crate::renderer::html::escape) fn reference_url(s: &str) -> String {
    let mut out = String::new();
    for byte in s.bytes() {
        match byte {
            b'&' => out.push_str("&amp;"),
            b' ' | b'"' | b'<' | b'>' | b'[' | b'\\' | b']' | b'`' | 0x80.. => {
                write!(out, "%{byte:02X}").unwrap();
            }
            _ => out.push(byte.into()),
        }
    }
    out
}

#[test]
fn url_escape_matches_reference_at_every_offset_and_tail() {
    for needle in ["é", "中", "🙂", "é中🙂", "&", "[", "%", " ", "`", "a"] {
        for offset in 0..=40 {
            for tail in [0, 1, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
                let source = format!("{}{}{}", "u".repeat(offset), needle, "v".repeat(tail));
                let mut actual = String::new();
                write_url_escaped_into(&mut actual, &source);
                assert_eq!(actual, reference_url(&source), "source: {source:?}");
            }
        }
    }
}

#[test]
fn commonmark_url_syntax_bytes_are_percent_encoded() {
    for (source, expected) in [
        (r"foo\bar", "foo%5Cbar"),
        ("https://foo.bar.`baz", "https://foo.bar.%60baz"),
        (
            "https://example.com/?search=][ref]",
            "https://example.com/?search=%5D%5Bref%5D",
        ),
        ("https://example.com/\\[\\", "https://example.com/%5C%5B%5C"),
    ] {
        let mut actual = String::new();
        write_url_escaped_into(&mut actual, source);
        assert_eq!(actual, expected, "source: {source:?}");
    }
}

#[test]
fn url_escape_handles_escape_heavy_ascii_before_unicode_linearly() {
    let mut source = String::with_capacity(4097);
    for _ in 0..2048 {
        source.push('&');
    }
    source.push('é');

    let mut actual = String::new();
    write_url_escaped_into(&mut actual, &source);
    assert_eq!(actual, reference_url(&source));
}

#[test]
fn url_classifiers_match_their_needles_in_every_lane() {
    let is_needle = |byte| {
        matches!(
            byte,
            b' ' | b'"' | b'&' | b'<' | b'>' | b'[' | b'\\' | b']' | b'`' | 0x80..
        )
    };
    assert_classifiers_match::<Url<true>>(is_needle);
    assert_classifiers_match::<Url<false>>(is_needle);
}

#[test]
fn ascii_and_unicode_runs_of_every_length_alternate() {
    // Non-ASCII text switches to one table step per byte and back after
    // sixteen ASCII bytes.
    for ascii in 0..=50 {
        for unicode in 1..=12 {
            let source = format!("{}&{}", "a/b?".repeat(10), "é".repeat(unicode))
                + &"u".repeat(ascii)
                + &"🙂".repeat(unicode)
                + &"[".repeat(ascii % 5);
            let mut actual = String::new();
            write_url_escaped_into(&mut actual, &source);
            assert_eq!(actual, reference_url(&source), "source: {source:?}");
        }
    }
}

#[test]
fn ipv6_authority_keeps_its_brackets_around_other_replacements() {
    for (source, expected) in [
        ("http://[::1]", "http://[::1]"),
        (
            "http://[::1]:80/a[b]&é",
            "http://[::1]:80/a%5Bb%5D&amp;%C3%A9",
        ),
        ("//[2001:db8::1]/[", "//[2001:db8::1]/%5B"),
        ("http://é[&@[::1]/é", "http://%C3%A9%5B&amp;@[::1]/%C3%A9"),
        ("http://[a]b@[::1]:8/ ", "http://%5Ba%5Db@[::1]:8/%20"),
        ("http://[::1]é/", "http://%5B::1%5D%C3%A9/"),
        ("/é[::1]", "/%C3%A9%5B::1%5D"),
    ] {
        let mut actual = String::new();
        write_url_escaped_into(&mut actual, source);
        assert_eq!(actual, expected, "source: {source:?}");
    }
}

#[test]
fn invalid_ipv6_authority_is_escaped_without_html_injection() {
    let source = r#"https://[::1\"onerror=\"x]/"#;
    let mut actual = String::new();
    write_url_escaped_into(&mut actual, source);
    assert_eq!(actual, "https://%5B::1%5C%22onerror=%5C%22x%5D/");
}
