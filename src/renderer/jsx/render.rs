//! Direct AST-to-JSX renderer.

use std::collections::BTreeMap;

use crate::ast::{
    AlignKind, Attribute, BlockQuote, CodeBlock, DefinitionList, DefinitionListDefinition,
    DefinitionListTerm, Document, Figure, FootnoteDefinition, FootnoteReference, Heading, Html,
    Image, InlineSpan, Link, List, ListItem, MathBlock, MdxJsxAttributeEntry, MdxJsxAttributeValue,
    MdxJsxFlowElement, MdxJsxTextElement, Node, Paragraph, Span, Table, TableRow, ThematicBreak,
};
use crate::callout::{CalloutKind, detect_callout};
use crate::outline::OutlineEntry;
use crate::renderer::{
    HeadingIdPlanner, JsxRendererOptions, JsxSourceMapping, map_heading_level, slugify_heading,
};

use super::code_metadata::{CodeBlockMetadata, parse_code_block_metadata};
use super::heading_text::heading_text;
use super::line_index::LineIndex;
use super::{
    JsxCodeBlock, JsxCodeBlockInput, JsxCodeBlockRenderOutput, JsxModuleSource, JsxOutput,
    JsxRenderHooks,
};

pub(super) fn render_code_block(
    code: &str,
    language: Option<&str>,
    meta: Option<&str>,
    options: &JsxRendererOptions,
    hooks: &mut dyn JsxRenderHooks,
) -> JsxCodeBlockRenderOutput {
    let code_block = CodeBlock {
        lang: language,
        meta,
        value: code,
        span: Span::new(0, 0),
    };
    let mut renderer = Renderer::new("", options, hooks);
    let metadata = renderer.render_code_block_inner(&code_block, true);
    JsxCodeBlockRenderOutput {
        jsx: renderer.output.body,
        language: metadata.language,
        title: metadata.title,
        label: metadata.label,
        line_numbers: metadata.line_number_start.is_some(),
    }
}

/// Converts trusted HTML, including inline SVG, to JSX source.
///
/// The conversion follows the rules for authored raw HTML in a JSX document:
/// text is emitted as string expressions, HTML comments become JSX comments,
/// HTML attribute names are mapped to their JSX spelling, and SVG attribute
/// names keep their case, with hyphenated and namespaced names camel-cased.
/// It does not sanitize the input; pass only trusted application output.
pub fn html_to_jsx(html: &str) -> String {
    let options = JsxRendererOptions::default();
    let mut hooks = super::NoJsxRenderHooks;
    let mut renderer = Renderer::new("", &options, &mut hooks);
    renderer.write_raw_html(html);
    renderer.output.body
}

pub(super) fn render_document(
    document: &Document<'_>,
    source: &str,
    options: &JsxRendererOptions,
    hooks: &mut dyn JsxRenderHooks,
) -> JsxOutput {
    render_document_with_references(document, source, options, hooks).0
}

/// Renders a document and also returns each component reference with its full
/// member path, such as `ui.Badge`, in first-reference order. Module assembly
/// needs the path; [`JsxOutput::components`] holds only the root identifiers.
pub(super) fn render_document_with_references(
    document: &Document<'_>,
    source: &str,
    options: &JsxRendererOptions,
    hooks: &mut dyn JsxRenderHooks,
) -> (JsxOutput, Vec<String>) {
    let mut renderer = Renderer::new(source, options, hooks);
    renderer.push("<>\n");
    let mut considered_first_h1 = false;
    for child in &document.children {
        if let Node::Heading(heading) = child
            && heading.depth == 1
            && !considered_first_h1
        {
            considered_first_h1 = true;
            if let Some(title) = options
                .omit_title_heading
                .as_deref()
                .map(str::trim)
                .filter(|title| !title.is_empty())
                && heading_text(&heading.children).trim() == title
            {
                renderer.output.omitted_title_heading = Some(heading.span);
                continue;
            }
        }
        renderer.render_node(child);
    }
    renderer.push("</>");
    (renderer.output, renderer.references)
}

/// Takes the hooks as a trait object: they run only for code blocks, and this
/// way the renderer exists once, in this crate, for every hook type.
struct Renderer<'a, 'options, 'hooks> {
    source: &'a str,
    line_index: LineIndex<'a>,
    options: &'options JsxRendererOptions,
    hooks: &'hooks mut dyn JsxRenderHooks,
    output: JsxOutput,
    references: Vec<String>,
    seen_tags: Vec<&'static str>,
    generated_line: u32,
    generated_column: u32,
    generated_previous_cr: bool,
    id_planner: HeadingIdPlanner,
    footnote_targets: BTreeMap<String, String>,
    footnote_reference_ids: BTreeMap<String, String>,
    footnote_reference_counts: BTreeMap<String, usize>,
    raw_text_element: Option<String>,
    inline_context_depth: usize,
}

impl<'a, 'options, 'hooks> Renderer<'a, 'options, 'hooks> {
    fn new(
        source: &'a str,
        options: &'options JsxRendererOptions,
        hooks: &'hooks mut dyn JsxRenderHooks,
    ) -> Self {
        let mut output = JsxOutput::default();
        if !source.is_empty() {
            output.body.reserve(source.len().saturating_mul(2));
        }
        Self {
            source,
            line_index: LineIndex::new(source),
            options,
            hooks,
            output,
            references: Vec::new(),
            seen_tags: Vec::new(),
            generated_line: 0,
            generated_column: 0,
            generated_previous_cr: false,
            id_planner: HeadingIdPlanner::new(),
            footnote_targets: BTreeMap::new(),
            footnote_reference_ids: BTreeMap::new(),
            footnote_reference_counts: BTreeMap::new(),
            raw_text_element: None,
            inline_context_depth: 0,
        }
    }

    /// Appends generated markup: single-line ASCII, so the column advances by
    /// its length and nothing has to be scanned.
    #[inline]
    fn push_markup(&mut self, value: &'static str) {
        debug_assert!(value.is_ascii() && !value.contains(['\r', '\n']));
        self.output.body.push_str(value);
        self.generated_column = self.generated_column.saturating_add(value.len() as u32);
        self.generated_previous_cr = false;
    }

    /// Appends a generated line feed. One behind a carriage return ends no
    /// second line.
    fn push_newline(&mut self) {
        self.output.body.push('\n');
        if !self.generated_previous_cr {
            self.generated_line = self.generated_line.saturating_add(1);
            self.generated_column = 0;
        }
        self.generated_previous_cr = false;
    }

    fn push(&mut self, value: &str) {
        if value.is_empty() {
            return;
        }
        self.output.body.push_str(value);
        let bytes = value.as_bytes();
        if bytes.is_ascii() && memchr::memchr2(b'\r', b'\n', bytes).is_none() {
            self.generated_column = self.generated_column.saturating_add(bytes.len() as u32);
            self.generated_previous_cr = false;
            return;
        }
        for ch in value.chars() {
            match ch {
                '\r' => {
                    self.generated_line = self.generated_line.saturating_add(1);
                    self.generated_column = 0;
                    self.generated_previous_cr = true;
                }
                '\n' if self.generated_previous_cr => self.generated_previous_cr = false,
                '\n' => {
                    self.generated_line = self.generated_line.saturating_add(1);
                    self.generated_column = 0;
                    self.generated_previous_cr = false;
                }
                _ => {
                    self.generated_column =
                        self.generated_column.saturating_add(ch.len_utf16() as u32);
                    self.generated_previous_cr = false;
                }
            }
        }
    }

    /// Streams `value` escaped as JS string contents straight into
    /// `self.output.body` and returns the UTF-16 column count added.
    fn push_js_string_inner(&mut self, value: &str) -> u32 {
        let mut added_cols = 0u32;
        let bytes = value.as_bytes();
        let mut start = 0usize;
        let mut i = 0usize;
        while i < bytes.len() {
            let b = bytes[i];
            if !needs_js_escape_check(b) {
                i += plain_js_run_len(&bytes[i..]);
                continue;
            }
            if i > start {
                self.output.body.push_str(&value[start..i]);
                added_cols = added_cols.saturating_add((i - start) as u32);
            }
            if b < 0x80 {
                let esc: &str = match b {
                    b'"' => "\\\"",
                    b'\\' => "\\\\",
                    b'\n' => "\\n",
                    b'\r' => "\\r",
                    b'\t' => "\\t",
                    0x08 => "\\b",
                    0x0C => "\\f",
                    _ => {
                        use std::fmt::Write as _;
                        let _ = write!(self.output.body, "\\u{b:04x}");
                        added_cols = added_cols.saturating_add(6);
                        i += 1;
                        start = i;
                        continue;
                    }
                };
                self.output.body.push_str(esc);
                added_cols = added_cols.saturating_add(esc.len() as u32);
                i += 1;
            } else {
                let Some(ch) = value[i..].chars().next() else {
                    break;
                };
                let ch_len = ch.len_utf8();
                match ch {
                    '\u{2028}' => {
                        self.output.body.push_str("\\u2028");
                        added_cols = added_cols.saturating_add(6);
                    }
                    '\u{2029}' => {
                        self.output.body.push_str("\\u2029");
                        added_cols = added_cols.saturating_add(6);
                    }
                    ch if ch.is_control() => {
                        use std::fmt::Write as _;
                        let _ = write!(self.output.body, "\\u{:04x}", ch as u32);
                        added_cols = added_cols.saturating_add(6);
                    }
                    _ => {
                        self.output.body.push_str(&value[i..i + ch_len]);
                        added_cols = added_cols.saturating_add(ch.len_utf16() as u32);
                    }
                }
                i += ch_len;
            }
            start = i;
        }
        if start < bytes.len() {
            self.output.body.push_str(&value[start..]);
            added_cols = added_cols.saturating_add((bytes.len() - start) as u32);
        }
        added_cols
    }

