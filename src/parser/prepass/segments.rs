//! Bounding the structural definition pass to the parts of a document that
//! can hold a definition.
//!
//! The real block grammar stays the only authority on what a definition is
//! (see [`super`]), but it does not have to run over the whole document. This
//! planner turns the shape filter's candidate openers into byte ranges that
//! begin and end at *safe root boundaries*: line starts where the real parser
//! provably sits at the document root with every container and leaf block
//! closed. Parsing `&source[start..end]` with a fresh `Definitions`-phase
//! parser then yields exactly the definitions the full parse yields there.
//!
//! # Why a column-0 line start can be trusted
//!
//! The planner never models containers. It only ever calls a line a boundary
//! when the line begins at column 0 and the real parser demonstrably starts a
//! root block there: the first line, a line after a blank one, or a line after
//! an opaque region the planner itself tracked. Nothing carries block state
//! across that shape:
//!
//! * A list item's continuation indent is at least two columns, and after a
//!   blank line a list continues only through a line indented that far or
//!   through a sibling marker. A column-0 marker after a blank line opens a
//!   fresh list in a segment parse, and every item's content is a function of
//!   its own marker line, so no definition moves.
//! * A blank line ends a block quote outright, and lazy continuation — the one
//!   way a column-0 line joins a container — is blocked right after a blank
//!   line and while a fence is open inside the container.
//! * Indented code, footnote-definition bodies, definition-list bodies and
//!   tables all stop at a non-blank line indented fewer than four columns.
//! * Paragraphs, headings, thematic breaks and setext underlines end at the
//!   blank line.
//!
//! The one exception is a definition list: a column-0 `:` line after a blank
//! line continues the list above it, so such a line is never a boundary while
//! the option is on.
//!
//! # Opaque regions
//!
//! What is left are the constructs that really do span blank lines: fenced
//! code and HTML blocks of types 1-5. Those are recognized from column 0 with
//! the parser's own recognizers and closed with the parser's own closing rules
//! ([`fenced_close_bounds`], [`html_block_end`]), so a candidate inside one is
//! dropped and no boundary is claimed inside one.
//!
//! # Lines the planner cannot place
//!
//! Two shapes are genuinely ambiguous. An opener indented one to three columns
//! is either a root block or a list item's body — indented code needs four
//! columns, and every such opener starts a block, so it can never be a lazy
//! continuation. A column-0 type-7 HTML line after a non-blank line is either
//! a block or paragraph text, because type 7 alone never interrupts a
//! paragraph; that one *can* be a container's lazy continuation.
//!
//! Neither is tracked. Instead the planner locates the end the "root region"
//! reading would give, with the search truncated at the next column-0 content
//! line, and then skips the whole region — keeping its candidates, because the
//! two readings may disagree about where it ends. That is sound exactly when
//! nothing inside the region can begin a root block under either reading, and
//! the planner accepts two proofs of that:
//!
//! * The region covers only the opener's own line, so it has no interior.
//! * The region closes before the next column-0 content line, every non-blank
//!   interior line is indented at least as far as the opener, and the opener
//!   interrupts paragraphs. Then the root reading makes the interior opaque,
//!   while the container reading keeps the enclosing list item open through
//!   all of it — an item's continuation indent is at most the opener's, since
//!   the opener is part of its content.
//!
//! Anything else falls back to the full pass. Skipping rather than walking the
//! interior is also what keeps the planner linear: every closer search either
//! ends the walk or covers a range the walk then jumps over.
//!
//! # What the walk reads
//!
//! Only two kinds of line can change a plan: one that holds a candidate, and
//! one that opens a region. So while no segment is open the walk jumps between
//! them, taking the nearest of the next fence-run line for either fence byte,
//! the next `<` or (with math on) `$` at an indent of at most three columns,
//! and the line of the next candidate opener. Each searcher remembers one
//! answer, so together they read the document once. Beyond the last candidate
//! only a line comment can matter, and the walk stops when there is none.
//!
//! Boundaries are not tracked forwards for that reason: a candidate's segment
//! start is found by walking back from its line to the nearest one, which costs
//! the bytes that segment is about to parse anyway. Once a segment is open the
//! walk does read every line, because the boundary that closes it can be any of
//! them. Whether the real parser starts a root block on a line is decided from
//! the line itself — it is the first line, the line after a blank one, or the
//! line after a tracked region's end.

use smallvec::SmallVec;

use crate::ParserOptions;

use memchr::{memchr, memrchr2};

use super::super::Parser;
use super::super::fenced_code::fenced_close_bounds;
use super::super::html::{HtmlBlockStart, html_block_bounds, html_block_end};
use super::super::line_opening::{next_definition_marker, next_line_comment};
use super::super::line_scan::{
    is_line_ending_byte, line_end, line_terminator_end, next_line_start,
};
use super::super::reference::fence_open;
use super::next_fence_run_line;

/// The `[` openers the shape filter judged possible, ascending.
pub(in crate::parser) type CandidateOpeners = SmallVec<[CandidateRun; 16]>;

/// One candidate opener, or several on lines that follow each other.
///
/// Between the lines of `first` and `last` lie only lines that open with a `[`
/// in column 0, and empty ones. None of them opens a region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::parser) struct CandidateRun {
    /// Byte offset of the first `[`.
    pub first: usize,
    /// Byte offset of the last `[`, which is the first one for a single opener.
    pub last: usize,
}

impl CandidateRun {
    pub(in crate::parser) const fn single(open: usize) -> Self {
        Self {
            first: open,
            last: open,
        }
    }
}

