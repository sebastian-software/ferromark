//! Document-wide definition discovery.
//!
//! A cheap syntax-shape filter keeps ordinary documents out of collection.
//! Link definitions and footnote labels are collected by the real block
//! grammar, so root and container definitions share context and scope.
//!
//! The filter reports *where* the possible definition openers are, not just
//! that one exists. [`segments`] turns those offsets into the byte ranges the
//! structural pass has to parse — each one bounded by a line start where the
//! real parser is provably at the document root — so an ordinary document no
//! longer block-parses itself twice because of a single `]:`. The planner
//! falls back to the whole body whenever it cannot prove a bound, and the
//! block grammar remains the only authority on what a definition is. See
//! `docs/decisions/2026-09-16-segmented-definition-pass.md`.

use std::rc::Rc;
use std::sync::LazyLock;

use memchr::{memchr, memmem, memrchr, memrchr2};

use super::Parser;
use super::footnote::FootnoteLabels;
use super::line_scan::{is_line_ending_byte, line_terminator_end, next_line_start};
use super::reference::ReferenceMap;
use super::root_scan::DefinitionCloser;

mod segments;

/// The segmented pass is proven against the unsegmented one, over the bundled
/// specification fixtures, the frozen measurement corpora and generated token
/// soup. `gzip` only exists so the corpora can be read without a compression
/// dependency; both modules are test-only, and the root scan's tests and the
/// renderer's heading ID equivalence tests read the same corpora.
#[cfg(test)]
mod equivalence;
#[cfg(test)]
pub mod gzip;

pub(super) use segments::{
    CandidateOpeners, CandidateRun, DENSITY_SAMPLE, DefinitionPlan, MIN_PLANNED_BYTES,
    SEGMENT_COST_BYTES, plan_definition_pass,
};

/// Three-byte fence-run searchers, built once for the process.
///
/// A closing fence line holds at least three of its fence byte in a row, so
/// the needle is a necessary condition for one — enough to skip straight to
/// the first line that could possibly close an open fence. The one-shot
/// `memmem::find` would rebuild its SIMD prefilter for every fence in the
/// document.
static BACKTICK_RUN: LazyLock<memmem::Finder<'static>> =
    LazyLock::new(|| memmem::Finder::new("```"));
static TILDE_RUN: LazyLock<memmem::Finder<'static>> = LazyLock::new(|| memmem::Finder::new("~~~"));

/// Definition-closer searcher, built once for the process, for the same
/// reason: a short document spends more time building a one-shot finder's
/// prefilter than searching with it.
pub(super) static DEFINITION_CLOSER: LazyLock<memmem::Finder<'static>> =
    LazyLock::new(|| memmem::Finder::new("]:"));

/// Start of the first line at or after `from` holding a run of three
/// `fence_byte`s, or `None` when the rest of the source holds none.
pub(super) fn next_fence_run_line(bytes: &[u8], from: usize, fence_byte: u8) -> Option<usize> {
    // `from` is one past a newline, which is one past the end when the last
    // line of the document is unterminated.
    let from = from.min(bytes.len());
    let finder = if fence_byte == b'`' {
        &*BACKTICK_RUN
    } else {
        &*TILDE_RUN
    };
    let at = from + finder.find(&bytes[from..])?;
    // `from` is a line start, so the match's line starts at or after it.
    Some(memrchr2(b'\n', b'\r', &bytes[from..at]).map_or(from, |off| from + off + 1))
}

/// Furthest an opening `[` can sit before the `]:` that closes its label:
/// `[`, at most 1,000 label bytes, and `]` span 1,002 bytes, so the `]` of a
/// well-formed reference definition is at most 1,001 bytes past its `[`. A label
/// over several lines can be further apart in the source: see
/// [`long_label_opener`].
const MAX_LABEL_SPAN: usize = 1001;

/// What the shape filter learned about a source that holds both a `[` and a
/// `]:`.
pub(super) struct CandidateScan {
    /// Some opener could begin a definition.
    pub any: bool,
    /// Some opener could begin a *link reference* definition, rather than only
    /// an enabled footnote label.
    pub link: bool,
    /// The openers sit too close together for planning to pay for itself, so
    /// the walk stopped early and `openers` is deliberately incomplete. Only a
    /// full-body pass may follow.
    pub dense: bool,
}

/// [`definition_candidates`] with the two probes [`Parser::build_prepass`]
/// runs for it, for tests that start from a bare source.
#[cfg(test)]
pub(super) fn scan_definition_candidates(
    source: &str,
    footnotes: bool,
    mdx: bool,
    plan: bool,
    openers: &mut CandidateOpeners,
) -> CandidateScan {
    let bytes = source.as_bytes();
    let absent = CandidateScan {
        any: false,
        link: false,
        dense: false,
    };
    if memchr(b'[', bytes).is_none() {
        return absent;
    }
    let Some(first_closer) = DEFINITION_CLOSER.find(bytes) else {
        return absent;
    };
    definition_candidates(source, footnotes, mdx, first_closer, plan, openers)
}