    fn push_js_string(&mut self, value: &str) {
        self.output.body.reserve(value.len().saturating_add(2));
        self.output.body.push('"');
        let inner_cols = self.push_js_string_inner(value);
        self.output.body.push('"');
        self.generated_column = self
            .generated_column
            .saturating_add(inner_cols.saturating_add(2));
        self.generated_previous_cr = false;
    }

    fn push_string_child(&mut self, value: &str) {
        self.push_markup("{");
        self.push_js_string(value);
        self.push_markup("}");
    }

    fn push_string_attribute(&mut self, name: &str, value: &str) {
        self.push_markup(" ");
        self.push(name);
        self.push_markup("={");
        self.push_js_string(value);
        self.push_markup("}");
    }

    fn push_string_attribute_with_suffix(&mut self, name: &str, prefix: &str, suffix: &str) {
        self.push_markup(" ");
        self.push(name);
        self.push_markup("={");
        self.output
            .body
            .reserve(prefix.len().saturating_add(suffix.len()).saturating_add(2));
        self.output.body.push('"');
        let cols = self
            .push_js_string_inner(prefix)
            .saturating_add(self.push_js_string_inner(suffix));
        self.output.body.push('"');
        self.generated_column = self.generated_column.saturating_add(cols.saturating_add(2));
        self.generated_previous_cr = false;
        self.push_markup("}");
    }

    fn push_boolean_attribute(&mut self, name: &str, value: bool) {
        self.push_markup(" ");
        self.push(name);
        self.push_markup("={");
        self.push(if value { "true}" } else { "false}" });
    }

    fn add_mapping(&mut self, span: Span) {
        self.add_mapping_at(span.start as usize);
    }

    fn add_mapping_at(&mut self, source_offset: usize) {
        let (source_line, source_column) = self.line_index.position(source_offset);
        self.output.mappings.push(JsxSourceMapping {
            generated_line: self.generated_line,
            generated_column: self.generated_column,
            source_line,
            source_column,
        });
    }

    fn push_source(&mut self, value: &str, source_offset: usize) {
        let mut cursor = 0usize;
        self.add_mapping_at(source_offset);
        while cursor < value.len() {
            let next_line_break = value[cursor..]
                .char_indices()
                .find(|(_, ch)| matches!(ch, '\r' | '\n'));
            let Some((relative, ch)) = next_line_break else {
                self.push(&value[cursor..]);
                return;
            };
            let break_start = cursor + relative;
            if break_start > cursor {
                self.push(&value[cursor..break_start]);
            }
            let break_len = if ch == '\r' && value.as_bytes().get(break_start + 1) == Some(&b'\n') {
                2
            } else {
                ch.len_utf8()
            };
            self.push(&value[break_start..break_start + break_len]);
            cursor = break_start + break_len;
            self.add_mapping_at(source_offset.saturating_add(cursor));
        }
    }

    fn render_node(&mut self, node: &Node<'_>) {
        if let Node::MdxjsEsm(esm) = node {
            self.output.esm.push(JsxModuleSource {
                value: esm.value.to_owned(),
                span: esm.span,
            });
            return;
        }
        if matches!(node, Node::Definition(_)) {
            return;
        }

        self.add_mapping(node.span());
        let planned_id = if !matches!(node, Node::Heading(_)) {
            node.explicit_element_id()
                .map(|id| self.id_planner.plan(id))
        } else {
            None
        };

        match node {
            Node::Paragraph(value) => self.render_paragraph(value),
            Node::Heading(value) => self.render_heading(value),
            Node::ThematicBreak(value) => self.render_thematic_break(value),
            Node::BlockQuote(value) => self.render_block_quote(value),
            Node::List(value) => self.render_list(value),
            Node::ListItem(value) => self.render_list_item(value, false),
            Node::CodeBlock(value) => self.render_code_block(value),
            Node::MathBlock(value) => self.render_math_block(value),
            Node::Html(value) => self.render_html(value),
            Node::Table(value) => self.render_table(value, planned_id.as_deref()),
            Node::Figure(value) => self.render_figure(value, planned_id.as_deref()),
            Node::DefinitionList(value) => self.render_definition_list(value),
            Node::DefinitionListTerm(value) => self.render_definition_list_term(value),
            Node::DefinitionListDefinition(value) => self.render_definition_list_definition(value),
            Node::Text(value) => self.push_string_child(value.value),
            Node::Span(value) => self.render_span(value, planned_id.as_deref()),
            Node::Emphasis(value) => self.render_wrapped_inline("em", &value.children),
            Node::Strong(value) => self.render_wrapped_inline("strong", &value.children),
            Node::InlineCode(value) => self.render_inline_code(value.value),
            Node::InlineMath(value) => self.render_inline_math(value.value),
            Node::Break(_) => self.render_void("br"),
            Node::Link(value) => self.render_link(value, planned_id.as_deref()),
            Node::Image(value) => self.render_image(value, planned_id.as_deref()),
            Node::Highlight(value) => self.render_wrapped_inline("mark", &value.children),
            Node::Delete(value) => self.render_wrapped_inline("del", &value.children),
            Node::Insertion(value) => self.render_wrapped_inline("ins", &value.children),
            Node::Superscript(value) => self.render_wrapped_inline("sup", &value.children),
            Node::Subscript(value) => self.render_wrapped_inline("sub", &value.children),
            Node::FootnoteReference(value) => self.render_footnote_reference(value),
            Node::FootnoteDefinition(value) => self.render_footnote_definition(value),
            Node::MdxJsxFlowElement(value) => self.render_mdx_flow_element(value),
            Node::MdxJsxTextElement(value) => self.render_mdx_text_element(value),
            Node::MdxFlowExpression(value) => {
                self.push_markup("{");
                self.push_source(value.value, value.span.start.saturating_add(1) as usize);
                self.push_markup("}");
            }
            Node::MdxTextExpression(value) => {
                self.push_markup("{");
                self.push_source(value.value, value.span.start.saturating_add(1) as usize);
                self.push_markup("}");
            }
            Node::Definition(_) | Node::MdxjsEsm(_) => {}
        }
    }

    /// Lists an intrinsic element once. Nearly every call finds its tag by
    /// address; only a literal not seen before is compared by its text.
    fn record_generated_element(&mut self, tag: &'static str) {
        if self.seen_tags.iter().any(|seen| std::ptr::eq(*seen, tag)) {
            return;
        }
        self.seen_tags.push(tag);
        if !self.output.elements.iter().any(|element| element == tag) {
            self.output.elements.push(tag.to_owned());
        }
    }

    fn start_generated(&mut self, tag: &'static str) {
        self.record_generated_element(tag);
        self.push_markup("<");
        if let Some(prefix) = self
            .options
            .component_prefix
            .as_deref()
            .filter(|prefix| !prefix.is_empty())
        {
            self.push(prefix);
            self.push_markup(".");
        }
        self.push_markup(tag);
    }

    fn end_generated(&mut self, tag: &'static str) {
        self.push_markup("</");
        if let Some(prefix) = self
            .options
            .component_prefix
            .as_deref()
            .filter(|prefix| !prefix.is_empty())
        {
            self.push(prefix);
            self.push_markup(".");
        }
        self.push_markup(tag);
        self.push_markup(">");
    }

    fn render_void(&mut self, tag: &'static str) {
        self.start_generated(tag);
        self.push_markup(" />");
    }

    fn add_component(&mut self, name: &str) {
        let root = name.split('.').next().unwrap_or(name);
        let member = name.contains('.');
        let intrinsic = root.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
            || name.contains(['-', ':']);
        if root.is_empty() || (!member && intrinsic) {
            return;
        }
        if !self
            .output
            .components
            .iter()
            .any(|component| component == root)
        {
            self.output.components.push(root.to_owned());
        }
        if !self.references.iter().any(|reference| reference == name) {
            self.references.push(name.to_owned());
        }
    }

    fn render_paragraph(&mut self, paragraph: &Paragraph<'_>) {
        self.start_generated("p");
        self.push_markup(">");
        self.render_inline_children(&paragraph.children);
        self.end_generated("p");
        self.push_newline();
    }