/// `(start, end)` byte ranges of the body, in document order, merged so that
/// no two of them lie closer together than one segment costs.
pub(in crate::parser) type Segments = SmallVec<[(usize, usize); 4]>;

/// What the structural definition pass should parse.
pub(in crate::parser) enum DefinitionPlan {
    /// The whole body, exactly as the unsegmented pass did.
    Fallback,
    /// Only these ranges. An empty list means no structural pass at all.
    Segments(Segments),
}

/// A UTF-8 byte-order mark.
///
/// Parser construction strips one from the start of its source, so a segment
/// may never begin on one: the sub-parse would drop three bytes that the full
/// parse keeps as ordinary content.
const BOM: &[u8] = b"\xEF\xBB\xBF";

/// What one segment costs, expressed in bytes of ordinary block parsing.
///
/// A segment is not free: it builds a parser over the temporary arena, runs
/// the block grammar over its own bytes, and hands its tree to the collector.
/// Against the block-parse throughput of the measured corpora that fixed part
/// is worth on the order of this many bytes. So `k` segments cost at least
/// `k * SEGMENT_COST_BYTES` beyond the bytes they hold, which bounds both uses
/// below:
///
/// * a document whose candidates span `S` bytes with `k` openers cannot profit
///   from planning when `S / k` is under this, because the plan can never skip
///   more than `S` and must pay `k` fixed costs;
/// * two segments separated by a gap narrower than this are cheaper parsed
///   together than apart.
///
/// Both are performance heuristics. Every plan the planner does produce stays
/// exact, and so does every fallback.
pub(in crate::parser) const SEGMENT_COST_BYTES: usize = 256;

/// Openers to see before the density average above is trusted.
///
/// One tight pair proves nothing — a document can open with two adjacent
/// definitions and then hold a megabyte of prose.
pub(in crate::parser) const DENSITY_SAMPLE: usize = 8;

/// A body shorter than this has nothing worth skipping: it is a handful of
/// lines, so the plan is either the whole body or nothing at all, and the
/// planner's own setup already costs more than the difference.
pub(in crate::parser) const MIN_PLANNED_BYTES: usize = 64;

/// Receives the candidate openers that survive the opaque-region filter.
///
/// Production planning does not need them; the differential tests assert that
/// every survivor really is covered by a segment.
trait CandidateSink {
    fn keep(&mut self, run: CandidateRun);
}

struct IgnoreCandidates;

impl CandidateSink for IgnoreCandidates {
    #[inline]
    fn keep(&mut self, _run: CandidateRun) {}
}

#[cfg(test)]
impl CandidateSink for CandidateOpeners {
    fn keep(&mut self, run: CandidateRun) {
        self.push(run);
    }
}

/// Plans the structural pass for `source` (a parser's normalized body).
pub(in crate::parser) fn plan_definition_pass(
    source: &str,
    options: &ParserOptions,
    openers: &[CandidateRun],
) -> DefinitionPlan {
    plan_with_sink(source, options, openers, &mut IgnoreCandidates)
}

/// What an opener would make opaque, before its end has been located.
#[derive(Clone, Copy)]
enum RegionKind {
    Fence(u8, usize),
    Html(HtmlBlockStart),
}

/// Verdict for a line that might open an opaque region.
enum RegionVerdict {
    /// The line opens nothing the planner has to track.
    None,
    /// The line opens a tracked region ending at this offset.
    Region(usize),
    /// The line may open this region, and may be ordinary container or
    /// paragraph content. Safe to ignore while no column-0 content line lies
    /// inside the range the region would cover. The flag marks an opener that
    /// keeps an enclosing list item open rather than lazily continuing it.
    Ambiguous(RegionKind, bool),
    /// The line's meaning cannot be bounded at all.
    Unknown,
}

/// The first column-0 content line at or after a queried offset.
///
/// The planner walks forwards, so one remembered answer serves every query
/// inside the range it already covered and the scans partition the document.
struct RootLines {
    scanned_from: usize,
    found: usize,
}

impl RootLines {
    const fn new() -> Self {
        Self {
            scanned_from: 0,
            found: 0,
        }
    }

    fn next(&mut self, bytes: &[u8], from: usize) -> usize {
        if self.scanned_from <= from && from <= self.found {
            return self.found;
        }
        let mut at = from;
        while at < bytes.len() {
            // A line at column 0 that is neither blank nor indented.
            if !matches!(bytes[at], b' ' | b'\t' | b'\n' | b'\r') {
                break;
            }
            at = next_line_start(bytes, at);
        }
        self.scanned_from = from;
        self.found = at;
        at
    }
}

/// One remembered "next hit at or after `from`" answer.
///
/// The planner jumps between the few lines that can matter, and asking for
/// each of them repeats the same search from a position the previous answer
/// already covers. Remembering one answer per searcher makes every searcher
/// cover the document once in total: a stale answer is re-searched from a
/// position past it, so no two searches overlap.
#[derive(Clone, Copy)]
struct NextHit {
    from: usize,
    hit: Option<usize>,
}

impl NextHit {
    /// `from` is past any real offset, so the first query always searches.
    const UNSEARCHED: Self = Self {
        from: usize::MAX,
        hit: None,
    };

    fn at_or_after(
        &mut self,
        pos: usize,
        search: impl FnOnce(usize) -> Option<usize>,
    ) -> Option<usize> {
        if self.from <= pos {
            match self.hit {
                // Nothing lies at or after `self.from`, so nothing lies at or
                // after the later `pos` either.
                None => return None,
                Some(hit) if pos <= hit => return Some(hit),
                Some(_) => {}
            }
        }
        self.from = pos;
        self.hit = search(pos);
        self.hit
    }
}

