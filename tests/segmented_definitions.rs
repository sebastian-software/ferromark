//! Rendered-output regressions for the segmented definition pre-pass.
//!
//! The pre-pass no longer block-parses the whole document to find link
//! reference and footnote definitions; it parses only the segments that can
//! hold one, each bounded by a line start where the real parser is at the
//! document root (see `docs/decisions/2026-09-16-segmented-definition-pass.md`).
//! These tests fix the observable consequences of that boundary rule: which
//! `[label]:` lines become definitions and which stay text.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use ferromark::parser::ParserOptions;
use ferromark::renderer::HtmlRendererOptions;
use ferromark::{to_html, to_html_with_options};

fn render(source: &str, options: ParserOptions) -> String {
    to_html_with_options(source, options, HtmlRendererOptions::new()).expect("source should parse")
}

fn gfm(source: &str) -> String {
    render(source, ParserOptions::gfm())
}

fn commonmark(source: &str) -> String {
    to_html(source).expect("source should parse")
}

fn with_definition_lists(source: &str) -> String {
    render(
        source,
        ParserOptions {
            definition_lists: true,
            ..ParserOptions::gfm()
        },
    )
}

/// The three line endings the boundary scan has to treat alike.
fn line_ending_variants(source: &str) -> [String; 3] {
    [
        source.to_owned(),
        source.replace('\n', "\r\n"),
        source.replace('\n', "\r"),
    ]
}

#[track_caller]
fn assert_defines(html: &str, url: &str) {
    assert!(html.contains(url), "expected a link to {url} in {html}");
    assert!(!html.contains("]:"), "definition leaked as text: {html}");
}

#[track_caller]
fn assert_does_not_define(html: &str, label: &str) {
    assert!(
        !html.contains("href=\"/hidden\""),
        "{label} must not define a reference: {html}"
    );
}

#[test]
fn an_unclosed_quoted_fence_does_not_hide_a_later_root_definition() {
    // CommonMark 0.31.2 example 128: the fence ends with its block quote, so
    // `bbb` is a root paragraph and the definition after it is real.
    for source in line_ending_variants("[ref]\n\n> ```\n> aaa\n\nbbb\n\n[ref]: /url\n") {
        assert_defines(&gfm(&source), "href=\"/url\"");
    }
    for source in line_ending_variants("[ref]\n\n> ~~~\n> aaa\n\nbbb\n\n[ref]: /url\n") {
        assert_defines(&gfm(&source), "href=\"/url\"");
    }
}

#[test]
fn a_fence_indented_inside_a_list_item_hides_only_its_own_content() {
    let source = "[ref]\n\n- item\n\n  ```\n  [ref]: /hidden\n  ```\n\n[ref]: /url\n";
    let html = gfm(source);
    assert!(html.contains("href=\"/url\""), "{html}");
    assert_does_not_define(&html, "an indented fence");
}

#[test]
fn a_root_html_block_containing_a_fence_line_does_not_open_one() {
    // The fence run is HTML content, so the definition after the block is
    // still discovered at the root.
    let source = "[ref]\n\n<div>\n```\n</div>\n\n[ref]: /url\n";
    assert_defines(&gfm(source), "href=\"/url\"");
}

#[test]
fn an_html_comment_spanning_blank_lines_defines_nothing() {
    let source = "[ref]\n\n<!-- start\n\n[ref]: /hidden\n\n-->\n\n[ref]: /url\n";
    let html = gfm(source);
    assert!(html.contains("href=\"/url\""), "{html}");
    assert_does_not_define(&html, "an HTML comment");
}

#[test]
fn a_script_block_containing_a_definition_shape_defines_nothing() {
    let source =
        "[ref]\n\n<script>\nconst map = { x: 1 }\n[ref]: /hidden\n</script>\n\n[ref]: /url\n";
    let html = gfm(source);
    assert!(html.contains("href=\"/url\""), "{html}");
    assert_does_not_define(&html, "a script block");
}

