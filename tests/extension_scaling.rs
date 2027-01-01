//! Three opt-in extensions answered "nothing closes this" by reading to the
//! end of the document, once for every opener, so ordinary text cost O(n²).
//!
//! Measured on the release build before the fix, at 32 KiB and 128 KiB —
//! x16 for every x4 of input, which is the signature:
//!
//! - math: `$a ` 0.37 s / 5.9 s, `$1 ` 0.38 s / 6.2 s, `$$a ` 0.54 s /
//!   6.7 s, the same runs with their only closing `$` inside a code span
//!   0.47 s / 6.0 s, and `$$ a` lines 0.29 s / 3.7 s;
//! - MDX: `<A>` with one closer behind the run 0.72 s / 9.4 s, the same
//!   inline 0.72 s / 11.4 s, `<A>` over a `{` run 0.41 s / 5.3 s and over
//!   one with a `}` behind it 0.83 s / 10.7 s (0.98 s / 17.5 s when the tag
//!   closes too), a brace run with one `}` behind it 0.33 s / 5.4 s,
//!   0.33 s / 5.3 s inline, and an unclosed attribute expression —
//!   `<A {>` 0.09 s / 1.29 s, `<A x={>` 0.05 s / 0.81 s, `</A {>` inside an
//!   element 0.12 s / 2.00 s;
//! - definition lists: lazy body lines 0.04 s / 0.82 s.
//!
//! All of them are 0.1 to 1.7 ms and 0.5 to 4.0 ms now.
//!
//! None of these is a crafted document. `$5 for a $10 book` is prose, a
//! shell snippet outside a fence is full of braces, and a list of terms
//! under a definition body is what the extension is for.
//!
//! Each test pins the cost back to linear and the parse the memo now
//! short-circuits: the shape an extension specifies has to survive the
//! early answer, and the literal fallbacks have to stay literal.

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use ferromark::allocator::Allocator;
use ferromark::parser::{Parser, ParserOptions};
use ferromark::renderer::HtmlRenderer;

#[path = "support/pretty.rs"]
mod pretty;
#[path = "support/timing.rs"]
mod timing;

/// Generous enough that a slow shared runner never trips it, and far below
/// what the quadratic paths needed at these sizes.
const BUDGET: Duration = Duration::from_secs(30);

/// Every shape here is a few milliseconds of real work at 128 KiB, in a
/// debug build too. This is an absolute limit next to the ratio, so a parser
/// that is slow at both sizes cannot pass. It applies to the fastest parse,
/// because the others also measure the load of the machine.
const SANITY: Duration = Duration::from_secs(5);

const SMALL: usize = 32 * 1024;
const LARGE: usize = 128 * 1024;

fn math_options() -> ParserOptions {
    ParserOptions {
        math: true,
        ..ParserOptions::gfm()
    }
}

fn mdx_options() -> ParserOptions {
    ParserOptions::mdx()
}

fn definition_options() -> ParserOptions {
    ParserOptions {
        definition_lists: true,
        ..ParserOptions::gfm()
    }
}

fn render(source: &str, options: ParserOptions) -> String {
    let allocator = Allocator::new();
    let document = Parser::with_options(&allocator, source, options)
        .parse()
        .expect("source should parse");
    HtmlRenderer::new().render(&document).trim().to_string()
}

/// An MDX expression renders to nothing, so its nodes are pinned instead.
fn tree(source: &str, options: ParserOptions) -> String {
    let allocator = Allocator::new();
    let document = Parser::with_options(&allocator, source, options)
        .parse()
        .expect("source should parse");
    let mut out = String::new();
    pretty::format_document(&document, source, &mut out);
    out
}

/// `unit` repeated to at least `bytes`, between a prefix and a suffix. The
/// suffix is what the cheap "is there a closer at all" guards cannot answer
/// with: one closer behind the run leaves every opener in it to be decided
/// on its own.
fn run_to(prefix: &str, unit: &str, bytes: usize, suffix: &str) -> String {
    let mut out = String::with_capacity(bytes + prefix.len() + unit.len() + suffix.len());
    out.push_str(prefix);
    while out.len() < bytes {
        out.push_str(unit);
    }
    out.push_str(suffix);
    out
}

fn backticks(len: usize) -> String {
    "`".repeat(len)
}