/// Where every possible definition opener sits.
///
/// A bare `]:` anywhere is not enough: ordinary prose can mention the token
/// and force the much more expensive structural pre-pass. The opening `[` of
/// either a reference or footnote definition must begin a block line after
/// optional container prefixes. Reference labels are capped at 1,000 bytes;
/// footnote labels are line-bounded but have no length cap. This scanner only
/// proves that necessary shape exists; the full pre-pass remains responsible
/// for validating syntax and block context.
///
/// The caller has already established that the source holds a `[` and has
/// located the first `]:` at `first_closer`, so neither probe is repeated
/// here: those two searches are the whole cost for a document without
/// definitions, and they belong on the caller's lean frame.
///
/// Every positively judged opener is appended to `openers` in ascending order,
/// alone or as part of a [`CandidateRun`], which is what [`segments`] needs to
/// bound the structural pass. Overreport-
/// ing is safe there — an extra opener only widens a segment — but missing one
/// is not, so the walk judges link and footnote openers alike and no longer
/// stops at the first link candidate.
///
/// The scan is driven from the `]:` side. A document that holds one anywhere
/// used to make every `[` in it pay for a backwards line search and a forward
/// label search, which is the expensive direction on link-dense prose: `[` is
/// the common byte and `]:` the rare one. Walking the `]:` occurrences instead
/// bounds the work per occurrence to the label window before it, and the
/// window start only moves forwards, so an opener is judged once no matter how
/// many `]:` follow it.
fn definition_candidates(
    source: &str,
    footnotes: bool,
    mdx: bool,
    first_closer: usize,
    plan: bool,
    openers: &mut CandidateOpeners,
) -> CandidateScan {
    // Monomorphize rather than branch: without planning the walk is the
    // original two-flag scan, and it should compile to exactly that. No plan
    // covers MDX (see [`segments`]), so its openers need no collecting.
    if plan && !mdx {
        definition_candidates_impl::<true>(source, footnotes, mdx, first_closer, openers)
    } else {
        definition_candidates_impl::<false>(source, footnotes, mdx, first_closer, openers)
    }
}

fn definition_candidates_impl<const PLAN: bool>(
    source: &str,
    footnotes: bool,
    mdx: bool,
    first_closer: usize,
    openers: &mut CandidateOpeners,
) -> CandidateScan {
    let bytes = source.as_bytes();
    let mut found = false;
    let mut link = false;
    // Openers before this offset have already been judged. Their verdict
    // cannot improve for a later `]:`: the length window only moves forwards,
    // and a footnote label that already failed to share a line with one `]:`
    // shares even less with the next.
    let mut judged = 0;
    let mut closer = first_closer;
    let mut tagless = 0;
    // Bytes between the first and the last opener of every run.
    let mut in_runs = 0;
    loop {
        // `]:` cannot overlap itself, so the next search starts past it.
        let mut from = closer + 2;
        let collected = openers.len();
        let label_start = closer.saturating_sub(MAX_LABEL_SPAN);
        // Footnote labels cannot span lines, but unlike reference labels their
        // parser deliberately has no length cap, so their window is the line
        // rather than the label span. Only openers at or past `judged` are
        // still undecided, so the backwards search stops there: the two
        // searches then partition the source and cost one pass in total.
        // Without planning a footnote label that is already known has nothing
        // left to prove, so the wider window is dropped as soon as one is
        // found — collecting every opener needs it for all of them.
        let line_start =
            (footnotes && (PLAN || !found)).then(|| bounded_line_start(bytes, judged, closer));
        let window_start = line_start.map_or(label_start, |start| start.min(label_start));
        let mut at = window_start.max(judged);
        while let Some(offset) = memchr(b'[', &bytes[at..closer]) {
            let open = at + offset;
            at = open + 1;
            let is_footnote = footnotes && bytes.get(open + 1) == Some(&b'^');
            let in_window = if is_footnote {
                (PLAN || !found) && line_start.is_some_and(|start| open >= start)
            } else {
                open >= label_start
            };
            if !in_window || !opens_block_line(bytes, open, label_start, mdx, &mut tagless) {
                continue;
            }
            if is_footnote {
                found = true;
            } else if PLAN {
                link = true;
            } else {
                // Nothing will be planned, so a link candidate settles
                // everything the caller still asks about.
                return CandidateScan {
                    any: true,
                    link: true,
                    dense: false,
                };
            }
            if PLAN {
                openers.push(CandidateRun::single(open));
            }
        }
        if label_start > judged
            && openers.len() == collected
            && let Some(open) = long_label_opener(bytes, judged, closer)
            && open < label_start
            && !(footnotes && bytes.get(open + 1) == Some(&b'^'))
            && opens_block_line(bytes, open, label_start, mdx, &mut 0)
        {
            link = true;
            if !PLAN {
                break;
            }
            openers.push(CandidateRun::single(open));
        }
        judged = closer;
        if PLAN
            && openers.len() > collected
            && let Some(run) = openers.last_mut()
            && let Some(after) = extend_run(bytes, run, closer, footnotes)
        {
            in_runs += run.last - run.first;
            judged = after;
            from = after;
        }
        // Stop as soon as the openers are provably too dense to plan: the
        // span they cover cannot pay for one segment each. Everything after
        // this point would only be collected to be thrown away. A run costs
        // one segment at most and next to nothing to collect, so the usual
        // list of link targets does not count as dense.
        if PLAN
            && link
            && openers.len() >= DENSITY_SAMPLE
            && judged - openers[0].first - in_runs < openers.len() * SEGMENT_COST_BYTES
        {
            return CandidateScan {
                any: true,
                link: true,
                dense: true,
            };
        }
        let Some(offset) = DEFINITION_CLOSER.find(&bytes[from..]) else {
            break;
        };
        closer = from + offset;
    }
    // A link candidate settles both flags: every link definition goes through
    // the block grammar, whatever the footnote scan found.
    CandidateScan {
        any: link || found,
        link,
        dense: false,
    }
}

