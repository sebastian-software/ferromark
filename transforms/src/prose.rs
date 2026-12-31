//! Shared traversal of prose-bearing block and inline AST children.

use ferromark::ast::{Document, Node, Span};

use crate::{BoxError, TextRun, TransformContext};

pub type NodeList<'arena> = ferromark::allocator::Vec<'arena, Node<'arena>>;

/// Visits each prose-bearing sibling list, then its nested block or inline lists.
pub fn visit_document_prose<'arena, F>(
    document: &mut Document<'arena>,
    context: &TransformContext<'arena>,
    visit_link_labels: bool,
    visit_text_runs: &mut F,
) -> Result<(), BoxError>
where
    F: FnMut(&mut NodeList<'arena>, &TransformContext<'arena>, &[Span]) -> Result<(), BoxError>,
{
    let raw_html_spans = raw_html_text_spans(document, visit_link_labels);
    visit_block_children(
        &mut document.children,
        context,
        visit_link_labels,
        &raw_html_spans,
        visit_text_runs,
    )
}

pub fn is_in_raw_html(run: &TextRun<'_, '_>, raw_html_spans: &[Span]) -> bool {
    if raw_html_spans.is_empty() {
        return false;
    }
    let run_span = run.source_span();
    !run_span.is_empty() && overlaps_any(run_span, raw_html_spans)
}