/// `next(2)`, `next(3)`, and so on behind `prefix`, until it has `bytes`.
/// Returns the number that comes next as well.
fn growing_to(bytes: usize, prefix: &str, next: impl Fn(usize) -> String) -> (String, usize) {
    let mut out = prefix.to_string();
    let mut len = 2;
    while out.len() < bytes {
        out.push_str(&next(len));
        len += 1;
    }
    (out, len)
}

/// A definition body followed by lazy continuation lines, with a second
/// item far behind them so the marker cache cannot settle the question.
fn definition_run(bytes: usize) -> String {
    let mut out = String::with_capacity(bytes + 32);
    out.push_str("term\n: body\n");
    let mut line = 0;
    while out.len() < bytes {
        out.push_str("lazy line ");
        out.push_str(&line.to_string());
        out.push('\n');
        line += 1;
    }
    out.push_str("\npara\n\n: x\n");
    out
}

/// Parses `runs` times in a row on a worker thread, so a regression fails the
/// suite in bounded time instead of hanging it.
fn parse_within_budget(source: &str, options: &ParserOptions, runs: u32) -> Duration {
    let owned = source.to_string();
    let options = options.clone();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let started = Instant::now();
        let parsed = (0..runs).all(|_| {
            let allocator = Allocator::new();
            Parser::with_options(&allocator, &owned, options.clone())
                .parse()
                .is_ok()
        });
        let _ = sender.send((parsed, started.elapsed()));
    });
    let (parsed, elapsed) = receiver
        .recv_timeout(BUDGET)
        .expect("an extension run should parse in bounded time");
    assert!(parsed, "an extension run should parse to a document");
    elapsed
}

/// 4x the input. Linear costs about 4x the time; quadratic costs 16x, which
/// is what every shape here measured before the fix.
fn assert_linear(name: &str, options: &ParserOptions, shape: impl Fn(usize) -> String) {
    assert_linear_between(SMALL, LARGE, name, options, shape);
}

/// [`assert_linear`] for other sizes. The farther they are apart, the clearer
/// a cost shows that grows faster than the input but slower than its square.
fn assert_linear_between(
    small: usize,
    large: usize,
    name: &str,
    options: &ParserOptions,
    shape: impl Fn(usize) -> String,
) {
    let growth = u32::try_from(large / small).expect("a small factor");
    // One shape is timed at a time; the parses that only check output are
    // too short to disturb them.
    let (small_source, large_source) = (shape(small), shape(large));
    let estimate = timing::compare(
        2.0 * f64::from(growth),
        growth,
        |runs| parse_within_budget(&small_source, options, runs),
        || parse_within_budget(&large_source, options, 1),
    );

    assert!(
        estimate.large < SANITY,
        "{name}: {large} bytes exceeded the {SANITY:?} bound. {estimate}"
    );
    assert!(
        estimate.is_within_bound(),
        "{name}: {estimate}. Linear is about x{growth}, quadratic about x{}.",
        growth * growth
    );
}

#[test]
fn inline_math_runs_cost_linear_time() {
    // A `$` opener used to scan every later `$` to the end of the content,
    // and — unlike the `^`/`~` script spans — kept going past a `$` that
    // cannot close. The digit-prefixed form pays the same scan before it
    // can even decide to open.
    for (name, unit) in [
        ("bare", "$a "),
        ("digit", "$1 "),
        ("display", "$$a "),
        ("spaced", "$ a "),
        ("after text", "a$1 "),
    ] {
        assert_linear(name, &math_options(), |bytes| run_to("", unit, bytes, ""));
    }
}

#[test]
fn insertion_delimiters_in_many_autolinks_cost_linear_time() {
    let options = ParserOptions {
        insertions: true,
        autolinks: true,
        ..ParserOptions::gfm()
    };
    assert_linear("insertion pluses inside autolinks", &options, |bytes| {
        run_to("++z ", "https://a.co/x++y ", bytes, "")
    });
}

#[test]
fn inline_math_runs_with_one_closer_cost_linear_time() {
    // One closing `$` behind the run is what a cheap last-closer guard
    // cannot answer with.
    for (name, unit) in [("bare", "$a "), ("digit", "$1 "), ("display", "$$a ")] {
        assert_linear(name, &math_options(), |bytes| {
            run_to("", unit, bytes, "$x$")
        });
    }
}

