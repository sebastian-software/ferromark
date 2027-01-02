//! GFM `tagfilter` extension — "Disallowed Raw HTML".
//!
//! GFM neutralizes a small set of raw HTML tags that change how the rest of
//! the document is interpreted (a stray `<style>` or `<xmp>` swallows the
//! markup after it, and `<script>`/`<iframe>` execute or embed). Filtering
//! replaces only the leading `<` with `&lt;`, so the tag becomes visible
//! text while everything else in the raw HTML is preserved.
//!
//! Enabled via [`HtmlRendererOptions::disallow_raw_html`](super::options::HtmlRendererOptions::disallow_raw_html);
//! it is off by default because passing raw HTML through is the documented
//! Markdown behaviour that embeds (`<iframe>` video players, `<style>`
//! blocks) rely on.

/// Tags filtered by the extension, in the order the spec lists them.
const DISALLOWED: [&str; 9] = [
    "title",
    "textarea",
    "style",
    "xmp",
    "iframe",
    "noembed",
    "noframes",
    "script",
    "plaintext",
];

/// Writes `value` into `out`, escaping the `<` of every disallowed tag.
///
/// Raw HTML is mostly tags, so the next `<` is a few bytes away and a search
/// that starts over behind each one costs more than what it finds. This asks
/// for every `<` of a block at once instead.
///
/// Out of line, because few documents have raw HTML: inlined into the
/// renderer's visitor, the scan slows down rendering for all the others.
#[inline(never)]
pub(super) fn write_filtered_into(out: &mut String, value: &str) {
    let bytes = value.as_bytes();
    let mut copied = 0;
    // Every disallowed name needs at least `NAMES.len()` bytes after the `<`.
    // Leaving those out saves short inline tags a good part of the search.
    let openings = &bytes[..bytes.len().saturating_sub(NAMES.len())];
    for_each_angle_bracket(openings, |at| {
        if is_disallowed_tag(bytes, at) {
            write_escaped_bracket(out, &value[copied..at]);
            copied = at + 1;
        }
    });
    out.push_str(&value[copied..]);
}

/// Writes the text in front of a disallowed tag and the tag's escaped `<`.
///
/// Out of line: these tags are rare, and with the two copies inlined the scan
/// keeps its own state in memory.
#[cold]
#[inline(never)]
fn write_escaped_bracket(out: &mut String, before: &str) {
    out.push_str(before);
    out.push_str("&lt;");
}

/// Calls `found` with the position of every `<` in `bytes`, in order.
///
/// From 64 bytes on, targets with a vector mask take a whole block per step,
/// which keeps long text without a tag cheap as well. Shorter values, and
/// every value elsewhere, go by words.
///
/// What does not fill the last step is read again from the end of `bytes`,
/// without the part that was already answered.
#[inline]
fn for_each_angle_bracket(bytes: &[u8], found: impl FnMut(usize)) {
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "x86_64", target_feature = "sse2")
    ))]
    if let Some(last) = bytes.last_chunk() {
        let mut found = found;
        let (blocks, rest) = bytes.as_chunks();
        let mut from = 0;
        for block in blocks {
            each_set_bit(vector::angle_brackets(block), |bit| found(from + bit));
            from += BLOCK;
        }
        if !rest.is_empty() {
            let mask = vector::angle_brackets(last) >> (BLOCK - rest.len());
            each_set_bit(mask, |bit| found(from + bit));
        }
        return;
    }
    for_each_angle_bracket_by_words(bytes, found);
}

/// [`for_each_angle_bracket`] in steps of eight bytes.
#[inline]
fn for_each_angle_bracket_by_words(bytes: &[u8], mut found: impl FnMut(usize)) {
    let (words, rest) = bytes.as_chunks();
    let mut from = 0;
    for word in words {
        each_set_bit(word_angle_brackets(*word), |bit| found(from + bit / 8));
        from += WORD;
    }
    if let Some(last) = bytes.last_chunk() {
        if !rest.is_empty() {
            let mask = word_angle_brackets(*last) >> ((WORD - rest.len()) * 8);
            each_set_bit(mask, |bit| found(from + bit / 8));
        }
    } else {
        for (at, byte) in bytes.iter().enumerate() {
            if *byte == b'<' {
                found(at);
            }
        }
    }
}

