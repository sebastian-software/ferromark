//! Explicit, language-aware typography for prose in a parsed document.

use std::error::Error;
use std::fmt;
use std::ops::Range;
use std::str::FromStr;

use ferromark::ast::{Document, Node, Span};

use crate::prose::raw_html_text_spans;
use crate::{BoxError, TextRun, TransformContext, TransformPass};

/// A supported language for the optional typography pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TypographyLanguage {
    /// English (`en`).
    English,
    /// Spanish (`es`).
    Spanish,
    /// French (`fr`).
    French,
    /// Portuguese (`pt`).
    Portuguese,
    /// German (`de`).
    German,
    /// Italian (`it`).
    Italian,
    /// Dutch (`nl`).
    Dutch,
    /// Polish (`pl`).
    Polish,
    /// Russian (`ru`).
    Russian,
    /// Ukrainian (`uk`).
    Ukrainian,
    /// Czech (`cs`).
    Czech,
    /// Danish (`da`).
    Danish,
    /// Finnish (`fi`).
    Finnish,
    /// Norwegian Bokmål (`nb`).
    NorwegianBokmal,
    /// Swedish (`sv`).
    Swedish,
}

impl TypographyLanguage {
    /// Returns this language's lowercase ISO 639-1 code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::French => "fr",
            Self::Portuguese => "pt",
            Self::German => "de",
            Self::Italian => "it",
            Self::Dutch => "nl",
            Self::Polish => "pl",
            Self::Russian => "ru",
            Self::Ukrainian => "uk",
            Self::Czech => "cs",
            Self::Danish => "da",
            Self::Finnish => "fi",
            Self::NorwegianBokmal => "nb",
            Self::Swedish => "sv",
        }
    }

    fn converts_apostrophes(self) -> bool {
        !matches!(self, Self::Russian | Self::Ukrainian)
    }

    fn converts_double_hyphens(self) -> bool {
        matches!(self, Self::English | Self::Russian)
    }

    fn converts_measurement_spaces(self) -> bool {
        !matches!(self, Self::Russian | Self::Ukrainian)
    }
}

impl FromStr for TypographyLanguage {
    type Err = UnsupportedTypographyLanguage;

    fn from_str(language: &str) -> Result<Self, Self::Err> {
        match language {
            "en" => Ok(Self::English),
            "es" => Ok(Self::Spanish),
            "fr" => Ok(Self::French),
            "pt" => Ok(Self::Portuguese),
            "de" => Ok(Self::German),
            "it" => Ok(Self::Italian),
            "nl" => Ok(Self::Dutch),
            "pl" => Ok(Self::Polish),
            "ru" => Ok(Self::Russian),
            "uk" => Ok(Self::Ukrainian),
            "cs" => Ok(Self::Czech),
            "da" => Ok(Self::Danish),
            "fi" => Ok(Self::Finnish),
            "nb" => Ok(Self::NorwegianBokmal),
            "sv" => Ok(Self::Swedish),
            _ => Err(UnsupportedTypographyLanguage {
                language: language.to_owned(),
            }),
        }
    }
}

/// Error returned when a language code is not supported by the typography pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedTypographyLanguage {
    language: String,
}

impl UnsupportedTypographyLanguage {
    /// Returns the unsupported language code.
    #[must_use]
    pub fn language(&self) -> &str {
        &self.language
    }
}

impl fmt::Display for UnsupportedTypographyLanguage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "unsupported typography language {:?}; supported languages are cs, da, de, en, es, fi, fr, it, nb, nl, pl, pt, ru, sv, and uk",
            self.language
        )
    }
}

impl Error for UnsupportedTypographyLanguage {}

/// Configuration for the optional typography pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypographyOptions {
    language: TypographyLanguage,
    dashes: bool,
    ellipses: bool,
    guillemet_digraphs: bool,
}

impl TypographyOptions {
    /// Creates typography options for one explicit language.
    ///
    /// Dash and ellipsis conversion are enabled. The pass never detects a
    /// language or changes languages within a document.
    #[must_use]
    pub const fn new(language: TypographyLanguage) -> Self {
        Self {
            language,
            dashes: true,
            ellipses: true,
            guillemet_digraphs: false,
        }
    }

    /// Enables or disables dash conversion independently of other rules.
    #[must_use]
    pub const fn with_dashes(mut self, enabled: bool) -> Self {
        self.dashes = enabled;
        self
    }

    /// Enables or disables ellipsis conversion independently of other rules.
    #[must_use]
    pub const fn with_ellipses(mut self, enabled: bool) -> Self {
        self.ellipses = enabled;
        self
    }

    /// Enables conversion of parser-preserved `<<…>>` digraphs.
    ///
    /// The parser's `guillemet_digraphs` option must also be enabled so the
    /// enclosed text is available to this pass.
    #[must_use]
    pub const fn with_guillemet_digraphs(mut self, enabled: bool) -> Self {
        self.guillemet_digraphs = enabled;
        self
    }

    /// Returns the configured language.
    #[must_use]
    pub const fn language(self) -> TypographyLanguage {
        self.language
    }

    /// Returns whether dash conversion is enabled.
    #[must_use]
    pub const fn dashes(self) -> bool {
        self.dashes
    }

    /// Returns whether ellipsis conversion is enabled.
    #[must_use]
    pub const fn ellipses(self) -> bool {
        self.ellipses
    }

    /// Returns whether `<<…>>` digraphs are converted by this pass.
    #[must_use]
    pub const fn guillemet_digraphs(self) -> bool {
        self.guillemet_digraphs
    }
}

/// A pass that applies explicit language-aware typography to prose text.
///
/// Quotes pair across ordinary inline markup. Code, math, raw HTML, MDX
/// expressions, image metadata, link destinations and detected renderer
/// autolinks are protected. Paragraphs and other block containers have
/// independent quote context. Existing Unicode punctuation is preserved.
pub struct TypographyPass {
    options: TypographyOptions,
}

impl TypographyPass {
    /// Creates a typography pass with the given language and options.
    #[must_use]
    pub const fn new(options: TypographyOptions) -> Self {
        Self { options }
    }
}

impl TransformPass for TypographyPass {
    fn name(&self) -> &'static str {
        "typography"
    }

    fn apply<'arena>(
        &mut self,
        document: &mut Document<'arena>,
        context: &TransformContext<'arena>,
    ) -> Result<(), BoxError> {
        let raw_html_spans = raw_html_text_spans(document, true);
        if self.options.guillemet_digraphs {
            transform_block_children::<true>(
                &mut document.children,
                context,
                self.options,
                &raw_html_spans,
            );
        } else {
            transform_block_children::<false>(
                &mut document.children,
                context,
                self.options,
                &raw_html_spans,
            );
        }
        Ok(())
    }
}

enum InlineItem<'arena> {
    Text {
        value: &'arena str,
        protected: Vec<Range<usize>>,
        escaped: Vec<Range<usize>>,
    },
    Boundary,
    HtmlBoundary,
    SoftBreak,
}

