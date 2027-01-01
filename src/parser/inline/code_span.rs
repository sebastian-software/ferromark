//! Inline code spans (CommonMark "Code spans").
//!
//! The opener is a run of backticks; the closer is the next run of exactly
//! the same length. Everything in between is literal, so this is one of the
//! few inline constructs that can be skipped over in bulk rather than
//! walked byte by byte.

use crate::allocator::Vec;
use crate::ast::{Node, Span};
use memchr::{memchr, memchr2, memchr3};
use smallvec::SmallVec;

use super::super::Parser;
use super::super::line_scan::{is_line_ending_byte, line_terminator_end};

/// Where the last backtick run of each length is in one inline slice.
///
/// An opener without a closer shows only at the end of the slice, so every one
/// of them would cost a search that far. A search that fails records the runs
/// it has read, and a later one reads only what none has read before. That
/// answers every opener exactly: the closer is a whole run, wherever the
/// search for it starts.
///
/// Everything that steps over code spans in a slice has to share one record.
/// Links and formulas start a walk each, so a record per walk would cost one
/// more pass over the slice for each of them.
#[derive(Default)]
pub(in crate::parser) struct BacktickRuns {
    /// Every run behind this position is recorded.
    known_from: Option<usize>,
    last_end: LastEnds,
}

/// The end of the last run of each length, or 0 for a length without a run.
///
/// Only the short lengths have a place in a table, because one long run would
/// need a large one in every slice around it. Looking up a long run takes less
/// time than reading it did.
#[derive(Default)]
struct LastEnds {
    /// By length, below [`Self::LONG`].
    short: SmallVec<[usize; 8]>,
    /// Length and end of the others, sorted by length.
    long: SmallVec<[(usize, usize); 2]>,
}

impl LastEnds {
    const LONG: usize = 64;

    #[inline]
    fn get(&self, len: usize) -> usize {
        if len < Self::LONG {
            return self.short.get(len).copied().unwrap_or(0);
        }
        self.long
            .binary_search_by_key(&len, |run| run.0)
            .map_or(0, |found| self.long[found].1)
    }

    /// Notes a run of `len` that ends at `end`, unless one ends behind it.
    fn note(&mut self, len: usize, end: usize) {
        let last = if len < Self::LONG {
            if self.short.len() <= len {
                self.short.resize(len + 1, 0);
            }
            &mut self.short[len]
        } else {
            let place = match self.long.binary_search_by_key(&len, |run| run.0) {
                Ok(found) => found,
                Err(place) => {
                    self.long.insert(place, (len, end));
                    place
                }
            };
            &mut self.long[place].1
        };
        *last = end.max(*last);
    }
}

impl BacktickRuns {
    /// Where the search for the closer of `len` backticks can stop. `from` is
    /// the end of the opener, and also the answer if nothing closes it.
    #[inline]
    fn search_end(&self, bytes: &[u8], len: usize, from: usize) -> usize {
        match self.known_from {
            Some(known_from) if self.last_end.get(len) <= from => known_from.max(from),
            _ => bytes.len(),
        }
    }

    /// Records the runs behind `from`, the end of an opener without a closer.
    #[cold]
    fn record(&mut self, bytes: &[u8], from: usize) {
        let known_from = self.known_from.unwrap_or(bytes.len());
        let mut at = from;
        while at < known_from
            && let Some(offset) = memchr(b'`', &bytes[at..known_from])
        {
            at += offset;
            let len = Parser::marker_run_len(bytes, at, b'`');
            at += len;
            self.last_end.note(len, at);
        }
        self.known_from = Some(from.min(known_from));
    }

    /// The end of the code span that opens at `at`, or of the run there if
    /// nothing closes it.
    pub(in crate::parser) fn skip(&mut self, bytes: &[u8], at: usize) -> usize {
        let len = Parser::marker_run_len(bytes, at, b'`');
        let run_end = at + len;
        let stop = self.search_end(bytes, len, run_end);
        Parser::closed_code_span_end(&bytes[..stop], at).unwrap_or_else(|| {
            self.record(bytes, run_end);
            run_end
        })
    }
}

impl<'a> Parser<'a> {
    pub(super) fn parse_inline_code(
        &self,
        content: &'a str,
        offset: usize,
        children: &mut Vec<'a, Node<'a>>,
        pos: &mut usize,
        backticks: &mut BacktickRuns,
    ) {
        let bytes = content.as_bytes();
        let open_len = Self::marker_run_len(bytes, *pos, b'`');
        let code_start = *pos + open_len;

        let search_end = backticks.search_end(bytes, open_len, code_start);

        // The closer is the next backtick run of exactly the opener's
        // length (CommonMark "Code spans"). memchr jumps between runs, and
        // searching for the line ending in the same pass answers the question
        // `normalize_code_span` would otherwise re-scan the whole span for.
        let mut cursor = code_start;
        let mut has_newline = false;
        while cursor < search_end {
            let Some(off) = memchr3(b'`', b'\n', b'\r', &bytes[cursor..search_end]) else {
                break;
            };
            cursor += off;
            if is_line_ending_byte(bytes[cursor]) {
                has_newline = true;
                cursor = line_terminator_end(bytes, cursor);
                continue;
            }
            let run = Self::marker_run_len(bytes, cursor, b'`');
            if run == open_len {
                let span = Span::new((offset + *pos) as u32, (offset + cursor + run) as u32);
                children.push(Node::InlineCode(crate::ast::InlineCode {
                    value: self.normalize_code_span(&content[code_start..cursor], has_newline),
                    span,
                }));
                *pos = cursor + run;
                return;
            }
            cursor += run;
        }

        // No closer: the opening run is literal text.
        backticks.record(bytes, code_start);
        Self::push_text(
            children,
            &content[*pos..code_start],
            offset + *pos,
            offset + code_start,
        );
        *pos = code_start;
    }

