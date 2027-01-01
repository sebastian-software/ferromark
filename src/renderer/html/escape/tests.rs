//! Differential tests: every escape path must agree with a plain
//! byte-at-a-time reference, including the vector classifiers.

use super::nibble::NeedleSet;
use super::one_pass::{escape, escape_words};
use super::url::tests::reference_url;
use super::*;

/// What a character becomes in text, if it is replaced at all.
fn text_replacement(ch: char) -> Option<&'static str> {
    Some(match ch {
        '&' => "&amp;",
        '<' => "&lt;",
        '>' => "&gt;",
        '"' => "&quot;",
        '\'' => "&#39;",
        _ => return None,
    })
}

/// What a character becomes in an attribute value, if it is replaced at all.
fn attribute_replacement(ch: char) -> Option<&'static str> {
    match ch {
        '\r' => Some("&#13;"),
        '\n' => Some("&#10;"),
        _ => text_replacement(ch),
    }
}

/// Straightforward escaper the block loops must match.
fn reference(s: &str, replacement: fn(char) -> Option<&'static str>) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match replacement(ch) {
            Some(text) => out.push_str(text),
            None => out.push(ch),
        }
    }
    out
}

/// Runs `s` through the loop this target picks and through the eight-byte
/// loop, which other targets use for every length. Both must stop at `end`
/// and write `expected` up to there.
///
/// Both start without spare capacity, so they grow the output on the way.
fn check_loops<N: NeedleSet>(s: &str, end: usize, expected: &str) {
    for (path, escape) in [
        ("chosen", escape::<N> as fn(&mut String, &str) -> usize),
        ("words", escape_words::<N>),
    ] {
        let mut out = String::from("é:");
        out.shrink_to_fit();
        assert_eq!(escape(&mut out, s), end, "{path}: {s:?}");
        assert_eq!(out.strip_prefix("é:"), Some(expected), "{path}: {s:?}");
    }
}

fn check(s: &str) {
    let text = reference(s, text_replacement);
    let mut actual = String::new();
    write_escaped_into(&mut actual, s);
    assert_eq!(actual, text, "text escape: {s:?}");
    check_loops::<Text>(s, s.len(), &text);

    let scheme = s.find("://").unwrap_or(s.len());
    let in_front = reference(&s[..scheme], text_replacement);
    check_loops::<TextUntilScheme>(s, scheme, &in_front);

    let mut url = String::new();
    write_url_escaped_into(&mut url, s);
    assert_eq!(url, reference_url(s), "url escape: {s:?}");

    let attribute = reference(s, attribute_replacement);
    let mut actual = String::new();
    write_attribute_escaped_into(&mut actual, s);
    assert_eq!(actual, attribute, "attribute escape: {s:?}");
    check_loops::<Attribute>(s, s.len(), &attribute);
}

#[test]
fn matches_reference_on_fixtures() {
    for case in [
        "",
        "a",
        "&",
        "<>",
        "plain ascii text with no escapes at all",
        "&<>\"'",
        "a&b<c>d\"e'f",
        "exactly-8b",
        "seven77",
        "&&&&&&&&&&&&&&&&",
        "trailing escape &",
        "& leading escape",
        // The folded masks admit no extra bytes, but these neighbours are
        // the ones a sloppy fold would leak: 0x21 0x23 0x25 0x3D 0x3F.
        "!#%=?",
        "!#%=? &<>\"' !#%=?",
        "\r\n",
        "\n\r\r\n\n",
        "日本語\r\n<&>\"'\n🙂\r",
    ] {
        check(case);
    }
}

#[test]
fn runs_of_every_length_are_copied_intact() {
    for len in 0..=200 {
        let run: String = (0..len)
            .map(|i| char::from(b'a' + u8::try_from(i % 26).unwrap()))
            .collect();
        for (prefix, suffix) in [("", ""), ("&", ""), ("", "<"), ("'", "\"")] {
            let source = format!("{prefix}{run}{suffix}");
            check(&source);
            let mut out = String::from("existing-content");
            write_escaped_into(&mut out, &source);
            assert_eq!(
                out,
                format!("existing-content{}", reference(&source, text_replacement))
            );
        }
    }
}

#[test]
fn matches_reference_on_borrow_propagation_shapes() {
    // `has_zero` can flag a 0x01 lane that borrowed from a real match
    // below it. These interleavings put such bytes directly after a match
    // inside the same word, which is where a wrong lane index would show.
    for filler in ["!", "#", "%", "=", "?", "\x01", "\x00"] {
        for needle in ["&", "<", ">", "\"", "'", " "] {
            for lead in 0..9 {
                let mut s = "x".repeat(lead);
                s.push_str(needle);
                for _ in 0..8 {
                    s.push_str(filler);
                }
                s.push_str(needle);
                check(&s);
            }
        }
    }
}

