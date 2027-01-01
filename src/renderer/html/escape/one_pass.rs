//! Escaping that classifies and copies the same bytes in one pass.
//!
//! Scanning for the next needle and then copying the clean run in front of it
//! reads the input twice and pays one length-dependent copy per run. Here
//! every block is stored to the output as soon as it is loaded, whether or not
//! it is clean, and the output length only moves past the lanes that were. A
//! needle is overwritten by its replacement, which is itself one fixed
//! eight-byte store from a padded table, and the rest of the block is stored
//! again right behind it.
//!
//! A block is sixteen bytes on targets with a vector classifier. It is eight
//! bytes, in a general-purpose register, everywhere else and for strings
//! shorter than one vector.
//!
//! Storing a full block at the end of the output needs that much spare
//! capacity there. Whenever a loop stores a block, the output has room for
//! the rest of the input and one more block. A clean step uses as much of that
//! room as it takes off the input. A replacement grows the output by up to
//! five bytes, so the room is checked again behind it.
//!
//! The last, partial block takes the same steps. It is assembled from reads
//! inside the string, with zeros above the bytes that are left.
//!
//! The store-then-advance loops, the padded replacement table and the shifted
//! tail follow OX-Content (MIT); see `UPSTREAM.md`. Answering a whole block
//! from one classification, the SSE2 form and the wide step for long clean
//! runs are ours.

use super::nibble::NeedleSet;

/// The most bytes one replacement takes, such as `&quot;`.
const LONGEST_REPLACEMENT: usize = 6;

/// Strings from this length on look for long clean runs.
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "x86_64", target_feature = "sse2")
))]
const LONG_STRING: usize = 256;

/// A replacement padded to one eight-byte store.
#[derive(Clone, Copy)]
pub(super) struct Replacement {
    bytes: [u8; 8],
    len: u8,
}

impl Replacement {
    pub(super) const NONE: Self = Self {
        bytes: [0; 8],
        len: 0,
    };

    pub(super) const fn new(text: &str) -> Self {
        let text = text.as_bytes();
        assert!(text.len() <= LONGEST_REPLACEMENT && text.is_ascii());
        let mut bytes = [0; 8];
        let mut i = 0;
        while i < text.len() {
            bytes[i] = text[i];
            i += 1;
        }
        Self {
            bytes,
            len: text.len() as u8,
        }
    }

    /// `byte` as it is.
    pub(super) const fn verbatim(byte: u8) -> Self {
        Self {
            bytes: [byte, 0, 0, 0, 0, 0, 0, 0],
            len: 1,
        }
    }

    /// The `%XX` form of `byte`.
    pub(super) const fn percent(byte: u8) -> Self {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        Self {
            bytes: [
                b'%',
                HEX[(byte >> 4) as usize],
                HEX[(byte & 0x0F) as usize],
                0,
                0,
                0,
                0,
                0,
            ],
            len: 3,
        }
    }

    /// The `\u00XX` form of `byte`.
    pub(super) const fn js_unicode(byte: u8) -> Self {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        Self {
            bytes: [
                b'\\',
                b'u',
                b'0',
                b'0',
                HEX[(byte >> 4) as usize],
                HEX[(byte & 0x0F) as usize],
                0,
                0,
            ],
            len: 6,
        }
    }

    /// Writes the replacement to `dst` and returns its length. The store is
    /// always eight bytes wide.
    ///
    /// # Safety
    ///
    /// Eight bytes at `dst` must be writable.
    #[allow(unsafe_code)]
    #[inline]
    unsafe fn store(&self, dst: *mut u8) -> usize {
        // SAFETY: the caller's contract; the store needs no alignment.
        unsafe { dst.cast::<[u8; 8]>().write_unaligned(self.bytes) };
        usize::from(self.len)
    }
}

/// Appends the table entry of every byte of `bytes`, clean or not.
///
/// One step per byte with nothing to predict, for input whose needles are too
/// dense and too irregular for the block loops. `table` must have an entry
/// for each of these bytes.
#[allow(unsafe_code)]
#[inline]
pub(super) fn replace_each(out: &mut String, bytes: &[u8], table: &[Replacement; 256]) {
    // SAFETY: the reservation covers the longest replacement for every byte
    // plus the unused end of the last eight-byte store. Replacements are
    // ASCII, so `out` stays UTF-8.
    unsafe {
        let vec = out.as_mut_vec();
        // Saturating, so that a length that would overflow fails to reserve.
        vec.reserve(
            bytes
                .len()
                .saturating_mul(LONGEST_REPLACEMENT)
                .saturating_add(8),
        );
        let mut at = vec.len();
        let dst = vec.as_mut_ptr();
        for &byte in bytes {
            at += table[usize::from(byte)].store(dst.add(at));
        }
        vec.set_len(at);
    }
}