    fn render_heading(&mut self, heading: &Heading<'_>) {
        let level = map_heading_level(heading.depth, self.options.heading_level_offset);
        let text = heading_text(&heading.children);
        let id = if self.options.heading_ids {
            let mut candidate = self.options.heading_id_prefix.clone();
            if let Some(explicit) = heading.explicit_id() {
                candidate.push_str(explicit);
            } else {
                candidate.push_str(&slugify_heading(&text));
            }
            Some(self.id_planner.plan(&candidate))
        } else {
            None
        };

        let tag = match level {
            1 => "h1",
            2 => "h2",
            3 => "h3",
            4 => "h4",
            5 => "h5",
            _ => "h6",
        };
        self.start_generated(tag);
        if let Some(id) = id.as_deref() {
            self.push_string_attribute("id", id);
        }
        let classes = heading.classes();
        if !classes.is_empty() {
            self.push_string_attribute("className", &classes.join(" "));
        }
        if let Some(attributes) = &heading.attributes {
            self.write_element_attributes(&attributes.values, &["id", "class", "className"]);
        }
        self.push_markup(">");
        self.output.headings.push(OutlineEntry {
            level,
            text,
            id,
            span: heading.span,
        });
        self.render_inline_children(&heading.children);
        self.end_generated(tag);
        self.push_newline();
    }

    fn render_thematic_break(&mut self, _break_node: &ThematicBreak) {
        self.render_void("hr");
        self.push_newline();
    }

    fn render_block_quote(&mut self, block_quote: &BlockQuote<'_>) {
        if self.options.callouts
            && let Some(Node::Paragraph(paragraph)) = block_quote.children.first()
            && let Some((kind, consumed)) = detect_callout(paragraph)
        {
            self.render_callout(kind, paragraph, consumed, &block_quote.children[1..]);
            return;
        }

        self.start_generated("blockquote");
        self.push_markup(">");
        self.push_newline();
        for child in &block_quote.children {
            self.render_node(child);
        }
        self.end_generated("blockquote");
        self.push_newline();
    }

