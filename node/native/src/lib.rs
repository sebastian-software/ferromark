pub mod batch;
#[cfg(feature = "boundary-bench")]
pub mod boundary;
pub mod code_callback;
mod default_renderer;
pub mod document;
pub mod highlighted_html;
pub mod input;
pub mod jsx;
pub mod jsx_compiler;
mod options;
pub mod output;
pub mod packed;
pub mod plugins;
pub mod projection;
pub mod text;

use std::collections::HashMap;
use std::sync::Arc;

use crate::batch::{HtmlBatch, Sources};
use crate::input::Utf8Input;
use crate::options::{CoreOptions, addon_defaults};
use crate::output::{OutputText, js_string};
use ferromark::{
    AbbreviationOptions, Allocator, HeadingIdPlanner, HtmlRenderHooks, HtmlRenderer, Parser,
    ParserOptions,
    ast::{Node, Visit},
};
use ferromark_transforms::{
    EmojiShortcodesPass, GitHubReferencesPass, TransformContext, TransformPipeline,
    TypographyLanguage, TypographyOptions, TypographyPass,
};
use napi::bindgen_prelude::{AsyncTask, Buffer, Either3, Error, Null, Result, Status, Undefined};
use napi::{Env, JsString};
use napi_derive::napi;

#[cfg(feature = "panic-test")]
#[napi(catch_unwind)]
pub fn __test_panic_unwind() {
    panic!("ferromark N-API panic-unwind verification");
}

// Renders `markdown` on the thread's kept renderer and panics while the
// renderer is still out of its slot, so the verification can check that later
// calls render as before.
#[cfg(feature = "panic-test")]
#[napi(catch_unwind)]
pub fn __test_panic_in_default_renderer(
    #[napi(ts_arg_type = "string | Uint8Array")] markdown: Utf8Input,
) -> Result<()> {
    render_one_shot(markdown.try_as_str()?, None, |_| {
        panic!("ferromark N-API panic-unwind verification in the kept renderer")
    })
}

#[napi(object)]
#[derive(Clone)]
pub struct TypographyConfig {
    pub language: Option<String>,
    pub dashes: Option<bool>,
    pub ellipses: Option<bool>,
}

#[napi(object)]
#[derive(Clone)]
pub struct NativePassConfig {
    pub kind: Option<String>,
    pub language: Option<String>,
    pub dashes: Option<bool>,
    pub ellipses: Option<bool>,
    pub repository: Option<String>,
}

#[napi(object)]
#[derive(Clone)]
pub struct Options {
    pub render_policy: Option<String>,
    pub allow_html: Option<bool>,
    pub tables: Option<bool>,
    pub merged_table_cells: Option<bool>,
    pub table_colgroup: Option<bool>,
    pub table_column_names: Option<bool>,
    pub table_attributes: Option<bool>,
    pub strikethrough: Option<bool>,
    pub superscript: Option<bool>,
    pub subscript: Option<bool>,
    pub task_lists: Option<bool>,
    pub autolink_literals: Option<bool>,
    pub disallowed_raw_html: Option<bool>,
    pub footnotes: Option<bool>,
    pub highlight: Option<bool>,
    pub inline_footnotes: Option<bool>,
    pub allow_link_refs: Option<bool>,
    pub front_matter: Option<bool>,
    pub heading_ids: Option<bool>,
    pub heading_offset: Option<f64>,
    pub heading_id_prefix: Option<String>,
    pub heading_attributes: Option<bool>,
    pub math: Option<bool>,
    pub callouts: Option<bool>,
    pub definition_lists: Option<bool>,
    pub line_comments: Option<bool>,
    pub cjk_emphasis: Option<bool>,
    pub mdx: Option<bool>,
    pub image_attributes: Option<bool>,
    pub image_captions: Option<bool>,
    pub extended_attributes: Option<bool>,
    pub bracketed_spans: Option<bool>,
    pub link_base_path: Option<String>,
    pub typography: Option<TypographyConfig>,
    pub passes: Option<Vec<NativePassConfig>>,
    pub blockquote_attributions: Option<bool>,
    pub insertions: Option<bool>,
    pub guillemet_digraphs: Option<bool>,
    pub auto_abbreviations: Option<bool>,
    #[napi(ts_type = "Record<string, string | undefined | null>")]
    pub abbreviations: Option<HashMap<String, Either3<String, Null, Undefined>>>,
    pub preset: Option<String>,
}