#[test]
fn a_type_seven_tag_after_a_paragraph_line_keeps_its_document_definitions() {
    // `<custom>` cannot interrupt a paragraph, so the planner cannot place it;
    // whichever way it is resolved, the definitions must not change.
    let source = "[ref]\n\nparagraph\n<custom>\n\n```\n[ref]: /hidden\n```\n\n[ref]: /url\n";
    let html = gfm(source);
    assert!(html.contains("href=\"/url\""), "{html}");
    assert_does_not_define(&html, "a fence after a type-7 line");
}

#[test]
fn a_definition_list_body_after_a_blank_line_still_holds_its_definition() {
    let source = "[ref]\n\nterm\n\n: body text\n\n  [ref]: /url\n";
    let html = with_definition_lists(source);
    assert!(html.contains("href=\"/url\""), "{html}");

    // With the option off the same lines are ordinary paragraphs, and the
    // definition is a root one.
    let html = gfm(source);
    assert!(html.contains("href=\"/url\""), "{html}");
}

#[test]
fn a_tilde_fence_hides_backtick_runs_and_the_definitions_between_them() {
    let source = "[ref]\n\n~~~\n```\n[ref]: /hidden\n```\n~~~\n\n[ref]: /url\n";
    let html = gfm(source);
    assert!(html.contains("href=\"/url\""), "{html}");
    assert_does_not_define(&html, "a tilde-fenced block");
}

#[test]
fn a_closer_longer_than_its_opener_still_closes_the_fence() {
    for source in line_ending_variants("[ref]\n\n```\n[ref]: /hidden\n`````\n\n[ref]: /url\n") {
        let html = gfm(&source);
        assert!(html.contains("href=\"/url\""), "{html}");
        assert_does_not_define(&html, "a fenced block");
    }
}

#[test]
fn a_backtick_in_an_info_string_is_not_a_fence() {
    // ``` a ``` is an inline code span, so the line below it is a root
    // definition rather than fenced content.
    let source = "[ref]\n\n``` a ```\n\n[ref]: /url\n";
    assert_defines(&gfm(source), "href=\"/url\"");
}

#[test]
fn definitions_in_lists_and_block_quotes_are_still_collected() {
    for container in [
        "- [ref]: /url",
        "> [ref]: /url",
        "- item\n\n  [ref]: /url",
        "> - [ref]: /url",
        "1. [ref]: /url",
    ] {
        let html = commonmark(&format!("[ref]\n\n{container}\n"));
        assert!(html.contains("href=\"/url\""), "{container:?}: {html}");
    }
}

#[test]
fn the_first_definition_wins_across_two_segments() {
    // The candidates sit in different segments, separated by a fenced block
    // that holds no candidate at all.
    let source = "[ref]\n\n[ref]: /first\n\n```\ncode\n```\n\n[ref]: /second\n";
    let html = gfm(source);
    assert!(html.contains("href=\"/first\""), "{html}");
    assert!(!html.contains("/second"), "{html}");
}

#[test]
fn a_footnote_and_a_link_definition_in_different_segments_both_resolve() {
    let source = "Text[^note] and [ref].\n\n[^note]: the note\n\n```\ncode\n```\n\n[ref]: /url\n";
    let html = gfm(source);
    assert!(html.contains("href=\"/url\""), "{html}");
    assert!(html.contains("the note"), "{html}");
    assert!(html.contains("footnote"), "{html}");
}

#[test]
fn a_lazy_continuation_of_a_list_item_is_not_a_definition() {
    let source = "[ref]\n\n- item\n[ref]: /hidden\n";
    let html = gfm(source);
    assert_does_not_define(&html, "a lazy continuation");
    assert!(
        html.contains("[ref]:"),
        "the line stays paragraph text: {html}"
    );
}

#[test]
fn a_definition_right_after_a_heading_is_collected() {
    for source in line_ending_variants("[ref]\n\n# Heading\n[ref]: /url\n") {
        assert_defines(&gfm(&source), "href=\"/url\"");
    }
}