    fn render_callout(
        &mut self,
        kind: CalloutKind,
        paragraph: &Paragraph<'_>,
        consumed: usize,
        remaining: &[Node<'_>],
    ) {
        let key = kind.class_name();
        let component = self.options.callout_components.get(key).map(String::as_str);
        if let Some(component) = component {
            self.add_component(component);
            self.push_markup("<");
            self.push(component);
            self.push_markup(" kind=");
            self.push_markup("{");
            self.push_js_string(key);
            self.push_markup("} title=");
            self.push_markup("{");
            self.push_js_string(kind.label());
            self.push_markup("}>");
        } else {
            self.start_generated("blockquote");
            self.push_string_attribute_with_suffix("className", "ox-callout ox-callout--", key);
            self.push_markup(">");
            self.push_newline();
            self.start_generated("p");
            self.push_string_attribute("className", "ox-callout-title");
            self.push_markup(">");
            self.push_string_child(kind.label());
            self.end_generated("p");
            self.push_newline();
        }

        if callout_paragraph_has_body(paragraph, consumed) {
            self.add_mapping(paragraph.span);
            if component.is_none() {
                self.start_generated("p");
                self.push_markup(">");
                self.render_callout_paragraph_body(paragraph, consumed);
                self.end_generated("p");
                self.push_newline();
            } else {
                self.render_callout_paragraph_body(paragraph, consumed);
            }
        }
        for child in remaining {
            self.render_node(child);
        }
        if let Some(component) = component {
            self.push_markup("</");
            self.push(component);
            self.push_markup(">");
        } else {
            self.end_generated("blockquote");
        }
        self.push_newline();
    }

    fn render_callout_paragraph_body(&mut self, paragraph: &Paragraph<'_>, consumed: usize) {
        let mut remaining = consumed;
        let mut before_body = true;
        for child in &paragraph.children {
            if let Node::Text(text) = child {
                let mut value = text.value;
                if remaining > 0 {
                    let skip = remaining.min(value.len());
                    value = &value[skip..];
                    remaining -= skip;
                }
                if before_body {
                    value = value.trim_start();
                }
                if value.is_empty() {
                    continue;
                }
                before_body = false;
                self.push_string_child(value);
            } else {
                before_body = false;
                self.render_node(child);
            }
        }
    }

    fn render_list(&mut self, list: &List<'_>) {
        let tag = if list.ordered { "ol" } else { "ul" };
        self.start_generated(tag);
        if let Some(start) = list.start.filter(|start| *start != 1)
            && list.ordered
        {
            self.push_markup(" start={");
            self.push(&start.to_string());
            self.push_markup("}");
        }
        self.push_markup(">");
        self.push_newline();
        let tight = !list.spread;
        for item in &list.children {
            self.render_list_item(item, tight);
        }
        self.end_generated(tag);
        self.push_newline();
    }

    fn render_list_item(&mut self, item: &ListItem<'_>, tight: bool) {
        self.start_generated("li");
        self.push_markup(">");
        if let Some(checked) = item.checked {
            self.start_generated("input");
            self.push_string_attribute("type", "checkbox");
            self.push_boolean_attribute("checked", checked);
            self.push_boolean_attribute("disabled", true);
            self.push_markup(" /> ");
        }
        for child in &item.children {
            if tight {
                if let Node::Paragraph(paragraph) = child {
                    self.add_mapping(paragraph.span);
                    self.render_inline_children(&paragraph.children);
                    continue;
                }
                if !self.output.body.ends_with('\n') {
                    self.push_newline();
                }
            }
            self.render_node(child);
        }
        self.end_generated("li");
        self.push_newline();
    }

    fn render_code_block(&mut self, code: &CodeBlock<'_>) {
        self.render_code_block_inner(code, false);
    }

    fn render_code_block_inner(
        &mut self,
        code: &CodeBlock<'_>,
        standalone: bool,
    ) -> CodeBlockMetadata {
        let input = JsxCodeBlockInput {
            code: code.value,
            language: code.lang,
            meta: code.meta,
            span: code.span,
        };
        let hooked = if standalone {
            None
        } else {
            self.hooks.render_code_block(input)
        };
        let metadata = parse_code_block_metadata(
            code.lang,
            code.meta,
            code.value,
            self.options.show_line_numbers,
        );
        let language_component = if !standalone && hooked.is_none() {
            metadata
                .language
                .as_deref()
                .and_then(|language| self.code_component_for(language))
        } else {
            None
        };
        let component = if !standalone && hooked.is_none() {
            language_component
                .clone()
                .or_else(|| self.options.code_block_component.clone())
        } else {
            None
        };
        let highlighted = if hooked.is_none() && (standalone || language_component.is_none()) {
            self.hooks.highlight_code_block(JsxCodeBlockInput {
                language: metadata.language.as_deref(),
                ..input
            })
        } else {
            None
        }
        .filter(|highlighted| is_valid_highlighted_code(highlighted, code.value));

        self.output.code_blocks.push(JsxCodeBlock {
            value: code.value.to_owned(),
            language: code.lang.map(str::to_owned),
            meta: code.meta.map(str::to_owned),
            span: code.span,
            component: component.clone(),
        });

        if let Some(snippet) = hooked {
            self.push(&snippet);
        } else if let Some(component) = language_component.as_deref() {
            self.add_component(component);
            self.push_markup("<");
            self.push(component);
            if let Some(language) = metadata.language.as_deref() {
                self.push_string_attribute("language", language);
            }
            if let Some(meta) = code.meta {
                self.push_string_attribute("meta", meta);
            }
            self.push_markup(">");
            self.push_string_child(code.value);
            self.push_markup("</");
            self.push(component);
            self.push_markup(">");
        } else {
            let global_component = component.as_deref();
            if let Some(component) = global_component {
                self.add_component(component);
                self.push_markup("<");
                self.push(component);
                self.push_string_attribute("code", code.value);
                if let Some(language) = metadata.language.as_deref() {
                    self.push_string_attribute("language", language);
                }
                if let Some(title) = metadata.title.as_deref() {
                    self.push_string_attribute("title", title);
                }
                if let Some(label) = metadata.label.as_deref() {
                    self.push_string_attribute("data-label", label);
                }
                self.push_boolean_attribute("lineNumbers", metadata.line_number_start.is_some());
                self.push_markup(">");
            }
            self.render_code_markup(
                code.value,
                metadata.language.as_deref(),
                &metadata,
                highlighted.as_ref(),
            );
            if let Some(component) = global_component {
                self.push_markup("</");
                self.push(component);
                self.push_markup(">");
            }
        }
        if !self.output.body.ends_with('\n') {
            self.push_newline();
        }
        metadata
    }

    fn code_component_for(&self, language: &str) -> Option<String> {
        self.options
            .code_block_components
            .get(language)
            .or_else(|| {
                let normalized = language.to_ascii_lowercase();
                self.options.code_block_components.get(&normalized)
            })
            .cloned()
    }

    fn render_code_markup(
        &mut self,
        code: &str,
        language: Option<&str>,
        metadata: &CodeBlockMetadata,
        highlighted: Option<&super::JsxHighlightedCodeBlock>,
    ) {
        let line_numbers = metadata.line_number_start.is_some();
        let has_ranges = metadata.highlighted_lines.iter().any(|selected| *selected);
        let has_metadata =
            line_numbers || has_ranges || metadata.title.is_some() || metadata.label.is_some();
        let wrap_lines = highlighted.is_some() || line_numbers || has_ranges;

        self.start_generated("pre");
        let mut classes = Vec::new();
        if highlighted.is_some() {
            classes.push("shiki");
        }
        if has_metadata {
            classes.push("ox-code-block");
        }
        if line_numbers {
            classes.push("ox-code-block--line-numbers");
            classes.push("line-numbers-mode");
        }
        if has_ranges {
            classes.push("ox-code-block--annotated");
            classes.push("has-highlighted");
        }
        if !classes.is_empty() {
            let classes = classes.join(" ");
            self.push_string_attribute("className", &classes);
        }
        if let Some(highlighted) = highlighted {
            self.write_highlight_colors(highlighted);
        }
        if let Some(title) = metadata.title.as_deref() {
            self.push_string_attribute("data-code-title", title);
        }
        if let Some(label) = metadata.label.as_deref() {
            self.push_string_attribute("data-label", label);
        }
        if let Some(line_number_start) = metadata.line_number_start {
            self.push_string_attribute("data-line-numbers", "true");
            self.push_string_attribute("data-line-number-start", &line_number_start.to_string());
        }
        self.push_markup(">");

        self.start_generated("code");
        if let Some(language) = language.filter(|language| !language.is_empty()) {
            self.push_string_attribute_with_suffix("className", "language-", language);
        }
        self.push_markup(">");
        if wrap_lines {
            let lines: Vec<&str> = code.split('\n').collect();
            for (index, line) in lines.iter().enumerate() {
                if index > 0 {
                    self.push_string_child("\n");
                }
                let mut line_classes = Vec::with_capacity(3);
                line_classes.push("line");
                if line_numbers || has_ranges {
                    line_classes.push("ox-code-line");
                }
                let highlighted_line = metadata
                    .highlighted_lines
                    .get(index)
                    .copied()
                    .unwrap_or(false);
                if highlighted_line {
                    line_classes.push("ox-code-line--highlight");
                    line_classes.push("highlighted");
                }
                self.start_generated("span");
                let classes = line_classes.join(" ");
                self.push_string_attribute("className", &classes);
                self.push_string_attribute("data-line", &(index + 1).to_string());
                if let Some(start) = metadata.line_number_start {
                    let number = start.saturating_add(index).to_string();
                    self.push_string_attribute("data-ln", &number);
                }
                self.push_markup(">");
                if let Some(fragment) = highlighted.and_then(|value| value.lines.get(index)) {
                    self.write_raw_html(fragment);
                } else {
                    self.push_string_child(line);
                }
                self.end_generated("span");
            }
        } else {
            self.push_string_child(code);
        }
        self.end_generated("code");
        self.end_generated("pre");
    }

    fn write_highlight_colors(&mut self, highlighted: &super::JsxHighlightedCodeBlock) {
        let has_colors = highlighted.foreground.is_some()
            || highlighted.background.is_some()
            || highlighted.dark_foreground.is_some()
            || highlighted.dark_background.is_some();
        if !has_colors {
            return;
        }
        self.push_markup(" style={{");
        let mut emitted = false;
        if let Some(foreground) = highlighted.foreground.as_deref() {
            self.write_jsx_style_property("color", foreground, &mut emitted);
        }
        if let Some(background) = highlighted.background.as_deref() {
            self.write_jsx_style_property("backgroundColor", background, &mut emitted);
        }
        if highlighted.dark_foreground.is_some() || highlighted.foreground.is_some() {
            if let Some(foreground) = highlighted.foreground.as_deref() {
                self.write_jsx_style_property("--shiki-light", foreground, &mut emitted);
            }
            if let Some(foreground) = highlighted.dark_foreground.as_deref() {
                self.write_jsx_style_property("--shiki-dark", foreground, &mut emitted);
            }
        }
        if highlighted.dark_background.is_some() || highlighted.background.is_some() {
            if let Some(background) = highlighted.background.as_deref() {
                self.write_jsx_style_property("--shiki-light-bg", background, &mut emitted);
            }
            if let Some(background) = highlighted.dark_background.as_deref() {
                self.write_jsx_style_property("--shiki-dark-bg", background, &mut emitted);
            }
        }
        self.push_markup("}}");
    }

    fn write_jsx_style_property(&mut self, name: &str, value: &str, emitted: &mut bool) {
        if *emitted {
            self.push_markup(", ");
        }
        if name.starts_with("--") {
            self.push_js_string(name);
        } else {
            self.push(name);
        }
        self.push_markup(": ");
        self.push_js_string(value);
        *emitted = true;
    }

    fn render_math_block(&mut self, math: &MathBlock<'_>) {
        self.start_generated("div");
        self.push_string_attribute("className", "ox-math ox-math-block");
        self.push_string_attribute("data-ox-tex", math.value);
        self.push_markup(">");
        self.start_generated("math");
        self.push_markup(" display={\"block\"}>");
        self.start_generated("mtext");
        self.push_markup(">");
        self.push_string_child(math.value);
        self.end_generated("mtext");
        self.end_generated("math");
        self.end_generated("div");
        self.push_newline();
    }

    fn render_html(&mut self, html: &Html<'_>) {
        self.write_raw_html(html.value);
        if self.inline_context_depth == 0
            && !html.value.ends_with('\n')
            && !self.output.body.ends_with('\n')
        {
            self.push_newline();
        }
    }

    fn write_raw_html(&mut self, raw: &str) {
        let bytes = raw.as_bytes();
        let mut cursor = 0usize;
        while cursor < bytes.len() {
            if let Some(tag) = self.raw_text_element.as_deref() {
                let closing = find_raw_text_closer(raw, cursor, tag);
                let end = closing.unwrap_or(bytes.len());
                if cursor < end {
                    let content = &raw[cursor..end];
                    let decoded = if matches!(tag, "script" | "style") {
                        content.to_owned()
                    } else {
                        decode_html_entities(content)
                    };
                    self.push_string_child(&decoded);
                    cursor = end;
                }
                if cursor == bytes.len() {
                    break;
                }
            }

            let Some(relative_open) = raw[cursor..].find('<') else {
                let tail = &raw[cursor..];
                if !tail.is_empty() {
                    self.push_string_child(&decode_html_entities(tail));
                }
                break;
            };
            let open = cursor + relative_open;
            if open > cursor {
                let text = &raw[cursor..open];
                let decoded = match self.raw_text_element.as_deref() {
                    Some("script" | "style") => text.to_owned(),
                    _ => decode_html_entities(text),
                };
                self.push_string_child(&decoded);
            }

            if raw[open..].starts_with("<!--")
                && let Some(end) = raw[open + 4..].find("-->")
            {
                // JSX cannot contain HTML comments. Retain the comment as
                // a source-only JSX comment, which has no runtime child.
                let comment = raw[open + 4..open + 4 + end].replace("*/", "* /");
                self.push_markup("{/*");
                self.push(&comment);
                self.push_markup("*/}");
                cursor = open + 4 + end + 3;
                continue;
            }

            if (raw[open..].starts_with("<!") || raw[open..].starts_with("<?"))
                && let Some(end) = raw[open..].find('>')
            {
                self.push_string_child(&raw[open..open + end + 1]);
                cursor = open + end + 1;
                continue;
            }

            if let Some((parsed, end)) = parse_raw_tag(raw, open) {
                if parsed.name.contains(':') {
                    // Namespaced XML tags are not accepted by all JSX
                    // compilers. Preserve the original source visibly.
                    self.push_string_child(&raw[open..end]);
                } else {
                    self.write_raw_tag(&parsed);
                }
                if parsed.closing {
                    if self
                        .raw_text_element
                        .as_deref()
                        .is_some_and(|name| name.eq_ignore_ascii_case(parsed.name))
                    {
                        self.raw_text_element = None;
                    }
                } else if !parsed.self_closing && !is_void_html_element(parsed.name) {
                    self.raw_text_element = ["script", "style", "textarea", "title"]
                        .iter()
                        .any(|name| parsed.name.eq_ignore_ascii_case(name))
                        .then(|| parsed.name.to_ascii_lowercase());
                }
                cursor = end;
                continue;
            }

            self.push_string_child("<");
            cursor = open + 1;
        }
    }

    fn write_raw_tag(&mut self, tag: &RawTag<'_>) {
        if tag.closing {
            self.push_markup("</");
            self.push(&raw_tag_name(tag.name));
            self.push_markup(">");
            return;
        }

        self.push_markup("<");
        self.push(&raw_tag_name(tag.name));
        let svg = is_svg_element_name(tag.name) && !is_html_element_name(tag.name);
        for attribute in &tag.attributes {
            let normalized_name = attribute.name.to_ascii_lowercase();
            let svg_name;
            let name = if svg {
                svg_name = svg_jsx_attribute_name(attribute.name);
                svg_name.as_str()
            } else {
                jsx_attribute_name(&normalized_name)
            };
            if attribute.name.eq_ignore_ascii_case("style") {
                if let Some(value) = attribute.value {
                    self.write_style_attribute(&decode_html_entities(value));
                } else {
                    self.write_style_attribute("");
                }
            } else {
                self.push_markup(" ");
                self.push(name);
                if let Some(value) = attribute.value {
                    self.push_markup("=");
                    if attribute.quoted {
                        self.push(&attribute.quote.to_string());
                        self.push(value);
                        self.push(&attribute.quote.to_string());
                    } else {
                        self.push_markup("{");
                        self.push_js_string(&decode_html_entities(value));
                        self.push_markup("}");
                    }
                }
            }
        }
        if tag.self_closing || is_void_html_element(tag.name) {
            self.push_markup(" />");
        } else {
            self.push_markup(">");
        }
    }

    fn write_style_attribute(&mut self, style: &str) {
        self.push_markup(" style={{");
        let mut emitted = false;
        for declaration in css_declarations(style) {
            let Some((property, value)) = declaration.split_once(':') else {
                continue;
            };
            let property = property.trim();
            let value = value.trim();
            if property.is_empty() || value.is_empty() {
                continue;
            }
            if emitted {
                self.push_markup(", ");
            }
            if property.starts_with("--") {
                self.push_js_string(property);
            } else {
                let property = css_property_to_js(property);
                if is_js_identifier(&property) {
                    self.push(&property);
                } else {
                    self.push_js_string(&property);
                }
            }
            self.push_markup(": ");
            self.push_js_string(value);
            emitted = true;
        }
        self.push_markup("}}");
    }

    fn render_table(&mut self, table: &Table<'_>, planned_id: Option<&str>) {
        self.start_generated("table");
        if let Some(attributes) = &table.attributes {
            if let Some(id) = planned_id {
                self.push_string_attribute("id", id);
            }
            if !attributes.classes.is_empty() {
                self.push_string_attribute("className", &attributes.classes.join(" "));
            }
            self.write_element_attributes(&attributes.attributes, &["id", "class", "className"]);
        }
        self.push_markup(">");
        self.render_table_caption(table);

        for (row_index, row) in table.children.iter().enumerate() {
            if row_index == 0 {
                self.push_newline();
                self.start_generated("thead");
                self.push_markup(">");
                self.render_table_row(row, true, table.align.as_slice());
                self.end_generated("thead");
            } else if row_index == 1 {
                self.push_newline();
                self.start_generated("tbody");
                self.push_markup(">");
                self.render_table_row(row, false, table.align.as_slice());
                // Close tbody after all remaining rows.
                for later in table.children.iter().skip(row_index + 1) {
                    self.render_table_row(later, false, table.align.as_slice());
                }
                self.end_generated("tbody");
                break;
            }
        }
        self.end_generated("table");
        self.push_newline();
    }

    fn render_table_caption(&mut self, table: &Table<'_>) {
        let Some(attributes) = &table.attributes else {
            return;
        };
        if attributes.caption.is_empty() {
            return;
        }
        self.push_newline();
        self.start_generated("caption");
        self.push_markup(">");
        self.render_inline_children(&attributes.caption);
        self.end_generated("caption");
    }

    fn render_table_row(&mut self, row: &TableRow<'_>, header: bool, align: &[AlignKind]) {
        self.push_newline();
        self.start_generated("tr");
        self.push_markup(">");
        let mut column_index = 0usize;
        for cell in &row.children {
            self.push_newline();
            let tag = if header { "th" } else { "td" };
            self.start_generated(tag);
            if let Some(alignment) = align.get(column_index) {
                let alignment = match alignment {
                    AlignKind::None => None,
                    AlignKind::Left => Some("left"),
                    AlignKind::Center => Some("center"),
                    AlignKind::Right => Some("right"),
                };
                if let Some(alignment) = alignment {
                    self.push_string_attribute("align", alignment);
                }
            }
            if cell.colspan > 1 {
                self.push_markup(" colSpan={");
                self.push(&cell.colspan.to_string());
                self.push_markup("}");
            }
            self.push_markup(">");
            self.render_inline_children(&cell.children);
            self.end_generated(tag);
            column_index = column_index.saturating_add(cell.colspan.max(1));
        }
        self.end_generated("tr");
    }

    fn render_figure(&mut self, figure: &Figure<'_>, planned_id: Option<&str>) {
        self.start_generated("figure");
        if let Some(attributes) = &figure.attributes {
            if let Some(id) = planned_id {
                self.push_string_attribute("id", id);
            }
            if !attributes.classes.is_empty() {
                self.push_string_attribute("className", &attributes.classes.join(" "));
            }
            self.write_element_attributes(&attributes.values, &["id", "class", "className"]);
        }
        self.push_markup(">");
        self.render_node(&figure.content);
        self.push_newline();
        self.start_generated("figcaption");
        self.push_markup(">");
        self.render_inline_children(&figure.caption);
        self.end_generated("figcaption");
        self.push_newline();
        self.end_generated("figure");
        self.push_newline();
    }

    fn render_definition_list(&mut self, list: &DefinitionList<'_>) {
        self.start_generated("dl");
        self.push_string_attribute("className", "ox-definition-list");
        self.push_markup(">");
        for child in &list.children {
            self.render_node(child);
        }
        self.end_generated("dl");
        self.push_newline();
    }

    fn render_definition_list_term(&mut self, term: &DefinitionListTerm<'_>) {
        self.start_generated("dt");
        self.push_markup(">");
        self.render_inline_children(&term.children);
        self.end_generated("dt");
        self.push_newline();
    }

    fn render_definition_list_definition(&mut self, definition: &DefinitionListDefinition<'_>) {
        self.start_generated("dd");
        self.push_markup(">");
        if definition.children.len() == 1
            && let Some(Node::Paragraph(paragraph)) = definition.children.first()
        {
            self.add_mapping(paragraph.span);
            self.render_inline_children(&paragraph.children);
        } else {
            self.push_newline();
            for child in &definition.children {
                self.render_node(child);
            }
        }
        self.end_generated("dd");
        self.push_newline();
    }

    fn render_wrapped_inline(&mut self, tag: &'static str, children: &[Node<'_>]) {
        self.start_generated(tag);
        self.push_markup(">");
        self.render_inline_children(children);
        self.end_generated(tag);
    }