fn core_options(options: Option<Options>) -> Result<CoreOptions> {
    let CoreOptions {
        mut parser,
        mut html,
        mut auto_abbreviations,
        mut abbreviations,
        mut heading_level_offset,
        mut heading_id_prefix,
        mut pipeline,
    } = addon_defaults();
    if let Some(options) = options {
        // A preset replaces the syntax defaults first, so every individual
        // option below still overrides it.
        if let Some(preset) = options.preset.as_deref() {
            match preset {
                "ffm" => {
                    // Keep the package's own autolink default; FFM adds syntax only.
                    parser = ParserOptions {
                        autolinks: parser.autolinks,
                        ..ParserOptions::ffm()
                    };
                    auto_abbreviations = true;
                }
                _ => {
                    return Err(Error::new(Status::InvalidArg, "preset must be 'ffm'"));
                }
            }
        }
        if let Some(policy) = options.render_policy {
            html.sanitize = match policy.as_str() {
                "untrusted" => true,
                "trusted" => false,
                _ => {
                    return Err(Error::new(
                        Status::InvalidArg,
                        "renderPolicy must be either 'untrusted' or 'trusted'",
                    ));
                }
            };
        }
        if options.allow_html == Some(false) {
            html.sanitize = true;
        }
        macro_rules! apply {
            ($target:expr, $value:expr) => {
                if let Some(value) = $value {
                    $target = value;
                }
            };
        }
        apply!(parser.tables, options.tables);
        apply!(parser.merged_table_cells, options.merged_table_cells);
        apply!(html.table_colgroup, options.table_colgroup);
        apply!(html.table_column_names, options.table_column_names);
        apply!(parser.table_attributes, options.table_attributes);
        apply!(parser.strikethrough, options.strikethrough);
        apply!(parser.superscript, options.superscript);
        apply!(parser.subscript, options.subscript);
        apply!(parser.task_lists, options.task_lists);
        apply!(parser.autolinks, options.autolink_literals);
        apply!(html.disallow_raw_html, options.disallowed_raw_html);
        apply!(parser.footnotes, options.footnotes);
        apply!(parser.highlight, options.highlight);
        apply!(parser.inline_footnotes, options.inline_footnotes);
        apply!(parser.allow_link_refs, options.allow_link_refs);
        apply!(parser.front_matter, options.front_matter);
        apply!(html.heading_ids, options.heading_ids);
        if let Some(offset) = options.heading_offset {
            if !offset.is_finite()
                || offset.fract() != 0.0
                || offset < f64::from(i32::MIN)
                || offset > f64::from(i32::MAX)
            {
                return Err(Error::new(
                    Status::InvalidArg,
                    "headingOffset must be an integer in the signed 32-bit range",
                ));
            }
            heading_level_offset = offset as i32;
        }
        if let Some(prefix) = options.heading_id_prefix {
            HtmlRenderer::validate_heading_id_prefix(&prefix)
                .map_err(|error| Error::new(Status::InvalidArg, error.to_string()))?;
            heading_id_prefix = prefix;
        }
        apply!(parser.heading_attributes, options.heading_attributes);
        apply!(parser.math, options.math);
        apply!(html.callouts, options.callouts);
        apply!(parser.definition_lists, options.definition_lists);
        apply!(parser.line_comments, options.line_comments);
        apply!(parser.cjk_emphasis, options.cjk_emphasis);
        apply!(parser.mdx, options.mdx);
        apply!(parser.image_attributes, options.image_attributes);
        apply!(parser.image_captions, options.image_captions);
        apply!(parser.extended_attributes, options.extended_attributes);
        apply!(parser.bracketed_spans, options.bracketed_spans);
        apply!(
            parser.blockquote_attributions,
            options.blockquote_attributions
        );
        apply!(parser.insertions, options.insertions);
        apply!(parser.guillemet_digraphs, options.guillemet_digraphs);
        if let Some(base) = options.link_base_path {
            // The JavaScript string is owned, so this becomes `Cow::Owned`;
            // every other renderer option keeps its borrowed default.
            html.base_url = base.into();
            html.convert_md_links = true;
        }
        if let Some(enabled) = options.auto_abbreviations {
            auto_abbreviations = enabled;
        }
        if let Some(overrides) = options.abbreviations {
            abbreviations.overrides = overrides
                .into_iter()
                .filter_map(|(term, entry)| match entry {
                    Either3::A(title) => Some((term, Some(title))),
                    Either3::B(_) => Some((term, None)),
                    Either3::C(()) => None,
                })
                .collect();
        }
        let typography_config = options.typography;
        let pass_configs = options.passes;
        if typography_config.is_some() && pass_configs.is_some() {
            return Err(Error::new(
                Status::InvalidArg,
                "typography cannot be configured alongside ordered passes; put typography in passes",
            ));
        }
        if let Some(config) = typography_config {
            let language = config.language.ok_or_else(|| {
                Error::new(
                    Status::InvalidArg,
                    "typography.language is required when typography is configured",
                )
            })?;
            let language = language
                .parse::<TypographyLanguage>()
                .map_err(|error| Error::new(Status::InvalidArg, error.to_string()))?;
            let mut resolved =
                TypographyOptions::new(language).with_guillemet_digraphs(parser.guillemet_digraphs);
            if let Some(enabled) = config.dashes {
                resolved = resolved.with_dashes(enabled);
            }
            if let Some(enabled) = config.ellipses {
                resolved = resolved.with_ellipses(enabled);
            }
            pipeline.add(TypographyPass::new(resolved));
        }
        if let Some(configs) = pass_configs {
            for (index, config) in configs.into_iter().enumerate() {
                append_native_pass(&mut pipeline, config, index, parser.guillemet_digraphs)?;
            }
        }
    }
    Ok(CoreOptions {
        parser,
        html,
        auto_abbreviations,
        abbreviations,
        heading_level_offset,
        heading_id_prefix,
        pipeline,
    })
}