#[test]
fn definitions_on_the_first_and_last_line_are_collected() {
    let html = gfm("[a]: /first\n\ntext\n\n[a] [b]\n\n[b]: /last");
    assert!(html.contains("href=\"/first\""), "{html}");
    assert!(html.contains("href=\"/last\""), "{html}");
}

#[test]
fn a_candidate_inside_an_unterminated_fence_never_defines() {
    let source = "[ref]\n\n```\n[ref]: /hidden\n";
    let html = gfm(source);
    assert_does_not_define(&html, "an unterminated fence");
    assert!(html.contains("<code>"), "{html}");
}

#[test]
fn an_indented_fence_inside_a_list_item_keeps_a_following_root_definition() {
    // The shape that made real documentation fall back: every fence in the
    // item body is indented, and the item is followed by a root definition.
    for source in line_ending_variants(
        "[ref]\n\n- first\n  ```ts\n  const a: 1\n  ```\n- second\n  ```json\n  {}\n  ```\n\n[ref]: /url\n",
    ) {
        assert_defines(&gfm(&source), "href=\"/url\"");
    }
}

#[test]
fn a_root_fence_indented_one_column_still_hides_its_content() {
    let source = "[ref]\n\n ```\n[ref]: /hidden\n ```\n\n[ref]: /url\n";
    let html = gfm(source);
    assert!(html.contains("href=\"/url\""), "{html}");
    assert_does_not_define(&html, "a fence indented one column");
}

#[test]
fn an_unclosed_root_fence_indented_one_column_hides_everything_after_it() {
    let source = "[ref]\n\n ```\n[ref]: /hidden\n";
    assert_does_not_define(&gfm(source), "an unclosed indented fence");
}

#[test]
fn nested_footnote_definitions_keep_their_labels() {
    let source = "Text[^outer]\n\n[^outer]: body[^inner]\n\n    [^inner]: nested\n";
    let html = gfm(source);
    assert!(html.contains("footnote"), "{html}");
    assert!(!html.contains("[^inner]:"), "{html}");
}

#[test]
fn a_document_without_any_candidate_renders_unchanged() {
    // The pre-pass must still short-circuit: `]:` in prose is not a shape.
    let html = gfm("Earlier [link](https://example.com).\n\n- Skip `]:` in prose.\n");
    assert!(html.contains("https://example.com"), "{html}");
    assert!(html.contains("]:"), "{html}");
}

#[test]
fn a_reference_dense_document_still_resolves_every_definition() {
    // Planning cannot pay for itself here, so the pre-pass runs over the whole
    // body. That decision must not change a single definition.
    let mut source = String::new();
    for index in 0..40 {
        writeln!(source, "[r{index}]: /u{index}").expect("string write");
    }
    source.push('\n');
    for index in 0..40 {
        write!(source, "[link][r{index}] ").expect("string write");
    }
    source.push('\n');
    let html = gfm(&source);
    for index in 0..40 {
        assert!(
            html.contains(&format!("href=\"/u{index}\"")),
            "missing /u{index} in {html}"
        );
    }
    assert!(!html.contains("]:"), "{html}");
}

#[test]
fn a_list_of_definitions_after_a_long_body_still_resolves() {
    // The usual README: prose and code, then every link target. Only the list
    // is parsed for definitions, with or without line comments.
    let mut source = String::new();
    for index in 0..40 {
        writeln!(
            source,
            "Paragraph {index} with [a link][r{index}].\n\n```js\n// [r{index}]: /hidden\n```\n"
        )
        .expect("string write");
    }
    for index in 0..40 {
        writeln!(source, "[r{index}]: /u{index}").expect("string write");
    }
    for options in [ParserOptions::gfm(), ParserOptions::ffm()] {
        for source in line_ending_variants(&source) {
            let html = render(&source, options.clone());
            for index in 0..40 {
                assert!(html.contains(&format!("href=\"/u{index}\"")), "{html}");
            }
            assert!(!html.contains("href=\"/hidden\""), "{html}");
        }
    }
}