    fn render_inline_code(&mut self, value: &str) {
        self.start_generated("code");
        self.push_markup(">");
        self.push_string_child(value);
        self.end_generated("code");
    }

    fn render_inline_math(&mut self, value: &str) {
        self.start_generated("span");
        self.push_string_attribute("className", "ox-math ox-math-inline");
        self.push_string_attribute("data-ox-tex", value);
        self.push_markup(">");
        self.start_generated("math");
        self.push_markup(">");
        self.start_generated("mtext");
        self.push_markup(">");
        self.push_string_child(value);
        self.end_generated("mtext");
        self.end_generated("math");
        self.end_generated("span");
    }

    fn render_inline_children(&mut self, children: &[Node<'_>]) {
        self.inline_context_depth = self.inline_context_depth.saturating_add(1);
        for child in children {
            self.render_node(child);
        }
        self.inline_context_depth = self.inline_context_depth.saturating_sub(1);
    }

    fn render_link(&mut self, link: &Link<'_>, planned_id: Option<&str>) {
        self.start_generated("a");
        self.push_string_attribute("href", link.url);
        if let Some(title) = link.title {
            self.push_string_attribute("title", title);
        }
        if let Some(attributes) = &link.attributes {
            if let Some(id) = planned_id {
                self.push_string_attribute("id", id);
            }
            if !attributes.classes.is_empty() {
                self.push_string_attribute("className", &attributes.classes.join(" "));
            }
            self.write_element_attributes(
                &attributes.values,
                &["href", "title", "id", "class", "className"],
            );
        }
        self.push_markup(">");
        self.render_inline_children(&link.children);
        self.end_generated("a");
    }

    fn render_image(&mut self, image: &Image<'_>, planned_id: Option<&str>) {
        self.start_generated("img");
        self.push_string_attribute("src", image.url);
        self.push_string_attribute("alt", image.alt);
        if let Some(title) = image.title {
            self.push_string_attribute("title", title);
        }
        if let Some(attributes) = &image.attributes {
            if let Some(id) = planned_id {
                self.push_string_attribute("id", id);
            }
            if !attributes.classes.is_empty() {
                self.push_string_attribute("className", &attributes.classes.join(" "));
            }
            let reserved: &[&str] = if image.title.is_some() {
                &["src", "alt", "id", "class", "className", "title"]
            } else {
                &["src", "alt", "id", "class", "className"]
            };
            self.write_element_attributes(&attributes.values, reserved);
        }
        self.push_markup(" />");
    }

    fn render_span(&mut self, span: &InlineSpan<'_>, planned_id: Option<&str>) {
        self.start_generated("span");
        if let Some(id) = planned_id {
            self.push_string_attribute("id", id);
        }
        if !span.classes.is_empty() {
            self.push_string_attribute("className", &span.classes.join(" "));
        }
        self.write_element_attributes(&span.attributes, &["id", "class", "className"]);
        self.push_markup(">");
        self.render_inline_children(&span.children);
        self.end_generated("span");
    }

    fn render_mdx_flow_element(&mut self, element: &MdxJsxFlowElement<'_>) {
        self.render_mdx_element(
            element.name,
            &element.attributes,
            &element.children,
            element.self_closing,
            false,
        );
    }

    fn render_mdx_text_element(&mut self, element: &MdxJsxTextElement<'_>) {
        self.render_mdx_element(
            element.name,
            &element.attributes,
            &element.children,
            element.self_closing,
            true,
        );
    }

    fn render_mdx_element(
        &mut self,
        name: Option<&str>,
        attributes: &[MdxJsxAttributeEntry<'_>],
        children: &[Node<'_>],
        self_closing: bool,
        inline: bool,
    ) {
        let Some(name) = name else {
            self.push_markup("<>");
            if inline {
                self.render_inline_children(children);
            } else {
                for child in children {
                    self.render_node(child);
                }
            }
            self.push_markup("</>");
            return;
        };

        self.add_component(name);
        self.push_markup("<");
        self.push(name);
        for attribute in attributes {
            match attribute {
                MdxJsxAttributeEntry::Attribute(attribute) => {
                    self.push_markup(" ");
                    self.push(attribute.name);
                    match &attribute.value {
                        None => {}
                        Some(MdxJsxAttributeValue::Literal(value)) => {
                            if let Some((source_value, source_offset)) =
                                self.original_literal_attribute(attribute.span)
                            {
                                self.push_markup("=");
                                self.push_source(&source_value, source_offset);
                            } else {
                                self.push_markup("={");
                                self.push_js_string(value);
                                self.push_markup("}");
                            }
                        }
                        Some(MdxJsxAttributeValue::Expression(expression)) => {
                            self.push_markup("={");
                            self.push_source(
                                expression.value,
                                expression.span.start.saturating_add(1) as usize,
                            );
                            self.push_markup("}");
                        }
                    }
                }
                MdxJsxAttributeEntry::Expression(expression) => {
                    self.push_markup(" ");
                    self.push_markup("{");
                    self.push_source(
                        expression.value,
                        expression.span.start.saturating_add(1) as usize,
                    );
                    self.push_markup("}");
                }
            }
        }
        if self_closing {
            self.push_markup(" />");
            return;
        }
        self.push_markup(">");
        if inline {
            self.render_inline_children(children);
        } else {
            for child in children {
                self.render_node(child);
            }
        }
        self.push_markup("</");
        self.push(name);
        self.push_markup(">");
    }

    fn render_footnote_reference(&mut self, footnote: &FootnoteReference<'_>) {
        let target = self.footnote_target_id(footnote.identifier);
        let occurrence = self
            .footnote_reference_counts
            .entry(footnote.identifier.to_owned())
            .or_default();
        *occurrence += 1;
        let occurrence = *occurrence;
        let reference = self.footnote_reference_id(footnote.identifier, occurrence);

        self.start_generated("sup");
        self.push_markup(">");
        self.start_generated("a");
        self.push_string_attribute_with_suffix("href", "#", &target);
        self.push_string_attribute("id", &reference);
        self.push_markup(">");
        self.push_string_child(footnote.identifier);
        self.end_generated("a");
        self.end_generated("sup");
    }

    fn render_footnote_definition(&mut self, footnote: &FootnoteDefinition<'_>) {
        let target = self.footnote_target_id(footnote.identifier);
        let reference = self.footnote_reference_id(footnote.identifier, 1);
        self.start_generated("div");
        self.push_string_attribute("id", &target);
        self.push_string_attribute("className", "footnote");
        self.push_markup(">");
        self.push_newline();
        for child in &footnote.children {
            self.render_node(child);
        }
        self.start_generated("a");
        self.push_string_attribute_with_suffix("href", "#", &reference);
        self.push_markup(">");
        self.push_string_child("↩");
        self.end_generated("a");
        self.push_newline();
        self.end_generated("div");
        self.push_newline();
    }

    fn footnote_target_id(&mut self, identifier: &str) -> String {
        if let Some(target) = self.footnote_targets.get(identifier) {
            return target.clone();
        }
        let mut candidate = String::with_capacity("fn-".len() + identifier.len());
        candidate.push_str("fn-");
        candidate.push_str(identifier);
        let target = self.id_planner.plan(&candidate);
        self.footnote_targets
            .insert(identifier.to_owned(), target.clone());
        target
    }

    fn footnote_reference_id(&mut self, identifier: &str, occurrence: usize) -> String {
        if occurrence == 1
            && let Some(reference) = self.footnote_reference_ids.get(identifier)
        {
            return reference.clone();
        }
        let mut candidate = String::with_capacity("fnref-".len() + identifier.len() + 12);
        candidate.push_str("fnref-");
        candidate.push_str(identifier);
        if occurrence > 1 {
            candidate.push('-');
            candidate.push_str(&occurrence.to_string());
        }
        let reference = self.id_planner.plan(&candidate);
        if occurrence == 1 {
            self.footnote_reference_ids
                .insert(identifier.to_owned(), reference.clone());
        }
        reference
    }

    fn write_element_attributes(&mut self, attributes: &[Attribute<'_>], reserved: &[&str]) {
        for attribute in attributes {
            let needs_data_prefix = !is_standard_html_attribute(attribute.name)
                && !attribute.name.starts_with("data-")
                && !attribute.name.starts_with("aria-");
            if reserved.contains(&attribute.name)
                || (needs_data_prefix
                    && attributes
                        .iter()
                        .any(|other| other.name.strip_prefix("data-") == Some(attribute.name)))
            {
                continue;
            }
            if attribute.name == "style" {
                self.write_style_attribute(attribute.value);
                continue;
            }
            self.push_markup(" ");
            if needs_data_prefix {
                self.push_markup("data-");
                self.push(attribute.name);
            } else {
                self.push(jsx_attribute_name(attribute.name));
            }
            self.push_markup("={");
            self.push_js_string(attribute.value);
            self.push_markup("}");
        }
    }

    fn original_literal_attribute(&self, span: Span) -> Option<(String, usize)> {
        let raw = self.source.get(span.start as usize..span.end as usize)?;
        let equals = raw.find('=')?;
        let after_equals = &raw[equals + 1..];
        let leading_space = after_equals.len() - after_equals.trim_start().len();
        let value = after_equals[leading_space..].trim_end();
        matches!(value.as_bytes().first(), Some(b'\'' | b'"')).then_some((
            value.to_owned(),
            (span.start as usize)
                .saturating_add(equals + 1)
                .saturating_add(leading_space),
        ))
    }
}

fn is_valid_highlighted_code(highlighted: &super::JsxHighlightedCodeBlock, code: &str) -> bool {
    highlighted.lines.len() == code.split('\n').count()
        && highlighted
            .lines
            .iter()
            .all(|line| !line.contains(['\n', '\r']))
}

fn callout_paragraph_has_body(paragraph: &Paragraph<'_>, consumed: usize) -> bool {
    let mut remaining = consumed;
    for child in &paragraph.children {
        if let Node::Text(text) = child {
            let skip = remaining.min(text.value.len());
            remaining -= skip;
            if !text.value[skip..].trim().is_empty() {
                return true;
            }
        } else {
            return true;
        }
    }
    false
}

/// Tracks HTML raw text elements for static analysis using JSX's tag scanner.
/// HTML ignores a self-closing slash on these non-void start tags.
pub fn update_raw_text_context(raw: &str, context: &mut Option<String>) {
    let mut cursor = 0;
    while let Some(relative) = raw[cursor..].find('<') {
        let open = cursor + relative;
        if raw[open..].starts_with("<!--")
            && let Some(end) = raw[open + 4..].find("-->")
        {
            cursor = open + 4 + end + 3;
            continue;
        }
        if let Some((tag, end)) = parse_raw_tag(raw, open) {
            if tag.closing {
                if context
                    .as_deref()
                    .is_some_and(|name| name.eq_ignore_ascii_case(tag.name))
                {
                    *context = None;
                }
            } else if context.is_none()
                && ["script", "style", "textarea", "title"]
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(tag.name))
            {
                *context = Some(tag.name.to_ascii_lowercase());
            }
            cursor = end;
        } else {
            cursor = open + 1;
        }
    }
}

fn jsx_attribute_name(name: &str) -> &str {
    match name {
        "class" => "className",
        "for" => "htmlFor",
        "accept-charset" => "acceptCharset",
        "http-equiv" => "httpEquiv",
        "tabindex" => "tabIndex",
        "colspan" => "colSpan",
        "rowspan" => "rowSpan",
        "maxlength" => "maxLength",
        "minlength" => "minLength",
        "readonly" => "readOnly",
        "crossorigin" => "crossOrigin",
        "referrerpolicy" => "referrerPolicy",
        "autofocus" => "autoFocus",
        "autoplay" => "autoPlay",
        "contenteditable" => "contentEditable",
        "spellcheck" => "spellCheck",
        "srcset" => "srcSet",
        "usemap" => "useMap",
        "datetime" => "dateTime",
        "formaction" => "formAction",
        "inputmode" => "inputMode",
        "playsinline" => "playsInline",
        "frameborder" => "frameBorder",
        "viewbox" => "viewBox",
        "preserveaspectratio" => "preserveAspectRatio",
        "xlink:href" => "xlinkHref",
        "xml:lang" => "xmlLang",
        _ => name,
    }
}

/// Maps an SVG attribute to its JSX name. SVG names are case-sensitive
/// (`markerWidth`, `refX`), so they are not lowercased like HTML names.
fn svg_jsx_attribute_name(name: &str) -> String {
    if name.eq_ignore_ascii_case("class") {
        return "className".to_owned();
    }
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("data-") || lower.starts_with("aria-") {
        return lower;
    }
    if !name.contains(['-', ':']) {
        return name.to_owned();
    }
    let mut output = String::with_capacity(name.len());
    let mut upper = false;
    for character in name.chars() {
        if matches!(character, '-' | ':') {
            upper = !output.is_empty();
        } else if upper {
            output.push(character.to_ascii_uppercase());
            upper = false;
        } else {
            output.push(character);
        }
    }
    output
}

fn is_standard_html_attribute(name: &str) -> bool {
    const STANDARD: &[&str] = &[
        "abbr",
        "accept",
        "accept-charset",
        "accesskey",
        "action",
        "align",
        "alt",
        "as",
        "async",
        "autocapitalize",
        "autocomplete",
        "autofocus",
        "autoplay",
        "capture",
        "charset",
        "checked",
        "cite",
        "class",
        "cols",
        "colspan",
        "content",
        "contenteditable",
        "controls",
        "coords",
        "crossorigin",
        "data",
        "datetime",
        "decoding",
        "default",
        "defer",
        "dir",
        "dirname",
        "disabled",
        "download",
        "draggable",
        "enctype",
        "enterkeyhint",
        "fetchpriority",
        "for",
        "form",
        "formaction",
        "headers",
        "height",
        "hidden",
        "high",
        "href",
        "hreflang",
        "http-equiv",
        "id",
        "inert",
        "inputmode",
        "integrity",
        "ismap",
        "kind",
        "label",
        "lang",
        "list",
        "loading",
        "loop",
        "low",
        "max",
        "maxlength",
        "media",
        "method",
        "min",
        "minlength",
        "multiple",
        "muted",
        "name",
        "nonce",
        "open",
        "optimum",
        "pattern",
        "placeholder",
        "playsinline",
        "poster",
        "preload",
        "readonly",
        "referrerpolicy",
        "rel",
        "required",
        "reversed",
        "role",
        "rows",
        "rowspan",
        "sandbox",
        "scope",
        "selected",
        "shape",
        "size",
        "sizes",
        "slot",
        "span",
        "spellcheck",
        "src",
        "srcdoc",
        "srcset",
        "start",
        "step",
        "style",
        "tabindex",
        "target",
        "title",
        "translate",
        "type",
        "usemap",
        "value",
        "width",
        "wrap",
    ];
    STANDARD.binary_search(&name).is_ok()
}

struct RawTag<'a> {
    name: &'a str,
    closing: bool,
    self_closing: bool,
    attributes: Vec<RawAttribute<'a>>,
}

struct RawAttribute<'a> {
    name: &'a str,
    value: Option<&'a str>,
    quoted: bool,
    quote: char,
}

fn parse_raw_tag(raw: &str, start: usize) -> Option<(RawTag<'_>, usize)> {
    let bytes = raw.as_bytes();
    if bytes.get(start) != Some(&b'<') {
        return None;
    }
    let mut cursor = start + 1;
    let closing = bytes.get(cursor) == Some(&b'/');
    if closing {
        cursor += 1;
    }
    let name_start = cursor;
    while let Some(byte) = bytes.get(cursor) {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':' | b'.') {
            cursor += 1;
        } else {
            break;
        }
    }
    if cursor == name_start || !bytes[name_start].is_ascii_alphabetic() {
        return None;
    }
    let name = &raw[name_start..cursor];
    let mut attributes = Vec::new();
    let mut self_closing = false;

