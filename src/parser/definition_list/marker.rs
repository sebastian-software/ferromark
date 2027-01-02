//! The search for the next line that could be a definition list body.
//!
//! With definition lists on, every parser asks this of its whole source once,
//! and nearly always the answer is that there is none. Colons themselves are
//! common, in prose, in URLs and in code, so a search that stops at each of
//! them spends its time on starting over. A marker also has a blank on both
//! sides, and next to nothing else does. So the source is read in blocks, and
//! only a block that holds such a colon is looked at byte by byte.

use memchr::memchr_iter;

/// Bytes that one step decides about.
const BLOCK: usize = 128;

/// Offset of the first `:` at or after `from` that starts a line, after at most
/// three spaces, and has a blank, a line ending or nothing behind it. The
/// length of `bytes` if there is none.
///
/// This is only the syntax a marker needs. Whether it starts a body depends on
/// what the line is part of.
pub(super) fn next(bytes: &[u8], from: usize) -> usize {
    let marker_in = |from: usize, to: usize| {
        memchr_iter(b':', &bytes[from..to])
            .map(|offset| from + offset)
            .find(|&colon| is_marker(bytes, colon))
    };
    let mut at = from;
    if at == 0 && !bytes.is_empty() {
        // The first byte has no byte before it, which a block needs.
        if is_marker(bytes, 0) {
            return 0;
        }
        at = 1;
    }
    while let Some(window) = at
        .checked_sub(1)
        .and_then(|start| bytes.get(start..)?.first_chunk())
    {
        if holds_lone_colon(window)
            && let Some(marker) = marker_in(at, at + BLOCK)
        {
            return marker;
        }
        at += BLOCK;
    }
    marker_in(at, bytes.len()).unwrap_or(bytes.len())
}

/// Whether one of the inner bytes is a `:` between two bytes that are at most
/// a space.
///
/// There is no branch in the loop, so compilers turn it into vector code. Only
/// with the flags as bytes does that keep sixteen of them in a vector.
#[inline]
fn holds_lone_colon(window: &[u8; BLOCK + 2]) -> bool {
    let mut found = 0;
    for index in 0..BLOCK {
        found |= u8::from(window[index + 1] == b':')
            & u8::from(window[index] <= b' ')
            & u8::from(window[index + 2] <= b' ');
    }
    found != 0
}

fn is_marker(bytes: &[u8], colon: usize) -> bool {
    if bytes[colon] != b':'
        || !matches!(
            bytes.get(colon + 1),
            None | Some(b' ' | b'\t' | b'\n' | b'\r')
        )
    {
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

    use super::{BLOCK, next};

    /// The search this one replaces, which stops at every colon.
    fn stopping_at_every_colon(bytes: &[u8], start: usize) -> usize {
        for relative in memchr::memchr_iter(b':', &bytes[start..]) {
            let colon = start + relative;
            if !matches!(
                bytes.get(colon + 1),
                None | Some(b' ' | b'\t' | b'\n' | b'\r')
            ) {
                continue;
            }
            let mut prefix = colon;
            while prefix > 0 && colon - prefix < 3 && bytes[prefix - 1] == b' ' {
                prefix -= 1;
            }
            if prefix == 0 || matches!(bytes[prefix - 1], b'\n' | b'\r') {
                return colon;
            }
        }
        bytes.len()
    }

    #[test]
    fn finds_a_marker_at_every_offset_from_every_start() {
        for len in [
            0,
            1,
            2,
            BLOCK - 1,
            BLOCK,
            BLOCK + 1,
            BLOCK + 2,
            2 * BLOCK + 3,
        ] {
            for marker in [": ", "\n:\n", "\r   :\t", "\n    : ", "\n:x", " : ", "::"] {
                for at in 0..=len {
                    let mut source = vec![b'x'; len];
                    source.splice(at..at, marker.bytes());
                    for start in [0, 1, at, at + 1, source.len()] {
                        let start = start.min(source.len());
                        assert_eq!(
                            next(&source, start),
                            stopping_at_every_colon(&source, start),
                            "{marker:?} at {at} of {len} from {start}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn agrees_on_generated_sources() {
        let tokens = [
            ":", ": ", ":\n", "\n", "\r", "\r\n", " ", "   ", "\t", "a", "word ", "é", "https://",
        ];
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut random = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) as usize
        };
        for _ in 0..2_000 {
            let mut source = Vec::new();
            // Colons are rare, so that whole blocks are passed over.
            for _ in 0..random() % 120 {
                let token = tokens[random() % tokens.len()];
                let token = if token.contains(':') && random() % 8 > 0 {
                    "text "
                } else {
                    token
                };
                source.extend_from_slice(token.as_bytes());
            }
            let mut start = 0;
            loop {
                let found = next(&source, start);
                assert_eq!(found, stopping_at_every_colon(&source, start));
                if found == source.len() {
                    break;
                }
                start = found + 1;
            }
        }
    }
}