/// Start of the line holding the next candidate opener, remembered per index.
struct CandidateLine {
    index: usize,
    line: usize,
}

impl CandidateLine {
    const UNSET: Self = Self {
        index: usize::MAX,
        line: 0,
    };

    /// `pos` must be a line start at or before the opener, which bounds the
    /// backwards search to the distance the walk has left to cover.
    fn of(
        &mut self,
        bytes: &[u8],
        openers: &[CandidateRun],
        index: usize,
        pos: usize,
    ) -> Option<usize> {
        // A region can end inside a run, and then starts right behind it.
        let open = openers.get(index)?.first.max(pos);
        if self.index != index || self.line < pos {
            self.index = index;
            self.line = memrchr2(b'\n', b'\r', &bytes[pos..open]).map_or(pos, |off| pos + off + 1);
        }
        Some(self.line)
    }
}

/// Start of the first line at or after `from` whose first non-whitespace byte
/// is `marker`, indented at most three columns.
///
/// A tab in the indentation always reaches column four, so such a line is
/// never an opener the planner has to judge.
fn next_marker_line(bytes: &[u8], from: usize, marker: u8) -> Option<usize> {
    let mut at = from;
    while let Some(offset) = memchr(marker, &bytes[at..]) {
        let found = at + offset;
        let mut start = found;
        loop {
            if start == 0 {
                return Some(0);
            }
            match bytes[start - 1] {
                b' ' if found - start < 3 => start -= 1,
                b'\n' | b'\r' => return Some(start),
                _ => break,
            }
        }
        at = found + 1;
    }
    None
}

/// Start of the line that one of the searches in [`super::super::line_opening`]
/// answered with, or `None` when there was no such line.
fn opened_line(bytes: &[u8], marker: usize) -> Option<usize> {
    // Only the indentation lies between the marker and its line start.
    let indent = bytes.get(..marker)?.iter().rev();
    (marker < bytes.len()).then(|| marker - indent.take_while(|byte| **byte == b' ').count())
}

/// Whether the line before `line_start` holds nothing but spaces and tabs.
///
/// Walking back stops at the first byte that settles it, so a line of prose
/// costs one load and a blank line costs its own width.
fn previous_line_is_blank(bytes: &[u8], line_start: usize) -> bool {
    if line_start == 0 {
        return false;
    }
    let mut at = line_start - 1;
    if bytes[at] == b'\n' && at > 0 && bytes[at - 1] == b'\r' {
        at -= 1;
    }
    while at > 0 && matches!(bytes[at - 1], b' ' | b'\t') {
        at -= 1;
    }
    at == 0 || is_line_ending_byte(bytes[at - 1])
}

/// Start of the line before the one beginning at `line_start`.
fn preceding_line_start(bytes: &[u8], line_start: usize) -> usize {
    debug_assert!(line_start > 0, "the first line has no predecessor");
    let mut end = line_start - 1;
    if bytes[end] == b'\n' && end > 0 && bytes[end - 1] == b'\r' {
        end -= 1;
    }
    memrchr2(b'\n', b'\r', &bytes[..end]).map_or(0, |offset| offset + 1)
}

/// The greatest boundary at or before `line`, never earlier than `floor`.
///
/// `floor` is the end of the most recent tracked region or segment, which is a
/// boundary in its own right, so the walk always terminates on one. Its cost
/// is the distance back to that boundary — the very bytes the segment it
/// opens will parse.
///
/// `may_be_term` is the answer of [`may_be_term`] for `candidate_line`. Lines
/// before it that it would have to be asked for are passed over.
fn segment_start(
    bytes: &[u8],
    candidate_line: usize,
    floor: usize,
    options: &ParserOptions,
    may_be_term: bool,
) -> usize {
    let mut line = candidate_line;
    while line > floor {
        if previous_line_is_blank(bytes, line)
            && boundary_shape(bytes, line, options)
            && !(options.definition_lists
                && bytes[line] == b'['
                && (may_be_term || line != candidate_line))
        {
            return line;
        }
        line = preceding_line_start(bytes, line);
    }
    floor
}