/// Bytes per step of the vector loop, one per bit of its mask.
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "x86_64", target_feature = "sse2")
))]
const BLOCK: usize = 64;

/// Bytes per step of the word loop.
const WORD: usize = 8;

/// Calls `found` with the index of every set bit, lowest first.
#[inline]
fn each_set_bit(mut mask: u64, mut found: impl FnMut(usize)) {
    while mask != 0 {
        found(mask.trailing_zeros() as usize);
        mask &= mask - 1;
    }
}

/// The top bit of every byte of `word` that is `<`, and no other bit.
///
/// The sum stays within its byte, so unlike the usual test for a zero byte
/// this one is exact in all eight of them.
#[inline]
fn word_angle_brackets(word: [u8; WORD]) -> u64 {
    const LOW_BITS: u64 = u64::from_le_bytes([0x7F; WORD]);
    let differs = u64::from_le_bytes(word) ^ u64::from_le_bytes([b'<'; WORD]);
    !(((differs & LOW_BITS) + LOW_BITS) | differs | LOW_BITS)
}

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
mod vector {
    use std::arch::aarch64::*;

    use super::BLOCK;

    /// One bit for every byte of `block` that is `<`, the first one lowest.
    #[inline]
    pub(super) fn angle_brackets(block: &[u8; BLOCK]) -> u64 {
        // SAFETY: the four loads cover the 64 bytes of `block`, and NEON is
        // part of the aarch64 baseline.
        unsafe {
            let lanes = |at: usize| vceqq_u8(vld1q_u8(block.as_ptr().add(at)), vdupq_n_u8(b'<'));
            let [a, b, c, d] = [lanes(0), lanes(16), lanes(32), lanes(48)];
            // Packing the mask takes longer than this test, which is all that
            // long text without a tag needs.
            let any = vorrq_u8(vorrq_u8(a, b), vorrq_u8(c, d));
            if vmaxvq_u32(vreinterpretq_u32_u8(any)) == 0 {
                return 0;
            }
            // Every pairwise sum packs neighboring lanes, whose bits differ,
            // until eight lanes share a byte.
            let bits = vreinterpretq_u8_u64(vdupq_n_u64(0x8040_2010_0804_0201));
            let halves = vpaddq_u8(
                vpaddq_u8(vandq_u8(a, bits), vandq_u8(b, bits)),
                vpaddq_u8(vandq_u8(c, bits), vandq_u8(d, bits)),
            );
            vgetq_lane_u64::<0>(vreinterpretq_u64_u8(vpaddq_u8(halves, halves)))
        }
    }
}

#[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
#[allow(unsafe_code)]
mod vector {
    use std::arch::x86_64::*;

    use super::BLOCK;

    /// One bit for every byte of `block` that is `<`, the first one lowest.
    #[inline]
    pub(super) fn angle_brackets(block: &[u8; BLOCK]) -> u64 {
        let lanes = |at: usize| {
            // SAFETY: the four loads cover the 64 bytes of `block`, and the
            // `cfg` on this module admits only builds with SSE2 enabled.
            let mask = unsafe {
                let bytes = _mm_loadu_si128(block.as_ptr().add(at).cast());
                _mm_movemask_epi8(_mm_cmpeq_epi8(bytes, _mm_set1_epi8(b'<'.cast_signed())))
            };
            // `movemask` fills only the low 16 bits.
            u64::from(mask.cast_unsigned()) << at
        };
        lanes(0) | lanes(16) | lanes(32) | lanes(48)
    }
}

/// For every byte, the [`DISALLOWED`] names with that letter at `index` in
/// either case, as a bit set of their positions in the list. Derived at
/// compile time, so the two cannot drift apart.
const fn names_by_letter(index: usize) -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut i = 0;
    while i < DISALLOWED.len() {
        let letter = DISALLOWED[i].as_bytes()[index];
        table[letter as usize] |= 1 << i;
        table[letter.to_ascii_uppercase() as usize] |= 1 << i;
        i += 1;
    }
    table
}