/// Appends `s` to `out` with every needle of `N` replaced, and returns how
/// much of `s` that covered: all of it, unless [`NeedleSet::stops_at`] ended
/// the pass at a needle, which is then the first byte not written.
#[inline]
pub(super) fn escape<N: NeedleSet>(out: &mut String, s: &str) -> usize {
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "x86_64", target_feature = "sse2")
    ))]
    if s.len() >= 16 {
        // SAFETY: the length check above.
        #[allow(unsafe_code)]
        return unsafe {
            if s.len() < LONG_STRING {
                vector::escape_vectors::<N, false>(out, s)
            } else {
                vector::escape_vectors::<N, true>(out, s)
            }
        };
    }
    escape_words::<N>(out, s)
}

/// Keeps the first `at` bytes of `vec` and makes room for `needed` more.
///
/// # Safety
///
/// `vec[..at]` is within the capacity, initialized and whole UTF-8.
#[allow(unsafe_code)]
#[cold]
#[inline(never)]
unsafe fn grow(vec: &mut Vec<u8>, at: usize, needed: usize) {
    // SAFETY: the caller's contract.
    unsafe { vec.set_len(at) };
    vec.reserve(needed);
}

/// The eight-byte loop: every string on targets without a vector classifier,
/// and strings shorter than one vector elsewhere.
#[allow(unsafe_code)]
#[inline]
pub(super) fn escape_words<N: NeedleSet>(out: &mut String, s: &str) -> usize {
    let bytes = s.as_bytes();
    let len = bytes.len();
    if len == 0 {
        return 0;
    }
    // SAFETY: where a word is stored, `capacity - at >= len - i + 8` holds:
    // the two reservations establish it and a clean step takes the same
    // amount off both sides. A replacement follows at most seven lanes later
    // and no later than the last input byte, which leaves more than the eight
    // bytes it writes.
    //
    // `at` counts only whole input bytes and replacements, so everything
    // below it is initialized. The length is set in three places, none of
    // which splits a character by the rules of `NeedleSet`: at the end of the
    // input, in front of a needle that ends the pass, and in `grow`. The last
    // one only follows an ASCII needle: a needle above `0x7F` is replaced by
    // itself, which takes one byte off both sides of the bound above and so
    // needs no more room. `out` stays UTF-8 even if a reservation panics.
    unsafe {
        let vec = out.as_mut_vec();
        vec.reserve(len + 8);
        let mut at = vec.len();
        let mut dst = vec.as_mut_ptr();
        let mut capacity = vec.capacity();
        let mut i = 0;
        while i < len {
            let word = load_word(bytes, i);
            dst.add(at)
                .cast::<[u8; 8]>()
                .write_unaligned(word.to_le_bytes());
            let mask = N::word_mask(word);
            if mask == 0 {
                // Two exits instead of a `min`, which would put the length
                // into the loop's dependency chain.
                if len - i < 8 {
                    at += len - i;
                    i = len;
                    break;
                }
                at += 8;
                i += 8;
                continue;
            }
            let lane = (mask.trailing_zeros() / 8) as usize;
            at += lane;
            i += lane;
            if N::stops_at(bytes, i) {
                break;
            }
            at += N::REPLACEMENTS[usize::from(bytes[i])].store(dst.add(at));
            i += 1;
            if capacity - at < len - i + 8 {
                grow(vec, at, len - i + 8);
                dst = vec.as_mut_ptr();
                capacity = vec.capacity();
            }
        }
        vec.set_len(at);
        i
    }
}

/// The bytes of `bytes[i..]`, at most eight, as a little-endian word with
/// zeros above them. Never reads outside `bytes`.
///
/// Forced inline: this is a handful of instructions per word, and a call
/// would cost as much as the work.
#[allow(clippy::inline_always)]
#[inline(always)]
fn load_word(bytes: &[u8], i: usize) -> u64 {
    let len = bytes.len();
    let rest = len - i;
    if rest >= 8 {
        return u64::from_le_bytes(read(bytes, i));
    }
    if len >= 8 {
        // The last eight bytes, shifted down past the ones already done.
        return u64::from_le_bytes(read(bytes, len - 8)) >> ((8 - rest) * 8);
    }
    if rest >= 4 {
        // Two four-byte reads that overlap in the middle; the overlap holds
        // the same bytes in both, so OR-ing them is exact.
        let low = u64::from(u32::from_le_bytes(read(bytes, i)));
        let high = u64::from(u32::from_le_bytes(read(bytes, len - 4)));
        return low | (high << ((rest - 4) * 8));
    }
    // One to three bytes: first, middle and last cover all of them.
    let byte = |at: usize| u64::from(bytes[at]);
    byte(i) | (byte(i + rest / 2) << (rest / 2 * 8)) | (byte(len - 1) << ((rest - 1) * 8))
}

#[inline]
fn read<const N: usize>(bytes: &[u8], at: usize) -> [u8; N] {
    let mut chunk = [0; N];
    chunk.copy_from_slice(&bytes[at..at + N]);
    chunk
}

