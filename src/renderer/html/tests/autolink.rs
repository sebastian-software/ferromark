use crate::allocator::Allocator;
use crate::ast::Node;
use crate::parser::Parser;
use crate::renderer::html::escape::{write_escaped_into, write_url_escaped_into};
use crate::renderer::html::{HtmlRenderer, HtmlRendererOptions, find_autolink_ranges};

#[test]
fn test_autolink_enabled_by_default() {
    let allocator = Allocator::new();
    let doc = Parser::new(&allocator, "see http://example.com here")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::new();
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_can_be_disabled() {
    let allocator = Allocator::new();
    let doc = Parser::new(&allocator, "see http://example.com here")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: false,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_basic_http_and_https() {
    let allocator = Allocator::new();
    let doc = Parser::new(&allocator, "see http://example.com and https://example.org")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_target_blank_can_be_disabled() {
    let allocator = Allocator::new();
    let doc = Parser::new(&allocator, "go to https://example.com now")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        autolink_target_blank: false,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_strips_trailing_punctuation() {
    let allocator = Allocator::new();
    let doc = Parser::new(
        &allocator,
        "find it at https://example.com. or (https://example.org) maybe",
    )
    .parse()
    .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_word_boundary_required() {
    let allocator = Allocator::new();
    // "shttp://x" must not match — the prefix is glued to a word char.
    let doc = Parser::new(&allocator, "shttp://x and http://y")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_custom_pattern_registration() {
    let allocator = Allocator::new();
    let doc = Parser::new(&allocator, "email mailto:foo@example.com please")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        autolink_patterns: vec!["mailto:".into()].into(),
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_many_patterns_uses_table_fallback() {
    // Five patterns with five distinct leading letters exceed the
    // three-needle SIMD fast path, exercising the `FirstByteIndex`
    // lookup-table fallback. All schemes must still autolink.
    let allocator = Allocator::new();
    let doc = Parser::new(
        &allocator,
        "a http://h.test b ftp://f.test c mailto:m@x d tel:123 e ssh://s.test f",
    )
    .parse()
    .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        autolink_patterns: vec![
            "http://".into(),
            "ftp://".into(),
            "mailto:".into(),
            "tel:".into(),
            "ssh://".into(),
        ]
        .into(),
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_does_not_nest_inside_existing_link() {
    let allocator = Allocator::new();
    // The text inside the explicit markdown link contains a URL — the
    // builtin must not wrap that URL in a second <a>.
    let doc = Parser::new(&allocator, "[visit https://example.com here](/page)")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    assert_eq!(html.matches("<a ").count(), 1, "nested anchor in: {html}");
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_escapes_query_string_safely() {
    let allocator = Allocator::new();
    // `&` inside the URL must be escaped both as href and as visible
    // text — otherwise the output would be parser-ambiguous HTML.
    let doc = Parser::new(&allocator, "see http://a.test/?q=foo&r=bar now")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_prose_full_of_candidate_first_bytes_stays_plain() {
    let allocator = Allocator::new();
    // Every `h` here hits the first-byte index; the second-byte filter
    // must reject them all without producing links (and without panicking
    // when the candidate is the last byte of the text).
    let doc = Parser::new(&allocator, "the theory holds hereabouts, hush; ends with h")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    assert!(!html.contains("<a "), "unexpected link in: {html}");
}

#[test]
fn test_autolink_uppercase_prefix_still_matches_through_filter() {
    let allocator = Allocator::new();
    let doc = Parser::new(&allocator, "loud HTTPS://CAPS.test here")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    assert_eq!(
        html.matches("<a ").count(),
        1,
        "missing uppercase autolink in: {html}"
    );
}

#[test]
fn test_autolink_conflicting_second_bytes_disable_the_filter() {
    let allocator = Allocator::new();
    // Two patterns share the first byte but disagree on the second; the
    // filter must fall back to full prefix checks so both still match.
    let doc = Parser::new(&allocator, "a http://one.test b hxxp://two.test c")
        .parse()
        .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        autolink_patterns: vec!["http://".into(), "hxxp://".into()].into(),
        ..Default::default()
    });
    let html = renderer.render(&doc);
    assert_eq!(
        html.matches("<a ").count(),
        2,
        "expected both schemes in: {html}"
    );
}

#[test]
fn test_autolink_single_byte_pattern_bypasses_the_filter() {
    let allocator = Allocator::new();
    // A one-byte pattern has no second byte to filter on; candidates must
    // go straight to the prefix check.
    let doc = Parser::new(&allocator, "go htail now").parse().unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        autolink_patterns: vec!["h".into()].into(),
        ..Default::default()
    });
    let html = renderer.render(&doc);
    assert_eq!(
        html.matches("<a ").count(),
        1,
        "single-byte pattern should link in: {html}"
    );
}

#[test]
fn default_gate_requires_colon_slash_slash() {
    use super::super::autolink::FirstByteIndex;

    let index = FirstByteIndex::from_patterns(&["http://", "https://"]);
    assert!(!index.may_match(b"Note: Listing 3-2: foo"));
    assert!(!index.may_match(b"no colons here"));
    assert!(index.may_match(b"see http://example.com"));
    assert!(index.may_match(b"://bare"));
}

/// The first-byte index is built once per renderer rather than once per
/// render, so every entry point that used to rebuild it must still see the
/// same index: plain renders, reused renderers, committed and provisional
/// fragments, and renderers that have been reset in between.
#[test]
fn autolink_index_survives_reuse_fragments_and_resets() {
    let allocator = Allocator::new();
    let sources = [
        "see http://example.com here",
        "> [!NOTE]\n> body http://example.com\n\nafter http://example.org\n",
        "[visit https://example.com here](/page) then https://example.org\n",
        "no urls at all",
        "email mailto:foo@example.com and http://example.com",
        "",
    ];
    let option_sets = [
        HtmlRendererOptions::default(),
        HtmlRendererOptions {
            autolink_urls: false,
            ..Default::default()
        },
        HtmlRendererOptions {
            autolink_patterns: vec!["mailto:".into()].into(),
            ..Default::default()
        },
        // An empty pattern list leaves the renderer without an index at all.
        HtmlRendererOptions {
            autolink_patterns: Vec::new().into(),
            ..Default::default()
        },
        // Five distinct leading bytes fall back to the lookup table.
        HtmlRendererOptions {
            autolink_patterns: vec![
                "http://".into(),
                "ftp://".into(),
                "mailto:".into(),
                "tel:".into(),
                "ssh://".into(),
            ]
            .into(),
            ..Default::default()
        },
    ];

    let documents: Vec<_> = sources
        .iter()
        .map(|source| Parser::new(&allocator, source).parse().unwrap())
        .collect();

    for options in option_sets {
        let expected: Vec<String> = documents
            .iter()
            .map(|document| HtmlRenderer::with_options(options.clone()).render(document))
            .collect();

        let mut reused = HtmlRenderer::with_options(options.clone());
        let mut reset_between = HtmlRenderer::with_options(options.clone());
        let mut fragments = HtmlRenderer::with_options(options.clone());
        // Two passes so the second one runs against fully warmed state.
        for _ in 0..2 {
            for (document, expected) in documents.iter().zip(&expected) {
                assert_eq!(reused.render_borrowed(document), expected.as_str());

                reset_between.reset_incremental_state();
                assert_eq!(&reset_between.render(document), expected);

                fragments.reset_incremental_state();
                assert_eq!(&fragments.render_provisional_fragment(document), expected);
                fragments.reset_incremental_state();
                assert_eq!(&fragments.render_incremental_fragment(document), expected);
            }
        }
    }
}

/// Callout bodies suppress autolinking by taking the renderer's index for the
/// duration of the body. With the index now owned by the renderer rather than
/// rebuilt per render, the restore has to bring it back for the rest of the
/// document and for every later render.
#[test]
fn callout_suppression_returns_the_shared_autolink_index() {
    let allocator = Allocator::new();
    let doc = Parser::new(
        &allocator,
        "> [!NOTE]\n> body http://example.com\n\nafter http://example.org\n",
    )
    .parse()
    .unwrap();
    let mut renderer = HtmlRenderer::new();
    for _ in 0..3 {
        let html = renderer.render(&doc);
        assert_eq!(html.matches("<a ").count(), 1, "{html}");
        assert!(html.contains("href=\"http://example.org\""), "{html}");
        assert!(!html.contains("href=\"http://example.com\""), "{html}");
    }
}

#[test]
fn test_autolink_stops_at_cjk_sentence_punctuation() {
    let allocator = Allocator::new();
    let doc = Parser::new(
        &allocator,
        "句点直後: https://example.com/foo。次の文。\n\n読点: https://example.com/qux、続き。\n\n全角括弧: 全角（https://example.com/baz）です。",
    )
    .parse()
    .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

#[test]
fn test_autolink_keeps_non_ascii_iri_paths() {
    let allocator = Allocator::new();
    let doc = Parser::new(
        &allocator,
        "IRI: https://ja.wikipedia.org/wiki/日本語 です。",
    )
    .parse()
    .unwrap();
    let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
        autolink_urls: true,
        ..Default::default()
    });
    let html = renderer.render(&doc);
    insta::assert_snapshot!(html);
}

/// What the renderer writes for one text node, built from the public matcher:
/// find the ranges first, then write the text around them.
fn reference_text(text: &str) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    for range in find_autolink_ranges(text, &["http://", "https://"]) {
        write_escaped_into(&mut out, &text[cursor..range.start]);
        let url = &text[range.clone()];
        out.push_str("<a href=\"");
        write_url_escaped_into(&mut out, url);
        out.push_str("\" target=\"_blank\" rel=\"noopener noreferrer\">");
        write_escaped_into(&mut out, url);
        out.push_str("</a>");
        cursor = range.end;
    }
    write_escaped_into(&mut out, &text[cursor..]);
    out
}

#[test]
fn links_found_while_escaping_match_the_standalone_matcher() {
    // The escaper has written everything in front of `://` by the time it is
    // found, including the `http` that belongs to the link. Random sequences
    // of these pieces put schemes at the start of a node, behind other
    // schemes, behind word characters and replacements, and at its end.
    const PIECES: [&str; 24] = [
        "http://",
        "https://",
        "http",
        "https",
        "HTTP",
        "hTTps",
        "ftp",
        "h",
        "s",
        "://",
        "://",
        "://",
        ":",
        "/",
        ".",
        "example.com",
        "x",
        " ",
        "(",
        ")",
        "'",
        "é",
        "。",
        "ordinary words in between ",
    ];
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut links = 0;
    let mut renderer = HtmlRenderer::new();
    for round in 0..10_000 {
        let mut source = String::new();
        for _ in 0..1 + round % 12 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            source.push_str(PIECES[(state % PIECES.len() as u64) as usize]);
        }
        let allocator = Allocator::new();
        let doc = Parser::new(&allocator, &source).parse().unwrap();
        let mut expected = String::new();
        for block in &doc.children {
            let Node::Paragraph(paragraph) = block else {
                panic!("{source:?} is not a paragraph");
            };
            expected.push_str("<p>");
            for inline in &paragraph.children {
                let Node::Text(text) = inline else {
                    panic!("{source:?} is not plain text");
                };
                expected.push_str(&reference_text(text.value));
            }
            expected.push_str("</p>\n");
        }
        links += expected.matches("<a ").count();
        assert_eq!(renderer.render(&doc), expected, "{source:?}");
    }
    assert!(links > 2_000, "only {links} links");
}