    loop {
        skip_ascii_space(bytes, &mut cursor);
        match bytes.get(cursor) {
            Some(b'>') => {
                cursor += 1;
                break;
            }
            Some(b'/') if bytes.get(cursor + 1) == Some(&b'>') => {
                self_closing = true;
                cursor += 2;
                break;
            }
            None => return None,
            _ => {}
        }

        if closing {
            return None;
        }
        let attribute_start = cursor;
        while let Some(byte) = bytes.get(cursor) {
            if byte.is_ascii_whitespace() || matches!(byte, b'=' | b'/' | b'>') {
                break;
            }
            cursor += 1;
        }
        if cursor == attribute_start {
            return None;
        }
        let attribute_name = &raw[attribute_start..cursor];
        skip_ascii_space(bytes, &mut cursor);
        if bytes.get(cursor) != Some(&b'=') {
            attributes.push(RawAttribute {
                name: attribute_name,
                value: None,
                quoted: false,
                quote: '"',
            });
            continue;
        }
        cursor += 1;
        skip_ascii_space(bytes, &mut cursor);
        if let quote @ (b'\'' | b'"') = bytes.get(cursor).copied()? {
            cursor += 1;
            let value_start = cursor;
            while let Some(byte) = bytes.get(cursor) {
                if *byte == quote {
                    break;
                }
                cursor += 1;
            }
            if bytes.get(cursor) != Some(&quote) {
                return None;
            }
            let value = &raw[value_start..cursor];
            cursor += 1;
            attributes.push(RawAttribute {
                name: attribute_name,
                value: Some(value),
                quoted: true,
                quote: quote as char,
            });
        } else {
            let value_start = cursor;
            while let Some(byte) = bytes.get(cursor) {
                if byte.is_ascii_whitespace() || matches!(byte, b'>' | b'/') {
                    break;
                }
                cursor += 1;
            }
            if cursor == value_start {
                return None;
            }
            attributes.push(RawAttribute {
                name: attribute_name,
                value: Some(&raw[value_start..cursor]),
                quoted: false,
                quote: '"',
            });
        }
    }

