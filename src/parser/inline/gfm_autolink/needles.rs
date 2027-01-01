//! The test that rules out autolinks for most text.
//!
//! Every autolink holds `@`, `www.`, or `://`. Most blocks hold none of them,
//! so this test reads almost every byte of a document once more and has to do
//! very little per byte.
//!
//! The two longer needles are found through pairs of bytes at even offsets.
//! Wherever `www.` starts, one such pair is `ww`, and wherever `://` starts,
//! one is `:/` or `//`. So a vector of sixteen-bit lanes sees each needle
//! without a second, shifted load, and a needle never falls between two
//! vectors. Prose rarely holds such a pair, and a lane that does is settled by
//! looking at the bytes around it.

use super::scan::scheme_is_markdown_destination;

/// Which `://` count as needles.
pub(in crate::parser::inline) trait Schemes {
    /// Whether the `://` at `at` counts.
    fn counts(bytes: &[u8], at: usize) -> bool;
}

/// Every `://`, for the value of a text node.
pub(in crate::parser::inline) struct AnyScheme;

impl Schemes for AnyScheme {
    #[inline]
    fn counts(_: &[u8], _: usize) -> bool {
        true
    }
}

/// Every `://` but those of Markdown link destinations, for the raw source of
/// a block.
pub(super) struct SchemeOutsideDestination;

impl Schemes for SchemeOutsideDestination {
    #[inline]
    fn counts(bytes: &[u8], at: usize) -> bool {
        !scheme_is_markdown_destination(bytes, at)
    }
}

/// No `://` at all, which leaves `@` and `www.`.
pub(super) struct NoScheme;

impl Schemes for NoScheme {
    #[inline]
    fn counts(_: &[u8], _: usize) -> bool {
        false
    }
}

/// Whether `bytes` holds `@`, `www.`, or a `://` that counts for `S`.
#[inline]
pub(in crate::parser::inline) fn holds_needle<S: Schemes>(bytes: &[u8]) -> bool {
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "x86_64", target_feature = "sse2")
    ))]
    if bytes.len() >= vector::STEP {
        // SAFETY: the length check above.
        #[allow(unsafe_code)]
        return unsafe { vector::holds_needle::<S>(bytes) };
    }
    holds_needle_words::<S>(bytes)
}

/// Whether a needle starts at `at`.
#[inline]
fn starts_needle<S: Schemes>(bytes: &[u8], at: usize) -> bool {
    match bytes[at] {
        b'@' => true,
        b'w' => bytes[at..].starts_with(b"www."),
        b':' => bytes[at..].starts_with(b"://") && S::counts(bytes, at),
        _ => false,
    }
}

/// The search for text shorter than one vector, and for all text on targets
/// without a vector form.
#[inline]
fn holds_needle_words<S: Schemes>(bytes: &[u8]) -> bool {
    let len = bytes.len();
    // The last step ends at the end and may cover some bytes twice.
    let clean = len >= 8
        && (0..len - 8)
            .step_by(8)
            .chain([len - 8])
            .all(|at| word_pairs(load_word(bytes, at)) == 0);
    !clean && (0..len).any(|at| starts_needle::<S>(bytes, at))
}

#[inline]
fn load_word(bytes: &[u8], at: usize) -> u64 {
    let mut word = [0; 8];
    word.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(word)
}

/// Nonzero if `word` holds `@`, or `ww`, `:/`, or `//` at an even offset. It
/// may also be nonzero behind such a lane, which changes nothing here.
#[inline]
const fn word_pairs(word: u64) -> u64 {
    const BYTES: u64 = 0x0101_0101_0101_0101;
    const PAIRS: u64 = 0x0001_0001_0001_0001;
    let at_sign = word ^ (BYTES * b'@' as u64);
    let mut found = at_sign.wrapping_sub(BYTES) & !at_sign & (BYTES << 7);
    let mut i = 0;
    while i < LANE_PAIRS.len() {
        let pair = word ^ (PAIRS * LANE_PAIRS[i] as u64);
        found |= pair.wrapping_sub(PAIRS) & !pair & (PAIRS << 15);
        i += 1;
    }
    found
}