fn plan_with_sink<S: CandidateSink>(
    source: &str,
    options: &ParserOptions,
    openers: &[CandidateRun],
    kept: &mut S,
) -> DefinitionPlan {
    // MDX gives `<`, `{` and identifier lines block meanings the rules below
    // do not model.
    if options.mdx {
        return DefinitionPlan::Fallback;
    }
    let bytes = source.as_bytes();
    if bytes.starts_with(BOM) {
        return DefinitionPlan::Fallback;
    }

    let mut segments = Segments::new();
    // Start of a segment whose candidate has been seen but whose end is not
    // known yet.
    let mut open_segment: Option<usize> = None;
    let mut candidate = 0usize;
    let mut line_start = 0usize;
    // End of the most recent tracked opaque region. The real parser is at the
    // document root there, which makes it a root block start.
    let mut region_end = 0usize;
    // The most recent line that is known to be a boundary: the end of a region
    // or of a segment. No segment after it has to start before it, and walking
    // back beyond it would read the same lines again for every candidate.
    let mut floor = 0usize;
    // Whether a candidate lies between here and the blank line before it. A
    // definition reads on to the next blank line, and its label, destination
    // or title may take in a line that would open a region anywhere else.
    let mut may_be_in_definition = false;
    let mut root_lines = RootLines::new();
    let mut backtick_runs = NextHit::UNSEARCHED;
    let mut tilde_runs = NextHit::UNSEARCHED;
    let mut open_tags = NextHit::UNSEARCHED;
    let mut math_markers = NextHit::UNSEARCHED;
    let mut comment_lines = NextHit::UNSEARCHED;
    let mut body_lines = NextHit::UNSEARCHED;
    let mut candidate_line = CandidateLine::UNSET;

    // A line comment is invisible to the grammar, so the rules above hold only
    // while no such line is. In code and raw HTML the line is plain content.
    // Hence: every line of the shape has to lie in a region tracked below.
    let next_comment = |from: usize, lines: &mut NextHit| {
        options
            .line_comments
            .then(|| {
                lines.at_or_after(from, |from| {
                    opened_line(bytes, next_line_comment(bytes, from))
                })
            })
            .flatten()
    };

    while line_start < bytes.len() {
        if open_segment.is_none() {
            // Nothing between here and the next line that can hold a candidate
            // or open a region can change the plan, so none of it is read. A
            // region past the last candidate cannot either, which is why the
            // candidate's line is the target the searchers are clamped to.
            //
            // A comment line counts as such a target too, wherever it is: one
            // outside code and raw HTML sends the document to the full pass.
            let comment = next_comment(line_start, &mut comment_lines);
            let candidate = candidate_line.of(bytes, openers, candidate, line_start);
            let Some(mut event) = candidate.into_iter().chain(comment).min() else {
                break;
            };
            if let Some(at) =
                backtick_runs.at_or_after(line_start, |from| next_fence_run_line(bytes, from, b'`'))
            {
                event = event.min(at);
            }
            if let Some(at) =
                tilde_runs.at_or_after(line_start, |from| next_fence_run_line(bytes, from, b'~'))
            {
                event = event.min(at);
            }
            if let Some(at) =
                open_tags.at_or_after(line_start, |from| next_marker_line(bytes, from, b'<'))
            {
                event = event.min(at);
            }
            if options.math
                && let Some(at) =
                    math_markers.at_or_after(line_start, |from| next_marker_line(bytes, from, b'$'))
            {
                event = event.min(at);
            }
            line_start = event;
            if line_start >= bytes.len() {
                break;
            }
        }

        if next_comment(line_start, &mut comment_lines) == Some(line_start) {
            return DefinitionPlan::Fallback;
        }

        let end = line_end(bytes, line_start);
        let next = line_terminator_end(bytes, end);

        let mut content = line_start;
        while content < end && matches!(bytes[content], b' ' | b'\t') {
            content += 1;
        }
        if content == end {
            // A blank line closes every leaf block and every block quote, and
            // it cannot hold a candidate.
            may_be_in_definition = false;
            line_start = next;
            continue;
        }

        let indent = content - line_start;
        let trimmed = &source[content..end];
        // The real parser starts a fresh root block on the first line, on a
        // line after a blank one, and on the line after a tracked region.
        let at_root = line_start == 0
            || line_start == region_end
            || previous_line_is_blank(bytes, line_start);

        if indent == 0 {
            // A region's own opening line is still a root block start, so the
            // boundary closes an open segment before the region opens.
            if at_root
                && open_segment.is_some()
                && boundary_shape(bytes, line_start, options)
                && !may_be_term(bytes, line_start, options, &mut body_lines)
                && let Some(start) = open_segment.take()
            {
                push_segment(&mut segments, start, line_start);
                floor = line_start;
            }

            match root_region(bytes, line_start, next, trimmed, options, at_root) {
                RegionVerdict::Unknown => return DefinitionPlan::Fallback,
                RegionVerdict::Region(_) | RegionVerdict::Ambiguous(..) if may_be_in_definition => {
                    return DefinitionPlan::Fallback;
                }
                RegionVerdict::Region(end_of_region) => {
                    // Candidates inside code or raw HTML cannot be definitions.
                    // One that ends on a line of a run hides only the start.
                    while candidate < openers.len() && openers[candidate].last < end_of_region {
                        candidate += 1;
                    }
                    // A region's last line is a closing fence or a terminator
                    // line, so the line at its end starts a fresh root block;
                    // a type-6 region instead ends on the blank line the loop
                    // reads next, which says the same thing.
                    //
                    // A parser takes a byte-order mark off the start of its
                    // source, and a segment may have to start here.
                    if bytes[end_of_region..].starts_with(BOM) {
                        return DefinitionPlan::Fallback;
                    }
                    region_end = end_of_region;
                    floor = end_of_region;
                    line_start = end_of_region;
                    continue;
                }
                RegionVerdict::Ambiguous(kind, _) => {
                    let limit = root_lines.next(bytes, next);
                    let Some(block_end) = bounded_region_end(bytes, limit, line_start, next, kind)
                    else {
                        return DefinitionPlan::Fallback;
                    };
                    if block_end > next {
                        // The block reading would swallow the lines that
                        // follow, the paragraph reading would not.
                        return DefinitionPlan::Fallback;
                    }
                    // The region is the opener's own line, so the two readings
                    // differ only in what that one line is called. Its own
                    // candidates, if any, stay live below.
                }
                RegionVerdict::None => {}
            }
        } else if matches!(trimmed.as_bytes()[0], b'`' | b'~' | b'<' | b'$')
            // Four columns or more is indented code at the root, and a tab
            // always reaches column four.
            && indent <= 3
            && !bytes[line_start..content].contains(&b'\t')
        {
            // A line indented one to three columns may be a root block or the
            // body of a list item that ends at the next column-0 line. Both
            // readings agree about every boundary as long as the walk can skip
            // whatever the block reading would make opaque.
            match shallow_region(trimmed, options) {
                RegionVerdict::Unknown => return DefinitionPlan::Fallback,
                RegionVerdict::Ambiguous(..) if may_be_in_definition => {
                    return DefinitionPlan::Fallback;
                }
                RegionVerdict::Ambiguous(kind, keeps_container_open) => {
                    let limit = root_lines.next(bytes, next);
                    let Some(shallow_end) =
                        bounded_region_end(bytes, limit, line_start, next, kind)
                    else {
                        return DefinitionPlan::Fallback;
                    };
                    if keeps_container_open
                        && interior_is_indented(bytes, next, shallow_end, indent)
                    {
                        // The readings may also disagree about whether a line
                        // inside is code, and so about a comment there.
                        if next_comment(next, &mut comment_lines)
                            .is_some_and(|line| line < shallow_end)
                        {
                            return DefinitionPlan::Fallback;
                        }
                        // Opaque under one reading, container content under the
                        // other: nothing inside can start a root block. Its
                        // candidates still have to be collected, because the
                        // two readings may disagree about where it ends.
                        if candidate < openers.len() && openers[candidate].first < shallow_end {
                            may_be_in_definition = true;
                            open_segment.get_or_insert_with(|| {
                                segment_start(bytes, line_start, floor, options, false)
                            });
                            // Every line in here is indented, so no run.
                            while candidate < openers.len()
                                && openers[candidate].first < shallow_end
                            {
                                kept.keep(openers[candidate]);
                                candidate += 1;
                            }
                        }
                        // The container reading leaves a block open here, so
                        // this end is not a root block start.
                        line_start = shallow_end;
                        continue;
                    }
                    if shallow_end > next {
                        // Walking the interior instead would have to judge its
                        // lines without knowing which reading holds, and the
                        // scan that found this end would then be repeated for
                        // each of them. Hand the document to the full pass.
                        return DefinitionPlan::Fallback;
                    }
                    // The region is the opener's own line; nothing follows it
                    // that the two readings could disagree about.
                }
                RegionVerdict::Region(_) | RegionVerdict::None => {}
            }
        }

        let mut resume = next;
        if candidate < openers.len() && openers[candidate].first < next {
            may_be_in_definition = true;
            open_segment.get_or_insert_with(|| {
                let may_be_term = may_be_term(bytes, line_start, options, &mut body_lines);
                segment_start(bytes, line_start, floor, options, may_be_term)
            });
            while candidate < openers.len() && openers[candidate].first < next {
                let run = openers[candidate];
                kept.keep(run);
                // No line of a run changes anything: one segment holds it all.
                // The boundaries inside would only split it into segments that
                // touch.
                if run.last >= next {
                    resume = next_line_start(bytes, run.last);
                }
                candidate += 1;
            }
        }

        line_start = resume;
    }

    if let Some(start) = open_segment {
        push_segment(&mut segments, start, bytes.len());
    }
    DefinitionPlan::Segments(segments)
}