fn append_native_pass(
    pipeline: &mut TransformPipeline,
    config: NativePassConfig,
    index: usize,
    guillemet_digraphs: bool,
) -> Result<()> {
    let option = |name: &str| format!("passes[{index}].{name}");
    let kind = config.kind.ok_or_else(|| {
        Error::new(
            Status::InvalidArg,
            format!("{} is required", option("kind")),
        )
    })?;

    match kind.as_str() {
        "typography" => {
            if config.repository.is_some() {
                return Err(Error::new(
                    Status::InvalidArg,
                    format!(
                        "{} is only valid for githubReferences",
                        option("repository")
                    ),
                ));
            }
            let language = config.language.ok_or_else(|| {
                Error::new(
                    Status::InvalidArg,
                    format!("{} is required for typography", option("language")),
                )
            })?;
            let language = language
                .parse::<TypographyLanguage>()
                .map_err(|error| Error::new(Status::InvalidArg, error.to_string()))?;
            let mut options =
                TypographyOptions::new(language).with_guillemet_digraphs(guillemet_digraphs);
            if let Some(enabled) = config.dashes {
                options = options.with_dashes(enabled);
            }
            if let Some(enabled) = config.ellipses {
                options = options.with_ellipses(enabled);
            }
            pipeline.add(TypographyPass::new(options));
        }
        "githubReferences" => {
            if config.language.is_some() || config.dashes.is_some() || config.ellipses.is_some() {
                return Err(Error::new(
                    Status::InvalidArg,
                    format!("{} only accepts kind and repository", option("kind")),
                ));
            }
            let repository = config.repository.ok_or_else(|| {
                Error::new(
                    Status::InvalidArg,
                    format!("{} is required for githubReferences", option("repository")),
                )
            })?;
            let pass = GitHubReferencesPass::new(&repository)
                .map_err(|error| Error::new(Status::InvalidArg, error.to_string()))?;
            pipeline.add(pass);
        }
        "emojiShortcodes" => {
            if config.language.is_some()
                || config.dashes.is_some()
                || config.ellipses.is_some()
                || config.repository.is_some()
            {
                return Err(Error::new(
                    Status::InvalidArg,
                    format!("{} only accepts kind", option("kind")),
                ));
            }
            pipeline.add(EmojiShortcodesPass::new());
        }
        _ => {
            return Err(Error::new(
                Status::InvalidArg,
                format!(
                    "{} must be 'githubReferences', 'emojiShortcodes', or 'typography'",
                    option("kind")
                ),
            ));
        }
    }

    Ok(())
}