#[test]
fn inline_math_runs_with_a_hidden_candidate_cost_linear_time() {
    // The one `$` that could close sits inside a code span the scan steps
    // over, so the candidate memo cannot refuse the run and every opener
    // walked to the end for a `None`.
    for (name, unit, suffix) in [
        ("bare", "$a ", "`$`"),
        ("digit", "$1 ", "`$`"),
        ("display", "$$a ", "`$`"),
        ("after a code span", "$a ", "`x` `$`"),
    ] {
        assert_linear(name, &math_options(), |bytes| {
            run_to("", unit, bytes, suffix)
        });
    }
}

#[test]
fn display_math_lines_cost_linear_time() {
    // Every line opening with `$$` asks for the terminator twice: once
    // through the block dispatch, once through the block-start probe.
    for (name, unit) in [
        ("text", "$$ a\n"),
        ("bare", "$$x\n"),
        ("indented", "  $$a\n"),
    ] {
        assert_linear(name, &math_options(), |bytes| run_to("", unit, bytes, ""));
    }
}

#[test]
fn jsx_open_runs_cost_linear_time() {
    // `<A>` repeated nests one level per tag, so a single `</A>` closes the
    // innermost opener only and every other one has to learn that for
    // itself.
    for (name, prefix, suffix) in [
        ("flow, one closer", "", "</A>"),
        ("text, one closer", "x", "</A>"),
        ("flow, no closer", "", ""),
        ("text, no closer", "x", ""),
    ] {
        assert_linear(name, &mdx_options(), |bytes| {
            run_to(prefix, "<A>", bytes, suffix)
        });
    }
}

#[test]
fn jsx_tags_over_brace_runs_cost_linear_time() {
    // The tag walk steps over `{...}` whole, and an unclosed `{` reports
    // that only after reading to the end of the slice. The walk takes that
    // answer from the same record the expression parse does, so a `}`
    // behind the run — which no cheap guard can refuse — costs one walk for
    // the whole run, whether or not the tag itself closes.
    for (name, prefix, unit, suffix) in [
        ("bare", "<A>", "{", ""),
        ("spaced", "<A>", "{ ", ""),
        ("nested", "<A>", "{a{b", ""),
        ("one closer", "<A>", "{", "}"),
        ("one closer, in text", "x<A>", "{", "}"),
        ("one closer, tag closes", "<A>", "{", "}</A>"),
        ("one closer, spaced", "<A>", "{ ", "}"),
    ] {
        assert_linear(name, &mdx_options(), |bytes| {
            run_to(prefix, unit, bytes, suffix)
        });
    }
}

#[test]
fn tags_with_unclosed_attribute_braces_cost_linear_time() {
    // An attribute expression that never closes is read by the opening-tag
    // scan, which runs for every `<` the inline dispatch reaches and again
    // for every tag a closing-tag walk steps over — before any closer walk
    // starts. It asks the same record as the rest.
    for (name, prefix, unit, suffix) in [
        ("spread", "", "<A {>", ""),
        ("spread, one closer", "", "<A {>", "}"),
        ("spread, tag closes", "", "<A {>", "</A>"),
        ("attribute value", "", "<A x={>", ""),
        ("closing tag", "<A>", "</A {>", ""),
    ] {
        assert_linear(name, &mdx_options(), |bytes| {
            run_to(prefix, unit, bytes, suffix)
        });
    }
}

#[test]
fn brace_runs_with_one_closer_cost_linear_time() {
    // `tests/mdx_brace_scaling.rs` covers the run with nothing to close it,
    // which the last-closer guard answers. One `}` behind the run defeats
    // that guard and leaves every brace to the balanced scan.
    for (name, prefix, unit) in [
        ("flow", "", "{"),
        ("flow, spaced", "", "{ "),
        ("text", "x", "{"),
        ("text, spaced", "x", "{ "),
        ("lines", "", "{\n"),
        ("nested", "", "{a{b"),
    ] {
        assert_linear(name, &mdx_options(), |bytes| {
            run_to(prefix, unit, bytes, "}")
        });
    }
}