#[test]
fn a_line_comment_may_sit_anywhere_around_a_definition() {
    for source in [
        "// note\n\n[a]: /one\n\n[a]\n",
        "[a]: /one\n// note\n\n[a]\n",
        "[a]:\n// note\n/one\n\n[a]\n",
        "- item\n\n// note\n  [a]: /one\n\n[a]\n",
        "```\n// code\n```\n// note\n[a]: /one\n\n[a]\n",
    ] {
        for source in line_ending_variants(source) {
            let html = render(&source, ParserOptions::ffm());
            assert!(html.contains("href=\"/one\""), "{source:?}: {html}");
            assert!(!html.contains("note"), "{source:?}: {html}");
        }
    }
}

#[test]
fn a_label_may_be_longer_in_the_source_than_a_label() {
    let list = "[z]: /z\n".repeat(8);
    let padding = " ".repeat(996);
    for source in [
        // Without the prefix the label has 999 bytes.
        format!("> [a{padding}\n> b]: /one\n\n{list}\n[a b] [z]\n"),
        format!("- [a{padding}\n  b]: /one\n\n{list}\n[a b] [z]\n"),
        // Without the comment it has three. The fence belongs to the label.
        format!(
            "[a\n//{}\nb]: /one\n\n{list}\n[a b] [z]\n",
            "x".repeat(1_000)
        ),
    ] {
        for source in line_ending_variants(&source) {
            let html = render(&source, ParserOptions::ffm());
            assert!(html.contains("href=\"/one\""), "{source:?}: {html}");
            assert!(html.contains("href=\"/z\""), "{source:?}: {html}");
        }
    }
    let html = render(
        &format!(
            "[a\n```\n//{}\nb]: /one\n\n[z]: /z\n\n[z]\n",
            "x".repeat(1_000)
        ),
        ParserOptions::ffm(),
    );
    assert!(html.contains("href=\"/z\""), "{html}");
}

/// The filter for possible definitions looks back at most one label from a `]:`.
/// A checkbox can be further away than that, and the label can be longer still
/// when its lines start with prefixes that the parser takes off.
#[test]
fn a_definition_after_a_checkbox_resolves() {
    let list = "[z]: /z\n".repeat(8);
    for options in [ParserOptions::gfm(), ParserOptions::ffm()] {
        for length in [1, 900, 985, 990, 991, 992, 993, 994, 995, 996, 997] {
            let label = "b".repeat(length);
            for checkbox in ["[ ]", "[x]", "[X]"] {
                for source in [
                    format!("{list}\n- {checkbox} [a\n  {label}]: /u\n\n[a {label}]\n"),
                    format!("> - {checkbox} [a\n>   {label}]: /u\n\n{list}\n[a {label}]\n"),
                    format!("{list}\n- {checkbox} [a{label}]: /u\n\n[a{label}]\n"),
                ] {
                    let html = render(&source, options.clone());
                    assert!(html.contains("href=\"/u\""), "{source:?}: {html}");
                }
            }
        }
    }
}

/// An MDX tag can hold a `]:` in an attribute, and Markdown can start behind it.
#[test]
fn a_definition_behind_an_mdx_tag_resolves() {
    for length in [1, 900, 997] {
        let label = "b".repeat(length);
        let source = format!("<Card a=\"]:\">> [a\n> {label}]: /u\n</Card>\n\n[a {label}]\n");
        let html = render(&source, ParserOptions::mdx());
        assert!(html.contains("href=\"/u\""), "{source:?}: {html}");
    }
}

#[test]
fn a_definition_in_a_definition_list_body_resolves_on_its_own() {
    // The candidate filter used to miss the opener after the `: ` marker, so
    // this link worked only next to another definition.
    let html = with_definition_lists("term\n: [a]: /one\n\n[a]\n");
    assert!(html.contains("href=\"/one\""), "{html}");
}

