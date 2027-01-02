//! The search for the next line that could be a definition list body.
//!
//! With definition lists on, every parser asks this of its whole source once,
//! and nearly always the answer is that there is none. Colons themselves are
//! common, in prose, in URLs and in code, so a search that stops at each of
//! them spends its time on starting over. Next to none of them could open a
//! line, though, and the two bytes before a colon tell. So the source is read in
//! blocks, and only a block that holds such a colon is looked at byte by byte.

use memchr::{memchr, memchr_iter};

/// Bytes that one step decides about.
const BLOCK: usize = 128;

/// Blocks without a colon after which the next colon is searched for instead.
/// For a long way that is at least as fast, and faster with wide vectors.
const QUIET: usize = 8;

/// Offset of the first `:` at or after `from` that starts a line, after at most
/// three spaces, and has a blank, a line ending or nothing behind it. The
/// length of `bytes` if there is none.
///
/// This is only the syntax a marker needs. Whether it starts a body depends on
/// what the line is part of.
pub(super) fn next(bytes: &[u8], from: usize) -> usize {
    let marker_in = |from: usize, to: usize| {
        memchr_iter(b':', bytes.get(from..to).unwrap_or_default())
            .map(|offset| from + offset)
            .find(|&colon| is_marker(bytes, colon))
    };
    let mut at = from;
    if bytes.len() > from + BLOCK + 2 {
        // A block needs two bytes before it.
        if from < 2 {
            if let Some(marker) = marker_in(from, 2) {
                return marker;
            }
            at = 2;
        }
        let mut quiet = 0;
        while let Some(window) = bytes[at - 2..].first_chunk() {
            if !holds_colon(window) {
                quiet += 1;
            } else if holds_opening_colon(window)
                && let Some(marker) = marker_in(at, at + BLOCK)
            {
                return marker;
            } else {
                quiet = 0;
            }
            at += BLOCK;
            if quiet == QUIET {
                let Some(colon) = memchr(b':', &bytes[at..]) else {
                    return bytes.len();
                };
                at += colon;
                quiet = 0;
            }
        }
    }
    marker_in(at, bytes.len()).unwrap_or(bytes.len())
}

/// Whether the block behind the first two bytes holds a `:`.
///
/// There is no branch in this loop or the next one, so compilers turn them into
/// vector code. Only with the flags as bytes does that keep sixteen of them in
/// a vector.
#[inline]
fn holds_colon(window: &[u8; BLOCK + 2]) -> bool {
    let mut found = 0;
    for index in 0..BLOCK {
        found |= u8::from(window[index + 2] == b':');
    }
    found != 0
}

/// Whether the block behind the first two bytes holds a `:` that could open a
/// line: the byte before it is a line ending, or both bytes before it are at
/// most a space. Other control characters pass as line endings.
#[inline]
fn holds_opening_colon(window: &[u8; BLOCK + 2]) -> bool {
    let mut found = 0;
    for index in 0..BLOCK {
        let [before, last] = [window[index], window[index + 1]];
        found |= u8::from(window[index + 2] == b':')
            & (u8::from(last < b' ') | (u8::from(last <= b' ') & u8::from(before <= b' ')));
    }
    found != 0
}

/// Whether the `:` at `colon` is a marker.
fn is_marker(bytes: &[u8], colon: usize) -> bool {
    if !matches!(
        bytes.get(colon + 1),
        None | Some(b' ' | b'\t' | b'\n' | b'\r')
    ) {
        return false;
    }
    let mut prefix = colon;
    while prefix > 0 && colon - prefix < 3 && bytes[prefix - 1] == b' ' {
        prefix -= 1;
    }
    prefix == 0 || matches!(bytes[prefix - 1], b'\n' | b'\r')
}

#[cfg(test)]
mod tests {
    // Owned sources keep the comparison independent of production storage.
    #![allow(
        clippy::disallowed_macros,
        clippy::disallowed_methods,
        clippy::disallowed_types
    )]

    use super::{BLOCK, QUIET, next};

    /// The search must give what a look at every offset gives.
    #[track_caller]
    fn check(source: &[u8], from: usize) -> usize {
        let opens_line = |at: usize| {
            let line = source[..at]
                .iter()
                .rposition(|byte| matches!(byte, b'\n' | b'\r'))
                .map_or(0, |end| end + 1);
            at - line <= 3 && source[line..at].iter().all(|byte| *byte == b' ')
        };
        let expected = (from..source.len())
            .find(|&at| {
                source[at] == b':'
                    && matches!(
                        source.get(at + 1),
                        None | Some(b' ' | b'\t' | b'\n' | b'\r')
                    )
                    && opens_line(at)
            })
            .unwrap_or(source.len());
        let found = next(source, from);
        assert_eq!(
            found,
            expected,
            "{:?} from {from}",
            String::from_utf8_lossy(source)
        );
        found
    }

    #[test]
    fn finds_a_marker_at_every_offset() {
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
            for marker in [": ", "\n:\n", "\r   :\t", "\n    : ", "\n:x", " : ", "::"] {
                for front in ["", "x:x:"] {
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
    fn finds_a_marker_behind_a_long_way_without_colons() {
        for front in ["", "x:"] {
            let end = front.len() + QUIET * BLOCK;
            for at in end - 2 * BLOCK..end + 2 * BLOCK {
                let mut source = front.as_bytes().to_vec();
                source.resize(at, b'x');
                source.extend_from_slice(b"\n  : x\n: x:");
                source.resize(end + 4 * BLOCK, b'x');
                let found = check(&source, 0);
                assert_eq!(found, at + 3);
                check(&source, found + 1);
            }
        }
    }

    #[test]
    fn a_start_behind_the_end_finds_nothing() {
        assert_eq!(next(b"", 1), 0);
        assert_eq!(next(b": x", 9), 3);
    }

    #[test]
    fn agrees_on_generated_sources() {
        let colons = [":", ": ", ":\n", "https://"];
        let others = ["\n", "\r", "\r\n", " ", "   ", "\t", "a", "word ", "é"];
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
                    colons[random() % colons.len()]
                } else {
                    others[random() % others.len()]
                };
                source.extend_from_slice(token.as_bytes());
            }
            let mut start = 0;
            while start < source.len() {
                start = check(&source, start) + 1;
            }
        }
    }
}
