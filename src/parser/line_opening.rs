//! Searches for the next line that opens with a rare marker.
//!
//! Two optional constructs begin with a marker at the start of a line, after at
//! most three spaces: the `:` of a definition list body and the `//` of a line
//! comment. A document is searched for them as a whole, and nearly always the
//! answer is that there is none. But the bytes are common, in prose, in URLs
//! and in code, so a search that stops at each of them spends its time on
//! starting over. Next to none of them could open a line, though, and the two
//! bytes before one tell. So the source is read in blocks, and only a block that
//! holds such a byte is looked at byte by byte.

use memchr::{memchr, memchr_iter};

/// Bytes that one step decides about.
const BLOCK: usize = 128;

/// Blocks without the byte after which the next one is searched for instead.
/// For a long way that is at least as fast, and faster with wide vectors.
const QUIET: usize = 8;

/// Offset of the first `:` at or after `from` that opens a line and has a
/// blank, a line ending or nothing behind it. The length of `bytes` if there is
/// none.
///
/// This is only the syntax a definition list body needs. Whether the line is
/// one depends on what it is part of.
pub(in crate::parser) fn next_definition_marker(bytes: &[u8], from: usize) -> usize {
    next(bytes, from, b':', |byte| {
        matches!(byte, None | Some(b' ' | b'\t' | b'\n' | b'\r'))
    })
}

/// Offset of the first `//` at or after `from` that opens a line. The length of
/// `bytes` if there is none.
///
/// This is all that makes a line a comment outside code and raw HTML.
pub(in crate::parser) fn next_line_comment(bytes: &[u8], from: usize) -> usize {
    next(bytes, from, b'/', |byte| byte == Some(&b'/'))
}

/// The first `marker` that opens a line and is followed by a byte that
/// `accepts`.
#[inline]
fn next(bytes: &[u8], from: usize, marker: u8, accepts: impl Fn(Option<&u8>) -> bool) -> usize {
    let hit_in = |from: usize, to: usize| {
        memchr_iter(marker, bytes.get(from..to).unwrap_or_default())
            .map(|offset| from + offset)
            .find(|&at| accepts(bytes.get(at + 1)) && opens_line(bytes, at))
    };
    let mut at = from;
    if bytes.len().saturating_sub(from) > BLOCK + 2 {
        // A block needs two bytes before it.
        if from < 2 {
            if let Some(hit) = hit_in(from, 2) {
                return hit;
            }
            at = 2;
        }
        let mut quiet = 0;
        while let Some(window) = bytes[at - 2..].first_chunk() {
            if !holds(window, marker) {
                quiet += 1;
            } else if may_open_line(window, marker)
                && let Some(hit) = hit_in(at, at + BLOCK)
            {
                return hit;
            } else {
                quiet = 0;
            }
            at += BLOCK;
            if quiet == QUIET {
                let Some(offset) = memchr(marker, &bytes[at..]) else {
                    return bytes.len();
                };
                at += offset;
                quiet = 0;
            }
        }
    }
    hit_in(at, bytes.len()).unwrap_or(bytes.len())
}

/// Whether the block behind the first two bytes holds the marker.
///
/// There is no branch in this loop or the next one, so compilers turn them into
/// vector code. Only with the flags as bytes does that keep sixteen of them in
/// a vector.
#[inline]
fn holds(window: &[u8; BLOCK + 2], marker: u8) -> bool {
    let mut found = 0;
    for index in 0..BLOCK {
        found |= u8::from(window[index + 2] == marker);
    }
    found != 0
}

/// Whether the block behind the first two bytes holds a marker that could open
/// a line: the byte before it is a line ending, or both bytes before it are at
/// most a space. Other control characters pass as line endings.
#[inline]
fn may_open_line(window: &[u8; BLOCK + 2], marker: u8) -> bool {
    let mut found = 0;
    for index in 0..BLOCK {
        let [before, last] = [window[index], window[index + 1]];
        found |= u8::from(window[index + 2] == marker)
            & (u8::from(last < b' ') | (u8::from(last <= b' ') & u8::from(before <= b' ')));
    }
    found != 0
}

/// Whether only spaces, three at most, lie between `at` and its line start.
fn opens_line(bytes: &[u8], at: usize) -> bool {
    let mut start = at;
    while start > 0 && at - start < 3 && bytes[start - 1] == b' ' {
        start -= 1;
    }
    start == 0 || matches!(bytes[start - 1], b'\n' | b'\r')
}