/// End of an ambiguous opener's region, or `None` when ignoring the opener
/// would not be safe.
///
/// `limit` is the first column-0 content line at or after the opener's next
/// line. The closer is searched in the document truncated there, which bounds
/// the search *and* settles the question: a closer found inside the truncated
/// view is the one the untruncated search would find, while a region that
/// runs out of input could swallow the column-0 line and beyond. When `limit`
/// is the end of the document there is no such line left to swallow, so any
/// end is safe.
fn bounded_region_end(
    bytes: &[u8],
    limit: usize,
    line_start: usize,
    next: usize,
    kind: RegionKind,
) -> Option<usize> {
    let view = &bytes[..limit];
    let (region_end, closed) = match kind {
        RegionKind::Fence(fence_byte, fence_len) => {
            let (body_end, after_fence) = fenced_close_bounds(view, fence_byte, fence_len, next);
            // An unclosed fence reports the body running to the end of the
            // view; a real closing fence reports its own line start.
            (after_fence, body_end < limit)
        }
        RegionKind::Html(block_start) => html_block_bounds(view, line_start, block_start),
    };
    (closed || limit == bytes.len()).then_some(region_end)
}

/// Whether the definition on this line could be the term of a definition list.
///
/// A definition list goes on behind a blank line if the next line is a term,
/// and there the parser does not ask whether that line is a link reference or
/// footnote definition. At the start of a segment it asks that first. So such a
/// line is no boundary, unless no definition body comes after it.
fn may_be_term(
    bytes: &[u8],
    line_start: usize,
    options: &ParserOptions,
    body_lines: &mut NextHit,
) -> bool {
    options.definition_lists
        && bytes.get(line_start) == Some(&b'[')
        && body_lines
            .at_or_after(line_start, |from| {
                opened_line(bytes, next_definition_marker(bytes, from))
            })
            .is_some()
}

/// The half of the boundary predicate that reads only the line itself: a
/// column-0 content line that neither continues a definition list nor begins
/// a byte-order mark.
///
/// The other half — that the real parser reaches this line at the document
/// root — is `at_root` in the forward walk and a blank predecessor in the
/// backwards one.
fn boundary_shape(bytes: &[u8], line_start: usize, options: &ParserOptions) -> bool {
    match bytes.get(line_start) {
        None | Some(b' ' | b'\t' | b'\n' | b'\r') => false,
        // A `:` body line after a blank line continues the definition list
        // above it, so the parser is inside a `DefinitionList` there.
        Some(b':') if options.definition_lists => false,
        // Parser construction would strip a mark a sub-slice began with.
        _ => !bytes[line_start..].starts_with(BOM),
    }
}