fn parse_error(error: ferromark::ParseError) -> Error {
    Error::new(Status::InvalidArg, error.to_string())
}

/// The Rust side of `toHtml` and `toHtmlBuffer`, shared with the
/// `boundary-bench` diagnostics so they time exactly the code the exports run.
///
/// Without options, the call renders with this thread's kept renderer (see
/// `default_renderer.rs`); with options, with a renderer of its own. Either
/// way `emit` converts the HTML for JavaScript while the renderer still holds
/// it, and its result is the call's.
fn render_one_shot<T>(
    markdown: &str,
    options: Option<Options>,
    emit: impl FnOnce(&str) -> Result<T>,
) -> Result<T> {
    match options {
        None => default_renderer::render(markdown, emit),
        Some(_) => render_fresh(markdown, options, emit),
    }
}

/// Renders `markdown` with a renderer built for this call, hands the HTML to
/// `emit`, and drops the renderer.
fn render_fresh<T>(
    markdown: &str,
    options: Option<Options>,
    emit: impl FnOnce(&str) -> Result<T>,
) -> Result<T> {
    let mut renderer =
        Renderer::with_allocator(options, Allocator::for_source_len(markdown.len()))?;
    emit(renderer.render_reused(markdown)?)
}

/// Copies HTML into a Node `Buffer`.
///
/// Uses `Buffer` (backed by an owned `Vec<u8>`) rather than `BufferSlice::copy_from`
/// because locked `napi` 3.11.0 constructs its nonempty slice from the opaque
/// `napi_value` handle instead of the allocated data pointer.
fn html_buffer(html: &str) -> Result<Buffer> {
    Ok(html.as_bytes().to_vec().into())
}

// Every export that takes Markdown accepts a string or a `Uint8Array` of UTF-8
// through `Utf8Input` (see `input.rs`), which copies the bytes when the export
// first uses the text. `toHtml` creates its JavaScript string itself, from HTML
// the renderer still holds, and napi-rs declares the `JsString` it returns as
// `string`. (Plain comments: doc comments on exports become the published
// TypeScript declarations.)
#[napi(catch_unwind)]
pub fn to_html<'env>(
    env: &'env Env,
    #[napi(ts_arg_type = "string | Uint8Array")] markdown: Utf8Input,
    options: Option<Options>,
) -> Result<JsString<'env>> {
    render_one_shot(markdown.try_as_str()?, options, |html| js_string(env, html))
}

#[napi(catch_unwind)]
pub fn to_html_buffer(
    #[napi(ts_arg_type = "string | Uint8Array")] markdown: Utf8Input,
    options: Option<Options>,
) -> Result<Buffer> {
    render_one_shot(markdown.try_as_str()?, options, html_buffer)
}

/// Reuses arena storage and HTML buffers; documents never outlive a call.
#[napi]
pub struct Renderer {
    /// The options this renderer came from, for the threads of a batch.
    options: Option<Arc<Options>>,
    allocator: Allocator,
    parser: ParserOptions,
    html: HtmlRenderer,
    html_options: Option<ferromark::HtmlRendererOptions>,
    pipeline: TransformPipeline,
}

#[napi]
impl Renderer {
    #[napi(constructor, catch_unwind)]
    pub fn new(options: Option<Options>) -> Result<Self> {
        let kept = options.clone().map(Arc::new);
        let mut renderer = Self::with_allocator(options, Allocator::new())?;
        renderer.options = kept;
        Ok(renderer)
    }

    /// Internal to the `ferromark` facade: the constructor with packed options.
    #[napi(factory, catch_unwind, js_name = "withPackedOptions")]
    pub fn with_packed_options(
        set: u32,
        on: u32,
        heading_offset: Option<f64>,
        heading_id_prefix: Option<String>,
        link_base_path: Option<String>,
        typography: Option<TypographyConfig>,
        passes: Option<Vec<NativePassConfig>>,
    ) -> Result<Self> {
        let options = packed::unpack(
            set,
            on,
            heading_offset,
            heading_id_prefix,
            link_base_path,
            typography,
            passes,
        );
        Self::new(Some(options))
    }