fn visit_block_children<'arena, F>(
    nodes: &mut NodeList<'arena>,
    context: &TransformContext<'arena>,
    visit_link_labels: bool,
    raw_html_spans: &[Span],
    visit_text_runs: &mut F,
) -> Result<(), BoxError>
where
    F: FnMut(&mut NodeList<'arena>, &TransformContext<'arena>, &[Span]) -> Result<(), BoxError>,
{
    visit_text_runs(nodes, context, raw_html_spans)?;

    for node in nodes {
        match node {
            Node::Span(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Paragraph(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Heading(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::BlockQuote(node) => {
                visit_block_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::List(node) => {
                for item in &mut node.children {
                    visit_block_children(
                        &mut item.children,
                        context,
                        visit_link_labels,
                        raw_html_spans,
                        visit_text_runs,
                    )?;
                }
            }
            Node::ListItem(node) => {
                visit_block_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Table(node) => {
                if let Some(attributes) = &mut node.attributes {
                    visit_inline_children(
                        &mut attributes.caption,
                        context,
                        visit_link_labels,
                        raw_html_spans,
                        visit_text_runs,
                    )?;
                }
                for row in &mut node.children {
                    for cell in &mut row.children {
                        visit_inline_children(
                            &mut cell.children,
                            context,
                            visit_link_labels,
                            raw_html_spans,
                            visit_text_runs,
                        )?;
                    }
                }
            }
            Node::Figure(node) => {
                if let Node::BlockQuote(quote) = &mut node.content {
                    visit_block_children(
                        &mut quote.children,
                        context,
                        visit_link_labels,
                        raw_html_spans,
                        visit_text_runs,
                    )?;
                }
                visit_inline_children(
                    &mut node.caption,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::DefinitionList(node) => {
                visit_block_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::DefinitionListTerm(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::DefinitionListDefinition(node) => {
                visit_block_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::FootnoteDefinition(node) => {
                visit_block_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::MdxJsxFlowElement(node) => {
                visit_block_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Insertion(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Emphasis(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Strong(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Highlight(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Delete(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Superscript(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Subscript(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::MdxJsxTextElement(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Link(node) if visit_link_labels && !is_url_label(node.url, &node.children) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::ThematicBreak(_)
            | Node::CodeBlock(_)
            | Node::MathBlock(_)
            | Node::Html(_)
            | Node::Text(_)
            | Node::InlineCode(_)
            | Node::InlineMath(_)
            | Node::Break(_)
            | Node::Link(_)
            | Node::Image(_)
            | Node::FootnoteReference(_)
            | Node::Definition(_)
            | Node::MdxjsEsm(_)
            | Node::MdxFlowExpression(_)
            | Node::MdxTextExpression(_) => {}
        }
    }

    Ok(())
}

fn visit_inline_children<'arena, F>(
    nodes: &mut NodeList<'arena>,
    context: &TransformContext<'arena>,
    visit_link_labels: bool,
    raw_html_spans: &[Span],
    visit_text_runs: &mut F,
) -> Result<(), BoxError>
where
    F: FnMut(&mut NodeList<'arena>, &TransformContext<'arena>, &[Span]) -> Result<(), BoxError>,
{
    visit_text_runs(nodes, context, raw_html_spans)?;

    for node in nodes {
        match node {
            Node::Span(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Emphasis(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Strong(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Highlight(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Delete(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Insertion(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Superscript(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Subscript(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::MdxJsxTextElement(node) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::Link(node) if visit_link_labels && !is_url_label(node.url, &node.children) => {
                visit_inline_children(
                    &mut node.children,
                    context,
                    visit_link_labels,
                    raw_html_spans,
                    visit_text_runs,
                )?;
            }
            Node::ThematicBreak(_)
            | Node::Paragraph(_)
            | Node::Heading(_)
            | Node::BlockQuote(_)
            | Node::List(_)
            | Node::ListItem(_)
            | Node::CodeBlock(_)
            | Node::MathBlock(_)
            | Node::Html(_)
            | Node::Text(_)
            | Node::InlineCode(_)
            | Node::InlineMath(_)
            | Node::Break(_)
            | Node::Link(_)
            | Node::Image(_)
            | Node::Table(_)
            | Node::Figure(_)
            | Node::DefinitionList(_)
            | Node::DefinitionListTerm(_)
            | Node::DefinitionListDefinition(_)
            | Node::FootnoteReference(_)
            | Node::Definition(_)
            | Node::FootnoteDefinition(_)
            | Node::MdxJsxFlowElement(_)
            | Node::MdxjsEsm(_)
            | Node::MdxFlowExpression(_)
            | Node::MdxTextExpression(_) => {}
        }
    }

    Ok(())
}

pub fn raw_html_text_spans(document: &Document<'_>, visit_link_labels: bool) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut open_tags = Vec::new();
    collect_raw_html_text_spans(
        &document.children,
        visit_link_labels,
        &mut open_tags,
        &mut spans,
    );
    normalize_spans(&mut spans);
    spans
}

/// Sorts `spans` and merges overlapping ones, as [`overlaps_any`] requires.
///
/// Parsed text already arrives in source order and disjoint. Table captions,
/// figure captions and trees rewritten by an earlier pass may not.
fn normalize_spans(spans: &mut Vec<Span>) {
    if spans.is_sorted_by(|left, right| left.end <= right.start) {
        return;
    }
    spans.sort_unstable_by_key(|span| span.start);
    spans.dedup_by(|next, kept| {
        let overlaps = next.start < kept.end;
        if overlaps {
            kept.end = kept.end.max(next.end);
        }
        overlaps
    });
}

/// Whether `span` overlaps one of `spans`, the sorted and disjoint result of
/// [`raw_html_text_spans`].
///
/// Every text run asks this, so a linear search is quadratic in a document
/// with inline HTML throughout.
pub fn overlaps_any(span: Span, spans: &[Span]) -> bool {
    let candidate = spans.partition_point(|other| other.end <= span.start);
    spans
        .get(candidate)
        .is_some_and(|other| other.start < span.end)
}

fn collect_scoped_raw_html_text_spans(
    nodes: &[Node<'_>],
    visit_link_labels: bool,
    spans: &mut Vec<Span>,
) {
    // Inline raw HTML tags are scoped to one inline container so an unclosed
    // tag in one paragraph, heading, or table cell cannot disable transforms
    // across the rest of the document.
    let mut open_tags = Vec::new();
    collect_raw_html_text_spans(nodes, visit_link_labels, &mut open_tags, spans);
}

fn collect_raw_html_text_spans<'arena>(
    nodes: &[Node<'arena>],
    visit_link_labels: bool,
    open_tags: &mut Vec<&'arena str>,
    spans: &mut Vec<Span>,
) {
    for node in nodes {
        match node {
            Node::Span(node) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::Text(text) => {
                if !open_tags.is_empty() && !text.span.is_empty() {
                    spans.push(text.span);
                }
            }
            Node::Html(html) => update_open_html_tags(html.value, open_tags),
            Node::Paragraph(node) => {
                collect_scoped_raw_html_text_spans(&node.children, visit_link_labels, spans);
            }
            Node::Heading(node) => {
                collect_scoped_raw_html_text_spans(&node.children, visit_link_labels, spans);
            }
            Node::BlockQuote(node) => {
                collect_scoped_raw_html_text_spans(&node.children, visit_link_labels, spans);
            }
            Node::List(node) => {
                for item in &node.children {
                    collect_scoped_raw_html_text_spans(&item.children, visit_link_labels, spans);
                }
            }
            Node::ListItem(node) => {
                collect_scoped_raw_html_text_spans(&node.children, visit_link_labels, spans);
            }
            Node::Table(node) => {
                if let Some(attributes) = &node.attributes {
                    collect_scoped_raw_html_text_spans(
                        &attributes.caption,
                        visit_link_labels,
                        spans,
                    );
                }
                for row in &node.children {
                    for cell in &row.children {
                        collect_scoped_raw_html_text_spans(
                            &cell.children,
                            visit_link_labels,
                            spans,
                        );
                    }
                }
            }
            Node::Figure(node) => {
                collect_scoped_raw_html_text_spans(
                    std::slice::from_ref(&node.content),
                    visit_link_labels,
                    spans,
                );
                collect_scoped_raw_html_text_spans(&node.caption, visit_link_labels, spans);
            }
            Node::DefinitionList(node) => {
                collect_scoped_raw_html_text_spans(&node.children, visit_link_labels, spans);
            }
            Node::DefinitionListTerm(node) => {
                collect_scoped_raw_html_text_spans(&node.children, visit_link_labels, spans);
            }
            Node::DefinitionListDefinition(node) => {
                collect_scoped_raw_html_text_spans(&node.children, visit_link_labels, spans);
            }
            Node::FootnoteDefinition(node) => {
                collect_scoped_raw_html_text_spans(&node.children, visit_link_labels, spans);
            }
            Node::MdxJsxFlowElement(node) => {
                collect_scoped_raw_html_text_spans(&node.children, visit_link_labels, spans);
            }
            Node::Emphasis(node) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::Strong(node) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::Highlight(node) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::Delete(node) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::Insertion(node) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::Superscript(node) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::Subscript(node) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::MdxJsxTextElement(node) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::Link(node) if visit_link_labels && !is_url_label(node.url, &node.children) => {
                collect_raw_html_text_spans(&node.children, visit_link_labels, open_tags, spans);
            }
            Node::ThematicBreak(_)
            | Node::CodeBlock(_)
            | Node::MathBlock(_)
            | Node::InlineCode(_)
            | Node::InlineMath(_)
            | Node::Break(_)
            | Node::Link(_)
            | Node::Image(_)
            | Node::FootnoteReference(_)
            | Node::Definition(_)
            | Node::MdxjsEsm(_)
            | Node::MdxFlowExpression(_)
            | Node::MdxTextExpression(_) => {}
        }
    }
}

fn update_open_html_tags<'arena>(value: &'arena str, open_tags: &mut Vec<&'arena str>) {
    // Block HTML nodes contain whole lines or whole blocks, not a single
    // inline tag. Their contents are already opaque Html nodes in the AST.
    if value.ends_with('\n') {
        return;
    }
    let Some(tag) = parse_html_tag(value) else {
        return;
    };
    if tag.closing {
        if let Some(index) = open_tags
            .iter()
            .rposition(|open| open.eq_ignore_ascii_case(tag.name))
        {
            open_tags.truncate(index);
        }
    } else if !tag.self_closing && !is_void_html_tag(tag.name) {
        open_tags.push(tag.name);
    }
}

struct HtmlTag<'a> {
    name: &'a str,
    closing: bool,
    self_closing: bool,
}

fn parse_html_tag(value: &str) -> Option<HtmlTag<'_>> {
    if !value.starts_with('<') || !value.ends_with('>') {
        return None;
    }
    let closing = value.starts_with("</");
    let start = if closing { 2 } else { 1 };
    let bytes = value.as_bytes();
    let mut end = start;
    while bytes
        .get(end)
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
    {
        end += 1;
    }
    if end == start {
        return None;
    }
    Some(HtmlTag {
        name: &value[start..end],
        closing,
        self_closing: !closing && value[..value.len() - 1].trim_end().ends_with('/'),
    })
}

fn is_void_html_tag(name: &str) -> bool {
    match name.len() {
        2 => name.eq_ignore_ascii_case("br") || name.eq_ignore_ascii_case("hr"),
        3 => {
            name.eq_ignore_ascii_case("col")
                || name.eq_ignore_ascii_case("img")
                || name.eq_ignore_ascii_case("wbr")
        }
        4 => {
            name.eq_ignore_ascii_case("area")
                || name.eq_ignore_ascii_case("base")
                || name.eq_ignore_ascii_case("link")
                || name.eq_ignore_ascii_case("meta")
        }
        5 => {
            name.eq_ignore_ascii_case("embed")
                || name.eq_ignore_ascii_case("input")
                || name.eq_ignore_ascii_case("param")
                || name.eq_ignore_ascii_case("track")
        }
        6 => name.eq_ignore_ascii_case("source"),
        _ => false,
    }
}

fn is_url_label(url: &str, children: &[Node<'_>]) -> bool {
    matches!(children, [Node::Text(text)] if text.value == url)
}

#[cfg(test)]
mod tests {
    use super::{Span, normalize_spans, overlaps_any};

    #[test]
    fn overlap_search_matches_a_scan_of_the_collected_spans() {
        let collected: [&[(u32, u32)]; 7] = [
            &[],
            &[(3, 5)],
            &[(0, 2), (2, 4), (7, 9)],
            // Out of order, as a caption visited before its rows.
            &[(8, 11), (1, 3), (4, 6)],
            // Overlapping and nested, as a custom pass may leave them.
            &[(2, 9), (3, 4), (8, 12)],
            &[(5, 6), (5, 9), (0, 1)],
            &[(1, 4), (1, 4)],
        ];
        for spans in collected {
            let original: Vec<_> = spans.iter().map(|&(a, b)| Span::new(a, b)).collect();
            let mut normalized = original.clone();
            normalize_spans(&mut normalized);
            assert!(normalized.is_sorted_by(|a, b| a.end <= b.start));
            for start in 0..14 {
                for end in start..14 {
                    let expected = original
                        .iter()
                        .any(|span| start < span.end && span.start < end);
                    assert_eq!(
                        overlaps_any(Span::new(start, end), &normalized),
                        expected,
                        "{start}..{end} in {spans:?}"
                    );
                }
            }
        }
    }
}