/// The opener of a label over several lines that ends at `closer`, however far
/// back it is, unless it is before `from`.
///
/// [`MAX_LABEL_SPAN`] holds for the label the block grammar reads. By then the
/// prefixes of a container are gone from its lines, and so are line comments,
/// which makes it shorter than its source. No bound follows for the source, but
/// a label holds no bracket that is not escaped. So the nearest other bracket
/// is the opener, or there is none. A bracket on a line that is shaped like a
/// comment settles nothing either way.
///
/// Consecutive searches cover disjoint parts of the source, as `from` is the
/// `closer` before.
fn long_label_opener(bytes: &[u8], from: usize, closer: usize) -> Option<usize> {
    let mut end = closer;
    loop {
        let at = from + memrchr2(b'[', b']', &bytes[from..end])?;
        let escapes = bytes[from..at]
            .iter()
            .rev()
            .take_while(|&&byte| byte == b'\\')
            .count();
        if escapes % 2 == 1 {
            end = at;
            continue;
        }
        // A line that starts before `from` holds the previous `]:` too. If that
        // is a comment, the search from there has seen the lines before it.
        let line_start = bounded_line_start(bytes, from, at);
        if (line_start > from || from == 0 || is_line_ending_byte(bytes[from - 1]))
            && bytes[line_start..at].trim_ascii_start().starts_with(b"//")
        {
            end = line_start;
            continue;
        }
        return (bytes[at] == b'[' && memrchr2(b'\n', b'\r', &bytes[at..closer]).is_some())
            .then_some(at);
    }
}

/// Extends `run`, a single opener so far, over the lines after it that open
/// with a `[` too, and returns the start of the line after the last of them.
///
/// Link targets usually stand together, one per line. All of them are in the
/// segment of the first one, or in segments that touch, so finding each `]:`
/// and judging each opener would tell the planner nothing. Empty lines may lie
/// between them. `closer` is the `]:` of the opener, and only a label that ends
/// on its own line starts a run: otherwise anything could lie in between.
///
/// A run holds only openers of one kind, as the caller notes the kind of the
/// first one.
fn extend_run(
    bytes: &[u8],
    run: &mut CandidateRun,
    closer: usize,
    footnotes: bool,
) -> Option<usize> {
    let open = run.first;
    if open > 0 && !is_line_ending_byte(bytes[open - 1])
        || memrchr2(b'\n', b'\r', &bytes[open..closer]).is_some()
    {
        return None;
    }
    let is_footnote = |open: usize| footnotes && bytes.get(open + 1) == Some(&b'^');
    let mut after = next_line_start(bytes, closer);
    loop {
        let mut next = after;
        while bytes
            .get(next)
            .is_some_and(|&byte| is_line_ending_byte(byte))
        {
            next = line_terminator_end(bytes, next);
        }
        if bytes.get(next) != Some(&b'[') || is_footnote(next) != is_footnote(open) {
            break;
        }
        run.last = next;
        after = next_line_start(bytes, next);
    }
    (run.last > open).then_some(after)
}

/// Whether the bytes before `open` on its line could be a container prefix.
///
/// A necessary shape, not a container grammar. The `:` stands for the marker
/// of a definition list body. False positives (for example
/// indented code) are rejected by the real block parser. Under MDX a flow
/// component can begin Markdown children on its opening line, so a preceding
/// tag end also counts; the block grammar decides whether it really belongs to
/// JSX rather than raw HTML or prose.
///
/// The checkbox of a task list item can stand in the prefix too. Its `[` looks
/// like an opener as well, so one at or after `label_start` has been reported
/// for this line already, and only one before that has to be stepped over. That
/// also keeps the walks linear: at most one per `]:` gets past `label_start`.
///
/// The walk runs backwards from `open` and stops at the first byte that
/// settles the question, so ordinary prose pays for one byte. The search for a
/// tag end starts at `tagless` or at the start of the line, whichever is later:
/// the line of `tagless` holds none before it. Callers that judge openers in
/// order keep that offset from one to the next, so no byte is searched twice.
fn opens_block_line(
    bytes: &[u8],
    open: usize,
    label_start: usize,
    mdx: bool,
    tagless: &mut usize,
) -> bool {
    let mut at = open;
    while at > 0 {
        let byte = bytes[at - 1];
        if is_block_prefix_byte(byte) {
            if mdx && byte == b'>' {
                return true;
            }
            at -= 1;
            continue;
        }
        if byte == b']' && at <= label_start.saturating_add(2) && ends_checkbox(bytes, at) {
            at -= 3;
            continue;
        }
        // A line ending means the whole prefix was container bytes.
        if is_line_ending_byte(byte) {
            return true;
        }
        // Everything between here and `open` was a container byte, and none of
        // it was a tag end, so only the rest of the line can still qualify.
        if !mdx {
            return false;
        }
        let line_start = bounded_line_start(bytes, (*tagless).min(at - 1), at - 1);
        if memrchr(b'>', &bytes[line_start..at - 1]).is_some() {
            return true;
        }
        *tagless = open;
        return false;
    }
    true
}