    Some((
        RawTag {
            name,
            closing,
            self_closing,
            attributes,
        },
        cursor,
    ))
}

fn skip_ascii_space(bytes: &[u8], cursor: &mut usize) {
    while bytes.get(*cursor).is_some_and(u8::is_ascii_whitespace) {
        *cursor += 1;
    }
}

fn cmp_ascii_ignore_case(a: &str, b: &str) -> std::cmp::Ordering {
    for (&ab, &bb) in a.as_bytes().iter().zip(b.as_bytes()) {
        let ord = ab.to_ascii_lowercase().cmp(&bb.to_ascii_lowercase());
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
    }
    a.len().cmp(&b.len())
}

fn is_void_html_element(name: &str) -> bool {
    const VOID: &[&str] = &[
        "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param",
        "source", "track", "wbr",
    ];
    VOID.binary_search_by(|candidate| cmp_ascii_ignore_case(candidate, name))
        .is_ok()
}

fn find_raw_text_closer(raw: &str, from: usize, name: &str) -> Option<usize> {
    let bytes = raw.as_bytes();
    let pattern = name.as_bytes();
    if pattern.is_empty() || from >= bytes.len() {
        return None;
    }
    let mut cursor = from;
    while cursor + pattern.len() + 2 <= bytes.len() {
        if bytes.get(cursor..cursor + 2) == Some(b"</")
            && raw
                .get(cursor + 2..cursor + 2 + pattern.len())
                .is_some_and(|candidate| candidate.eq_ignore_ascii_case(name))
            && bytes
                .get(cursor + 2 + pattern.len())
                .is_some_and(|next| next.is_ascii_whitespace() || matches!(next, b'>' | b'/'))
        {
            return Some(cursor);
        }
        cursor += 1;
    }
    None
}

fn css_declarations(style: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut start = 0usize;
    let mut quote = None;
    let mut depth = 0usize;
    for (index, ch) in style.char_indices() {
        if let Some(active) = quote {
            if ch == active {
                quote = None;
            }
        } else {
            match ch {
                '\'' | '"' => quote = Some(ch),
                '(' => depth = depth.saturating_add(1),
                ')' => depth = depth.saturating_sub(1),
                ';' if depth == 0 => {
                    result.push(&style[start..index]);
                    start = index + ch.len_utf8();
                }
                _ => {}
            }
        }
    }
    if start < style.len() {
        result.push(&style[start..]);
    }
    result
}

fn css_property_to_js(property: &str) -> String {
    let mut output = String::with_capacity(property.len());
    let mut uppercase_next = false;
    for ch in property.chars() {
        if ch == '-' {
            uppercase_next = !output.is_empty();
        } else if uppercase_next {
            output.extend(ch.to_uppercase());
            uppercase_next = false;
        } else {
            output.push(ch);
        }
    }
    if property.starts_with("-ms-") {
        output
    } else if property.starts_with('-') {
        let mut chars = output.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            None => output,
        }
    } else {
        output
    }
}