    // Returns a JavaScript string copied from the renderer's warm output
    // buffer.
    #[napi(catch_unwind, js_name = "toHtml")]
    pub fn to_html<'env>(
        &mut self,
        env: &'env Env,
        #[napi(ts_arg_type = "string | Uint8Array")] markdown: Utf8Input,
    ) -> Result<JsString<'env>> {
        let html = self.render_reused(markdown.try_as_str()?)?;
        let output = js_string(env, html);
        self.trim_retained_buffers();
        output
    }

    #[napi(catch_unwind, js_name = "toHtmlBuffer")]
    pub fn to_html_buffer(
        &mut self,
        #[napi(ts_arg_type = "string | Uint8Array")] markdown: Utf8Input,
    ) -> Result<Buffer> {
        let html = self.render_reused(markdown.try_as_str()?)?;
        let output = html_buffer(html);
        self.trim_retained_buffers();
        output
    }

    // Every input is copied before this returns, so JavaScript can change a
    // `Uint8Array` afterwards.
    #[napi(
        catch_unwind,
        js_name = "toHtmlBatch",
        ts_return_type = "Promise<string[]>"
    )]
    pub fn to_html_batch(
        &self,
        #[napi(ts_arg_type = "(string | Uint8Array)[]")] markdown: Vec<Utf8Input>,
        concurrency: Option<u32>,
    ) -> Result<AsyncTask<HtmlBatch>> {
        let texts = markdown
            .into_iter()
            .map(Utf8Input::try_into_string)
            .collect::<Result<_>>()?;
        Ok(self.batch(Sources::Texts(texts), concurrency))
    }

    #[napi(
        catch_unwind,
        js_name = "toHtmlFiles",
        ts_return_type = "Promise<string[]>"
    )]
    pub fn to_html_files(
        &self,
        paths: Vec<String>,
        concurrency: Option<u32>,
    ) -> Result<AsyncTask<HtmlBatch>> {
        Ok(self.batch(Sources::files(paths), concurrency))
    }
}

impl Renderer {
    fn with_allocator(options: Option<Options>, allocator: Allocator) -> Result<Self> {
        let options = core_options(options)?;
        let html_options = (!options.pipeline.is_empty()).then(|| options.html.clone());
        let html = build_html_renderer(
            options.html,
            options.auto_abbreviations,
            options.abbreviations,
        )
        .with_heading_level_offset(options.heading_level_offset)
        .try_with_heading_id_prefix(options.heading_id_prefix)
        .map_err(|error| Error::new(Status::InvalidArg, error.to_string()))?;
        Ok(Self {
            options: None,
            allocator,
            parser: options.parser,
            html,
            html_options,
            pipeline: options.pipeline,
        })
    }

    fn batch(&self, sources: Sources, concurrency: Option<u32>) -> AsyncTask<HtmlBatch> {
        AsyncTask::new(HtmlBatch::new(self.options.clone(), sources, concurrency))
    }

    /// The Rust side of the reused `toHtml` and `toHtmlBuffer`, and of the
    /// one-shot ones, shared with the `boundary-bench` diagnostics so they
    /// time exactly this code.
    ///
    /// The arena is reset before and after rendering (releasing any multi-chunk
    /// growth immediately once the AST is no longer needed), and
    /// `HtmlRenderer::render_borrowed` clears the output, heading IDs and
    /// footnote state before writing.
    fn render_reused(&mut self, markdown: &str) -> Result<&str> {
        self.allocator.reset();
        let mut document = Parser::with_options(&self.allocator, markdown, self.parser.clone())
            .parse()
            .map_err(parse_error)?;
        if let Some(html_options) = self.html_options.as_ref() {
            let context = TransformContext::new(&self.allocator, markdown, html_options);
            self.pipeline
                .run(&mut document, &context)
                .map_err(|error| Error::new(Status::GenericFailure, error.to_string()))?;
        }
        let html = self.html.render_borrowed(&document);
        self.allocator.reset();
        Ok(html)
    }

    /// Releases oversized arena and renderer buffers after an outlier document
    /// so long-lived `Renderer` instances keep bounded idle memory.
    fn trim_retained_buffers(&mut self) {
        if self.allocator.allocated_bytes() > default_renderer::RETAINED_LIMIT {
            self.allocator = Allocator::new();
        }
        self.html
            .shrink_retained_buffers(default_renderer::RETAINED_LIMIT);
    }
}

