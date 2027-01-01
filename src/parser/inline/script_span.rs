use crate::allocator::Vec;
use crate::ast::{Node, Span};
use memchr::{memchr3, memrchr3};
use rustc_hash::FxHashMap;
use smallvec::SmallVec;

use super::Parser;
use crate::parser::error::ParseResult;

/// The closers of one marker in one inline slice.
///
/// A search for a closer steps over code spans. Many openers can search the
/// same text, and a backtick run may have to look far for its partner. So the
/// first search that meets a backtick or an escaped marker settles every stop
/// behind it in one pass, and the others look up their answer.
#[derive(Default)]
pub(super) struct ScriptClosers {
    /// Settled stops, the last one of the slice first.
    stops: Option<SmallVec<[Stop; 8]>>,
}

/// A place that a search looks at: a marker, a backtick run, or a line feed.
struct Stop {
    at: usize,
    /// What a search finds from here on.
    closer: Option<usize>,
}

impl ScriptClosers {
    /// The first `marker` at or after `from` that is neither escaped nor in a
    /// code span, unless the line ends first.
    fn find(&mut self, bytes: &[u8], from: usize, marker: u8) -> Option<usize> {
        let stop = from + memchr3(marker, b'`', b'\n', &bytes[from..])?;
        if bytes[stop] == b'\n' {
            return None;
        }
        if bytes[stop] == marker && !is_escaped_marker(bytes, stop) {
            return Some(stop);
        }
        // Later searches start behind this stop, so the pass can end here.
        let stops = self
            .stops
            .get_or_insert_with(|| Self::settle(bytes, stop, marker));
        let found = stops.binary_search_by(|settled| stop.cmp(&settled.at));
        debug_assert!(found.is_ok(), "no stop at {stop}");
        stops[found.ok()?].closer
    }

    /// Settles all stops from `first` on, which is one itself.
    #[cold]
    fn settle(bytes: &[u8], first: usize, marker: u8) -> SmallVec<[Stop; 8]> {
        let mut stops = SmallVec::new();
        // The next run of each length, and what a search finds behind it.
        let mut runs: FxHashMap<usize, (usize, Option<usize>)> = FxHashMap::default();
        let mut line_end = bytes.len();
        // What a search finds from the stop settled last.
        let mut closer = None;
        let mut end = bytes.len();
        while let Some(at) = memrchr3(marker, b'`', b'\n', &bytes[first..end]) {
            let mut at = first + at;
            match bytes[at] {
                b'\n' => {
                    line_end = at;
                    closer = None;
                }
                b'`' => {
                    let run_end = at + 1;
                    while at > first && bytes[at - 1] == b'`' {
                        at -= 1;
                    }
                    if let Some((partner, behind)) = runs.insert(run_end - at, (at, closer)) {
                        // A script span cannot cross a line feed, not even
                        // inside a code span.
                        closer = behind.filter(|_| partner < line_end);
                    }
                }
                _ if !is_escaped_marker(bytes, at) => closer = Some(at),
                _ => {}
            }
            stops.push(Stop { at, closer });
            end = at;
        }
        stops
    }
}

impl<'a> Parser<'a> {
    pub(super) fn parse_superscript_span(
        &self,
        content: &'a str,
        offset: usize,
        children: &mut Vec<'a, Node<'a>>,
        pos: &mut usize,
        closers: &mut ScriptClosers,
    ) -> ParseResult<()> {
        self.parse_script_span(
            content,
            offset,
            children,
            pos,
            closers,
            ScriptKind::Superscript,
        )
    }

    pub(super) fn parse_subscript_span(
        &self,
        content: &'a str,
        offset: usize,
        children: &mut Vec<'a, Node<'a>>,
        pos: &mut usize,
        closers: &mut ScriptClosers,
    ) -> ParseResult<()> {
        self.parse_script_span(
            content,
            offset,
            children,
            pos,
            closers,
            ScriptKind::Subscript,
        )
    }