fn decode_numeric_html_entity(rest: &str) -> Option<(char, usize)> {
    let bytes = rest.as_bytes();
    if bytes.get(..2) != Some(b"&#") {
        return None;
    }
    let (digits_start, radix) = match bytes.get(2) {
        Some(b'x' | b'X') => (3, 16u32),
        _ => (2, 10u32),
    };
    let mut end = digits_start;
    let mut value = 0u32;
    while let Some(&b) = bytes.get(end) {
        let digit = match b {
            b'0'..=b'9' => u32::from(b - b'0'),
            b'a'..=b'f' if radix == 16 => u32::from(b - b'a' + 10),
            b'A'..=b'F' if radix == 16 => u32::from(b - b'A' + 10),
            _ => break,
        };
        value = value.saturating_mul(radix).saturating_add(digit);
        end += 1;
    }
    if end == digits_start || bytes.get(end) != Some(&b';') {
        return None;
    }
    let ch = char::from_u32(value)
        .filter(|&c| c != '\0')
        .unwrap_or('\u{fffd}');
    Some((ch, end + 1))
}

pub fn decode_html_entities(value: &str) -> String {
    let Some(first) = memchr::memchr(b'&', value.as_bytes()) else {
        return value.to_owned();
    };
    let mut output = String::with_capacity(value.len());
    output.push_str(&value[..first]);
    let mut cursor = first;
    while cursor < value.len() {
        let Some(relative_ampersand) = memchr::memchr(b'&', &value.as_bytes()[cursor..]) else {
            output.push_str(&value[cursor..]);
            break;
        };
        let ampersand = cursor + relative_ampersand;
        output.push_str(&value[cursor..ampersand]);
        let rest = &value[ampersand..];
        if rest.as_bytes().get(1) == Some(&b'#') {
            if let Some((ch, len)) = decode_numeric_html_entity(rest) {
                output.push(ch);
                cursor = ampersand + len;
            } else {
                output.push('&');
                cursor = ampersand + 1;
            }
        } else if let Some((entity, len)) = crate::parser::scan_entity(rest) {
            match entity {
                crate::parser::EntityValue::Named(expansion) => output.push_str(expansion),
                crate::parser::EntityValue::Char(ch) => output.push(ch),
            }
            cursor = ampersand + len;
        } else {
            output.push('&');
            cursor = ampersand + 1;
        }
    }
    output
}

fn raw_tag_name(name: &str) -> String {
    if is_html_element_name(name) || !is_svg_element_name(name) {
        name.to_ascii_lowercase()
    } else {
        name.to_owned()
    }
}

fn is_js_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|ch| ch.is_ascii_alphabetic() || matches!(ch, '_' | '$'))
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '$'))
}

fn is_html_element_name(name: &str) -> bool {
    const ELEMENTS: &[&str] = &[
        "a",
        "abbr",
        "address",
        "area",
        "article",
        "aside",
        "audio",
        "b",
        "base",
        "bdi",
        "bdo",
        "blockquote",
        "body",
        "br",
        "button",
        "canvas",
        "caption",
        "cite",
        "code",
        "col",
        "colgroup",
        "data",
        "datalist",
        "dd",
        "del",
        "details",
        "dfn",
        "dialog",
        "div",
        "dl",
        "dt",
        "em",
        "embed",
        "fieldset",
        "figcaption",
        "figure",
        "footer",
        "form",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "head",
        "header",
        "hgroup",
        "hr",
        "html",
        "i",
        "iframe",
        "img",
        "input",
        "ins",
        "kbd",
        "label",
        "legend",
        "li",
        "link",
        "main",
        "map",
        "mark",
        "menu",
        "meta",
        "meter",
        "nav",
        "noscript",
        "object",
        "ol",
        "optgroup",
        "option",
        "output",
        "p",
        "picture",
        "pre",
        "progress",
        "q",
        "rp",
        "rt",
        "ruby",
        "s",
        "samp",
        "script",
        "search",
        "section",
        "select",
        "slot",
        "small",
        "source",
        "span",
        "strong",
        "style",
        "sub",
        "summary",
        "sup",
        "table",
        "tbody",
        "td",
        "template",
        "textarea",
        "tfoot",
        "th",
        "thead",
        "time",
        "title",
        "tr",
        "track",
        "u",
        "ul",
        "var",
        "video",
        "wbr",
    ];
    ELEMENTS
        .binary_search_by(|candidate| cmp_ascii_ignore_case(candidate, name))
        .is_ok()
}

fn is_svg_element_name(name: &str) -> bool {
    const ELEMENTS: &[&str] = &[
        "animate",
        "circle",
        "clipPath",
        "defs",
        "desc",
        "ellipse",
        "feBlend",
        "feColorMatrix",
        "feComponentTransfer",
        "feComposite",
        "feConvolveMatrix",
        "feDiffuseLighting",
        "feDisplacementMap",
        "feDistantLight",
        "feDropShadow",
        "feFlood",
        "feFuncA",
        "feFuncB",
        "feFuncG",
        "feFuncR",
        "feGaussianBlur",
        "feImage",
        "feMerge",
        "feMergeNode",
        "feMorphology",
        "feOffset",
        "fePointLight",
        "feSpecularLighting",
        "feSpotLight",
        "feTile",
        "feTurbulence",
        "filter",
        "foreignObject",
        "g",
        "image",
        "line",
        "linearGradient",
        "marker",
        "mask",
        "metadata",
        "mpath",
        "path",
        "pattern",
        "polygon",
        "polyline",
        "radialGradient",
        "rect",
        "set",
        "stop",
        "svg",
        "switch",
        "symbol",
        "text",
        "textPath",
        "tspan",
        "use",
        "view",
    ];
    ELEMENTS
        .binary_search_by(|candidate| cmp_ascii_ignore_case(candidate, name))
        .is_ok()
}

/// Bytes [`Renderer::push_js_string_inner`] cannot copy as they are, or whose
/// UTF-16 width is not one.
#[allow(clippy::needless_bitwise_bool)] // lets a whole chunk compile to vector compares
const fn needs_js_escape_check(byte: u8) -> bool {
    (byte < 0x20) | (byte >= 0x7F) | (byte == b'"') | (byte == b'\\')
}

/// Length of the prefix of `bytes` that goes into a JS string unchanged.
fn plain_js_run_len(bytes: &[u8]) -> usize {
    const CHUNK: usize = 16;
    let clean = bytes
        .chunks_exact(CHUNK)
        .take_while(|chunk| {
            !chunk
                .iter()
                .fold(false, |found, &byte| found | needs_js_escape_check(byte))
        })
        .count()
        * CHUNK;
    bytes[clean..]
        .iter()
        .position(|&byte| needs_js_escape_check(byte))
        .map_or(bytes.len(), |offset| clean + offset)
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::{JsxRendererOptions, Renderer};
    use crate::renderer::jsx::NoJsxRenderHooks;

    /// The escaping rule, one character at a time.
    fn escaped(value: &str) -> String {
        let mut out = String::from('"');
        for ch in value.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                '\u{8}' => out.push_str("\\b"),
                '\u{c}' => out.push_str("\\f"),
                ch if ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}') => {
                    let _ = write!(out, "\\u{:04x}", ch as u32);
                }
                ch => out.push(ch),
            }
        }
        out.push('"');
        out
    }

    #[test]
    fn js_strings_escape_alike_at_every_position_in_a_long_text() {
        let options = JsxRendererOptions::default();
        for special in [
            "\"", "\\", "\n", "\r", "\t", "\u{8}", "\u{c}", "\u{0}", "\u{1f}", "\u{7f}", "\u{85}",
            "\u{2028}", "\u{2029}", "é", "日", "🙂", "~ }",
        ] {
            for at in 0..40 {
                for tail in [0, 1, 15, 16, 17] {
                    let value = format!("{}{special}{}", "a".repeat(at), "b".repeat(tail));
                    let expected = escaped(&value);
                    let mut hooks = NoJsxRenderHooks;
                    let mut renderer = Renderer::new("", &options, &mut hooks);
                    renderer.push_js_string(&value);
                    assert_eq!(renderer.output.body, expected);
                    assert_eq!(
                        renderer.generated_column as usize,
                        expected.encode_utf16().count(),
                        "{value:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_generated_line_feed_counts_like_any_other() {
        let options = JsxRendererOptions::default();
        for before in ["", "text", "text\r", "text\r\n", "\n\r"] {
            let mut hooks = NoJsxRenderHooks;
            let mut expected = Renderer::new("", &options, &mut hooks);
            let mut hooks = NoJsxRenderHooks;
            let mut actual = Renderer::new("", &options, &mut hooks);
            expected.push(before);
            actual.push(before);
            for _ in 0..2 {
                expected.push("\n");
                actual.push_newline();
                assert_eq!(actual.output.body, expected.output.body);
                assert_eq!(
                    (actual.generated_line, actual.generated_column),
                    (expected.generated_line, expected.generated_column),
                    "after {before:?}"
                );
            }
        }
    }

    #[test]
    fn an_element_is_listed_once_for_all_addresses_of_its_name() {
        let options = JsxRendererOptions::default();
        let mut hooks = NoJsxRenderHooks;
        let mut renderer = Renderer::new("", &options, &mut hooks);
        // A second address for the same name, as another literal can have.
        let other: &'static str = String::from("p").leak();
        for tag in ["p", other, "em", "p", other] {
            renderer.start_generated(tag);
        }
        assert_eq!(renderer.output.elements, ["p", "em"]);
    }
}