#[test]
fn matches_reference_for_borrowing_pairs_at_every_offset() {
    // The last block is assembled from overlapping reads. The pairs below
    // are the ones that can borrow into the lane above a match: after the
    // mask folds, `<`/`>` leave a `0x01` lane on a following `=` or `?`,
    // and `"` on a following `#`. One is placed at every offset of every
    // length so each lands on both sides of the tail boundary.
    for pair in ["<=", "<?", ">=", ">?", "\"#"] {
        for len in 2..40usize {
            for at in 0..len - 1 {
                let mut s = "x".repeat(len);
                s.replace_range(at..at + 2, pair);
                check(&s);
            }
        }
    }
}

#[test]
fn matches_reference_for_every_byte_value_at_every_offset() {
    // Each classifier states its needle set on its own, so a wrong entry
    // would admit or drop a byte the replacement table disagrees with. Check
    // all 256 values at every offset of a buffer long enough to cross the
    // 16-byte step and land in the partial block, and at lengths below one
    // vector so the word path is covered too.
    for value in 0..=255u8 {
        for len in [1usize, 7, 8, 15, 16, 17, 33] {
            for at in 0..len {
                let mut buffer = vec![b'x'; len];
                buffer[at] = value;
                check(&String::from_utf8_lossy(&buffer));
            }
        }
    }
}

#[test]
fn matches_reference_on_pseudorandom_bytes() {
    // xorshift over the printable-plus-needles range; deterministic so a
    // failure is reproducible.
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let alphabet: Vec<u8> = (0x20u8..0x7f).chain(*b"&<>\"' \r\n").collect();
    for len in 0..200 {
        let mut s = String::with_capacity(len);
        for _ in 0..len {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            s.push(alphabet[(state % alphabet.len() as u64) as usize] as char);
        }
        check(&s);
    }
}

#[test]
fn matches_reference_on_multibyte_utf8() {
    check("日本語のテキスト");
    check("emoji 🎉 and <tags> mixed");
    check("café & naïve — \"quoted\"");
}

#[test]
fn matches_reference_for_runs_of_every_short_length() {
    // The partial block is read with a different strategy at 1, 4, 8 and 16
    // bytes. A run is the gap between two escapes, so bracketing a plain run
    // of every length puts each of those boundaries at the start, the middle
    // and the end of a pass.
    for len in 0..=40usize {
        let run = "x".repeat(len);
        check(&run);
        check(&format!("&{run}"));
        check(&format!("{run}&"));
        check(&format!("&{run}&"));
        check(&format!("<{run}>{run}\""));
    }
}

#[test]
fn blocks_keep_multibyte_sequences_intact() {
    // The blocks are byte-oriented, so anything that split a multi-byte
    // sequence would surface as invalid UTF-8 rather than a wrong escape.
    // Sweep lengths that straddle every branch boundary.
    for filler in ["é", "→", "🙂", "日本語"] {
        for count in 0..=12usize {
            let run = filler.repeat(count);
            check(&run);
            check(&format!("&{run}<"));
        }
    }
}

/// Checks the classifiers of `N` against its needles, given as bytes: every
/// byte value in every lane, once among clean bytes, once among needles and
/// once in a run of consecutive values, so that each value also meets every
/// lane between its neighbors.
pub(super) fn assert_classifiers_match<N: NeedleSet>(is_needle: fn(u8) -> bool) {
    let clean = b'x';
    let needle = b'"';
    assert!(!is_needle(0) && !is_needle(clean) && is_needle(needle));
    for value in 0..=255u8 {
        let run = std::array::from_fn(|lane| value.wrapping_add(u8::try_from(lane).unwrap()));
        assert_block_matches::<N>(run, is_needle);
        for background in [clean, needle] {
            for lane in 0..16 {
                let mut block = [background; 16];
                block[lane] = value;
                assert_block_matches::<N>(block, is_needle);
            }
        }
    }
}

fn assert_block_matches<N: NeedleSet>(block: [u8; 16], is_needle: fn(u8) -> bool) {
    for half in [&block[..8], &block[8..]] {
        let mask = N::word_mask(u64::from_le_bytes(half.try_into().unwrap()));
        // Lanes above the first needle may be wrong, which the loop never
        // looks at.
        assert_eq!(
            (mask != 0).then(|| mask.trailing_zeros()),
            half.iter()
                .position(|&byte| is_needle(byte))
                .map(|lane| u32::try_from(lane).unwrap() * 8 + 7),
            "word mask of {half:02x?}"
        );
    }
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "x86_64", target_feature = "sse2")
    ))]
    vector::assert_block_matches::<N>(block, is_needle);
}