#[napi(object)]
pub struct Heading {
    pub level: u32,
    pub id: Option<String>,
    pub text: String,
}

#[napi(object, object_from_js = false)]
pub struct TransformResult {
    #[napi(ts_type = "string")]
    pub html: OutputText,
    pub headings: Vec<Heading>,
    pub front_matter: Option<String>,
}

struct Metadata {
    headings: Vec<Heading>,
    id_planner: HeadingIdPlanner,
    legacy_footnote_targets: HashMap<String, String>,
    legacy_footnote_reference_counts: HashMap<String, usize>,
    legacy_footnote_first_references: HashMap<String, String>,
    heading_ids: bool,
    heading_level_offset: i32,
    heading_id_prefix: String,
}

impl Metadata {
    fn legacy_footnote_target_id(&mut self, identifier: &str) -> String {
        if let Some(id) = self.legacy_footnote_targets.get(identifier) {
            return id.clone();
        }
        let mut base = String::from("fn-");
        base.push_str(identifier);
        let id = self.id_planner.plan(&base);
        self.legacy_footnote_targets
            .insert(identifier.to_owned(), id.clone());
        id
    }

    fn plan_legacy_footnote_reference(&mut self, identifier: &str) {
        let _ = self.legacy_footnote_target_id(identifier);
        let occurrence = self
            .legacy_footnote_reference_counts
            .entry(identifier.to_owned())
            .or_default();
        *occurrence += 1;
        let occurrence = *occurrence;
        if occurrence == 1 {
            let _ = self.legacy_footnote_first_reference_id(identifier);
            return;
        }
        let mut base = String::from("fnref-");
        base.push_str(identifier);
        if occurrence > 1 {
            base.push('-');
            base.push_str(&occurrence.to_string());
        }
        let _ = self.id_planner.plan(&base);
    }

    fn legacy_footnote_first_reference_id(&mut self, identifier: &str) -> String {
        if let Some(id) = self.legacy_footnote_first_references.get(identifier) {
            return id.clone();
        }
        let mut base = String::from("fnref-");
        base.push_str(identifier);
        let id = self.id_planner.plan(&base);
        self.legacy_footnote_first_references
            .insert(identifier.to_owned(), id.clone());
        id
    }
}

impl<'a> Visit<'a> for Metadata {
    fn visit_node(&mut self, node: &Node<'a>) {
        if !matches!(node, Node::Heading(_))
            && let Some(id) = node.explicit_element_id()
        {
            let _ = self.id_planner.plan(id);
        }
        ferromark::ast::walk_node(self, node);
    }

    fn visit_heading(&mut self, heading: &ferromark::ast::Heading<'a>) {
        let text = ferromark::collect_heading_text(&heading.children);
        let id = if self.heading_ids {
            let base = heading
                .explicit_id()
                .map_or_else(|| ferromark::slugify_heading(&text), str::to_owned);
            let mut requested = self.heading_id_prefix.clone();
            requested.push_str(&base);
            Some(self.id_planner.plan(&requested))
        } else {
            None
        };
        self.headings.push(Heading {
            level: u32::from(ferromark::map_heading_level(
                heading.depth,
                self.heading_level_offset,
            )),
            id,
            text,
        });
        ferromark::ast::walk_heading(self, heading);
    }

    fn visit_footnote_reference(&mut self, footnote_ref: &ferromark::ast::FootnoteReference<'a>) {
        self.plan_legacy_footnote_reference(footnote_ref.identifier);
    }

    fn visit_footnote_definition(&mut self, footnote_def: &ferromark::ast::FootnoteDefinition<'a>) {
        let _ = self.legacy_footnote_target_id(footnote_def.identifier);
        ferromark::ast::walk_footnote_definition(self, footnote_def);
        let _ = self.legacy_footnote_first_reference_id(footnote_def.identifier);
    }
}

pub(crate) use code_callback::CodeCallback;