    /// Applies the code span content rules: line endings become spaces,
    /// and one leading plus one trailing space is dropped when the content
    /// starts and ends with a space without being all spaces.
    ///
    /// `has_newline` comes from the closer scan, which already walked these
    /// bytes; re-deriving it here cost 1-3% of a parse because almost every
    /// code span is single-line and paid a whole extra scan to prove it.
    fn normalize_code_span(&self, raw: &'a str, has_newline: bool) -> &'a str {
        let value: &'a str = if has_newline {
            let mut converted =
                crate::allocator::String::with_capacity_in(raw.len(), self.allocator.bump());
            let bytes = raw.as_bytes();
            let mut start = 0usize;
            let mut cursor = 0usize;
            while let Some(rel) = memchr2(b'\r', b'\n', &bytes[cursor..]) {
                let at = cursor + rel;
                converted.push_str(&raw[start..at]);
                converted.push(' ');
                cursor = line_terminator_end(bytes, at);
                start = cursor;
            }
            converted.push_str(&raw[start..]);
            converted.into_bump_str()
        } else {
            raw
        };

        let stripped = value.starts_with(' ')
            && value.ends_with(' ')
            && value.len() >= 2
            && value.bytes().any(|byte| byte != b' ');
        if stripped {
            &value[1..value.len() - 1]
        } else {
            value
        }
    }
}

#[cfg(test)]
mod tests {
    use smallvec::SmallVec;

    use super::BacktickRuns;
    use crate::allocator::{Allocator, String};
    use crate::ast::Node;
    use crate::parser::Parser;

    fn push_run(source: &mut String<'_>, len: usize) {
        for _ in 0..len {
            source.push('`');
        }
    }

    #[test]
    fn walks_that_share_a_record_find_what_a_fresh_search_finds() {
        let arena = Allocator::new();
        let mut state = 0x7a3c_5e1d_9b2f_4681u64;
        let mut random = |below: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) as usize % below
        };
        let (mut paired, mut unpaired) = (0, 0);
        for round in 0..4_000usize {
            // Short runs, long ones, and the lengths around `LastEnds::LONG`.
            let (shortest, count) = [(1, 5), (1, 160), (1, 5), (62, 5)][round % 4];
            let mut source = arena.new_string();
            for _ in 0..round % 24 {
                push_run(&mut source, random(count) + shortest);
                source.push(' ');
            }
            let bytes = source.as_bytes();
            let mut runs = BacktickRuns::default();
            // The parser looks ahead from a position and then walks on from
            // there, so a later walk can start earlier, or inside a run.
            for _ in 0..4 {
                let mut at = random(bytes.len() + 1);
                while at < bytes.len() {
                    if bytes[at] != b'`' {
                        at += 1;
                        continue;
                    }
                    let run_end = at + Parser::marker_run_len(bytes, at, b'`');
                    let closed = Parser::closed_code_span_end(bytes, at);
                    paired += usize::from(closed.is_some());
                    unpaired += usize::from(closed.is_none());
                    at = runs.skip(bytes, at);
                    assert_eq!(at, closed.unwrap_or(run_end));
                }
            }
        }
        assert!(paired > 10_000 && unpaired > 10_000, "{paired} {unpaired}");
    }

    #[test]
    fn a_record_holds_only_what_the_failed_searches_have_read() {
        let arena = Allocator::new();
        let mut source = arena.new_string_from("` ` ``` ` `` ");
        push_run(&mut source, 100_000);
        let bytes = source.as_bytes();
        let mut runs = BacktickRuns::default();
        assert_eq!(runs.skip(bytes, 10), 12);
        assert_eq!(runs.known_from, Some(12));
        assert!(runs.last_end.short.is_empty());
        assert_eq!(runs.last_end.long.as_slice(), [(100_000, bytes.len())]);
        // The run in front of it reads up to there.
        assert_eq!(runs.skip(bytes, 4), 7);
        assert_eq!(runs.known_from, Some(7));
        assert_eq!(runs.last_end.short.as_slice(), [0, 9, 12]);
        // A closer is found without a change to the record.
        assert_eq!(runs.skip(bytes, 2), 9);
        assert_eq!(runs.known_from, Some(7));
    }

    #[test]
    fn paired_runs_behind_an_unpaired_one_stay_code_spans() {
        let arena = Allocator::new();
        let mut source = arena.new_string_from("``` ``x`` ");
        push_run(&mut source, 70);
        source.push('y');
        push_run(&mut source, 70);
        let source = source.into_bump_str();
        let allocator = Allocator::for_source_len(source.len());
        let document = Parser::new(&allocator, source)
            .parse()
            .expect("parse should succeed");
        let Node::Paragraph(paragraph) = &document.children[0] else {
            panic!("expected paragraph");
        };
        let codes: SmallVec<[&str; 4]> = paragraph
            .children
            .iter()
            .filter_map(|node| match node {
                Node::InlineCode(code) => Some(code.value),
                _ => None,
            })
            .collect();
        assert_eq!(codes.as_slice(), ["x", "y"]);
    }

    #[test]
    fn a_run_shortened_by_a_backslash_finds_its_partner() {
        let source = "``` \\``foo`";
        let allocator = Allocator::for_source_len(source.len());
        let doc = Parser::new(&allocator, source)
            .parse()
            .expect("parse should succeed");
        let Node::Paragraph(p) = &doc.children[0] else {
            panic!("expected paragraph");
        };
        assert!(
            p.children
                .iter()
                .any(|node| matches!(node, Node::InlineCode(code) if code.value == "foo")),
            "backslash-split backtick opener should still close on trailing single backtick: {:?}",
            p.children
        );
    }
}