#[test]
fn a_document_too_short_to_plan_still_resolves_its_definition() {
    let html = gfm("[a][b]\n\n[b]: /c \"d\"\n");
    assert!(html.contains("href=\"/c\""), "{html}");
    assert!(html.contains("title=\"d\""), "{html}");
}

/// A segment is parsed as a source of its own, and a parser takes a byte-order
/// mark off the start of its source. Behind a fence it is ordinary text, so the
/// line below is the second one of a paragraph.
#[test]
fn a_byte_order_mark_behind_a_region_stays_text() {
    let source = format!(
        "```\n{}\n```\n{}# heading\n[a]: /url\n\n[a]\n",
        "x".repeat(64),
        '\u{feff}',
    );
    let html = gfm(&source);
    assert!(html.contains("<p>[a]</p>"), "{html}");
}

/// Shapes whose planning must not rescan the same bytes once per line:
/// indented fence-run lines that never close, and indented HTML openers that
/// never terminate. The planner either skips such a region or hands the
/// document to the full pass; it never walks the region line by line.
fn indented_opener_run(line: &str, count: usize) -> String {
    line.repeat(count) + "\n[ref]: /url\n"
}

fn parse_batch(source: &str, options: &ParserOptions, runs: usize) -> Duration {
    let start = Instant::now();
    for _ in 0..runs {
        assert!(to_html_with_options(source, options.clone(), HtmlRendererOptions::new()).is_ok());
    }
    start.elapsed()
}

#[track_caller]
fn assert_planning_is_linear(source: impl Fn(usize) -> String, options: &ParserOptions) {
    let parse_batch = |source: &str, runs| parse_batch(source, options, runs);
    let small = source(2_000);
    let large = source(8_000);
    // Warm up, then keep the best of several alternating rounds so a noisy
    // machine cannot fail the guard on scheduling alone.
    let _ = parse_batch(&small, 1);
    let _ = parse_batch(&large, 1);
    let mut best = f64::INFINITY;
    for round in 0..5 {
        let (small_batch, large_once) = if round % 2 == 0 {
            (parse_batch(&small, 4), parse_batch(&large, 1))
        } else {
            let large_once = parse_batch(&large, 1);
            (parse_batch(&small, 4), large_once)
        };
        let ratio =
            large_once.as_secs_f64() / small_batch.max(Duration::from_micros(1)).as_secs_f64();
        best = best.min(ratio);
    }
    assert!(
        best < 3.0,
        "{:?}…: 8,000 lines cost x{best:.1} of four 2,000-line runs; planning rescans",
        &small[..16]
    );
}

#[test]
fn indented_fence_openers_plan_in_linear_time() {
    assert_planning_is_linear(
        |count| indented_opener_run("   ```a\n", count),
        &ParserOptions::gfm(),
    );
}

#[test]
fn indented_html_openers_plan_in_linear_time() {
    assert_planning_is_linear(
        |count| indented_opener_run("   <!-- x\n", count),
        &ParserOptions::gfm(),
    );
}

/// Any tag end on the line before an opener counts under MDX.
#[test]
fn mdx_openers_on_one_line_are_scanned_in_linear_time() {
    for start in ["", ">"] {
        assert_planning_is_linear(
            |count| format!("{start}{}]:", "x[^".repeat(count)),
            &ParserOptions {
                footnotes: true,
                ..ParserOptions::mdx()
            },
        );
    }
}

/// With definition lists on, a line that opens with a bracket is passed over on
/// the way back from a candidate, although the segment before may end there.
/// Without a link definition, no document counts as dense.
#[test]
fn footnote_labels_before_definitions_plan_in_linear_time() {
    assert_planning_is_linear(
        |count| "[^pad]\n [^a]: text\n\n".repeat(count),
        &ParserOptions::ffm(),
    );
}