    fn parse_script_span(
        &self,
        content: &'a str,
        offset: usize,
        children: &mut Vec<'a, Node<'a>>,
        pos: &mut usize,
        closers: &mut ScriptClosers,
        kind: ScriptKind,
    ) -> ParseResult<()> {
        let inner_start = *pos + 1;
        let closer = closers
            .find(content.as_bytes(), inner_start, kind.marker())
            .filter(|&end| is_script_text(&content[inner_start..end]));
        let Some(inner_end) = closer else {
            Self::push_text(
                children,
                &content[*pos..inner_start],
                offset + *pos,
                offset + inner_start,
            );
            *pos = inner_start;
            return Ok(());
        };

        let inner = &content[inner_start..inner_end];
        let inner_children = self.parse_inline(inner, offset + inner_start)?;
        let span = Span::new((offset + *pos) as u32, (offset + inner_end + 1) as u32);
        let node = match kind {
            ScriptKind::Superscript => {
                Node::Superscript(self.allocator.boxed(crate::ast::Superscript {
                    children: inner_children,
                    span,
                }))
            }
            ScriptKind::Subscript => Node::Subscript(self.allocator.boxed(crate::ast::Subscript {
                children: inner_children,
                span,
            })),
        };
        children.push(node);
        *pos = inner_end + 1;
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum ScriptKind {
    Superscript,
    Subscript,
}

impl ScriptKind {
    const fn marker(self) -> u8 {
        match self {
            Self::Superscript => b'^',
            Self::Subscript => b'~',
        }
    }
}

/// Whether `inner` can stand between two markers: not empty, and without
/// whitespace at either end.
fn is_script_text(inner: &str) -> bool {
    let mut chars = inner.chars();
    let first = chars.next();
    let last = chars.next_back().or(first);
    first.is_some_and(|ch| !ch.is_whitespace()) && last.is_some_and(|ch| !ch.is_whitespace())
}

pub(super) fn same_marker_neighbor(bytes: &[u8], pos: usize, marker: u8) -> bool {
    pos.checked_sub(1).is_some_and(|prev| bytes[prev] == marker)
        || bytes.get(pos + 1).is_some_and(|next| *next == marker)
}

fn is_escaped_marker(bytes: &[u8], pos: usize) -> bool {
    let mut backslashes = 0;
    let mut i = pos;
    while let Some(prev) = i.checked_sub(1) {
        if bytes[prev] != b'\\' {
            break;
        }
        backslashes += 1;
        i = prev;
    }
    backslashes % 2 == 1
}

#[cfg(test)]
mod tests {
    use super::{ScriptClosers, is_escaped_marker};
    use crate::allocator::Allocator;
    use crate::parser::Parser;

    /// The search as it reads: one stop after the other, each code span
    /// looked up on its own.
    fn reference(bytes: &[u8], from: usize, marker: u8) -> Option<usize> {
        let mut at = from;
        while at < bytes.len() {
            if bytes[at] == b'`' {
                at = Parser::closed_code_span_end(bytes, at)
                    .unwrap_or_else(|| at + Parser::marker_run_len(bytes, at, b'`'));
            } else if bytes[at] == marker && !is_escaped_marker(bytes, at) {
                return (!bytes[from..at].contains(&b'\n')).then_some(at);
            } else {
                at += 1;
            }
        }
        None
    }

    #[test]
    fn closers_match_a_search_from_every_marker() {
        let pieces = [
            "^", "^", "~", "`", "`", "``", "```", "\\", "\n", "\r", " ", "a", "é",
        ];
        let mut state = 0x7a3c_5e1d_9b2f_4681u64;
        let mut found = 0;
        for round in 0..40_000usize {
            let arena = Allocator::new();
            let mut source = arena.new_string();
            for _ in 0..round % 32 {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                source.push_str(pieces[(state >> 33) as usize % pieces.len()]);
            }
            let bytes = source.as_bytes();
            for marker in [b'^', b'~'] {
                let mut closers = ScriptClosers::default();
                for from in memchr::memchr_iter(marker, bytes).map(|at| at + 1) {
                    let expected = reference(bytes, from, marker);
                    found += usize::from(expected.is_some());
                    assert_eq!(
                        closers.find(bytes, from, marker),
                        expected,
                        "from {from} in {}",
                        bytes.escape_ascii()
                    );
                }
            }
        }
        assert!(found > 10_000, "{found}");
    }
}
