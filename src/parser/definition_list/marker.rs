//! The search for the next line that could be a definition list body.
//!
//! With definition lists on, every parser asks this of its whole source once,
//! and nearly always the answer is that there is none. Most prose has few
//! colons, and then nothing beats a search for the byte. But next to URLs, in
//! code and in tables they are common, and a search that stops at each of them
//! spends its time on starting over. A marker also has a blank on both sides,
//! and next to nothing else does. So where colons are dense, some of the source
//! is read in blocks, and only a block that holds such a colon is looked at byte
//! by byte.

use std::ops::ControlFlow;

use memchr::memchr_iter;

/// Bytes that one step decides about.
const BLOCK: usize = 128;

/// Blocks without a colon after which the search for the byte takes over again.
/// The colons of a heading say little about the prose below it.
const QUIET: usize = 3;

/// Colons are dense if, from where the search for the byte began, there is more
/// than one in this many bytes. To stop at one costs about as much as to read
/// this many bytes in blocks instead of searching them for the byte.
const DENSE: usize = 256;

/// Offset of the first `:` at or after `from` that starts a line, after at most
/// three spaces, and has a blank, a line ending or nothing behind it. The
/// length of `bytes` if there is none.
///
/// This is only the syntax a marker needs. Whether it starts a body depends on
/// what the line is part of.
pub(super) fn next(bytes: &[u8], mut from: usize) -> usize {
    'search: while let Some(rest) = bytes.get(from..) {
        for (others, offset) in memchr_iter(b':', rest).enumerate() {
            let colon = from + offset;
            if is_marker(bytes, colon) {
                return colon;
            }
            // One colon says nothing yet, and many lines have just that.
            if others > 0 && (others + 1) * DENSE > offset {
                match read_blocks(bytes, colon + 1) {
                    ControlFlow::Break(marker) => return marker,
                    ControlFlow::Continue(end) => from = end,
                }
                continue 'search;
            }
        }
        break;
    }
    bytes.len()
}

/// Breaks with the first marker, or continues with the offset behind the last
/// block it read. `at` must have a byte before it.
fn read_blocks(bytes: &[u8], mut at: usize) -> ControlFlow<usize, usize> {
    let mut quiet = 0;
    while quiet < QUIET
        && let Some(window) = bytes[at - 1..].first_chunk()
    {
        let [colon, lone_colon] = holds_colon(window);
        if lone_colon
            && let Some(marker) = memchr_iter(b':', &bytes[at..at + BLOCK])
                .map(|offset| at + offset)
                .find(|&colon| is_marker(bytes, colon))
        {
            return ControlFlow::Break(marker);
        }
        quiet = if colon { 0 } else { quiet + 1 };
        at += BLOCK;
    }
    ControlFlow::Continue(at)
}

/// Whether one of the inner bytes is a `:`, and whether one is a `:` between
/// two bytes that are at most a space.
///
/// There is no branch in the loop, so compilers turn it into vector code. Only
/// with the flags as bytes does that keep sixteen of them in a vector.
#[inline]
fn holds_colon(window: &[u8; BLOCK + 2]) -> [bool; 2] {
    let (mut colons, mut lone_colons) = (0, 0);
    for index in 0..BLOCK {
        let colon = u8::from(window[index + 1] == b':');
        colons |= colon;
        lone_colons |=
            colon & u8::from(window[index] <= b' ') & u8::from(window[index + 2] <= b' ');
    }
    [colons != 0, lone_colons != 0]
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
                // With two colons in front, the blocks start right behind them.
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
    fn finds_a_marker_around_the_last_block_of_a_run() {
        let front = b"x:x:";
        let end = front.len() + QUIET * BLOCK;
        for at in end - BLOCK..end + BLOCK {
            // Colons behind the run start the next one.
            for behind in ["", "x:x:x:", "x:\n: x"] {
                let mut source = front.to_vec();
                source.resize(at, b'x');
                source.extend_from_slice(b"\n  : x");
                source.extend_from_slice(behind.as_bytes());
                source.resize(end + 3 * BLOCK, b'x');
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
            // Sparse colons are searched for, dense ones are read in blocks.
            let spacing = [4, 32, 128][random() % 3];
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