#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "x86_64", target_feature = "sse2")
))]
#[allow(unsafe_code)]
mod vector {
    use super::super::nibble::{Classifier, LANE_BITS, NeedleSet, load, load_last, store};

    pub(super) fn assert_block_matches<N: NeedleSet>(block: [u8; 16], is_needle: fn(u8) -> bool) {
        let classifier = Classifier::<N>::new();
        let expected = (0..16)
            .filter(|&lane| is_needle(block[lane]))
            .fold(0u64, |mask, lane| {
                mask | ((1 << LANE_BITS) - 1) << (u32::try_from(lane).unwrap() * LANE_BITS)
            });
        // SAFETY: unaligned loads of sixteen-byte arrays.
        let (vector, clean) = unsafe { (load(block.as_ptr()), load([b'x'; 16].as_ptr())) };
        assert_eq!(classifier.lanes(vector), expected, "lanes of {block:02x?}");
        for at in 0..4 {
            let mut blocks = [clean; 4];
            blocks[at] = vector;
            assert_eq!(
                classifier.all_clean(blocks),
                expected == 0,
                "{block:02x?} at {at}"
            );
        }
    }

    #[test]
    fn last_block_is_shifted_down_over_zeros() {
        let block: [u8; 16] = std::array::from_fn(|lane| u8::try_from(lane).unwrap() + 1);
        for rest in 1..=16 {
            let mut shifted = [0xAA; 16];
            // SAFETY: both arrays are sixteen bytes long, and `rest` is in
            // `1..=16`.
            unsafe { store(shifted.as_mut_ptr(), load_last(block.as_ptr(), rest)) };
            assert_eq!(shifted[..rest], block[16 - rest..], "{rest}");
            assert!(shifted[rest..].iter().all(|&byte| byte == 0), "{rest}");
        }
    }
}

#[test]
fn text_and_attribute_classifiers_match_their_needles_in_every_lane() {
    assert_classifiers_match::<Text>(|byte| text_replacement(byte.into()).is_some());
    assert_classifiers_match::<Attribute>(|byte| attribute_replacement(byte.into()).is_some());
    assert_classifiers_match::<TextUntilScheme>(|byte| {
        byte == b':' || text_replacement(byte.into()).is_some()
    });
}

#[test]
fn colons_end_the_pass_only_in_front_of_two_slashes() {
    // Near misses and real schemes at every offset of every length, so the
    // three bytes straddle each block and word edge and the end of the
    // string. The long tail adds the loop with the wide step.
    for piece in [
        ":", "::", ":/", ":/:", "://", ":///", ":://", ":/://", "&://", "://://", "é://",
    ] {
        for before in 0..=70 {
            for after in (0..=20).chain([300]) {
                check(&format!(
                    "{}{piece}{}",
                    "x".repeat(before),
                    "y".repeat(after)
                ));
            }
        }
    }
}

#[test]
fn long_clean_runs_between_needles_match_reference() {
    // Strings of 256 bytes or more copy clean runs 64 bytes at a time once
    // four blocks in a row were clean. Two needles at every distance that
    // matters for that, in front of tails of several lengths.
    for run in (40..=200).chain([255, 256, 257, 320, 321, 511, 512, 513]) {
        for tail in [0, 1, 15, 16, 17, 250, 300] {
            let run = "é".repeat(run / 2) + &"r".repeat(run % 2);
            check(&format!("<{run}&{}", "t".repeat(tail)));
            check(&format!("{run}\"\n{run}{}", "t".repeat(tail)));
        }
    }
}

#[test]
fn output_grows_for_dense_needles_of_every_length() {
    for len in 0..=300 {
        check(&"\"".repeat(len));
        check(&"\"x".repeat(len / 2));
        check(&"& [é\n".repeat(len / 6));
    }
}

#[test]
fn every_needle_matches_reference_across_vector_steps_and_tails() {
    // Each byte either escaper replaces, and UTF-8 sequences of two, three
    // and four bytes, which URL escaping percent encodes, placed at the
    // 16-byte step edges and anywhere in the final vector of every length
    // up to 200: the vector loop, its partial block and the word loop below
    // 16 bytes each meet every needle, both at the start of a pass and behind
    // a replacement.
    for needle in [
        "&", "<", ">", "\"", "'", " ", "[", "\\", "]", "`", "é", "中", "🙂",
    ] {
        for len in needle.len()..=200 {
            let room = len - needle.len();
            for at in (0..=room).filter(|&at| at % 16 == 0 || at % 16 == 15 || at + 17 >= len) {
                let mut source = "x".repeat(at);
                source.push_str(needle);
                source.push_str(&"y".repeat(room - at));
                check(&source);
            }
        }
    }
}