/// Whether a task list checkbox ends before `end`, where its blank must follow.
fn ends_checkbox(bytes: &[u8], end: usize) -> bool {
    bytes.get(end) == Some(&b' ') && matches!(bytes[..end], [.., b'[', b' ' | b'x' | b'X', b']'])
}

const fn is_block_prefix_byte(byte: u8) -> bool {
    matches!(
        byte,
        b' ' | b'\t' | b'>' | b'-' | b'+' | b'*' | b'.' | b')' | b':' | b'0'..=b'9'
    )
}

/// Start of the line that `before` is on, or `from` if the line starts earlier.
///
/// Callers that only compare the result against offsets at or past `from` see
/// the same verdicts: when no terminator lies in `from..before`, the real line
/// start is at or before `from`, and every such comparison holds either way.
fn bounded_line_start(bytes: &[u8], from: usize, before: usize) -> usize {
    memrchr2(b'\n', b'\r', &bytes[from..before]).map_or(from, |off| from + off + 1)
}

impl<'a> Parser<'a> {
    /// Collects document-wide facts before resolving inline references.
    /// Absent maps stay `None`, avoiding shared allocations on ordinary input.
    ///
    /// Two byte searches settle the overwhelming majority of documents: one for
    /// `[` and one for `]:`. They are the whole cost of the pre-pass there, so
    /// they stay on this frame, and everything that needs the opener buffer
    /// lives behind a call that is never inlined — otherwise an ordinary parse
    /// pays for a buffer it never fills.
    ///
    /// The root parse usually hands in the `]:` answer as `closer`: its NUL
    /// search already walked the body for it (see `root_scan.rs`). A source
    /// without a `]:` then needs no search here at all, and one with a `]:`
    /// only the `[` probe. [`DefinitionCloser::Unscanned`] runs both searches.
    pub(super) fn build_prepass(
        &self,
        closer: DefinitionCloser,
    ) -> (Option<Rc<ReferenceMap<'a>>>, Option<Rc<FootnoteLabels>>) {
        if !self.options.allow_link_refs && !self.options.footnotes {
            return (None, None);
        }
        let first_closer = match closer {
            DefinitionCloser::Absent => return (None, None),
            DefinitionCloser::At(offset) => Some(offset),
            DefinitionCloser::Unscanned => None,
        };
        let bytes = self.source.as_bytes();
        if memchr(b'[', bytes).is_none() {
            return (None, None);
        }
        let Some(first_closer) = first_closer.or_else(|| DEFINITION_CLOSER.find(bytes)) else {
            return (None, None);
        };
        self.discover_definitions(first_closer)
    }

    /// The rest of the pre-pass, for a source that holds a `[` and a `]:`.
    #[inline(never)]
    fn discover_definitions(
        &self,
        first_closer: usize,
    ) -> (Option<Rc<ReferenceMap<'a>>>, Option<Rc<FootnoteLabels>>) {
        // The length heuristic is decided first: a body it rejects must not
        // pay for collecting openers no planner will ever read.
        let worth_planning = self.source.len() >= MIN_PLANNED_BYTES;
        // Inline capacity covers every document the openers are collected for.
        let mut openers = CandidateOpeners::new();
        let scan = definition_candidates(
            self.source,
            self.options.footnotes,
            self.options.mdx,
            first_closer,
            worth_planning,
            &mut openers,
        );
        if !scan.any
            || !((self.options.allow_link_refs && scan.link)
                || (self.options.footnotes && self.source.contains("[^")))
        {
            return (None, None);
        }
        // Two heuristics decide against planning. Both only ever choose the
        // pass this code replaced, so neither can change what is collected.
        let plan = if !worth_planning || scan.dense {
            DefinitionPlan::Fallback
        } else {
            plan_definition_pass(self.source, &self.options, &openers)
        };
        let (definitions, labels) = match plan {
            DefinitionPlan::Fallback => self.collect_definitions(&[(0, self.source.len())]),
            DefinitionPlan::Segments(segments) => {
                // Every candidate sat inside code or raw HTML: no arena
                // and no parser are built for this document.
                if segments.is_empty() {
                    return (None, None);
                }
                self.collect_definitions(&segments)
            }
        };
        (
            (!definitions.is_empty()).then(|| Rc::new(definitions)),
            (!labels.is_empty()).then(|| Rc::new(labels)),
        )
    }
}