#[cfg(test)]
mod tests {
    // Owned sources keep the comparison independent of production storage.
    #![allow(
        clippy::disallowed_macros,
        clippy::disallowed_methods,
        clippy::disallowed_types
    )]

    use super::{BLOCK, QUIET, next_definition_marker, next_line_comment};

    /// Both searches must give what a look at every offset gives.
    #[track_caller]
    fn check(source: &[u8], from: usize) -> [usize; 2] {
        let opens_line = |at: usize| {
            let line = source[..at]
                .iter()
                .rposition(|byte| matches!(byte, b'\n' | b'\r'))
                .map_or(0, |end| end + 1);
            at - line <= 3 && source[line..at].iter().all(|byte| *byte == b' ')
        };
        let first = |is_marker: fn(&[u8]) -> bool| {
            (from..source.len())
                .find(|&at| is_marker(&source[at..]) && opens_line(at))
                .unwrap_or(source.len())
        };
        let expected = [
            first(|rest| matches!(rest, [b':'] | [b':', b' ' | b'\t' | b'\n' | b'\r', ..])),
            first(|rest| rest.starts_with(b"//")),
        ];
        let found = [
            next_definition_marker(source, from),
            next_line_comment(source, from),
        ];
        assert_eq!(
            found,
            expected,
            "{:?} from {from}",
            String::from_utf8_lossy(source)
        );
        found
    }

    #[test]
    fn a_marker_opens_a_line_after_three_spaces_at_most() {
        for prefix in ["", "\n", "\r", "\r\n", "text\n", "\t\n"] {
            for (indent, opens) in [("", true), ("   ", true), ("    ", false), ("\t", false)] {
                for (marker, which) in [(": body", 0), ("// note", 1)] {
                    let source = format!("{prefix}{indent}{marker}");
                    let at = prefix.len() + indent.len();
                    let expected = if opens { at } else { source.len() };
                    assert_eq!(check(source.as_bytes(), 0)[which], expected, "{source:?}");
                }
            }
        }
    }

    #[test]
    fn finds_a_marker_at_every_offset() {
        let markers = [
            ": ", "\n:\n", "\r   :\t", "\n    : ", "\n:x", " : ", "::", "//", "\n///", "\r  // ",
            "\n    //", "\n/ /", " // ",
        ];
        let lengths = [
            0,
            1,
            2,
            BLOCK - 1,
            BLOCK,
            BLOCK + 1,
            BLOCK + 2,
            2 * BLOCK + 3,
        ];
        for len in lengths {
            for marker in markers {
                for front in ["", "x:x:x/x/"] {
                    for at in front.len()..=front.len() + len {
                        let mut source = front.as_bytes().to_vec();
                        source.resize(front.len() + len, b'x');
                        source.splice(at..at, marker.bytes());
                        for start in [0, 1, at, at + 1, source.len()] {
                            check(&source, start);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn finds_a_marker_behind_a_long_way_without_one() {
        for front in ["", "x:/"] {
            let end = front.len() + QUIET * BLOCK;
            for at in end - 2 * BLOCK..end + 2 * BLOCK {
                let mut source = front.as_bytes().to_vec();
                source.resize(at, b'x');
                source.extend_from_slice(b"\n  : x\n  // x\n: x:/\n//");
                source.resize(end + 4 * BLOCK, b'x');
                let [body, comment] = check(&source, 0);
                assert_eq!([body, comment], [at + 3, at + 9]);
                check(&source, body + 1);
                check(&source, comment + 1);
            }
        }
    }

    #[test]
    fn a_start_behind_the_end_finds_nothing() {
        assert_eq!(next_definition_marker(b"", 1), 0);
        assert_eq!(next_line_comment(&[b'x'; 2 * BLOCK], usize::MAX), 2 * BLOCK);
    }

    #[test]
    fn agrees_on_generated_sources() {
        let rare = [":", ": ", ":\n", "//", "/", "/ ", "https://"];
        let common = ["\n", "\r", "\r\n", " ", "   ", "\t", "a", "word ", "é"];
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut random = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) as usize
        };
        for _ in 0..1_000 {
            let spacing = [4, 32, 512][random() % 3];
            let mut source = Vec::new();
            for _ in 0..random() % 800 {
                let token = if random() % spacing == 0 {
                    rare[random() % rare.len()]
                } else {
                    common[random() % common.len()]
                };
                source.extend_from_slice(token.as_bytes());
            }
            for start in [0, source.len() / 3, source.len() / 2] {
                check(&source, start);
            }
        }
    }
}