fn render_document(
    markdown: &str,
    options: CoreOptions,
    callback: Option<CodeCallback<'_>>,
    collect_metadata: bool,
) -> Result<TransformResult> {
    if let Some(callback) = callback {
        let mut hooks = code_callback::JsCodeHooks::new(callback);
        let output =
            render_document_with_hooks(markdown, options, Some(&mut hooks), collect_metadata);
        code_callback::finish(&mut hooks, output)
    } else {
        render_document_with_hooks::<ferromark::NoHtmlRenderHooks>(
            markdown,
            options,
            None,
            collect_metadata,
        )
    }
}

pub(crate) fn render_document_with_hooks<H: HtmlRenderHooks>(
    markdown: &str,
    mut options: CoreOptions,
    hooks: Option<&mut H>,
    collect_metadata: bool,
) -> Result<TransformResult> {
    let allocator = Allocator::for_source_len(markdown.len());
    let mut document = Parser::with_options(&allocator, markdown, options.parser)
        .parse()
        .map_err(parse_error)?;
    if !options.pipeline.is_empty() {
        let context = TransformContext::new(&allocator, markdown, &options.html);
        options
            .pipeline
            .run(&mut document, &context)
            .map_err(|error| Error::new(Status::GenericFailure, error.to_string()))?;
    }
    let headings = if collect_metadata {
        let mut metadata = Metadata {
            headings: Vec::new(),
            id_planner: HeadingIdPlanner::new(),
            legacy_footnote_targets: HashMap::new(),
            legacy_footnote_reference_counts: HashMap::new(),
            legacy_footnote_first_references: HashMap::new(),
            heading_ids: options.html.heading_ids,
            heading_level_offset: options.heading_level_offset,
            heading_id_prefix: options.heading_id_prefix.clone(),
        };
        metadata.visit_document(&document);
        metadata.headings
    } else {
        Vec::new()
    };
    let front_matter = if collect_metadata {
        document
            .front_matter
            .as_ref()
            .map(|front| front.value.to_owned())
    } else {
        None
    };
    let mut renderer = build_html_renderer(
        options.html,
        options.auto_abbreviations,
        options.abbreviations,
    )
    .with_heading_level_offset(options.heading_level_offset)
    .try_with_heading_id_prefix(options.heading_id_prefix)
    .map_err(|error| Error::new(Status::InvalidArg, error.to_string()))?;
    let html = match hooks {
        Some(hooks) => renderer.render_with_code_hooks(&document, hooks),
        None => renderer.render(&document),
    };
    Ok(TransformResult {
        html: html.into(),
        headings,
        front_matter,
    })
}

fn build_html_renderer(
    html: ferromark::HtmlRendererOptions,
    auto_abbreviations: bool,
    abbreviations: AbbreviationOptions,
) -> HtmlRenderer {
    if auto_abbreviations {
        HtmlRenderer::with_options_and_abbreviations(html, abbreviations)
    } else {
        HtmlRenderer::with_options(html)
    }
}

#[napi(catch_unwind)]
pub fn transform(
    #[napi(ts_arg_type = "string | Uint8Array")] markdown: Utf8Input,
    options: Option<Options>,
) -> Result<TransformResult> {
    render_document(markdown.try_as_str()?, core_options(options)?, None, true)
}

#[napi(catch_unwind, ts_return_type = "string")]
pub fn to_html_with_renderer(
    #[napi(ts_arg_type = "string | Uint8Array")] markdown: Utf8Input,
    options: Option<Options>,
    #[napi(
        ts_arg_type = "(code: string, language: string | null | undefined, meta: string | null | undefined, block: CodeBlockStage) => string | CodeHookResult | null | undefined"
    )]
    renderer: crate::CodeCallback<'_>,
) -> Result<OutputText> {
    Ok(render_document(
        markdown.try_as_str()?,
        core_options(options)?,
        Some(renderer),
        false,
    )?
    .html)
}

#[napi(catch_unwind)]
pub fn transform_with_renderer(
    #[napi(ts_arg_type = "string | Uint8Array")] markdown: Utf8Input,
    options: Option<Options>,
    #[napi(
        ts_arg_type = "(code: string, language: string | null | undefined, meta: string | null | undefined, block: CodeBlockStage) => string | CodeHookResult | null | undefined"
    )]
    renderer: crate::CodeCallback<'_>,
) -> Result<TransformResult> {
    render_document(
        markdown.try_as_str()?,
        core_options(options)?,
        Some(renderer),
        true,
    )
}