/// The pairs that stand for `www.` and `://`, as little-endian lanes.
const LANE_PAIRS: [u16; 3] = [
    u16::from_le_bytes(*b"ww"),
    u16::from_le_bytes(*b":/"),
    u16::from_le_bytes(*b"//"),
];

#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "x86_64", target_feature = "sse2")
))]
#[allow(unsafe_code)]
mod vector {
    #[cfg(target_arch = "aarch64")]
    use std::arch::aarch64::*;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;

    use super::{LANE_PAIRS, Schemes, starts_needle};

    pub(super) const STEP: usize = 16;

    #[cfg(target_arch = "aarch64")]
    type Vector = uint8x16_t;
    #[cfg(target_arch = "x86_64")]
    type Vector = __m128i;

    /// Flags every `@` and every pair from [`LANE_PAIRS`] in the sixteen bytes
    /// at `p`. It also flags a digit in front of `/`, which saves a comparison
    /// and is as rare.
    ///
    /// # Safety
    ///
    /// Sixteen bytes at `p` must be readable.
    #[cfg(target_arch = "aarch64")]
    #[inline]
    unsafe fn flag(p: *const u8) -> Vector {
        let [ww, colon_slash, slashes] = LANE_PAIRS;
        // SAFETY: the caller's contract; the rest computes on registers.
        unsafe {
            let bytes = vld1q_u8(p);
            let pairs = vreinterpretq_u16_u8(bytes);
            let above_slashes = vsubq_u16(pairs, vdupq_n_u16(slashes));
            let scheme = vcleq_u16(above_slashes, vdupq_n_u16(colon_slash - slashes));
            let www = vceqq_u16(pairs, vdupq_n_u16(ww));
            let at_sign = vceqq_u8(bytes, vdupq_n_u8(b'@'));
            vorrq_u8(vreinterpretq_u8_u16(vorrq_u16(www, scheme)), at_sign)
        }
    }

    /// Flags every `@` and every pair from [`LANE_PAIRS`] in the sixteen bytes
    /// at `p`.
    ///
    /// # Safety
    ///
    /// Sixteen bytes at `p` must be readable.
    #[cfg(target_arch = "x86_64")]
    #[inline]
    unsafe fn flag(p: *const u8) -> Vector {
        // SAFETY: the caller's contract covers the load, and the module's
        // `cfg` admits only builds with SSE2.
        unsafe {
            let bytes = _mm_loadu_si128(p.cast());
            let [www, colon_slash, slashes] =
                LANE_PAIRS.map(|pair| _mm_cmpeq_epi16(bytes, _mm_set1_epi16(pair.cast_signed())));
            let at_sign = _mm_cmpeq_epi8(bytes, _mm_set1_epi8(b'@'.cast_signed()));
            _mm_or_si128(
                _mm_or_si128(www, at_sign),
                _mm_or_si128(colon_slash, slashes),
            )
        }
    }

    #[inline]
    fn either(a: Vector, b: Vector) -> Vector {
        // SAFETY: a register-only instruction that the module's `cfg` admits.
        unsafe {
            #[cfg(target_arch = "aarch64")]
            return vorrq_u8(a, b);
            #[cfg(target_arch = "x86_64")]
            return _mm_or_si128(a, b);
        }
    }

    #[inline]
    fn any(flags: Vector) -> bool {
        // SAFETY: as for `either`.
        unsafe {
            #[cfg(target_arch = "aarch64")]
            return vmaxvq_u8(flags) != 0;
            #[cfg(target_arch = "x86_64")]
            return _mm_movemask_epi8(flags) != 0;
        }
    }