#[test]
fn lazy_definition_body_lines_cost_linear_time() {
    // Every non-indented continuation line of a body asks whether a new
    // item starts there, and the term scan walks to the next blank line to
    // answer. A `:` marker further down the document keeps the marker cache
    // from settling it.
    assert_linear("lazy lines", &definition_options(), definition_run);
}

#[test]
fn script_spans_over_backtick_runs_cost_linear_time() {
    // The search for a closer steps over code spans, and a run of a length
    // that doesn't come again was searched for to the end of the paragraph.
    // Runs of 1, 2, 3, ... backticks need many bytes, so the cost grew with
    // the power of 1.5, and only distant sizes tell that from linear.
    let options = ParserOptions {
        superscript: true,
        ..ParserOptions::gfm()
    };
    assert_linear_between(SMALL, 16 * SMALL, "behind one marker", &options, |bytes| {
        growing_to(bytes, "^a ", |len| backticks(len) + " ").0
    });
    // The escaped backtick pairs with the one near the end for the first
    // search only, which hides the second marker from it.
    assert_linear_between(SMALL, 16 * SMALL, "hidden marker", &options, |bytes| {
        let (source, len) = growing_to(bytes, "^a \\` ^b ", |len| backticks(len) + " ");
        source + " ` " + &backticks(len)
    });
    // Every search pairs the run behind its marker with one behind all other
    // markers, and then meets the same code spans as the ones before.
    assert_linear_between(SMALL, 16 * SMALL, "hidden markers", &options, |bytes| {
        let (mut source, len) =
            growing_to(bytes / 4, "", |len| format!("^a \\{} ", backticks(len)));
        for len in 2..len {
            source.push_str(&backticks(len));
            source.push(' ');
        }
        while source.len() < bytes {
            source.push_str("`x` ");
        }
        source
    });
}

#[test]
fn backtick_runs_without_a_partner_cost_linear_time() {
    // Each code span of single backticks hides one of two equal runs. The
    // other one has no partner then, which took a search to the end, while
    // the runs still to come all looked as if they had one.
    let hidden_partner = |len| format!("` {0} ` {0} ", backticks(len));
    // The runs grow with the square root of the input, so a search per run
    // shows only on larger inputs.
    let (small, large) = (4 * SMALL, 64 * SMALL);
    for (name, options, prefix, suffix) in [
        ("code spans", ParserOptions::commonmark(), "", ""),
        ("link text", ParserOptions::commonmark(), "[a ", "](u)"),
        ("inline math", math_options(), "$a ", "b$"),
    ] {
        assert_linear_between(small, large, name, &options, |bytes| {
            growing_to(bytes, prefix, hidden_partner).0 + suffix
        });
    }
    // Every link, image, note, and formula starts a walk of its own over the
    // same slice, so what one of them finds out has to reach the others.
    let notes = ParserOptions {
        inline_footnotes: true,
        ..ParserOptions::gfm()
    };
    for (name, options, before, behind) in [
        ("links", ParserOptions::commonmark(), "[a ", " b](u) "),
        ("labels", ParserOptions::commonmark(), "[a][b ", " b] "),
        ("images", ParserOptions::commonmark(), "![a ", " b](u) "),
        ("notes", notes, "^[a ", " b] "),
        ("formulas", math_options(), "$a ", " b$ "),
        ("prices", math_options(), "$1 * ", " b$ "),
    ] {
        assert_linear_between(small, large, name, &options, |bytes| {
            growing_to(bytes, "", |len| {
                format!("{before}{}{behind}", backticks(len))
            })
            .0
        });
    }
}

#[test]
fn inline_math_keeps_its_shape() {
    // The early answers replace scans that ended in the literal fallback,
    // so each of these has to render exactly as it did.
    for (source, expected) in [
        ("$a $a $a ", "<p>$a $a $a</p>"),
        ("$1 $1 ", "<p>$1 $1</p>"),
        ("$$a $$a ", "<p>$$a $$a</p>"),
        ("$ a $", "<p>$ a $</p>"),
        ("a $5 and $10 b", "<p>a $5 and $10 b</p>"),
        (
            "$a$",
            "<p><span class=\"ox-math ox-math-inline\" data-ox-tex=\"a\">\
             <math><mtext>a</mtext></math></span></p>",
        ),
        (
            "x $1*2$ y",
            "<p>x <span class=\"ox-math ox-math-inline\" data-ox-tex=\"1*2\">\
             <math><mtext>1*2</mtext></math></span> y</p>",
        ),
        (
            "$a `$` b$",
            "<p><span class=\"ox-math ox-math-inline\" data-ox-tex=\"a `$` b\">\
             <math><mtext>a `$` b</mtext></math></span></p>",
        ),
        // The only `$` that could close is inside a code span, so the run
        // stays literal and the code span stays a code span.
        ("$a $a `$`", "<p>$a $a <code>$</code></p>"),
        ("$1 $1 `$`", "<p>$1 $1 <code>$</code></p>"),
        (
            "$a $a `x` `$`",
            "<p>$a $a <code>x</code> <code>$</code></p>",
        ),
    ] {
        assert_eq!(render(source, math_options()), expected, "for {source:?}");
    }
}