#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "x86_64", target_feature = "sse2")
))]
mod vector {
    use super::super::nibble::{Classifier, LANE_BITS, Vector, load, load_last, store};
    use super::{NeedleSet, grow};

    /// Clean blocks in a row before the sixteen-byte loop tries the wide one.
    const LONG_RUN: u32 = 4;

    /// Copies clean bytes sixty-four at a time and returns how many. It ends
    /// in front of the first step that has a needle or does not fit `len`.
    ///
    /// # Safety
    ///
    /// `len` bytes must be readable at `src` and writable at `dst`.
    #[allow(unsafe_code)]
    #[inline(never)]
    unsafe fn copy_clean_run<N: NeedleSet>(src: *const u8, len: usize, dst: *mut u8) -> usize {
        let classifier = Classifier::<N>::new();
        let mut done = 0;
        while len - done >= 64 {
            // SAFETY: all four blocks sit below `done + 64 <= len`.
            unsafe {
                let blocks = [
                    load(src.add(done)),
                    load(src.add(done + 16)),
                    load(src.add(done + 32)),
                    load(src.add(done + 48)),
                ];
                if !classifier.all_clean(blocks) {
                    break;
                }
                store(dst.add(done), blocks[0]);
                store(dst.add(done + 16), blocks[1]);
                store(dst.add(done + 32), blocks[2]);
                store(dst.add(done + 48), blocks[3]);
            }
            done += 64;
        }
        done
    }

    /// The sixteen-byte loop.
    ///
    /// `LONG` adds the wide step for clean runs. It is a separate instance
    /// because its call keeps more registers alive, which costs the short
    /// text nodes that most documents consist of.
    ///
    /// # Safety
    ///
    /// `s` must be at least sixteen bytes long.
    #[allow(unsafe_code)]
    pub(super) unsafe fn escape_vectors<N: NeedleSet, const LONG: bool>(
        out: &mut String,
        s: &str,
    ) -> usize {
        let bytes = s.as_bytes();
        let len = bytes.len();
        debug_assert!(len >= 16);
        let src = bytes.as_ptr();
        // SAFETY: loads read sixteen bytes at `i` when that many are left and
        // the last sixteen of the string otherwise, which `len >= 16` puts in
        // bounds. Stores, lengths and UTF-8 are as in
        // `escape_words`, with sixteen bytes for a block and `copy_clean_run`
        // writing no more than it takes off the input.
        unsafe {
            let load_rest = |i: usize| -> Vector {
                let rest = len - i;
                if rest >= 16 {
                    load(src.add(i))
                } else {
                    load_last(src.add(len - 16), rest)
                }
            };
            let vec = out.as_mut_vec();
            vec.reserve(len + 16);
            let mut at = vec.len();
            let mut dst = vec.as_mut_ptr();
            let mut capacity = vec.capacity();
            let classifier = Classifier::<N>::new();
            let mut i = 0;
            // Where the last full block starts.
            let last = len - 16;
            let mut clean_blocks = 0;
            'blocks: loop {
                // Clean blocks, up to one with a needle or the end. This loop
                // decides the speed of ordinary prose, so it does nothing but
                // move both ends forward.
                let mut mask = loop {
                    if i > last {
                        let rest = len - i;
                        if rest == 0 {
                            break 'blocks;
                        }
                        let block = load_last(src.add(last), rest);
                        store(dst.add(at), block);
                        let mask = classifier.lanes(block);
                        if mask == 0 {
                            at += rest;
                            i = len;
                            break 'blocks;
                        }
                        break mask;
                    }
                    let block = load(src.add(i));
                    store(dst.add(at), block);
                    let mask = classifier.lanes(block);
                    if mask != 0 {
                        break mask;
                    }
                    at += 16;
                    i += 16;
                    if LONG {
                        clean_blocks += 1;
                        if clean_blocks == LONG_RUN {
                            clean_blocks = 0;
                            let step = copy_clean_run::<N>(src.add(i), len - i, dst.add(at));
                            at += step;
                            i += step;
                        }
                    }
                };
                clean_blocks = 0;
                loop {
                    let lane_bit = mask.trailing_zeros();
                    let lane = (lane_bit / LANE_BITS) as usize;
                    at += lane;
                    i += lane;
                    if N::stops_at(bytes, i) {
                        break 'blocks;
                    }
                    at += N::REPLACEMENTS[usize::from(*src.add(i))].store(dst.add(at));
                    i += 1;
                    if capacity - at < len - i + 16 {
                        grow(vec, at, len - i + 16);
                        dst = vec.as_mut_ptr();
                        capacity = vec.capacity();
                    }
                    // The classifier already answered for the rest of this
                    // block, so only its bytes have to move.
                    mask = mask >> lane_bit >> LANE_BITS;
                    if mask == 0 {
                        break;
                    }
                    store(dst.add(at), load_rest(i));
                }
            }
            vec.set_len(at);
            i
        }
    }
}