    /// One bit for every pair that holds a flagged byte, in the order of the
    /// bytes. A bit stands for [`BYTES_PER_BIT`] of them.
    #[cfg(target_arch = "aarch64")]
    #[inline]
    fn flagged_pairs(flags: [Vector; 4]) -> u64 {
        // SAFETY: as for `either`.
        unsafe {
            let [a, b, c, d] = flags.map(|flags| {
                let pairs = vreinterpretq_u16_u8(flags);
                vreinterpretq_u8_u16(vtstq_u16(pairs, pairs))
            });
            // One byte per pair, of which one bit stays. Three pairwise
            // additions then collect eight of them in each byte.
            let bits = vreinterpretq_u8_u64(vdupq_n_u64(0x8040_2010_0804_0201));
            let low = vandq_u8(vuzp1q_u8(a, b), bits);
            let high = vandq_u8(vuzp1q_u8(c, d), bits);
            let sum = vpaddq_u8(low, high);
            let sum = vpaddq_u8(sum, sum);
            let sum = vpaddq_u8(sum, sum);
            u64::from(vgetq_lane_u32::<0>(vreinterpretq_u32_u8(sum)))
        }
    }

    #[cfg(target_arch = "aarch64")]
    const BYTES_PER_BIT: usize = 2;

    /// One bit for every pair that holds a flagged byte, in the order of the
    /// bytes. A bit stands for [`BYTES_PER_BIT`] of them.
    #[cfg(target_arch = "x86_64")]
    #[inline]
    fn flagged_pairs(flags: [Vector; 4]) -> u64 {
        let bytes = flags.into_iter().rev().fold(0, |bytes, flags| {
            // SAFETY: as for `either`.
            let lanes = unsafe { _mm_movemask_epi8(flags) };
            bytes << STEP | u64::from(lanes.cast_unsigned())
        });
        (bytes | bytes >> 1) & 0x5555_5555_5555_5555
    }

    #[cfg(target_arch = "x86_64")]
    const BYTES_PER_BIT: usize = 1;

    /// Whether the flagged pair at `pair` belongs to a needle. That is an `@` in
    /// either byte, or one of [`LANE_PAIRS`], which may sit at the start of its
    /// needle or one byte behind it.
    #[inline]
    fn pair_in_needle<S: Schemes>(bytes: &[u8], pair: usize) -> bool {
        match (bytes[pair], bytes[pair + 1]) {
            (b'@', _) | (_, b'@') => true,
            (b'w', _) => {
                bytes[pair + 2..].starts_with(b"w.")
                    || (bytes[pair + 2..].starts_with(b".") && bytes[..pair].ends_with(b"w"))
            }
            (first, _) => pair
                .checked_sub(usize::from(first == b'/'))
                .is_some_and(|colon| starts_needle::<S>(bytes, colon)),
        }
    }

    /// Whether one of the pairs that four steps flagged belongs to a needle.
    /// `position` turns an offset into those steps into one into `bytes`.
    #[inline]
    fn settle<S: Schemes>(
        bytes: &[u8],
        flags: [Vector; 4],
        position: impl Fn(usize) -> usize,
    ) -> bool {
        let mut pairs = flagged_pairs(flags);
        while pairs != 0 {
            let offset = pairs.trailing_zeros() as usize * BYTES_PER_BIT;
            if pair_in_needle::<S>(bytes, position(offset)) {
                return true;
            }
            pairs &= pairs - 1;
        }
        false
    }