#[test]
fn math_hidden_from_one_scan_still_closes_for_a_later_opener() {
    // The backtick inside the attribute is a code-span opener to the math
    // scan and part of a raw HTML tag to the parse, so the first `$` steps
    // over a region the second one opens inside. What one scan read is what
    // it may answer for; a `$` it never looked at scans for itself.
    assert_eq!(
        render("$a <i t=\"`\">$b$ x` z", math_options()),
        "<p>$a <i t=\"`\"><span class=\"ox-math ox-math-inline\" data-ox-tex=\"b\">\
         <math><mtext>b</mtext></math></span> x` z</p>"
    );
    // The same skip the other way round: the scan steps over the code span
    // and closes on the `$` behind it, so the span is math, not a code
    // span with math after it.
    assert_eq!(
        render("$a `x$y` $b$", math_options()),
        "<p><span class=\"ox-math ox-math-inline\" data-ox-tex=\"a `x$y` $b\">\
         <math><mtext>a `x$y` $b</mtext></math></span></p>"
    );
}

#[test]
fn display_math_keeps_its_shape() {
    for (source, expected) in [
        ("$$ a\n$$ a\n", "<p>$$ a\n$$ a</p>"),
        (
            "$$ a\n$$\n",
            "<div class=\"ox-math ox-math-block\" data-ox-tex=\" a&#10;\">\
             <math display=\"block\"><mtext> a\n</mtext></math></div>",
        ),
        (
            "$$\na\n$$\n",
            "<div class=\"ox-math ox-math-block\" data-ox-tex=\"&#10;a&#10;\">\
             <math display=\"block\"><mtext>\na\n</mtext></math></div>",
        ),
    ] {
        assert_eq!(render(source, math_options()), expected, "for {source:?}");
    }
}

#[test]
fn jsx_runs_keep_their_shape() {
    for (source, expected) in [
        (
            "<A><A></A>",
            "<p><A><span class=\"ox-island\" data-ox-island=\"A\"></span></p>",
        ),
        (
            "x<A><A></A>",
            "<p>x<A><span class=\"ox-island\" data-ox-island=\"A\"></span></p>",
        ),
        ("<A><A>", "<p><A><A></p>"),
        ("<A>{{{", "<p><A>{{{</p>"),
        (
            "<A>x</A>",
            "<div class=\"ox-island\" data-ox-island=\"A\">x</div>",
        ),
        // The brace run the tag walk steps over, with one `}` behind it.
        ("<A>{{{}", "<p><A>{{</p>"),
        ("x<A>{{{}", "<p>x<A>{{</p>"),
        (
            "<A>{{{}</A>",
            "<div class=\"ox-island\" data-ox-island=\"A\">{{</div>",
        ),
        // An attribute expression that never closes leaves the tag text.
        ("<A {>", "<p>&lt;A {&gt;</p>"),
        ("<A {><A {>", "<p>&lt;A {&gt;&lt;A {&gt;</p>"),
        ("<A x={>", "<A x={>"),
        ("<A></A {>", "<p><A>&lt;/A {&gt;</p>"),
    ] {
        assert_eq!(render(source, mdx_options()), expected, "for {source:?}");
    }
}