/// Classifies a column-0 content line as an opaque-region opener.
fn root_region(
    bytes: &[u8],
    line_start: usize,
    next: usize,
    trimmed: &str,
    options: &ParserOptions,
    at_root: bool,
) -> RegionVerdict {
    match trimmed.as_bytes()[0] {
        b'`' | b'~' => match fence_open(trimmed) {
            // The info string of the opening line cannot hold a definition, so
            // the region covers the opener too.
            Some((fence_byte, fence_len)) => {
                RegionVerdict::Region(fenced_close_bounds(bytes, fence_byte, fence_len, next).1)
            }
            None => RegionVerdict::None,
        },
        b'<' => {
            if let Some(block_start) = Parser::parse_html_block_start(trimmed) {
                // Types 1-6 interrupt an open paragraph, so they start a block
                // wherever they appear at column 0.
                RegionVerdict::Region(html_block_end(bytes, line_start, block_start))
            } else if !Parser::is_html_block_type7_line(trimmed) {
                RegionVerdict::None
            } else if at_root {
                RegionVerdict::Region(html_block_end(bytes, line_start, HtmlBlockStart::Other))
            } else {
                // A type-7 line never interrupts a paragraph, and after a
                // non-blank line the planner cannot tell whether one is open —
                // the line could even be a container's lazy continuation.
                RegionVerdict::Ambiguous(RegionKind::Html(HtmlBlockStart::Other), false)
            }
        }
        // A display-math block spans blank lines like a fence, and a single
        // `$` line can open one too. Math is off by default, so the whole
        // document falls back rather than growing a second closer rule.
        b'$' if options.math => RegionVerdict::Unknown,
        _ => RegionVerdict::None,
    }
}

/// What an opener indented one to three columns could make opaque.
///
/// Never [`RegionVerdict::Region`]: an indented opener is never tracked, only
/// bounded. The flag says whether the opener would keep an enclosing list item
/// open under the container reading — every kind here interrupts a paragraph
/// and so cannot be a lazy continuation, except a type-7 line, which can.
fn shallow_region(trimmed: &str, options: &ParserOptions) -> RegionVerdict {
    let opener = match trimmed.as_bytes()[0] {
        b'`' | b'~' => fence_open(trimmed).map(|(byte, len)| (RegionKind::Fence(byte, len), true)),
        b'<' => match Parser::parse_html_block_start(trimmed) {
            Some(block_start) => Some((RegionKind::Html(block_start), true)),
            None => Parser::is_html_block_type7_line(trimmed)
                .then_some((RegionKind::Html(HtmlBlockStart::Other), false)),
        },
        // A display-math block has its own closer rule; math is off by default.
        b'$' if options.math => return RegionVerdict::Unknown,
        _ => None,
    };
    opener.map_or(RegionVerdict::None, |(kind, keeps_container_open)| {
        RegionVerdict::Ambiguous(kind, keeps_container_open)
    })
}

/// Whether every non-blank line in `from..to` is indented at least `columns`.
///
/// A tab always reaches column four, and `columns` is at most three, so a line
/// whose indentation holds one satisfies any bound this function is asked for.
fn interior_is_indented(bytes: &[u8], from: usize, to: usize, columns: usize) -> bool {
    debug_assert!(columns <= 3, "only shallow openers ask for this");
    let mut at = from;
    while at < to {
        let end = line_end(bytes, at);
        let mut content = at;
        while content < end && matches!(bytes[content], b' ' | b'\t') {
            content += 1;
        }
        if content < end && content - at < columns && !bytes[at..content].contains(&b'\t') {
            return false;
        }
        at = line_terminator_end(bytes, end);
    }
    true
}

/// Appends `(start, end)`, merging it into the previous range when the gap
/// between them costs more to skip than to parse.
///
/// Merging keeps both outer offsets, and those are the only ones exactness
/// depends on: the earlier range's start and the later range's end are still
/// the boundaries they were.
fn push_segment(segments: &mut Segments, start: usize, end: usize) {
    match segments.last_mut() {
        Some(last) if start.saturating_sub(last.1) < SEGMENT_COST_BYTES => {
            last.1 = last.1.max(end);
        }
        _ => segments.push((start, end)),
    }
}

#[cfg(test)]
pub(in crate::parser) fn plan_with_survivors(
    source: &str,
    options: &ParserOptions,
    openers: &[CandidateRun],
) -> (DefinitionPlan, CandidateOpeners) {
    let mut kept = CandidateOpeners::new();
    let plan = plan_with_sink(source, options, openers, &mut kept);
    (plan, kept)
}