    /// # Safety
    ///
    /// `bytes` must be at least [`STEP`] long.
    #[inline]
    pub(super) unsafe fn holds_needle<S: Schemes>(bytes: &[u8]) -> bool {
        let p = bytes.as_ptr();
        let len = bytes.len();
        let mut at = 0;
        // SAFETY: each step starts at least `STEP` bytes in front of the end.
        unsafe {
            while at + 4 * STEP <= len {
                let flags = [
                    flag(p.add(at)),
                    flag(p.add(at + STEP)),
                    flag(p.add(at + 2 * STEP)),
                    flag(p.add(at + 3 * STEP)),
                ];
                if any(either(
                    either(flags[0], flags[1]),
                    either(flags[2], flags[3]),
                )) && settle::<S>(bytes, flags, |offset| at + offset)
                {
                    return true;
                }
                at += 4 * STEP;
            }
            // Up to four more steps, the last of which ends at the end. They
            // may overlap, which covers some bytes twice.
            let (tail, last) = (at, len - STEP);
            let mut flags = flag(p.add(last));
            while at < last {
                flags = either(flags, flag(p.add(at)));
                at += STEP;
            }
            if !any(flags) {
                return false;
            }
            let steps = [0, 1, 2, 3].map(|i| (tail + i * STEP).min(last));
            settle::<S>(bytes, steps.map(|at| flag(p.add(at))), |offset| {
                steps[offset / STEP] + offset % STEP
            })
        }
    }
}

#[cfg(test)]
mod tests {
    // Owned strings keep the test oracle independent of production arena storage.
    #![allow(
        clippy::disallowed_macros,
        clippy::disallowed_methods,
        clippy::disallowed_types
    )]

    use super::*;

    fn reference<S: Schemes>(bytes: &[u8]) -> bool {
        (0..bytes.len()).any(|at| starts_needle::<S>(bytes, at))
    }

    fn check_schemes<S: Schemes>(bytes: &[u8]) {
        let expected = reference::<S>(bytes);
        assert_eq!(holds_needle::<S>(bytes), expected, "{bytes:02x?}");
        assert_eq!(
            holds_needle_words::<S>(bytes),
            expected,
            "words: {bytes:02x?}"
        );
    }

    fn check(bytes: &[u8]) {
        check_schemes::<AnyScheme>(bytes);
        check_schemes::<SchemeOutsideDestination>(bytes);
        check_schemes::<NoScheme>(bytes);
    }

    #[test]
    fn finds_needles_at_every_offset_of_every_length() {
        // Each needle, its near misses, and link destinations, among bytes
        // that are one bit away from a part of a needle. Lengths take turns
        // with the fillers, which keeps the test short.
        let fillers = [b'x', b'/', b':', b'w', b'A', 0xC0, 0xF7];
        for (len, filler) in (0..=150usize).zip(fillers.into_iter().cycle()) {
            let clean: Vec<u8> = (0..len)
                .map(|at| if at % 3 == 0 { b' ' } else { filler })
                .collect();
            check(&clean);
            for piece in [
                &b"@"[..],
                b"www.",
                b"www",
                b"ww.",
                b"://",
                b":/",
                b"//",
                b": //",
                b"](https://",
                b"](ftp://",
                b"](x://",
                b"](http://a) https://",
            ] {
                for at in 0..(len + 1).saturating_sub(piece.len()) {
                    let mut bytes = clean.clone();
                    bytes[at..at + piece.len()].copy_from_slice(piece);
                    check(&bytes);
                }
            }
        }
    }

    #[test]
    fn finds_every_needle_among_others_that_do_not_count() {
        let pieces: [&[u8]; 12] = [
            b"](http://x) ",
            b"](https://y) ",
            b"ww ",
            b"wwww ",
            b"// ",
            b":/ ",
            b"prose ",
            b"x",
            b"",
            b"www.",
            b"://",
            b"@",
        ];
        let mut state = 0x7a3c_5e1d_9b2f_4681u64;
        let mut needles = 0;
        for round in 0..20_000usize {
            let mut bytes = Vec::new();
            for _ in 0..round % 40 {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                let roll = (state >> 33) as usize;
                // Needles are rare, so that they turn up at any distance.
                let kinds = if roll.is_multiple_of(64) { 12 } else { 9 };
                bytes.extend_from_slice(pieces[(roll / 64) % kinds]);
            }
            needles += usize::from(reference::<SchemeOutsideDestination>(&bytes));
            check(&bytes);
        }
        assert!((1_000..19_000).contains(&needles), "{needles}");
    }
}