#[test]
fn attribute_expressions_still_parse() {
    // The opening-tag scan takes its braces from the record now, so the
    // attributes it builds from them have to be the same ones.
    assert_eq!(
        render("<A {x}>t</A>", mdx_options()),
        "<div class=\"ox-island\" data-ox-island=\"A\" data-ox-props=\"{&quot;expressions&quot;:{},\
         &quot;props&quot;:{},&quot;spreads&quot;:[&quot;x&quot;]}\">\
         <script type=\"application/json\">{\"expressions\":{},\"props\":{},\"spreads\":[\"x\"]}\
         </script>t</div>"
    );
    assert_eq!(
        tree("a <A x={1} {...y}/> b", mdx_options()),
        "Document [0..21]\n  Paragraph [0..21]\n    Text \"a \" [0..2]\n    \
         MdxJsxTextElement name=Some(\"A\") self_closing=true [2..19]\n      \
         Attr name=\"x\" value=expression(\"1\") [5..10]\n      \
         AttrExpr value=\"...y\" [11..17]\n    Text \" b\" [19..21]\n"
    );
}

#[test]
fn a_closer_hidden_from_one_tag_still_closes_a_later_one() {
    // The memo is keyed by the opener it answers for, not by the slice
    // alone. The first `<A>` never sees the `</A>` below it — the tag walk
    // steps over the backtick run whole — and that answer must not reach
    // the second `<A>`, which the same `</A>` does close.
    assert_eq!(
        render("<A>`\n<A>x</A>\n`\n", mdx_options()),
        "<p><A>`</p>\n<div class=\"ox-island\" data-ox-island=\"A\">x</div>\n<p>`</p>"
    );
    assert_eq!(
        render("<A>{\n<A>x</A>\n}\n", mdx_options()),
        "<p><A>{</p>\n<div class=\"ox-island\" data-ox-island=\"A\">x</div>\n<p>}</p>"
    );
}

#[test]
fn braces_keep_their_shape() {
    // An expression renders to nothing — its source is stored, never
    // evaluated — so the nodes and their spans are what has to be pinned:
    // the braces that stay literal, and the one that does close.
    for (source, expected) in [
        (
            "{{{}",
            "Document [0..4]\n  Paragraph [0..4]\n    Text \"{\" [0..1]\n    \
             Text \"{\" [1..2]\n    MdxTextExpression value=\"\" [2..4]\n",
        ),
        (
            "x{{{}",
            "Document [0..5]\n  Paragraph [0..5]\n    Text \"x\" [0..1]\n    \
             Text \"{\" [1..2]\n    Text \"{\" [2..3]\n    MdxTextExpression value=\"\" [3..5]\n",
        ),
        (
            "{ { { }",
            "Document [0..7]\n  Paragraph [0..7]\n    Text \"{\" [0..1]\n    \
             Text \" \" [1..2]\n    Text \"{\" [2..3]\n    Text \" \" [3..4]\n    \
             MdxTextExpression value=\" \" [4..7]\n",
        ),
        (
            "{a}",
            "Document [0..3]\n  MdxFlowExpression value=\"a\" [0..3]\n",
        ),
        (
            "x{a}y",
            "Document [0..5]\n  Paragraph [0..5]\n    Text \"x\" [0..1]\n    \
             MdxTextExpression value=\"a\" [1..4]\n    Text \"y\" [4..5]\n",
        ),
        (
            "{a{b}}",
            "Document [0..6]\n  MdxFlowExpression value=\"a{b}\" [0..6]\n",
        ),
    ] {
        assert_eq!(tree(source, mdx_options()), expected, "for {source:?}");
    }
}

#[test]
fn definition_lists_keep_their_shape() {
    // The window the term scan records must not swallow the item that does
    // start after it.
    assert_eq!(
        render(
            "term\n: body\nlazy one\nlazy two\n\npara\n\n: x\n",
            definition_options()
        ),
        "<dl class=\"ox-definition-list\">\n<dt>term</dt>\n\
         <dd>body\nlazy one\nlazy two</dd>\n<dt>para</dt>\n<dd>x</dd>\n</dl>"
    );
    assert_eq!(
        render("term\n: body\n\nnext\n: also\n", definition_options()),
        "<dl class=\"ox-definition-list\">\n<dt>term</dt>\n<dd>body</dd>\n\
         <dt>next</dt>\n<dd>also</dd>\n</dl>"
    );
    assert_eq!(
        render("lazy only\nmore lazy\n\npara\n", definition_options()),
        "<p>lazy only\nmore lazy</p>\n<p>para</p>"
    );
}