#[derive(Clone, Copy)]
struct GuillemetToken {
    offset: usize,
    kind: GuillemetTokenKind,
}

#[derive(Clone, Copy)]
enum GuillemetTokenKind {
    Opening,
    Closing,
    TrimPadding,
}

#[derive(Clone, Copy)]
struct PendingGuillemet {
    item: usize,
    offset: usize,
}

#[derive(Default)]
struct QuoteState {
    stack: Vec<QuoteFrame>,
    previous: Option<char>,
}

#[derive(Clone, Copy)]
struct QuoteFrame {
    source: char,
    primary: bool,
}

#[derive(Clone, Copy)]
struct QuoteMarks {
    open: &'static str,
    close: &'static str,
}

impl QuoteState {
    fn reset(&mut self) {
        self.stack.clear();
        self.previous = None;
    }

    fn observe(&mut self, value: &str) {
        if let Some(last) = value.chars().last() {
            self.previous = Some(last);
        }
    }

    fn replace_quote(
        &mut self,
        source: char,
        next: Option<char>,
        language: TypographyLanguage,
    ) -> Option<&'static str> {
        if self
            .stack
            .last()
            .is_some_and(|frame| frame.source == source)
            && self.previous.is_some_and(can_close_quote)
            && let Some(frame) = self.stack.pop()
        {
            return Some(quote_marks(language, frame.primary).close);
        }

        if can_open_quote(self.previous, next) {
            let primary = self
                .stack
                .last()
                .map_or(source == '"', |frame| !frame.primary);
            self.stack.push(QuoteFrame { source, primary });
            return Some(quote_marks(language, primary).open);
        }

        if self.previous.is_some_and(can_close_quote) {
            return Some(quote_marks(language, source == '"').close);
        }

        None
    }

    #[inline]
    fn observe_authored_quote(
        &mut self,
        character: char,
        next: Option<char>,
        language: TypographyLanguage,
    ) {
        if let Some(primary) = symmetric_quote_level(character, language) {
            if self
                .stack
                .last()
                .is_some_and(|frame| frame.primary == primary)
            {
                if self.previous.is_some_and(can_close_quote)
                    && next.is_none_or(|next| !next.is_alphanumeric())
                {
                    self.stack.pop();
                }
                return;
            }

            if can_open_quote(self.previous, next) {
                self.stack.push(QuoteFrame {
                    source: if primary { '"' } else { '\'' },
                    primary,
                });
            }
            return;
        }

        if let Some((opening, primary)) = authored_quote_event(character, language) {
            if opening && can_open_quote(self.previous, next) {
                self.stack.push(QuoteFrame {
                    source: if primary { '"' } else { '\'' },
                    primary,
                });
            } else if !opening
                && self.stack.last().is_some_and(|frame| {
                    frame.primary == primary && self.previous.is_some_and(can_close_quote)
                })
            {
                self.stack.pop();
            }
        }
    }
}

fn transform_block_children<'arena, const GUILLEMET_DIGRAPHS: bool>(
    nodes: &mut [Node<'arena>],
    context: &TransformContext<'arena>,
    options: TypographyOptions,
    raw_html_spans: &[Span],
) {
    let mut cursor = 0;
    while cursor < nodes.len() {
        if is_inline_node(&nodes[cursor]) {
            let start = cursor;
            cursor += 1;
            while cursor < nodes.len() && is_inline_node(&nodes[cursor]) {
                cursor += 1;
            }
            transform_inline_children::<GUILLEMET_DIGRAPHS>(
                &mut nodes[start..cursor],
                context,
                options,
                raw_html_spans,
            );
        } else {
            transform_block_node::<GUILLEMET_DIGRAPHS>(
                &mut nodes[cursor],
                context,
                options,
                raw_html_spans,
            );
            cursor += 1;
        }
    }
}

