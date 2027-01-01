//! The escapers' needle sets and their vector classifiers.
//!
//! A [`NeedleSet`] says which bytes an escaper replaces and with what. It has
//! one classifier per block size of the loops in `one_pass`:
//!
//! - **aarch64** looks bytes up in a pair of 16-entry nibble tables with
//!   `vqtbl1q_u8`.
//! - **x86-64** compares against the needles with SSE2, which every x86-64
//!   processor has. The table lookup's x86 counterpart, `pshufb`, needs
//!   SSSE3, which the x86-64 baseline lacks; behind run-time detection it
//!   sits in a `#[target_feature]` function, so every escape would pay a
//!   detection check.
//! - The word test works on eight bytes in a general-purpose register. It
//!   serves strings shorter than one vector, and every string elsewhere.
//!
//! The vector forms answer each lane exactly; the word test is exact up to
//! its lowest set bit. All are covered by the differential tests in the
//! parent module.

use super::one_pass::Replacement;

/// One escaper's bytes to replace, and the tests that find them.
///
/// Implemented by a zero-sized marker per escaper, so each escape loop is
/// monomorphized with its classifier inlined.
///
/// A set never holds NUL, which fills the unused lanes of a partial block.
///
/// The loops rely on two more rules to keep the output UTF-8:
///
/// - [`Self::stops_at`] ends a pass only in front of a character, never at one
///   of its continuation bytes.
/// - A needle above `0x7F` that does not end the pass is its own replacement,
///   so no pass replaces a part of a character.
pub(super) trait NeedleSet {
    /// What to write for each byte of the set.
    const REPLACEMENTS: &'static [Replacement; 256];

    /// Nonzero iff `word` holds a byte of the set; the lowest set bit is then
    /// the top bit of the first such byte's lane.
    fn word_mask(word: u64) -> u64;

    /// The nibble tables for the NEON lookup.
    #[cfg(target_arch = "aarch64")]
    const NIBBLES: &'static NibbleTables;

    /// Sets the top bit of every lane of `v` that holds a byte of the set, and
    /// clears it in the others. The remaining bits are arbitrary.
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    fn flag_lanes(v: Vector) -> Vector;

    /// Whether the pass ends in front of the flagged byte at `at`, leaving it
    /// to the caller.
    #[inline]
    fn stops_at(_bytes: &[u8], _at: usize) -> bool {
        false
    }
}

/// Nibble-pair classifier tables for the NEON path, one pair per escaper.
///
/// A byte is flagged iff `low[b & 0x0F] & high[b >> 4]` is nonzero. The
/// needle sets split cleanly by high nibble, so each takes one bit per row it
/// has needles in, and no other byte shares both halves. A row without
/// needles has a zero high entry.
///
/// Sixteen entries is what a vector shuffle holds: `vqtbl1q_u8` classifies
/// all sixteen lanes in one instruction.
#[cfg(target_arch = "aarch64")]
pub(super) struct NibbleTables {
    pub(super) low: [u8; 16],
    pub(super) high: [u8; 16],
}

#[cfg(target_arch = "aarch64")]
pub(super) use neon::{Classifier, LANE_BITS, Vector, load, load_last, store};
#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
pub(super) use sse2::{Classifier, LANE_BITS, Vector, load, load_last, store};

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
mod neon {
    use super::NeedleSet;
    use std::arch::aarch64::*;
    use std::marker::PhantomData;

    pub(in crate::renderer::html::escape) type Vector = uint8x16_t;

    /// Mask bits per lane: `shrn` narrows each lane's answer to a nibble.
    pub(in crate::renderer::html::escape) const LANE_BITS: u32 = 4;

    /// Shuffle indices that move lane `k + j` to lane `j`: read sixteen of
    /// them starting at `k`. An index past the vector selects zero.
    static SHIFT_DOWN: [u8; 32] = {
        let mut indices = [0xFF; 32];
        let mut i = 0;
        while i < 16 {
            indices[i] = i as u8;
            i += 1;
        }
        indices
    };

    /// # Safety
    ///
    /// Sixteen bytes at `p` must be readable.
    #[inline]
    pub(in crate::renderer::html::escape) unsafe fn load(p: *const u8) -> Vector {
        // SAFETY: the caller's contract.
        unsafe { vld1q_u8(p) }
    }

    /// The last `rest` of the sixteen bytes at `p`, moved down to lane zero,
    /// with zeros above them.
    ///
    /// # Safety
    ///
    /// Sixteen bytes at `p` must be readable and `rest` at most sixteen.
    #[inline]
    pub(in crate::renderer::html::escape) unsafe fn load_last(p: *const u8, rest: usize) -> Vector {
        debug_assert!(rest <= 16);
        // SAFETY: the caller's contract; the indices start at `16 - rest`,
        // which leaves at least sixteen of the thirty-two.
        unsafe { vqtbl1q_u8(vld1q_u8(p), vld1q_u8(SHIFT_DOWN.as_ptr().add(16 - rest))) }
    }

    /// # Safety
    ///
    /// Sixteen bytes at `p` must be writable.
    #[inline]
    pub(in crate::renderer::html::escape) unsafe fn store(p: *mut u8, v: Vector) {
        // SAFETY: the caller's contract.
        unsafe { vst1q_u8(p, v) }
    }

    /// [`NeedleSet::NIBBLES`] in registers.
    pub(in crate::renderer::html::escape) struct Classifier<N> {
        low: uint8x16_t,
        high: uint8x16_t,
        needles: PhantomData<N>,
    }