#[cfg(test)]
mod tests {
    // Owned strings keep the test oracle independent of production storage.
    #![allow(
        clippy::disallowed_macros,
        clippy::disallowed_methods,
        clippy::disallowed_types
    )]

    use memchr::{memchr, memmem, memrchr2};

    use crate::parser::line_scan::line_end as scan_line_end;

    fn previous_line_start(bytes: &[u8], before: usize) -> usize {
        memrchr2(b'\n', b'\r', &bytes[..before]).map_or(0, |off| off + 1)
    }

    /// The original opener-driven walk, kept as an independent oracle for the
    /// `]:`-driven scan. It examines every `[` in the document and searches
    /// forward from each one for the `]:` that could close its label. Labels over
    /// several lines may be longer: [`closes_over_lines`] reads those.
    fn oracle(source: &str, footnotes: bool, mdx: bool) -> (bool, bool) {
        let bytes = source.as_bytes();
        let Some(mut open) = memchr(b'[', bytes) else {
            return (false, false);
        };
        if memmem::find(bytes, b"]:").is_none() {
            return (false, false);
        }

        let mut found = false;
        let mut line_start = previous_line_start(bytes, open);
        loop {
            let raw_prefix = &source[line_start..open];
            let without_checkboxes = raw_prefix
                .replace("[ ] ", " ")
                .replace("[x] ", " ")
                .replace("[X] ", " ");
            let block_prefix = without_checkboxes.bytes().all(|byte| {
                matches!(
                    byte,
                    b' ' | b'\t' | b'>' | b'-' | b'+' | b'*' | b'.' | b')' | b':' | b'0'..=b'9'
                )
            });
            if block_prefix || (mdx && raw_prefix.contains('>')) {
                let candidate_end = if footnotes && bytes.get(open + 1) == Some(&b'^') {
                    scan_line_end(bytes, open + 2)
                } else {
                    open.saturating_add(1003).min(bytes.len())
                };
                if memmem::find(&bytes[open + 1..candidate_end], b"]:").is_some()
                    || (!(footnotes && bytes.get(open + 1) == Some(&b'^'))
                        && closes_over_lines(&source[open + 1..]))
                {
                    if footnotes && bytes.get(open + 1) == Some(&b'^') {
                        found = true;
                    } else {
                        return (true, true);
                    }
                }
            }

            let search_start = open + 1;
            let Some(next) = memchr(b'[', &bytes[search_start..]) else {
                return (found, false);
            };
            open = search_start + next;
            if memrchr2(b'\n', b'\r', &bytes[search_start..open]).is_some() {
                line_start = previous_line_start(bytes, open);
            }
        }
    }

    /// Whether the label that starts here ends at a `]:` on another line, with no
    /// other bracket in it but escaped ones and those on comment lines.
    fn closes_over_lines(label: &str) -> bool {
        for (index, line) in label.split(['\n', '\r']).enumerate() {
            if index > 0 && line.trim_ascii_start().starts_with("//") {
                continue;
            }
            let mut rest = line.bytes().peekable();
            while let Some(byte) = rest.next() {
                match byte {
                    b'\\' => {
                        rest.next();
                    }
                    b'[' => return false,
                    b']' => return index > 0 && rest.peek() == Some(&b':'),
                    _ => {}
                }
            }
        }
        false
    }

    /// The boolean view both scan modes have to agree on.
    fn scan_view(source: &str, footnotes: bool, mdx: bool, plan: bool) -> (bool, bool) {
        let mut openers = super::CandidateOpeners::new();
        let scan = super::scan_definition_candidates(source, footnotes, mdx, plan, &mut openers);
        if !plan {
            assert!(
                openers.is_empty(),
                "the non-planning scan must not fill the buffer: {openers:?} for {source:?}"
            );
        }
        (scan.any, scan.link)
    }

    #[track_caller]
    fn check_against_oracle(source: &str) {
        for footnotes in [false, true] {
            for mdx in [false, true] {
                let mut openers = super::CandidateOpeners::new();
                let scan =
                    super::scan_definition_candidates(source, footnotes, mdx, true, &mut openers);
                assert_eq!(
                    (scan.any, scan.link),
                    oracle(source, footnotes, mdx),
                    "footnotes {footnotes}, mdx {mdx}, source {source:?}"
                );
                assert_eq!(
                    scan_view(source, footnotes, mdx, false),
                    (scan.any, scan.link),
                    "the two scan modes disagree: footnotes {footnotes}, mdx {mdx}, \
                     source {source:?}"
                );
                assert!(
                    openers.windows(2).all(|pair| pair[0].last < pair[1].first),
                    "openers must be strictly ascending: {openers:?} for {source:?}"
                );
                assert!(
                    openers
                        .iter()
                        .flat_map(|run| [run.first, run.last])
                        .all(|open| source.as_bytes().get(open) == Some(&b'[')),
                    "every reported opener must be a `[`: {openers:?} for {source:?}"
                );
            }
        }
    }

    fn definition_candidates(source: &str, footnotes: bool) -> (bool, bool) {
        scan_view(source, footnotes, false, true)
    }

    fn has_definition_candidate(source: &str, footnotes: bool) -> bool {
        definition_candidates(source, footnotes).0
    }

    fn is_dense(source: &str) -> bool {
        let mut openers = super::CandidateOpeners::new();
        super::scan_definition_candidates(source, true, false, true, &mut openers).dense
    }

    /// `count` reference definitions, each followed by a line of `spacing`
    /// bytes.
    fn spread_definitions(count: usize, spacing: usize) -> String {
        let line = "x".repeat(spacing);
        (0..count).fold(String::new(), |source, index| {
            source + &format!("[r{index}]: /u{index}\n{line}\n")
        })
    }

    #[test]
    fn definitions_a_short_line_apart_stop_the_scan_early() {
        // The plan could never skip enough to pay for one segment each, so the
        // scan gives up and the full pass runs.
        assert!(is_dense(&spread_definitions(40, 20)));
        // The same definitions spread thin are worth planning.
        assert!(!is_dense(&spread_definitions(
            40,
            4 * super::SEGMENT_COST_BYTES
        )));
        // Below the sample size the average proves nothing, however tight.
        assert!(!is_dense(&spread_definitions(
            super::DENSITY_SAMPLE - 1,
            20
        )));
    }

    #[test]
    fn a_dense_scan_still_reports_a_link_candidate() {
        let mut openers = super::CandidateOpeners::new();
        let source = spread_definitions(40, 20);
        let scan = super::scan_definition_candidates(&source, true, false, true, &mut openers);
        assert!(scan.dense && scan.any && scan.link);
    }

    #[test]
    fn a_list_of_definitions_is_one_run() {
        let runs = |source: &str| -> Vec<(usize, usize)> {
            let mut openers = super::CandidateOpeners::new();
            let scan = super::scan_definition_candidates(source, true, false, true, &mut openers);
            assert!(!scan.dense, "{source:?}");
            openers.iter().map(|run| (run.first, run.last)).collect()
        };
        let list = (0..40).fold(String::new(), |list, index| {
            list + &format!("[r{index}]: /u{index}\n")
        });
        let last = list.rfind('[').expect("definition");
        assert_eq!(runs(&list), [(0, last)]);
        // Empty lines may lie between, of any kind, and a line without `]:`
        // may be the start of a label that goes on.
        assert_eq!(runs("[a]: /a\n\n\r\n[b]: /b\r[c\nd]: /c"), [(0, 19)]);
        // Anything else ends a run: text, an indented line or other kind.
        assert_eq!(runs("[a]: /a\ntext\n[b]: /b"), [(0, 0), (13, 13)]);
        assert_eq!(runs("[a]: /a\n [b]: /b"), [(0, 0), (9, 9)]);
        assert_eq!(runs("[a]: /a\n[^b]: b\n[^c]: c"), [(0, 0), (8, 16)]);
        // Only a label that ends on its line starts one: a `]:` can be far.
        assert_eq!(runs("[a\n\n```\nx]: /a\n[b]: /b"), [(0, 0), (15, 15)]);
        assert_eq!(runs("> [a]: /a\n[b]: /b"), [(2, 2), (10, 10)]);
    }

    #[test]
    fn footnote_only_candidates_do_not_require_link_collection() {
        assert_eq!(
            definition_candidates("[^note]: body\n\n[^note]", true),
            (true, false)
        );
        assert_eq!(
            definition_candidates("[^note]: body\n\n[link]: /url", true),
            (true, true)
        );
        assert_eq!(definition_candidates("[^note]: /url", false), (true, true));
    }

    #[test]
    fn definition_candidate_rejects_inline_prose_decoys() {
        let source = "Earlier [link](https://example.com).\n- Skip the scan when no `]:` exists.";
        assert!(!has_definition_candidate(source, false));
        assert_eq!(
            definition_candidates("    [indented]: /code", false),
            (true, true)
        );
    }

    #[test]
    fn definition_candidate_accepts_valid_block_prefixes() {
        for source in [
            "[plain]: /url",
            "   [indented]: /url",
            "> [quoted]: /url",
            "> > [nested]: /url",
            "[multi\nline]: /url",
            "[^footnote]: body",
        ] {
            assert!(has_definition_candidate(source, true), "missed {source:?}");
        }
    }

    #[test]
    fn definition_candidate_keeps_the_label_length_boundary() {
        fn definition_with_label_len(prefix: &str, len: usize) -> compact_str::CompactString {
            let mut source = compact_str::CompactString::with_capacity(prefix.len() + len + 7);
            source.push_str(prefix);
            source.extend(std::iter::repeat_n('a', len));
            source.push_str("]: /url");
            source
        }

        let max_label = definition_with_label_len("[", 1000);
        let too_long = definition_with_label_len("[", 1001);

        assert!(has_definition_candidate(&max_label, false));
        assert!(!has_definition_candidate(&too_long, false));

        let long_footnote = definition_with_label_len("[^", 1001);
        assert!(has_definition_candidate(&long_footnote, true));
        assert!(!has_definition_candidate(&long_footnote, false));
    }

    #[test]
    fn candidate_scan_matches_the_opener_walk_on_generated_mixes() {
        for_each_generated_mix(|source| check_against_oracle(source));
    }

    /// Bracket, colon, caret, line ending, container prefix, and tag bytes in
    /// every proportion: the shapes that decide a candidate, dense enough that
    /// windows of neighbouring `]:` overlap.
    fn for_each_generated_mix(mut visit: impl FnMut(&str)) {
        let tokens = [
            "[", "]", ":", "^", "]:", "[^", "\n", "\r", "\r\n", " ", "\t", ">", "-", "+", "*", ".",
            ")", "0", "9", "a", "word ", "<div>", "é", "🙂",
        ];
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            (state >> 33) as usize
        };
        for _ in 0..4000 {
            let len = next() % 60;
            let mut source = String::new();
            for _ in 0..len {
                source.push_str(tokens[next() % tokens.len()]);
            }
            visit(&source);
        }
    }

    #[test]
    fn both_scan_modes_report_the_same_candidates_on_generated_mixes() {
        // A body too short to plan runs a scan that stops at the first link
        // candidate and never fills the opener buffer. What it tells the
        // caller has to be word for word what the collecting scan tells it.
        for_each_generated_mix(|source| {
            for footnotes in [false, true] {
                for mdx in [false, true] {
                    assert_eq!(
                        scan_view(source, footnotes, mdx, false),
                        scan_view(source, footnotes, mdx, true),
                        "footnotes {footnotes}, mdx {mdx}, source {source:?}"
                    );
                }
            }
        });
    }

    #[test]
    fn candidate_scan_matches_the_opener_walk_at_the_label_length_boundary() {
        for opener in ["[", "[^", "> [", "> [^", "   [", "<p>[", "x [", "-[^"] {
            for len in [0, 1, 998, 999, 1000, 1001, 1002, 1003, 1004, 2005] {
                let label = "a".repeat(len);
                check_against_oracle(&format!("{opener}{label}]: /url"));
                // A label that spans lines is line-bounded for footnotes and
                // only length-bounded for reference labels.
                check_against_oracle(&format!("{opener}{label}\nmore]: /url"));
                check_against_oracle(&format!("{opener}{label}\r\nmore]: /url"));
                // A second `]:` further along must not rescue an opener that
                // the first one already left out of range.
                check_against_oracle(&format!("{opener}{label}]x: /url\n]: tail"));
            }
        }
    }

    #[test]
    fn a_label_over_lines_may_be_longer_in_the_source_than_a_label() {
        let long = "x".repeat(1_500);
        let openers = |source: &str| -> Vec<usize> {
            check_against_oracle(source);
            let mut openers = super::CandidateOpeners::new();
            super::scan_definition_candidates(source, true, false, true, &mut openers);
            openers.iter().map(|run| run.first).collect()
        };
        for lines in [
            format!("// {long}\n"),
            format!("// [{long}]\n"),
            format!("{long}\n"),
            format!("\\[{long}\\]\n"),
            format!("// {long}\r\n  // []\r\n"),
        ] {
            assert_eq!(openers(&format!("[a\n{lines}b]: /one")), [0], "{lines:?}");
            assert_eq!(
                openers(&format!("[z]: /z\n\n> [a\n{lines}> b]: /one")),
                [0, 11],
                "{lines:?}"
            );
        }
        // Any other bracket ends the label, or starts one that is no opener.
        for lines in [
            format!("x [{long}\n"),
            format!("]{long}\n"),
            format!("\\\\]{long}\n"),
            format!("text [b] {long}\n"),
        ] {
            assert!(
                openers(&format!("[a\n{lines}b]: /one")).is_empty(),
                "{lines:?}"
            );
        }
        // A footnote label does not span lines.
        assert!(openers(&format!("[^a\n{long}\nb]: /one")).is_empty());
        // On one line nothing can be taken out of a label.
        assert!(openers(&format!("[a {long} b]: /one")).is_empty());
    }

    #[test]
    fn a_label_may_start_on_the_line_of_the_closer_before_it() {
        let long = "b".repeat(1_500);
        for (source, expected) in [
            (format!("<A a=\"]:\">> [a\n> {long}]: /u"), true),
            (format!("<A a=\"]:\"> [a\n{long}]: /u"), true),
            (format!("<A a=\"]:\"> [^a {long}]: text"), true),
            (format!("text ]: [a\n{long}]: /u"), false),
            (format!("]: [a\n{long}]: /u"), false),
            // The label before the comment is the one that counts.
            (format!("[a\n{long}\n// ]: [x\nb]: /u"), true),
            (format!("[a\n// {long} ]: [x\nb]: /u"), true),
            (format!("[a\n// {long} [x ]: [x\nb]: /u"), true),
        ] {
            check_against_oracle(&source);
            assert_eq!(
                scan_view(&source, true, true, false).0,
                expected,
                "{source:?}"
            );
        }
    }

    #[test]
    fn a_checkbox_before_a_label_does_not_hide_it() {
        let openers = |source: &str| -> Vec<usize> {
            check_against_oracle(source);
            let mut openers = super::CandidateOpeners::new();
            super::scan_definition_candidates(source, true, false, true, &mut openers);
            openers.iter().map(|run| run.first).collect()
        };
        for checkbox in ["[ ] ", "[x] ", "[X] "] {
            // The label is in the window of its `]:`, but the checkbox need not
            // be. In the window it is the opener reported for the line.
            for length in 985..=1_005 {
                let expected = match length {
                    ..=996 => vec![2],
                    997..=1_000 => vec![6],
                    _ => vec![],
                };
                let label = "b".repeat(length);
                let source = format!("- {checkbox}[{label}]: /u");
                assert_eq!(openers(&source), expected, "{length} {checkbox:?}");
            }
            let label = "b".repeat(1_500);
            assert_eq!(
                openers(&format!("- {checkbox}[a\n  // {label}\n  b]: /u")),
                [6]
            );
            assert_eq!(openers(&format!("- {checkbox}[^{label}]: text")), [6]);
            assert_eq!(
                openers(&format!("- {checkbox}- {checkbox}[^{label}]: text")),
                [12]
            );
            assert!(openers(&format!("- {checkbox}text [^{label}]: text")).is_empty());
            assert!(openers(&format!("text {checkbox}[^{label}]: text")).is_empty());
        }
        // Without the blank, or with another character, it is no checkbox.
        let label = "b".repeat(1_500);
        for prefix in ["- [x]", "- [y] ", "- [] ", "- x] ", "x] "] {
            assert!(
                openers(&format!("{prefix}[^{label}]: text")).is_empty(),
                "{prefix:?}"
            );
        }
    }

    #[test]
    fn candidate_scan_matches_the_opener_walk_on_adversarial_shapes() {
        let mut sources = vec![
            String::new(),
            "]: no opener at all".to_owned(),
            "]:[".to_owned(),
            "[".to_owned(),
            "[]:".to_owned(),
            "[^]:".to_owned(),
            "]:]:]:]:[a]: x".to_owned(),
            "> [a]: x\n[^b]: y".to_owned(),
            "[^a]: y\n[b]: x".to_owned(),
            "x[^a]: y".to_owned(),
            "<span>[a]: x".to_owned(),
            "<span>[^a]: x".to_owned(),
            "\r[a]: x".to_owned(),
            "\r\n[^a]: x".to_owned(),
        ];
        // Thousands of `]:` around sparse openers: the window before each one
        // is bounded, and openers behind it are never revisited.
        sources.push("]:".repeat(5000));
        sources.push(format!("[{}", "]:".repeat(5000)));
        sources.push(format!("x [{}", "]:".repeat(5000)));
        sources.push(format!("{}[a]: x", "]:".repeat(5000)));
        sources.push("[^".repeat(600) + &"]:".repeat(600));
        sources.push(format!("{}\n{}", "[^".repeat(600), "]:".repeat(600)));
        // Many openers per line, and many `]:` per line.
        sources.push("[a][b][c]: x".to_owned());
        sources.push("[a] [b] [^c]: x".to_owned());
        sources.push("> [a] [^b]: x ]: y ]: z".to_owned());
        sources.push(format!("{}[^tail]: x", " ".repeat(2000)));
        sources.push(format!("> {}[tail]: x", "-".repeat(2000)));
        for source in &sources {
            check_against_oracle(source);
        }
    }

    /// Definitions and footnote labels in a comparable, ordered form.
    type Collected = (Vec<(String, String, Option<String>)>, Vec<String>);

    fn collected(
        definitions: Option<&super::ReferenceMap<'_>>,
        labels: Option<&super::FootnoteLabels>,
    ) -> Collected {
        let mut references: Vec<_> = definitions
            .into_iter()
            .flatten()
            .map(|(identifier, definition)| {
                (
                    identifier.to_string(),
                    definition.url.to_string(),
                    definition.title.map(str::to_string),
                )
            })
            .collect();
        references.sort();
        let mut labels: Vec<_> = labels
            .into_iter()
            .flatten()
            .map(ToString::to_string)
            .collect();
        labels.sort();
        (references, labels)
    }

    #[test]
    fn a_handed_in_closer_collects_what_the_own_searches_collect() {
        use crate::allocator::Allocator;
        use crate::parser::{Parser, ParserOptions};

        // The root parse hands the pre-pass the `]:` its NUL scan found. The
        // pre-pass's own two searches must lead to the same collection, with
        // a BOM or front matter before the body, and with a NUL that forces
        // them to run.
        let options = [
            ParserOptions::default(),
            ParserOptions::gfm(),
            ParserOptions::mdx(),
            ParserOptions {
                allow_link_refs: false,
                footnotes: true,
                ..ParserOptions::default()
            },
            ParserOptions {
                front_matter: true,
                ..ParserOptions::gfm()
            },
        ];
        let check = |source: &str| {
            for body in [
                source.to_owned(),
                format!("\u{feff}{source}"),
                format!("---\ntitle: \"[a]: /x\"\n---\n{source}"),
                format!("{source}\0"),
            ] {
                for options in &options {
                    let allocator = Allocator::new();
                    let parser = Parser::with_options(&allocator, &body, options.clone());
                    let (definitions, labels) =
                        parser.build_prepass(super::DefinitionCloser::Unscanned);
                    assert_eq!(
                        collected(
                            parser.definitions.as_deref(),
                            parser.footnote_labels.as_deref()
                        ),
                        collected(definitions.as_deref(), labels.as_deref()),
                        "{options:?}, {body:?}"
                    );
                }
            }
        };
        // `]:` without any `[`, `[` only after the first `]:`, and a first
        // `]:` that is not the one closing a definition.
        for source in [
            "",
            "]: no opener",
            "]:[",
            "]: x\n\n[a]: /url\n\n[a]",
            "text ]: text\n[^n]: note\n\n[^n] [a]\n\n[a]: /url",
            "[a]\n\n[a]: /url",
        ] {
            check(source);
        }
        // Every prefix of a short document with definitions, so the root scan
        // ends on each tail length and stops at each `]:` in turn.
        let document = "Thanks, see [the docs][ref] and `a]:b`.\n\n[ref]: /target \"Title\"\n\n\
                        [^n]: note é🙂\n\nMore prose after the definitions, [ref] again.\n";
        for end in (0..=document.len()).filter(|&end| document.is_char_boundary(end)) {
            check(&document[..end]);
        }
        for_each_generated_mix(check);
        // Agreement alone would also hold if both sides found nothing.
        let allocator = Allocator::new();
        let parser = Parser::with_options(
            &allocator,
            "]: x\n\n[a]: /url\n\n[a]",
            ParserOptions::default(),
        );
        assert!(parser.definitions.is_some_and(|map| map.contains_key("a")));
    }
}