/// The names by their first three letters, which is the whole of the
/// shortest one.
///
/// Common tags share one or two letters with a name (`<td`, `<p`, `<img`,
/// `<strong`), but hardly any shares three (SVG's `<text`), so ordinary markup
/// stops at these tables and the branch behind them is easy to predict.
static NAMES: [[u16; 256]; 3] = [names_by_letter(0), names_by_letter(1), names_by_letter(2)];

/// Whether the `<` at `at` opens a disallowed tag.
///
/// The match is case-insensitive and must end at a tag boundary so that
/// longer names starting with a disallowed one (`<titlebar>`) pass through.
/// A closing tag (`</style>`) is filtered exactly like an opening one.
#[inline]
fn is_disallowed_tag(bytes: &[u8], at: usize) -> bool {
    let Some(next) = bytes.get(at + 1) else {
        return false;
    };
    let rest = &bytes[at + 1 + usize::from(*next == b'/')..];
    let Some([first, second, third]) = rest.first_chunk() else {
        return false;
    };
    let candidates = NAMES[0][usize::from(*first)]
        & NAMES[1][usize::from(*second)]
        & NAMES[2][usize::from(*third)];
    candidates != 0 && starts_with_name(rest, candidates)
}

/// Whether `rest` opens with one of the `candidates`, a bit set of positions
/// in [`DISALLOWED`], followed by a tag boundary.
#[cold]
#[inline(never)]
fn starts_with_name(rest: &[u8], mut candidates: u16) -> bool {
    while candidates != 0 {
        let name = DISALLOWED[candidates.trailing_zeros() as usize].as_bytes();
        candidates &= candidates - 1;
        if let Some((start, rest)) = rest.split_at_checked(name.len())
            && start.eq_ignore_ascii_case(name)
            // End of input counts as a boundary: cmark-gfm filters a trailing
            // `<script` with no `>` just as it filters a complete tag.
            && rest
                .first()
                .is_none_or(|byte| byte.is_ascii_whitespace() || matches!(byte, b'>' | b'/'))
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filter(value: &str) -> String {
        let mut out = String::new();
        write_filtered_into(&mut out, value);
        out
    }

    #[test]
    fn filters_disallowed_tags_case_insensitively() {
        assert_eq!(filter("<strong> <title>"), "<strong> &lt;title>");
        assert_eq!(filter("<XMP> and <xmp>"), "&lt;XMP> and &lt;xmp>");
        assert_eq!(filter("</script>"), "&lt;/script>");
        assert_eq!(filter("<script src=\"a.js\">"), "&lt;script src=\"a.js\">");
    }

    #[test]
    fn leaves_other_markup_untouched() {
        assert_eq!(filter("<em>hi</em>"), "<em>hi</em>");
        assert_eq!(filter("a < b and c > d"), "a < b and c > d");
        // Longer names that merely start with a disallowed tag are allowed.
        assert_eq!(filter("<titlebar> <styles>"), "<titlebar> <styles>");
    }

    #[test]
    fn filters_truncated_trailing_tag() {
        assert_eq!(filter("text <script"), "text &lt;script");
    }

    /// The filter as the GFM spec words it, one character at a time.
    fn reference_filter(value: &str) -> String {
        let mut out = String::new();
        for (at, ch) in value.char_indices() {
            let name = &value[at + ch.len_utf8()..];
            let name = name.strip_prefix('/').unwrap_or(name);
            let disallowed = DISALLOWED.iter().any(|tag| {
                name.get(..tag.len())
                    .is_some_and(|start| start.eq_ignore_ascii_case(tag))
                    && name.as_bytes().get(tag.len()).is_none_or(|byte| {
                        byte.is_ascii_whitespace() || matches!(byte, b'>' | b'/')
                    })
            });
            if ch == '<' && disallowed {
                out.push_str("&lt;");
            } else {
                out.push(ch);
            }
        }
        out
    }

    fn check(value: &str) {
        assert_eq!(filter(value), reference_filter(value), "value: {value:?}");
    }

    /// Ordinary tags and non-tags sharing letters with a disallowed name,
    /// plus bytes the tables have to turn away.
    const OTHER_NAMES: &str = "a p P pre s span strong stYx svg small sub sup source section t table \
         td tr th tbody thead tt time template text i img input if n nav noscript nobr no x xm \
         plain !-- ?php / // /p é ß 😀";

    /// Every disallowed name in several spellings, and everything close to one.
    fn names() -> Vec<String> {
        let mut names: Vec<String> = DISALLOWED
            .iter()
            .flat_map(|tag| {
                [
                    (*tag).to_owned(),
                    tag.to_ascii_uppercase(),
                    format!("{}{}", &tag[..1].to_ascii_uppercase(), &tag[1..]),
                    tag[..tag.len() - 1].to_owned(),
                    format!("{tag}x"),
                    format!("/{tag}"),
                    format!("//{tag}"),
                    format!("<{tag}"),
                ]
            })
            .collect();
        names.push(String::new());
        names.extend(OTHER_NAMES.split_whitespace().map(str::to_owned));
        names
    }

    #[test]
    fn agrees_with_the_reference_on_every_name_and_boundary() {
        for name in names() {
            for tail in ["", ">", "/>", " ", "\t", "\n", "\u{b}", "a", "-", "é"] {
                check(&format!("<{name}{tail}"));
                check(&format!("</{name}{tail}"));
            }
        }
    }

    #[test]
    fn agrees_with_the_reference_at_every_position() {
        // Around the word and block steps, and where the last one overlaps.
        for name in ["xmp", "/plaintext", "td", "strong"] {
            for before in 0..=136 {
                for after in [0, 1, 2, 3, 7, 8, 9, 55, 64, 65] {
                    let (before, after) = ("x".repeat(before), "y".repeat(after));
                    check(&format!("{before}<{name}>{after}"));
                    check(&format!("{before}<{name}>{after}<{name}"));
                }
            }
        }
    }

    #[test]
    fn agrees_with_the_reference_on_dense_markup() {
        // A small generator picks the pieces, so the gaps between tags and
        // the number of them per block vary.
        let pieces = [
            "<",
            "</",
            "/",
            ">",
            " ",
            "xmp",
            "XMP>",
            "<xmp>",
            "<td>",
            "</td>",
            "<style ",
            "title",
            "text",
            "é",
            "<p>plain words in a cell</p>",
            "\n",
        ];
        let mut state = 1_u32;
        for _ in 0..4_000 {
            let mut value = String::new();
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            for _ in 0..state >> 27 {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                value.push_str(pieces[(state >> 28) as usize]);
            }
            check(&value);
        }
    }

    #[test]
    fn finds_every_angle_bracket_and_nothing_else() {
        // Each length takes the word and block steps to a different end. The
        // other bytes are the ones a mask could take for a `<`.
        for len in 0..=200 {
            for (other, stride) in [(0x3B, 1), (0x3D, 2), (0xBC, 3), (0x3C ^ 0x80, 7), (0, 64)] {
                let bytes: Vec<u8> = (0..len)
                    .map(|at| if at % stride == 0 { b'<' } else { other })
                    .collect();
                for bytes in [&bytes[..], &vec![other; len]] {
                    let expected: Vec<usize> = (0..len).filter(|&at| bytes[at] == b'<').collect();
                    let mut found = Vec::new();
                    for_each_angle_bracket(bytes, |at| found.push(at));
                    assert_eq!(found, expected, "{len} bytes of {other:#04x}, {stride}");
                    found.clear();
                    for_each_angle_bracket_by_words(bytes, |at| found.push(at));
                    assert_eq!(found, expected, "words: {len} of {other:#04x}, {stride}");
                }
            }
        }
    }

    #[test]
    fn word_mask_is_exact_for_every_byte_and_lane() {
        for byte in 0..=u8::MAX {
            for lane in 0..WORD {
                for around in [0x00, b'<', 0x3D, 0xFF] {
                    let mut word = [around; WORD];
                    word[lane] = byte;
                    let expected = word.iter().enumerate().fold(0, |mask, (at, byte)| {
                        mask | u64::from(*byte == b'<') << (at * 8 + 7)
                    });
                    assert_eq!(word_angle_brackets(word), expected, "{word:x?}");
                }
            }
        }
    }
}