#[cfg(test)]
mod tests {
    // Owned strings keep the expectations independent of arena storage.
    #![allow(
        clippy::disallowed_macros,
        clippy::disallowed_methods,
        clippy::disallowed_types
    )]

    use crate::ParserOptions;

    use super::super::{CandidateOpeners, scan_definition_candidates};
    use super::{DefinitionPlan, plan_definition_pass};

    /// The planned ranges, or `None` when the document falls back.
    /// The planner's own verdict. The caller's density and length heuristics
    /// are deliberately not applied here — they only ever choose the full
    /// pass, and this helper exists to exercise the planner.
    fn plan(source: &str, options: &ParserOptions) -> Option<Vec<(usize, usize)>> {
        let mut openers = CandidateOpeners::new();
        let scan =
            scan_definition_candidates(source, options.footnotes, options.mdx, true, &mut openers);
        if scan.dense {
            // An incomplete opener list must never reach the planner.
            return None;
        }
        match plan_definition_pass(source, options, &openers) {
            DefinitionPlan::Fallback => None,
            DefinitionPlan::Segments(segments) => Some(segments.into_vec()),
        }
    }

    fn gfm() -> ParserOptions {
        ParserOptions::gfm()
    }

    #[test]
    fn a_candidate_inside_a_fence_leaves_nothing_to_parse() {
        // The `comment-incident` shape from the issue: the only `]:` line sits
        // inside a fenced example, so no arena and no parser are built at all.
        let source = "Thanks!\n\nTry this:\n\n```md\n[help]: /getting-started\n```\n\nDone.\n";
        assert_eq!(plan(source, &gfm()), Some(vec![]));
    }

    #[test]
    fn a_root_definition_is_bounded_by_its_own_paragraph() {
        let source = "# Title\n\nIntro text.\n\n[a]: /one\n[b]: /two\n\nMore prose.\n";
        let start = source.find("[a]:").expect("definition line");
        let end = source.find("More prose").expect("following paragraph");
        assert_eq!(plan(source, &gfm()), Some(vec![(start, end)]));
    }

    /// `[a]: /one`, `gap` bytes of prose, then `[b]: /two`.
    fn two_definitions_apart(gap: usize) -> String {
        let mut source = String::from("[a]: /one\n");
        while source.len() < gap {
            source.push_str("\nfiller filler filler filler\n");
        }
        source.push_str("\n[b]: /two\n");
        source
    }

    #[test]
    fn definitions_far_apart_produce_separate_segments() {
        let source = two_definitions_apart(4 * super::SEGMENT_COST_BYTES);
        let plan = plan(&source, &gfm()).expect("segmented");
        assert_eq!(plan.len(), 2, "{plan:?}");
        assert_eq!(plan[0].0, 0);
        assert_eq!(plan[1].0, source.rfind("[b]:").expect("second definition"));
    }

    #[test]
    fn definitions_a_short_gap_apart_share_one_segment() {
        // Skipping the gap would cost a second segment, which is worth more
        // than the bytes it saves.
        let source = two_definitions_apart(super::SEGMENT_COST_BYTES / 4);
        assert_eq!(plan(&source, &gfm()), Some(vec![(0, source.len())]));
    }

    #[test]
    fn adjacent_segments_merge_into_one_range() {
        let source = "[a]: /one\n\n[b]: /two\n";
        assert_eq!(plan(source, &gfm()), Some(vec![(0, source.len())]));
    }

    #[test]
    fn a_container_candidate_starts_its_segment_at_the_container() {
        let source = "prose\n\n- item\n\n  [a]: /one\n\nafter\n";
        let start = source.find("- item").expect("list marker");
        let end = source.find("after").expect("trailing paragraph");
        assert_eq!(plan(source, &gfm()), Some(vec![(start, end)]));
    }

    #[test]
    fn an_indented_fence_inside_a_list_item_does_not_force_a_fallback() {
        let source = "- first\n  ```ts\n  const a = 1\n  ```\n- second\n\n[a]: /one\n";
        let plan = plan(source, &gfm()).expect("segmented");
        assert_eq!(
            plan,
            vec![(source.find("[a]:").expect("definition"), source.len())]
        );
    }

    #[test]
    fn a_column_zero_line_inside_an_indented_fence_falls_back() {
        // The fence at column one could be a root block that swallows the
        // definition, or list content that cannot; the planner cannot tell.
        let source = "- item\n\n ```\n[a]: /one\n ```\n\nafter\n";
        assert_eq!(plan(source, &gfm()), None);
    }

    #[test]
    fn mdx_falls_back() {
        assert_eq!(plan("[a]: /one\n", &ParserOptions::mdx()), None);
    }

    fn with_line_comments() -> ParserOptions {
        ParserOptions {
            line_comments: true,
            ..ParserOptions::gfm()
        }
    }

    #[test]
    fn line_comments_are_planned_around_while_they_are_only_code() {
        for (source, start) in [
            // No line of the shape: URLs and trailing comments are not.
            ("See https://a.example // b.\n\n[a]: /one\n", "[a]"),
            ("    // four columns\n\n[a]: /one\n", "[a]"),
            ("```js\n// code\n```\n\n[a]: /one\n", "[a]"),
            ("<div>\n  // HTML\n</div>\n\n[a]: /one\n", "[a]"),
        ] {
            let start = source.find(start).expect("definition");
            assert_eq!(
                plan(source, &with_line_comments()),
                Some(vec![(start, source.len())]),
                "{source:?}"
            );
        }
        // Comments in code after the last candidate do not widen the plan.
        let source = "[a]: /one\n\nprose\n\n```js\n// code\n```\n";
        let end = source.find("prose").expect("paragraph");
        assert_eq!(plan(source, &with_line_comments()), Some(vec![(0, end)]));
    }

    #[test]
    fn a_line_comment_outside_code_falls_back() {
        for source in [
            "// comment\n\n[a]: /one\n",
            "text\n\n[a]: /one\n\n  // comment\n",
            // A comment past the last candidate can sit in a longer label than
            // the shape filter looks for.
            "[a]: /one\n\ntext\n\n[b\n// comment\nc]: /two\n",
            "text\r// comment\r\r[a]: /one",
            // The fence can be the list item's or the document's.
            "- item\n  ```js\n  // code\n  ```\n\n[a]: /one\n",
        ] {
            assert_eq!(plan(source, &with_line_comments()), None, "{source:?}");
            assert!(plan(source, &gfm()).is_some(), "{source:?}");
        }
    }

    #[test]
    fn a_math_line_falls_back_only_while_the_option_is_on() {
        let source = "$$\nx\n$$\n\n[a]: /one\n";
        assert_eq!(
            plan(source, &gfm()),
            Some(vec![(source.len() - 10, source.len())])
        );
        assert_eq!(
            plan(
                source,
                &ParserOptions {
                    math: true,
                    ..ParserOptions::gfm()
                }
            ),
            None
        );
    }

    #[test]
    fn a_definition_list_body_line_is_not_a_boundary() {
        let source = "term\n\n: body\n\n  [a]: /one\n";
        let options = ParserOptions {
            definition_lists: true,
            ..ParserOptions::gfm()
        };
        // The `:` line continues the list, so the segment reaches back to the
        // term rather than starting inside the definition list.
        assert_eq!(plan(source, &options), Some(vec![(0, source.len())]));
        // With the option off the `:` line is an ordinary paragraph start.
        let plan = plan(source, &gfm()).expect("segmented");
        assert_eq!(
            plan,
            vec![(source.find(": body").expect("body"), source.len())]
        );
    }

    #[test]
    fn a_region_may_end_inside_a_run() {
        // The comment ends on a line that looks like a definition, so the run
        // goes on behind it.
        let source = "<!--\n[a]: /one\n[b]: -->\n[c]: /two\n[d]: /three\n\ntext\n";
        let start = source.find("[c]").expect("definition");
        let end = source.find("text").expect("paragraph");
        assert_eq!(plan(source, &gfm()), Some(vec![(start, end)]));
        // A tag ends at the empty line between two of them.
        let source = "<div>\n[a]: /one\n\n[b]: /two\n";
        let start = source.find("[b]").expect("definition");
        assert_eq!(plan(source, &gfm()), Some(vec![(start, source.len())]));
    }

    #[test]
    fn a_region_a_definition_can_run_into_falls_back() {
        for source in [
            // The label, the destination or the title takes in the opener.
            "[a\n<script>\nb]: /one\n\n[b]: /two\n",
            "[a]:\n```\n\n[b]: /two\n",
            "[a]: /one\n   ~~~\n\n[b]: /two\n",
        ] {
            assert_eq!(plan(source, &gfm()), None, "{source:?}");
        }
        // No definition reads past a blank line.
        let source = "[a]: /one\n\n```\n[c]: /code\n```\n";
        assert_eq!(plan(source, &gfm()), Some(vec![(0, 11)]));
    }

    #[test]
    fn a_definition_that_may_be_a_term_is_not_a_boundary() {
        let options = ParserOptions {
            definition_lists: true,
            ..ParserOptions::gfm()
        };
        // `[a]: /one` is the second term of the list, and no definition.
        let source = "term\n: body\n\n[a]: /one\n: body\n\n[a]: /two\n";
        assert_eq!(plan(source, &options), Some(vec![(0, source.len())]));
        // Without a body after it, it can only be a definition.
        let source = "term\n: body\n\n[a]: /one\n\n[b]: /two\n";
        let start = source.find("[a]").expect("definition");
        assert_eq!(plan(source, &options), Some(vec![(start, source.len())]));
    }

    #[test]
    fn a_leading_byte_order_mark_falls_back() {
        assert_eq!(plan("\u{feff}[a]: /one\n", &gfm()), None);
    }

    #[test]
    fn an_opener_behind_the_last_segment_is_never_read() {
        // The indented fence would force a fallback if the walk reached it,
        // but no boundary behind the last segment can change the plan.
        let source = "[a]: /one\n\nfiller\n\n ```\nat column zero\n";
        let end = source.find("filler").expect("paragraph");
        assert_eq!(plan(source, &gfm()), Some(vec![(0, end)]));
    }

    #[test]
    fn an_opener_between_two_candidates_is_still_read() {
        let source = "[a]: /one\n\n ```\nat column zero\n ```\n\n[b]: /two\n";
        assert_eq!(plan(source, &gfm()), None);
    }

    #[test]
    fn a_region_end_is_a_segment_start_even_when_its_line_is_indented() {
        // Nothing before the fence can reach past it, so the definition's
        // segment starts where the parser returns to the root.
        let source = "prose\n\n```\ncode\n```\n   indented\n[a]: /one\n";
        let start = source.find("   indented").expect("region end");
        assert_eq!(plan(source, &gfm()), Some(vec![(start, source.len())]));
    }

    #[test]
    fn a_type_seven_line_covering_only_itself_is_not_a_fallback() {
        // `<custom>` after a paragraph line is either a one-line HTML block or
        // paragraph text; with a blank line under it the two readings differ
        // only in what that line is called.
        let source = "prose\n<custom>\n\n[a]: /one\n";
        let start = source.find("[a]:").expect("definition");
        assert_eq!(plan(source, &gfm()), Some(vec![(start, source.len())]));
    }

    #[test]
    fn a_type_seven_line_with_content_under_it_falls_back() {
        // Under the block reading the fence run is HTML content, under the
        // paragraph reading it opens a code block that hides the definition.
        assert_eq!(plan("prose\n<custom>\n```\n\n[a]: /one\n", &gfm()), None);
    }

    #[test]
    fn a_column_zero_type_seven_line_after_a_blank_opens_a_tracked_region() {
        let source = "prose\n\n<custom>\n[a]: /hidden\n\n[a]: /one\n";
        let start = source.find("[a]: /one").expect("root definition");
        assert_eq!(plan(source, &gfm()), Some(vec![(start, source.len())]));
    }
}