    impl<N: NeedleSet> Classifier<N> {
        #[inline]
        pub(in crate::renderer::html::escape) fn new() -> Self {
            // SAFETY: both tables are sixteen bytes, and NEON is part of the
            // aarch64 baseline.
            unsafe {
                Self {
                    low: vld1q_u8(N::NIBBLES.low.as_ptr()),
                    high: vld1q_u8(N::NIBBLES.high.as_ptr()),
                    needles: PhantomData,
                }
            }
        }

        /// Whether none of `blocks` holds a needle.
        #[inline]
        pub(in crate::renderer::html::escape) fn all_clean(&self, blocks: [Vector; 4]) -> bool {
            // SAFETY: NEON is part of the aarch64 baseline, and these
            // intrinsics compute on registers only.
            unsafe {
                let needles = |v| {
                    let low = vqtbl1q_u8(self.low, vandq_u8(v, vdupq_n_u8(0x0F)));
                    let high = vqtbl1q_u8(self.high, vshrq_n_u8(v, 4));
                    vandq_u8(low, high)
                };
                let [a, b, c, d] = blocks;
                let any = vorrq_u8(
                    vorrq_u8(needles(a), needles(b)),
                    vorrq_u8(needles(c), needles(d)),
                );
                vmaxvq_u32(vreinterpretq_u32_u8(any)) == 0
            }
        }

        /// The needle lanes of `v`, [`LANE_BITS`] equal bits per lane.
        #[inline]
        pub(in crate::renderer::html::escape) fn lanes(&self, v: Vector) -> u64 {
            // SAFETY: NEON is part of the aarch64 baseline, and these
            // intrinsics compute on registers only.
            unsafe {
                let low = vqtbl1q_u8(self.low, vandq_u8(v, vdupq_n_u8(0x0F)));
                let high = vqtbl1q_u8(self.high, vshrq_n_u8(v, 4));
                let flagged = vreinterpretq_u16_u8(vtstq_u8(low, high));
                vget_lane_u64(vreinterpret_u64_u8(vshrn_n_u16(flagged, 4)), 0)
            }
        }
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
#[allow(unsafe_code)]
mod sse2 {
    use super::NeedleSet;
    use std::arch::x86_64::*;
    use std::marker::PhantomData;

    pub(in crate::renderer::html::escape) type Vector = __m128i;

    /// Mask bits per lane, as `movemask` leaves them.
    pub(in crate::renderer::html::escape) const LANE_BITS: u32 = 1;

    /// # Safety
    ///
    /// Sixteen bytes at `p` must be readable.
    #[inline]
    pub(in crate::renderer::html::escape) unsafe fn load(p: *const u8) -> Vector {
        // SAFETY: the caller's contract; the load needs no alignment.
        unsafe { _mm_loadu_si128(p.cast()) }
    }

    /// The last `rest` of the sixteen bytes at `p`, moved down to lane zero,
    /// with zeros above them.
    ///
    /// SSE2 shifts a whole register only by a constant, so the variable shift
    /// runs on the two halves in general-purpose registers.
    ///
    /// # Safety
    ///
    /// Sixteen bytes at `p` must be readable and `rest` in `1..=16`.
    #[inline]
    pub(in crate::renderer::html::escape) unsafe fn load_last(p: *const u8, rest: usize) -> Vector {
        debug_assert!((1..=16).contains(&rest));
        // SAFETY: the caller's contract; `u128` and `__m128i` are both plain
        // sixteen-byte values, and x86-64 is little-endian, so the lowest
        // byte is lane zero.
        unsafe {
            let bytes = p.cast::<u128>().read_unaligned() >> ((16 - rest) * 8);
            _mm_set_epi64x((bytes >> 64) as i64, bytes as i64)
        }
    }

    /// # Safety
    ///
    /// Sixteen bytes at `p` must be writable.
    #[inline]
    pub(in crate::renderer::html::escape) unsafe fn store(p: *mut u8, v: Vector) {
        // SAFETY: the caller's contract; the store needs no alignment.
        unsafe { _mm_storeu_si128(p.cast(), v) }
    }

    /// The compares of [`NeedleSet::flag_lanes`], whose constants the compiler
    /// keeps in registers across the loop.
    pub(in crate::renderer::html::escape) struct Classifier<N>(PhantomData<N>);

    // `self` is unused because the constants live in the compares; the methods
    // take it to match the NEON classifier, which holds its tables.
    #[allow(clippy::unused_self)]
    impl<N: NeedleSet> Classifier<N> {
        #[inline]
        pub(in crate::renderer::html::escape) fn new() -> Self {
            Self(PhantomData)
        }

        /// Whether none of `blocks` holds a needle.
        #[inline]
        pub(in crate::renderer::html::escape) fn all_clean(&self, blocks: [Vector; 4]) -> bool {
            let [a, b, c, d] = blocks.map(N::flag_lanes);
            // SAFETY: the `cfg` on this module admits only builds with SSE2
            // enabled, and these intrinsics compute on registers only.
            unsafe { _mm_movemask_epi8(_mm_or_si128(_mm_or_si128(a, b), _mm_or_si128(c, d))) == 0 }
        }

        /// The needle lanes of `v`, [`LANE_BITS`] per lane.
        #[inline]
        pub(in crate::renderer::html::escape) fn lanes(&self, v: Vector) -> u64 {
            // SAFETY: as in `all_clean`.
            let mask = unsafe { _mm_movemask_epi8(N::flag_lanes(v)) };
            // `movemask` fills only the low 16 bits, so the value is never
            // negative and the conversion is exact.
            u64::from(mask.cast_unsigned())
        }
    }
}