fn transform_block_node<'arena, const GUILLEMET_DIGRAPHS: bool>(
    node: &mut Node<'arena>,
    context: &TransformContext<'arena>,
    options: TypographyOptions,
    raw_html_spans: &[Span],
) {
    match node {
        Node::Span(node) => {
            transform_inline_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::Paragraph(node) => {
            transform_inline_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::Heading(node) => {
            transform_inline_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::BlockQuote(node) => {
            transform_block_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::List(node) => {
            for item in &mut node.children {
                transform_block_children::<GUILLEMET_DIGRAPHS>(
                    &mut item.children,
                    context,
                    options,
                    raw_html_spans,
                );
            }
        }
        Node::ListItem(node) => {
            transform_block_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::Table(node) => {
            if let Some(attributes) = &mut node.attributes {
                transform_inline_children::<GUILLEMET_DIGRAPHS>(
                    &mut attributes.caption,
                    context,
                    options,
                    raw_html_spans,
                );
            }
            for row in &mut node.children {
                for cell in &mut row.children {
                    transform_inline_children::<GUILLEMET_DIGRAPHS>(
                        &mut cell.children,
                        context,
                        options,
                        raw_html_spans,
                    );
                }
            }
        }
        Node::Figure(node) => {
            transform_block_node::<GUILLEMET_DIGRAPHS>(
                &mut node.content,
                context,
                options,
                raw_html_spans,
            );
            transform_inline_children::<GUILLEMET_DIGRAPHS>(
                &mut node.caption,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::DefinitionList(node) => {
            transform_block_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::DefinitionListTerm(node) => {
            transform_inline_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::DefinitionListDefinition(node) => {
            transform_block_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::FootnoteDefinition(node) => {
            transform_block_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::MdxJsxFlowElement(node) => {
            transform_block_children::<GUILLEMET_DIGRAPHS>(
                &mut node.children,
                context,
                options,
                raw_html_spans,
            );
        }
        Node::ThematicBreak(_)
        | Node::CodeBlock(_)
        | Node::MathBlock(_)
        | Node::Html(_)
        | Node::Text(_)
        | Node::Emphasis(_)
        | Node::Strong(_)
        | Node::InlineCode(_)
        | Node::InlineMath(_)
        | Node::Break(_)
        | Node::Link(_)
        | Node::Image(_)
        | Node::Highlight(_)
        | Node::Delete(_)
        | Node::Superscript(_)
        | Node::Subscript(_)
        | Node::FootnoteReference(_)
        | Node::Definition(_)
        | Node::MdxJsxTextElement(_)
        | Node::MdxjsEsm(_)
        | Node::MdxFlowExpression(_)
        | Node::MdxTextExpression(_)
        | Node::Insertion(_) => {}
    }
}

fn is_inline_node(node: &Node<'_>) -> bool {
    matches!(
        node,
        Node::Text(_)
            | Node::Emphasis(_)
            | Node::Strong(_)
            | Node::InlineCode(_)
            | Node::InlineMath(_)
            | Node::Break(_)
            | Node::Link(_)
            | Node::Span(_)
            | Node::Image(_)
            | Node::Highlight(_)
            | Node::Delete(_)
            | Node::Insertion(_)
            | Node::Superscript(_)
            | Node::Subscript(_)
            | Node::FootnoteReference(_)
            | Node::Html(_)
            | Node::MdxJsxTextElement(_)
            | Node::MdxTextExpression(_)
    )
}

fn transform_inline_children<'arena, const GUILLEMET_DIGRAPHS: bool>(
    nodes: &mut [Node<'arena>],
    context: &TransformContext<'arena>,
    options: TypographyOptions,
    raw_html_spans: &[Span],
) {
    let mut items = Vec::new();
    let mut protected_urls = Vec::new();
    collect_inline_items::<GUILLEMET_DIGRAPHS>(
        nodes,
        context,
        raw_html_spans,
        &mut items,
        &mut protected_urls,
    );
    let next_after = next_char_after_items(&items);
    let guillemet_tokens = if GUILLEMET_DIGRAPHS {
        matched_guillemet_tokens(&items, &protected_urls)
    } else {
        Vec::new()
    };
    let mut state = QuoteState::default();
    let mut replacements = Vec::new();

    for (index, item) in items.iter().enumerate() {
        match item {
            InlineItem::Text {
                value,
                protected,
                escaped,
                ..
            } => replacements.push(transform_text::<GUILLEMET_DIGRAPHS>(
                value,
                protected,
                escaped,
                next_after[index],
                &items,
                index,
                &mut state,
                options,
                if GUILLEMET_DIGRAPHS {
                    &guillemet_tokens[index]
                } else {
                    &[]
                },
            )),
            InlineItem::Boundary => state.reset(),
            InlineItem::HtmlBoundary if GUILLEMET_DIGRAPHS => {}
            InlineItem::HtmlBoundary => state.reset(),
            InlineItem::SoftBreak => state.previous = Some(' '),
        }
    }

    let mut replacement_index = 0;
    apply_inline_replacements(nodes, &replacements, &mut replacement_index, context);
}

/// Finds complete `<<` / `>>` pairs across ordinary inline text nodes.
/// Protected nodes and URL ranges split quote context; raw HTML tags are
/// transparent so a pair can enclose ordinary inline HTML.
fn matched_guillemet_tokens(
    items: &[InlineItem<'_>],
    protected_urls: &[Option<Vec<Range<usize>>>],
) -> Vec<Vec<GuillemetToken>> {
    let mut tokens: Vec<Vec<GuillemetToken>> = (0..items.len()).map(|_| Vec::new()).collect();
    let mut pending = Vec::new();

    for (item_index, item) in items.iter().enumerate() {
        let InlineItem::Text {
            value,
            protected,
            escaped,
            ..
        } = item
        else {
            match item {
                InlineItem::Boundary => pending.clear(),
                InlineItem::HtmlBoundary | InlineItem::SoftBreak => {}
                InlineItem::Text { .. } => unreachable!(),
            }
            continue;
        };

        let bytes = value.as_bytes();
        let mut offset = 0;
        while offset < bytes.len() {
            let (marker, opening) = match bytes[offset] {
                b'<' => (b'<', true),
                b'>' => (b'>', false),
                _ => {
                    offset += next_char_at(value, offset).map_or(1, |(_, width)| width);
                    continue;
                }
            };
            if is_exact_doubled_marker(bytes, offset, marker)
                && !is_blocked(offset, protected, escaped)
                && !is_blocked(offset + 1, protected, escaped)
            {
                if opening {
                    // A marker directly in front of an autolink stays
                    // literal; otherwise the generated closing quote can
                    // be emitted as part of the link destination.
                    if !is_protected_immediately_after(items, item_index, offset + 2) {
                        pending.push(PendingGuillemet {
                            item: item_index,
                            offset,
                        });
                    }
                } else if let Some(open) = pending.pop()
                    && has_guillemet_content(items, open.item, open.offset + 2, item_index, offset)
                    && !is_url_protected_near_closer(items, protected_urls, item_index, offset)
                {
                    tokens[open.item].push(GuillemetToken {
                        offset: open.offset,
                        kind: GuillemetTokenKind::Opening,
                    });
                    tokens[item_index].push(GuillemetToken {
                        offset,
                        kind: GuillemetTokenKind::Closing,
                    });
                    for (padding_item, padding_offset) in
                        next_ascii_padding_locations(items, open.item, open.offset + 2)
                    {
                        tokens[padding_item].push(GuillemetToken {
                            offset: padding_offset,
                            kind: GuillemetTokenKind::TrimPadding,
                        });
                    }
                    for (padding_item, padding_offset) in
                        previous_ascii_padding_locations(items, item_index, offset)
                    {
                        tokens[padding_item].push(GuillemetToken {
                            offset: padding_offset,
                            kind: GuillemetTokenKind::TrimPadding,
                        });
                    }
                }
                offset += 2;
            } else {
                offset += 1;
            }
        }
    }

    for item_tokens in &mut tokens {
        item_tokens.sort_unstable_by_key(|token| token.offset);
    }
    tokens
}

fn has_guillemet_content(
    items: &[InlineItem<'_>],
    opening_item: usize,
    opening_content: usize,
    closing_item: usize,
    closing_offset: usize,
) -> bool {
    for (index, item) in items
        .iter()
        .enumerate()
        .take(closing_item + 1)
        .skip(opening_item)
    {
        match item {
            InlineItem::Text { value, .. } => {
                let start = if index == opening_item {
                    opening_content
                } else {
                    0
                };
                let end = if index == closing_item {
                    closing_offset
                } else {
                    value.len()
                };
                if value.get(start..end).is_some_and(|content| {
                    content.chars().any(|character| !character.is_whitespace())
                }) {
                    return true;
                }
            }
            InlineItem::Boundary | InlineItem::SoftBreak => return true,
            InlineItem::HtmlBoundary => {}
        }
    }
    false
}

fn is_ascii_padding(byte: Option<u8>) -> bool {
    matches!(byte, Some(b' ' | b'\t'))
}

fn next_ascii_padding_locations(
    items: &[InlineItem<'_>],
    item_index: usize,
    offset: usize,
) -> Vec<(usize, usize)> {
    let mut locations = Vec::new();
    let mut index = item_index;
    let mut cursor = offset;
    while let Some(item) = items.get(index) {
        match item {
            InlineItem::Text {
                value,
                protected,
                escaped,
                ..
            } => {
                while cursor < value.len()
                    && is_ascii_padding(value.as_bytes().get(cursor).copied())
                    && !is_blocked(cursor, protected, escaped)
                {
                    locations.push((index, cursor));
                    cursor += 1;
                }
                if cursor < value.len() {
                    return locations;
                }
                index += 1;
                cursor = 0;
            }
            InlineItem::Boundary | InlineItem::HtmlBoundary | InlineItem::SoftBreak => {
                return locations;
            }
        }
    }
    locations
}

fn previous_ascii_padding_locations(
    items: &[InlineItem<'_>],
    item_index: usize,
    offset: usize,
) -> Vec<(usize, usize)> {
    let mut locations = Vec::new();
    let mut index = item_index;
    let mut cursor = offset;
    loop {
        match items.get(index) {
            Some(InlineItem::Text {
                value,
                protected,
                escaped,
                ..
            }) => {
                let mut end = cursor.min(value.len());
                while let Some((start, character)) = value[..end].char_indices().next_back() {
                    if !character.is_ascii()
                        || !is_ascii_padding(Some(character as u8))
                        || is_blocked(start, protected, escaped)
                    {
                        return locations;
                    }
                    locations.push((index, start));
                    end = start;
                }
                let Some(previous) = index.checked_sub(1) else {
                    return locations;
                };
                index = previous;
                cursor = usize::MAX;
            }
            Some(InlineItem::Boundary | InlineItem::HtmlBoundary | InlineItem::SoftBreak)
            | None => {
                return locations;
            }
        }
    }
}

fn is_protected_immediately_after(
    items: &[InlineItem<'_>],
    item_index: usize,
    offset: usize,
) -> bool {
    if let Some(InlineItem::Text {
        value,
        protected,
        escaped,
        ..
    }) = items.get(item_index)
        && offset < value.len()
    {
        return is_blocked(offset, protected, escaped);
    }
    let mut index = item_index + 1;
    while let Some(item) = items.get(index) {
        match item {
            InlineItem::Text {
                value,
                protected,
                escaped,
                ..
            } => {
                if value.is_empty() {
                    index += 1;
                    continue;
                }
                return is_blocked(0, protected, escaped);
            }
            InlineItem::Boundary | InlineItem::HtmlBoundary | InlineItem::SoftBreak => {
                return false;
            }
        }
    }
    false
}

fn is_url_protected_near_closer(
    items: &[InlineItem<'_>],
    protected_urls_by_item: &[Option<Vec<Range<usize>>>],
    item_index: usize,
    offset: usize,
) -> bool {
    let mut index = item_index;
    let mut cursor = offset;
    loop {
        match items.get(index) {
            Some(InlineItem::Text { value, .. }) => {
                let mut end = cursor.min(value.len());
                while let Some((start, character)) = value[..end].char_indices().next_back() {
                    if protected_urls_by_item
                        .get(index)
                        .and_then(Option::as_deref)
                        .unwrap_or_default()
                        .iter()
                        .any(|range| range.start <= start && start < range.end)
                    {
                        return true;
                    }
                    if !(character.is_ascii()
                        && (character.is_ascii_punctuation()
                            || is_ascii_padding(Some(character as u8))))
                    {
                        return false;
                    }
                    end = start;
                }
                let Some(previous) = index.checked_sub(1) else {
                    return false;
                };
                index = previous;
                cursor = usize::MAX;
            }
            Some(InlineItem::Boundary | InlineItem::HtmlBoundary | InlineItem::SoftBreak)
            | None => return false,
        }
    }
}

fn is_exact_doubled_marker(bytes: &[u8], offset: usize, marker: u8) -> bool {
    bytes.get(offset..offset + 2) == Some(&[marker, marker])
        && (offset == 0 || bytes[offset - 1] != marker)
        && bytes.get(offset + 2) != Some(&marker)
}

fn collect_inline_items<'arena, const GUILLEMET_DIGRAPHS: bool>(
    nodes: &[Node<'arena>],
    context: &TransformContext<'arena>,
    raw_html_spans: &[Span],
    items: &mut Vec<InlineItem<'arena>>,
    protected_urls_by_item: &mut Vec<Option<Vec<Range<usize>>>>,
) {
    let mut index = 0usize;
    while index < nodes.len() {
        if matches!(nodes[index], Node::Text(_)) {
            let run_start = index;
            while index < nodes.len() && matches!(nodes[index], Node::Text(_)) {
                index += 1;
            }
            let run_end = index;

            if run_end - run_start == 1
                && let Node::Text(text) = &nodes[run_start]
            {
                let is_raw_html = !raw_html_spans.is_empty()
                    && !text.value.is_empty()
                    && !text.span.is_empty()
                    && raw_html_spans
                        .iter()
                        .any(|span| text.span.start < span.end && span.start < text.span.end);
                let (protected, protected_urls) = if GUILLEMET_DIGRAPHS {
                    let urls = context.find_autolink_ranges(text.value);
                    let protected = if is_raw_html {
                        if text.value.is_empty() {
                            Vec::new()
                        } else {
                            std::iter::once(0..text.value.len()).collect()
                        }
                    } else {
                        urls.clone()
                    };
                    (protected, Some(urls))
                } else {
                    let protected = if is_raw_html {
                        if text.value.is_empty() {
                            Vec::new()
                        } else {
                            std::iter::once(0..text.value.len()).collect()
                        }
                    } else {
                        context.find_autolink_ranges(text.value)
                    };
                    (protected, None)
                };
                items.push(InlineItem::Text {
                    value: text.value,
                    protected,
                    escaped: escaped_source_ranges::<GUILLEMET_DIGRAPHS>(
                        context.source(),
                        text.span,
                        text.value,
                    ),
                });
                if GUILLEMET_DIGRAPHS {
                    protected_urls_by_item.push(protected_urls);
                }
                continue;
            }

            let run = TextRun::from_slice(&nodes[run_start..run_end], run_start..run_end);
            let is_raw_html = !raw_html_spans.is_empty() && {
                let run_span = run.source_span();
                raw_html_spans
                    .iter()
                    .any(|span| run_span.start < span.end && span.start < run_span.end)
            };
            let protected_urls = GUILLEMET_DIGRAPHS.then(|| run.protected_url_ranges(context));
            let protected = if is_raw_html {
                std::iter::once(0..run.value().len()).collect()
            } else if let Some(protected_urls) = &protected_urls {
                protected_urls.clone()
            } else {
                run.protected_url_ranges(context)
            };
            let mut byte_cursor = 0usize;

            for node in &nodes[run_start..run_end] {
                let Node::Text(text) = node else {
                    continue;
                };
                let segment_end = byte_cursor + text.value.len();
                let mut node_protected = Vec::new();
                for range in &protected {
                    let start = range.start.max(byte_cursor);
                    let end = range.end.min(segment_end);
                    if start < end {
                        node_protected.push(start - byte_cursor..end - byte_cursor);
                    }
                }
                let node_protected_urls = protected_urls.as_ref().map(|urls| {
                    let mut sliced = Vec::new();
                    for range in urls {
                        let start = range.start.max(byte_cursor);
                        let end = range.end.min(segment_end);
                        if start < end {
                            sliced.push(start - byte_cursor..end - byte_cursor);
                        }
                    }
                    sliced
                });
                items.push(InlineItem::Text {
                    value: text.value,
                    protected: node_protected,
                    escaped: escaped_source_ranges::<GUILLEMET_DIGRAPHS>(
                        context.source(),
                        text.span,
                        text.value,
                    ),
                });
                if GUILLEMET_DIGRAPHS {
                    protected_urls_by_item.push(node_protected_urls);
                }
                byte_cursor = segment_end;
            }
            continue;
        }

        let node = &nodes[index];
        index += 1;
        match node {
            Node::Span(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::Text(_) => {}
            Node::Emphasis(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::Strong(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::Highlight(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::Delete(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::Insertion(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::Superscript(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::Subscript(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::MdxJsxTextElement(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::Link(node) if is_url_label(node.url, &node.children) => {
                items.push(InlineItem::Boundary);
                if GUILLEMET_DIGRAPHS {
                    protected_urls_by_item.push(None);
                }
            }
            Node::Link(node) => {
                collect_inline_items::<GUILLEMET_DIGRAPHS>(
                    &node.children,
                    context,
                    raw_html_spans,
                    items,
                    protected_urls_by_item,
                );
            }
            Node::Break(_) => {
                items.push(InlineItem::SoftBreak);
                if GUILLEMET_DIGRAPHS {
                    protected_urls_by_item.push(None);
                }
            }
            Node::Html(_) => {
                items.push(InlineItem::HtmlBoundary);
                if GUILLEMET_DIGRAPHS {
                    protected_urls_by_item.push(None);
                }
            }
            Node::InlineCode(_)
            | Node::InlineMath(_)
            | Node::Image(_)
            | Node::FootnoteReference(_)
            | Node::MdxTextExpression(_)
            | Node::ThematicBreak(_)
            | Node::Paragraph(_)
            | Node::Heading(_)
            | Node::BlockQuote(_)
            | Node::List(_)
            | Node::ListItem(_)
            | Node::CodeBlock(_)
            | Node::MathBlock(_)
            | Node::Table(_)
            | Node::Figure(_)
            | Node::DefinitionList(_)
            | Node::DefinitionListTerm(_)
            | Node::DefinitionListDefinition(_)
            | Node::Definition(_)
            | Node::FootnoteDefinition(_)
            | Node::MdxJsxFlowElement(_)
            | Node::MdxjsEsm(_)
            | Node::MdxFlowExpression(_) => {
                items.push(InlineItem::Boundary);
                if GUILLEMET_DIGRAPHS {
                    protected_urls_by_item.push(None);
                }
            }
        }
    }
}

fn apply_inline_replacements<'arena>(
    nodes: &mut [Node<'arena>],
    replacements: &[Option<String>],
    replacement_index: &mut usize,
    context: &TransformContext<'arena>,
) {
    for node in nodes {
        match node {
            Node::Span(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
            }
            Node::Text(text) => {
                if let Some(Some(value)) = replacements.get(*replacement_index) {
                    context.replace_text_value(text, value);
                }
                *replacement_index += 1;
            }
            Node::Emphasis(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
            }
            Node::Strong(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
            }
            Node::Highlight(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
            }
            Node::Delete(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
            }
            Node::Insertion(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
            }
            Node::Superscript(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
            }
            Node::Subscript(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
            }
            Node::MdxJsxTextElement(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
            }
            Node::Link(node) if is_url_label(node.url, &node.children) => {}
            Node::Link(node) => {
                apply_inline_replacements(
                    &mut node.children,
                    replacements,
                    replacement_index,
                    context,
                );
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
            | Node::InlineCode(_)
            | Node::InlineMath(_)
            | Node::Break(_)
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
}

fn is_url_label(url: &str, children: &[Node<'_>]) -> bool {
    matches!(children, [Node::Text(text)] if text.value == url)
}

fn next_char_after_items(items: &[InlineItem<'_>]) -> Vec<Option<char>> {
    let mut next_after = vec![None; items.len()];
    let mut next = None;

    for index in (0..items.len()).rev() {
        next_after[index] = next;
        match &items[index] {
            InlineItem::Text {
                value,
                protected,
                escaped,
                ..
            } => match first_context_char(value, protected, escaped) {
                ContextChar::Char(character) => next = Some(character),
                ContextChar::Empty => {}
                ContextChar::Boundary => next = None,
            },
            InlineItem::Boundary | InlineItem::HtmlBoundary => next = None,
            InlineItem::SoftBreak => next = Some(' '),
        }
    }

    next_after
}

enum ContextChar {
    Char(char),
    Empty,
    Boundary,
}

fn first_context_char(
    value: &str,
    protected: &[Range<usize>],
    escaped: &[Range<usize>],
) -> ContextChar {
    if value.is_empty() {
        return ContextChar::Empty;
    }
    if is_blocked(0, protected, escaped) {
        return ContextChar::Boundary;
    }
    match value.chars().next() {
        Some(character) => ContextChar::Char(character),
        None => ContextChar::Empty,
    }
}

/// ASCII characters no typography rule starts at.
///
/// Non-ASCII characters are missing because they include authored quotes, and
/// a space because it depends on its neighbors.
const PLAIN: [bool; 256] = {
    let mut plain = [false; 256];
    let mut byte = 0u8;
    while byte < 0x80 {
        plain[byte as usize] = !matches!(byte, b' ' | b'"' | b'\'' | b'-' | b'.');
        byte += 1;
    }
    plain
};

/// Length of the prefix of `text` that [`transform_text`] would copy without
/// a decision.
///
/// With `spaces`, that includes a space whose predecessor in the run is not a
/// digit. A leading space never counts: its predecessor is in `QuoteState`.
fn plain_run_len(text: &[u8], spaces: bool) -> usize {
    let mut previous = b'0';
    text.iter()
        .take_while(|&&byte| {
            let plain =
                PLAIN[usize::from(byte)] || (byte == b' ' && spaces && !previous.is_ascii_digit());
            previous = byte;
            plain
        })
        .count()
}

#[allow(clippy::too_many_arguments)]
fn transform_text<const GUILLEMET_DIGRAPHS: bool>(
    value: &str,
    protected: &[Range<usize>],
    escaped: &[Range<usize>],
    next_after: Option<char>,
    items: &[InlineItem<'_>],
    item_index: usize,
    state: &mut QuoteState,
    options: TypographyOptions,
    guillemet_tokens: &[GuillemetToken],
) -> Option<String> {
    let mut result: Option<String> = None;
    let mut copied = 0usize;
    let mut offset = 0usize;
    let mut protected_index = 0usize;
    let mut escaped_index = 0usize;
    let mut guillemet_index = 0usize;
    // Only the French and the double hyphen rules look at a space that does
    // not follow a digit.
    let plain_spaces = options.language() != TypographyLanguage::French
        && !(options.dashes() && options.language().converts_double_hyphens());

    let emit_edit = |result: &mut Option<String>,
                     copied: &mut usize,
                     edit_start: usize,
                     replacement: &str,
                     edit_end: usize| {
        let buf = result.get_or_insert_with(|| String::with_capacity(value.len()));
        buf.push_str(&value[*copied..edit_start]);
        buf.push_str(replacement);
        *copied = edit_end;
    };

    while offset < value.len() {
        advance_range_index(protected, &mut protected_index, offset);
        advance_range_index(escaped, &mut escaped_index, offset);
        if GUILLEMET_DIGRAPHS {
            while guillemet_tokens
                .get(guillemet_index)
                .is_some_and(|token| token.offset < offset)
            {
                guillemet_index += 1;
            }
        }

        if let Some(range) = protected.get(protected_index)
            && range.start <= offset
            && offset < range.end
        {
            let end = range.end.min(value.len());
            state.reset();
            offset = end;
            continue;
        }

        // No rule reads plain text, so a whole run only leaves its last
        // character as context. The run stops in front of the next range or
        // token, which the code around this handles.
        if PLAIN[usize::from(value.as_bytes()[offset])] {
            let mut limit = value.len();
            for next in [protected.get(protected_index), escaped.get(escaped_index)] {
                limit = next.map_or(limit, |range| limit.min(range.start));
            }
            if GUILLEMET_DIGRAPHS && let Some(token) = guillemet_tokens.get(guillemet_index) {
                limit = limit.min(token.offset);
            }
            if let Some(text) = value.as_bytes().get(offset..limit) {
                let run = plain_run_len(text, plain_spaces);
                if run > 0 {
                    state.previous = Some(char::from(text[run - 1]));
                    offset += run;
                    continue;
                }
            }
        }

        let Some(character) = value[offset..].chars().next() else {
            break;
        };
        let character_end = offset + character.len_utf8();

        if let Some(range) = escaped.get(escaped_index)
            && range.start <= offset
            && offset < range.end
        {
            state.previous = Some(character);
            offset = character_end;
            continue;
        }

        if GUILLEMET_DIGRAPHS
            && let Some(token) = guillemet_tokens.get(guillemet_index)
            && token.offset == offset
        {
            match token.kind {
                GuillemetTokenKind::TrimPadding => {
                    if is_ascii_padding(value.as_bytes().get(offset).copied()) {
                        emit_edit(&mut result, &mut copied, offset, "", offset + 1);
                        offset += 1;
                    }
                    guillemet_index += 1;
                    continue;
                }
                GuillemetTokenKind::Opening | GuillemetTokenKind::Closing => {
                    let replacement = if matches!(token.kind, GuillemetTokenKind::Opening) {
                        let primary = state.stack.last().is_none_or(|frame| !frame.primary);
                        state.stack.push(QuoteFrame {
                            source: '<',
                            primary,
                        });
                        quote_marks(options.language(), primary).open
                    } else {
                        let frame = state
                            .stack
                            .iter()
                            .rposition(|frame| frame.source == '<')
                            .map(|index| state.stack.remove(index));
                        quote_marks(options.language(), frame.is_none_or(|frame| frame.primary))
                            .close
                    };
                    emit_edit(&mut result, &mut copied, offset, replacement, offset + 2);
                    state.observe(replacement);
                    offset += 2;
                    guillemet_index += 1;
                    continue;
                }
            }
        }

        if character == '.'
            && options.ellipses()
            && value[offset..].starts_with("...")
            && !is_blocked(offset + 1, protected, escaped)
            && !is_blocked(offset + 2, protected, escaped)
        {
            emit_edit(&mut result, &mut copied, offset, "…", offset + 3);
            state.previous = Some('…');
            offset += 3;
            continue;
        }

        if character == '-' && options.dashes() && options.language().converts_double_hyphens() {
            if value[offset..].starts_with("---")
                && dash_boundary(
                    state.previous,
                    next_context_char(
                        value,
                        offset + 3,
                        protected,
                        escaped,
                        items,
                        item_index,
                        next_after,
                    ),
                )
            {
                emit_edit(&mut result, &mut copied, offset, "—", offset + 3);
                state.previous = Some('—');
                offset += 3;
                continue;
            }
            if value[offset..].starts_with("--")
                && dash_boundary(
                    state.previous,
                    next_context_char(
                        value,
                        offset + 2,
                        protected,
                        escaped,
                        items,
                        item_index,
                        next_after,
                    ),
                )
            {
                emit_edit(&mut result, &mut copied, offset, "—", offset + 2);
                state.previous = Some('—');
                offset += 2;
                continue;
            }
        }

        if character == ' ' {
            if options.language() == TypographyLanguage::French {
                let next = next_context_char(
                    value,
                    character_end,
                    protected,
                    escaped,
                    items,
                    item_index,
                    next_after,
                );
                if is_french_punctuation(next) {
                    emit_edit(&mut result, &mut copied, offset, "\u{00a0}", character_end);
                    state.previous = Some('\u{00a0}');
                    offset = character_end;
                    continue;
                }
            }

            if options.language().converts_measurement_spaces()
                && state
                    .previous
                    .is_some_and(|previous| previous.is_ascii_digit())
                && has_unit_after(value, character_end, protected, escaped)
            {
                emit_edit(&mut result, &mut copied, offset, "\u{00a0}", character_end);
                state.previous = Some('\u{00a0}');
                offset = character_end;
                continue;
            }

            if options.dashes()
                && options.language().converts_double_hyphens()
                && state
                    .previous
                    .is_some_and(|previous| !previous.is_whitespace())
            {
                let following_dash_length = dash_sequence_length(&value[character_end..]);
                if following_dash_length > 0
                    && next_context_char(
                        value,
                        character_end + following_dash_length,
                        protected,
                        escaped,
                        items,
                        item_index,
                        next_after,
                    )
                    .is_none_or(|ch| ch.is_whitespace() || is_closing_punctuation(ch))
                {
                    emit_edit(&mut result, &mut copied, offset, "\u{00a0}", character_end);
                    state.previous = Some('\u{00a0}');
                    offset = character_end;
                    continue;
                }
            }

            state.previous = Some(' ');
            offset = character_end;
            continue;
        }

        if character == '\'' || character == '"' {
            let next = next_context_char(
                value,
                character_end,
                protected,
                escaped,
                items,
                item_index,
                next_after,
            );
            if character == '\''
                && state.previous.is_some_and(char::is_alphanumeric)
                && next.is_some_and(char::is_alphanumeric)
            {
                if options.language().converts_apostrophes() {
                    emit_edit(&mut result, &mut copied, offset, "’", character_end);
                    state.previous = Some('’');
                } else {
                    state.previous = Some(character);
                }
                offset = character_end;
                continue;
            }

            if let Some(replacement) = state.replace_quote(character, next, options.language()) {
                emit_edit(&mut result, &mut copied, offset, replacement, character_end);
                state.observe(replacement);
                offset = character_end;
                continue;
            }

            state.previous = Some(character);
            offset = character_end;
            continue;
        }

        // Letters of any script are far more common than authored quotes and
        // need neither `next_context_char` nor `observe_authored_quote`.
        if is_unicode_quote(character) {
            let next = next_context_char(
                value,
                character_end,
                protected,
                escaped,
                items,
                item_index,
                next_after,
            );
            state.observe_authored_quote(character, next, options.language());
        }
        state.previous = Some(character);
        offset = character_end;
    }

    result.map(|mut buf| {
        buf.push_str(&value[copied..]);
        buf
    })
}

fn advance_range_index(ranges: &[Range<usize>], index: &mut usize, offset: usize) {
    while ranges.get(*index).is_some_and(|range| range.end <= offset) {
        *index += 1;
    }
}

fn is_blocked(offset: usize, protected: &[Range<usize>], escaped: &[Range<usize>]) -> bool {
    protected
        .iter()
        .chain(escaped)
        .any(|range| range.start <= offset && offset < range.end)
}

fn next_context_char(
    value: &str,
    offset: usize,
    protected: &[Range<usize>],
    escaped: &[Range<usize>],
    items: &[InlineItem<'_>],
    item_index: usize,
    next_after: Option<char>,
) -> Option<char> {
    if offset < value.len() {
        if is_blocked(offset, protected, escaped) {
            return None;
        }
        return value[offset..].chars().next();
    }

    let mut index = item_index + 1;
    while let Some(item) = items.get(index) {
        match item {
            InlineItem::Text {
                value,
                protected,
                escaped,
                ..
            } => match first_context_char(value, protected, escaped) {
                ContextChar::Char(character) => return Some(character),
                ContextChar::Empty => index += 1,
                ContextChar::Boundary => return None,
            },
            InlineItem::Boundary | InlineItem::HtmlBoundary => return None,
            InlineItem::SoftBreak => return Some(' '),
        }
    }
    next_after
}

fn can_open_quote(previous: Option<char>, next: Option<char>) -> bool {
    next.is_some_and(|character| !character.is_whitespace())
        && previous
            .is_none_or(|character| character.is_whitespace() || is_opening_punctuation(character))
}

fn can_close_quote(previous: char) -> bool {
    previous.is_alphanumeric() || is_closing_punctuation(previous)
}

fn is_opening_punctuation(character: char) -> bool {
    matches!(
        character,
        '(' | '[' | '{' | '<' | '«' | '„' | '‚' | '“' | '‘'
    )
}

fn is_closing_punctuation(character: char) -> bool {
    matches!(
        character,
        ')' | ']' | '}' | '>' | ',' | '.' | '!' | '?' | ';' | ':' | '»' | '”' | '’' | '“' | '‘'
    )
}

fn dash_boundary(previous: Option<char>, next: Option<char>) -> bool {
    previous.is_none_or(|character| character.is_whitespace() || is_opening_punctuation(character))
        && next
            .is_none_or(|character| character.is_whitespace() || is_closing_punctuation(character))
}

fn dash_sequence_length(value: &str) -> usize {
    if value.starts_with("---") {
        3
    } else if value.starts_with("--") {
        2
    } else {
        0
    }
}

fn quote_marks(language: TypographyLanguage, primary: bool) -> QuoteMarks {
    match (language, primary) {
        (TypographyLanguage::English, true) => QuoteMarks {
            open: "“",
            close: "”",
        },
        (TypographyLanguage::English, false) => QuoteMarks {
            open: "‘",
            close: "’",
        },
        (TypographyLanguage::Spanish, true) => QuoteMarks {
            open: "«",
            close: "»",
        },
        (TypographyLanguage::Spanish, false) => QuoteMarks {
            open: "“",
            close: "”",
        },
        (TypographyLanguage::French, true) => QuoteMarks {
            open: "«\u{202f}",
            close: "\u{202f}»",
        },
        (TypographyLanguage::French, false) => QuoteMarks {
            open: "“",
            close: "”",
        },
        (TypographyLanguage::Portuguese, true) => QuoteMarks {
            open: "«",
            close: "»",
        },
        (TypographyLanguage::Portuguese, false) => QuoteMarks {
            open: "“",
            close: "”",
        },
        (TypographyLanguage::German, true) => QuoteMarks {
            open: "„",
            close: "“",
        },
        (TypographyLanguage::German, false) => QuoteMarks {
            open: "‚",
            close: "‘",
        },
        (TypographyLanguage::Italian, true) => QuoteMarks {
            open: "«",
            close: "»",
        },
        (TypographyLanguage::Italian, false) => QuoteMarks {
            open: "“",
            close: "”",
        },
        (TypographyLanguage::Dutch, true) => QuoteMarks {
            open: "‘",
            close: "’",
        },
        (TypographyLanguage::Dutch, false) => QuoteMarks {
            open: "“",
            close: "”",
        },
        (TypographyLanguage::Polish, true) => QuoteMarks {
            open: "„",
            close: "”",
        },
        (TypographyLanguage::Polish, false) => QuoteMarks {
            open: "‚",
            close: "‘",
        },
        (TypographyLanguage::Russian, true) => QuoteMarks {
            open: "«",
            close: "»",
        },
        (TypographyLanguage::Russian, false) => QuoteMarks {
            open: "„",
            close: "“",
        },
        (TypographyLanguage::Ukrainian, true) => QuoteMarks {
            open: "«",
            close: "»",
        },
        (TypographyLanguage::Ukrainian, false) => QuoteMarks {
            open: "„",
            close: "“",
        },
        (TypographyLanguage::Czech, true) => QuoteMarks {
            open: "„",
            close: "“",
        },
        (TypographyLanguage::Czech, false) => QuoteMarks {
            open: "‚",
            close: "‘",
        },
        (TypographyLanguage::Danish, true) => QuoteMarks {
            open: "»",
            close: "«",
        },
        (TypographyLanguage::Danish, false) => QuoteMarks {
            open: "„",
            close: "“",
        },
        (TypographyLanguage::Finnish, true) => QuoteMarks {
            open: "”",
            close: "”",
        },
        (TypographyLanguage::Finnish, false) => QuoteMarks {
            open: "’",
            close: "’",
        },
        (TypographyLanguage::NorwegianBokmal, true) => QuoteMarks {
            open: "«",
            close: "»",
        },
        (TypographyLanguage::NorwegianBokmal, false) => QuoteMarks {
            open: "‘",
            close: "’",
        },
        (TypographyLanguage::Swedish, true) => QuoteMarks {
            open: "”",
            close: "”",
        },
        (TypographyLanguage::Swedish, false) => QuoteMarks {
            open: "’",
            close: "’",
        },
    }
}

/// Whether `character` is a quotation mark of any supported language.
const fn is_unicode_quote(character: char) -> bool {
    matches!(character, '«' | '»' | '‹' | '›' | '‘'..='‟')
}

fn symmetric_quote_level(character: char, language: TypographyLanguage) -> Option<bool> {
    for primary in [true, false] {
        let marks = quote_marks(language, primary);
        if marks.open == marks.close && marks.open.starts_with(character) {
            return Some(primary);
        }
    }
    None
}

fn authored_quote_event(character: char, language: TypographyLanguage) -> Option<(bool, bool)> {
    let primary = quote_marks(language, true);
    let secondary = quote_marks(language, false);
    let primary_open = primary.open.chars().next()?;
    let primary_close = primary.close.chars().last()?;
    let secondary_open = secondary.open.chars().next()?;
    let secondary_close = secondary.close.chars().last()?;

    if character == primary_open {
        Some((true, true))
    } else if character == primary_close {
        Some((false, true))
    } else if character == secondary_open {
        Some((true, false))
    } else if character == secondary_close {
        Some((false, false))
    } else {
        None
    }
}

fn is_french_punctuation(character: Option<char>) -> bool {
    matches!(character, Some(';' | ':' | '!' | '?'))
}

fn has_unit_after(
    value: &str,
    offset: usize,
    protected: &[Range<usize>],
    escaped: &[Range<usize>],
) -> bool {
    const UNITS: &[&str] = &["km/h", "°C", "km", "cm", "mm", "kg", "mg", "m", "g", "%"];
    if is_blocked(offset, protected, escaped) {
        return false;
    }
    UNITS.iter().any(|unit| {
        let Some(end) = offset.checked_add(unit.len()) else {
            return false;
        };
        if value
            .get(offset..end)
            .is_none_or(|candidate| candidate != *unit)
            || protected
                .iter()
                .chain(escaped)
                .any(|range| range.start < end && range.end > offset)
        {
            return false;
        }
        value[end..]
            .chars()
            .next()
            .is_none_or(|character| !character.is_alphanumeric())
    })
}

fn escaped_source_ranges<const GUILLEMET_DIGRAPHS: bool>(
    source: &str,
    span: Span,
    value: &str,
) -> Vec<Range<usize>> {
    let Some(raw) = source.get(span.start as usize..span.end as usize) else {
        return Vec::new();
    };
    // Unchanged source text cannot contain backslash escapes or HTML entities
    // (both shorten the decoded value relative to the raw Markdown slice).
    if raw == value || !raw.as_bytes().iter().any(|&b| b == b'\\' || b == b'&') {
        return Vec::new();
    }
    let mut raw_quotes = Vec::new();
    let mut raw_offset = 0;

    while raw_offset < raw.len() {
        if raw[raw_offset..].starts_with('\\')
            && let Some((character, width)) = next_char_at(raw, raw_offset + 1)
            && character.is_ascii_punctuation()
        {
            if matches!(character, '\'' | '"')
                || (GUILLEMET_DIGRAPHS && matches!(character, '<' | '>'))
            {
                raw_quotes.push((character, true));
            }
            // Always consume both bytes of a valid backslash escape (including
            // `\\`) so `\\"` is never misread as an escaped quote.
            raw_offset += 1 + width;
            continue;
        }

        if raw[raw_offset..].starts_with('&')
            && let Some((character, end)) = entity_at(raw, raw_offset)
            && (matches!(character, '\'' | '"')
                || (GUILLEMET_DIGRAPHS && matches!(character, '<' | '>')))
        {
            raw_quotes.push((character, true));
            raw_offset = end;
            continue;
        }

        if let Some((character, width)) = next_char_at(raw, raw_offset) {
            if matches!(character, '\'' | '"')
                || (GUILLEMET_DIGRAPHS && matches!(character, '<' | '>'))
            {
                raw_quotes.push((character, false));
            }
            raw_offset += width;
        } else {
            break;
        }
    }

    let text_quotes: Vec<_> = value
        .char_indices()
        .filter(|(_, character)| {
            matches!(character, '\'' | '"')
                || (GUILLEMET_DIGRAPHS && matches!(character, '<' | '>'))
        })
        .collect();

    if raw_quotes.len() != text_quotes.len()
        || raw_quotes
            .iter()
            .zip(&text_quotes)
            .any(|((raw_character, _), (_, text_character))| raw_character != text_character)
    {
        return Vec::new();
    }

    raw_quotes
        .iter()
        .zip(text_quotes)
        .filter_map(|((_, escaped), (offset, character))| {
            escaped.then_some(offset..offset + character.len_utf8())
        })
        .collect()
}

fn next_char_at(value: &str, offset: usize) -> Option<(char, usize)> {
    let character = value.get(offset..)?.chars().next()?;
    Some((character, character.len_utf8()))
}

fn entity_at(value: &str, start: usize) -> Option<(char, usize)> {
    let semicolon = value[start..].find(';')? + start;
    let name = &value[start + 1..semicolon];
    let character = if let Some(numeric) = name.strip_prefix('#') {
        if let Some(hexadecimal) = numeric
            .strip_prefix('x')
            .or_else(|| numeric.strip_prefix('X'))
        {
            u32::from_str_radix(hexadecimal, 16)
                .ok()
                .and_then(char::from_u32)?
        } else {
            numeric.parse::<u32>().ok().and_then(char::from_u32)?
        }
    } else {
        match name {
            "quot" => '"',
            "apos" => '\'',
            "lt" | "LT" => '<',
            "gt" | "GT" => '>',
            _ => return None,
        }
    };
    Some((character, semicolon + 1))
}

#[cfg(test)]
mod tests {
    use super::{
        TypographyLanguage, TypographyOptions, UnsupportedTypographyLanguage, is_unicode_quote,
        quote_marks,
    };

    #[test]
    fn parses_only_the_fifteen_reviewed_language_codes() {
        for language in [
            "cs", "da", "de", "en", "es", "fi", "fr", "it", "nb", "nl", "pl", "pt", "ru", "sv",
            "uk",
        ] {
            assert_eq!(
                language
                    .parse::<TypographyLanguage>()
                    .map(TypographyLanguage::as_str),
                Ok(language)
            );
        }
        assert_eq!(
            "en-US".parse::<TypographyLanguage>(),
            Err(UnsupportedTypographyLanguage {
                language: "en-US".to_owned(),
            })
        );
    }

    #[test]
    fn every_language_uses_known_quotation_marks() {
        for language in [
            TypographyLanguage::English,
            TypographyLanguage::Spanish,
            TypographyLanguage::French,
            TypographyLanguage::Portuguese,
            TypographyLanguage::German,
            TypographyLanguage::Italian,
            TypographyLanguage::Dutch,
            TypographyLanguage::Polish,
            TypographyLanguage::Russian,
            TypographyLanguage::Ukrainian,
            TypographyLanguage::Czech,
            TypographyLanguage::Danish,
            TypographyLanguage::Finnish,
            TypographyLanguage::NorwegianBokmal,
            TypographyLanguage::Swedish,
        ] {
            for primary in [true, false] {
                let marks = quote_marks(language, primary);
                // The marks `observe_authored_quote` compares with.
                for mark in [marks.open.chars().next(), marks.close.chars().last()] {
                    assert!(mark.is_some_and(is_unicode_quote), "{language:?}: {mark:?}");
                }
            }
        }
    }

    #[test]
    fn dash_and_ellipsis_toggles_are_independent() {
        let options = TypographyOptions::new(TypographyLanguage::English)
            .with_dashes(false)
            .with_ellipses(true);
        assert!(!options.dashes());
        assert!(options.ellipses());
    }
}
