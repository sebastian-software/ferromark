//! Training driver for the published Node addon's profile-guided build.
//!
//! `node/ferromark/scripts/build-native.mjs` builds this binary with
//! `-Cprofile-generate`, runs it over the frozen benchmark corpus and merges the
//! raw counters into a profile that the real `napi build` consumes through
//! `-Cprofile-use`. `ferromark-node` is `publish = false`, so this target is a
//! build tool and never ships.
//!
//! The binary links `ferromark` directly: a `cdylib` cannot be used as a library
//! target, and the addon's own N-API surface is a thin wrapper around the parser
//! and renderer that the training run exercises here. It does compile the
//! addon's own `src/options.rs`, so the configurations trained below start from
//! the very same defaults the shipped addon starts from and cannot drift.
//!
//! Usage: `pgo_train <corpus-directory> <milliseconds-per-file-and-lifecycle>`.
//! The directory holds one `.md` file per corpus case. Every file is run through
//! the four option combinations the addon reaches, each in the addon's two
//! lifecycles: a fresh allocator/renderer per document, and a retained allocator
//! and renderer reused across documents. After that, every file goes through the
//! entry points beyond plain HTML rendering; see [`Workload`]. The corpus is
//! plain Markdown, so an authored MDX document supplies module syntax,
//! components, expressions, and text for the native passes to replace.

// This is a build tool driven by a Node script; its progress summary is the only
// record of what the training run covered in a CI log.
#![allow(clippy::print_stdout)]

#[path = "../options.rs"]
mod options;

use std::error::Error;
use std::ffi::OsStr;
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};

use ferromark::{
    Allocator, HtmlRenderer, HtmlRendererOptions, JsxModuleOptions, JsxRenderer,
    JsxRendererOptions, MarkdownProjectionOptions, OutlineOptions, ParseError, Parser,
    ParserOptions, TextExtractionOptions,
};
use ferromark_transforms::{
    EmojiShortcodesPass, GitHubReferencesPass, TransformContext, TransformPipeline,
    TypographyLanguage, TypographyOptions, TypographyPass,
};

use crate::options::{CoreOptions, addon_defaults};

/// Module syntax, components, and expressions, which the corpus doesn't have.
const MDX_SAMPLE: &str = include_str!("../../training/sample.mdx");

/// How many corpus documents' worth of time [`MDX_SAMPLE`] gets.
const MDX_SAMPLE_WEIGHT: u32 = 16;

/// The option combinations the addon's entry points reach, every one of them
/// built from [`addon_defaults`] rather than from a core preset:
///
/// - `default`: what `toHtml(markdown)` uses with no options at all, with the
///   sanitizing output boundary the Node package defaults to.
/// - `trusted`: the same, with `renderPolicy: 'trusted'` turning sanitizing off.
/// - `extensions`: the default plus every syntax switch a Node option can turn
///   on, which is the widest parser and renderer the addon can be asked for.
/// - `mdx`: the default plus `mdx`, which changes how content is scanned
///   rather than adding constructs to the same scan.
fn configurations() -> [(&'static str, CoreOptions); 4] {
    [
        ("default", addon_defaults()),
        ("trusted", trusted()),
        ("extensions", every_extension()),
        ("mdx", with_mdx()),
    ]
}

/// `renderPolicy: 'trusted'`, the addon's only other output boundary.
fn trusted() -> CoreOptions {
    let mut options = addon_defaults();
    options.html.sanitize = false;
    options
}

/// Every syntax extension the addon's `Options` can switch on at once.
///
/// MDX is deliberately absent: it is its own configuration below, because it
/// changes how inline content is scanned rather than adding a construct.
fn every_extension() -> CoreOptions {
    let CoreOptions {
        mut parser,
        mut html,
        auto_abbreviations,
        abbreviations,
        heading_level_offset,
        heading_id_prefix,
        pipeline,
    } = addon_defaults();
    parser.tables = true;
    parser.merged_table_cells = true;
    parser.table_attributes = true;
    parser.strikethrough = true;
    parser.superscript = true;
    parser.subscript = true;
    parser.task_lists = true;
    parser.autolinks = true;
    parser.footnotes = true;
    parser.highlight = true;
    parser.inline_footnotes = true;
    parser.allow_link_refs = true;
    parser.front_matter = true;
    parser.heading_attributes = true;
    parser.math = true;
    parser.definition_lists = true;
    parser.line_comments = true;
    parser.cjk_emphasis = true;
    parser.image_attributes = true;
    parser.image_captions = true;
    parser.extended_attributes = true;
    parser.bracketed_spans = true;
    parser.blockquote_attributions = true;
    parser.insertions = true;
    parser.guillemet_digraphs = true;
    html.table_colgroup = true;
    html.table_column_names = true;
    html.disallow_raw_html = true;
    CoreOptions {
        parser,
        html,
        auto_abbreviations,
        abbreviations,
        heading_level_offset,
        heading_id_prefix,
        pipeline,
    }
}

/// The addon default with `mdx` on.
fn with_mdx() -> CoreOptions {
    let mut options = addon_defaults();
    options.parser.mdx = true;
    options
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(directory), Some(budget), None) =
        (arguments.next(), arguments.next(), arguments.next())
    else {
        return Err(
            "usage: pgo_train <corpus-directory> <milliseconds-per-file-and-lifecycle>".into(),
        );
    };
    let budget = Duration::from_millis(budget.parse::<u64>()?);
    let directory = Path::new(&directory);
    let sources = read_corpus(directory)?;
    if sources.is_empty() {
        return Err(format!("no .md files in {}", directory.display()).into());
    }

    let configurations = configurations();
    let start = Instant::now();
    let mut iterations: u64 = 0;
    for (name, source) in &sources {
        for (label, configuration) in &configurations {
            let (parser, html) = (&configuration.parser, &configuration.html);
            iterations += train_fresh(source, parser, html, budget)
                .map_err(|error| format!("{name} [{label}] fresh: {error}"))?;
            iterations += train_reuse(source, parser, html, budget)
                .map_err(|error| format!("{name} [{label}] reuse: {error}"))?;
        }
    }

    for workload in Workload::ALL {
        for (name, source) in &sources {
            iterations += workload
                .train(source, false, budget)
                .map_err(|error| format!("{name} [{workload:?}]: {error}"))?;
        }
        iterations += workload
            .train(MDX_SAMPLE, true, budget * MDX_SAMPLE_WEIGHT)
            .map_err(|error| format!("MDX sample [{workload:?}]: {error}"))?;
    }

    println!(
        "pgo_train: {} files x ({} configurations x 2 lifecycles + {} workloads), \
         {iterations} iterations in {:.1}s",
        sources.len(),
        configurations.len(),
        Workload::ALL.len(),
        start.elapsed().as_secs_f64(),
    );
    Ok(())
}

/// The addon's entry points besides plain HTML rendering.
#[derive(Clone, Copy, Debug)]
enum Workload {
    /// `compileJsx`.
    Body,
    /// `compileJsxModule`.
    Module,
    /// `metadata`, `extractText`, `projectMarkdown`, and the references of a
    /// prepared document.
    Analysis,
    /// `toHtml` with `passes`.
    Passes,
}

impl Workload {
    const ALL: [Self; 4] = [Self::Body, Self::Module, Self::Analysis, Self::Passes];

    fn train(self, source: &str, mdx: bool, budget: Duration) -> Result<u64, Box<dyn Error>> {
        let CoreOptions {
            mut parser, html, ..
        } = addon_defaults();
        parser.mdx = mdx;
        parser.mdx_compatible = mdx;
        parser.front_matter = mdx;
        let jsx = || JsxRendererOptions {
            heading_ids: html.heading_ids,
            callouts: html.callouts,
            ..JsxRendererOptions::default()
        };
        let mut pipeline = TransformPipeline::new();
        pipeline.add(GitHubReferencesPass::new("owner/repository")?);
        pipeline.add(EmojiShortcodesPass::new());
        pipeline.add(TypographyPass::new(TypographyOptions::new(
            TypographyLanguage::English,
        )));

        let start = Instant::now();
        let mut iterations = 0;
        loop {
            let allocator = Allocator::for_source_len(source.len());
            let mut document =
                Parser::with_options(&allocator, black_box(source), parser.clone()).parse()?;
            match self {
                Self::Body => {
                    black_box(JsxRenderer::with_options(jsx()).render(&document, source));
                }
                Self::Module => {
                    black_box(JsxRenderer::with_options(jsx()).render_module(
                        &document,
                        source,
                        &JsxModuleOptions {
                            filename: Some("document.mdx".to_owned()),
                            ..JsxModuleOptions::default()
                        },
                    )?);
                }
                Self::Analysis => {
                    black_box(document.outline(&OutlineOptions::default()));
                    black_box(document.extract_text(&TextExtractionOptions {
                        include_block_code: true,
                        rendering: jsx(),
                    }));
                    black_box(document.collect_references(source));
                    black_box(
                        document.project_markdown(source, &MarkdownProjectionOptions::default())?,
                    );
                }
                Self::Passes => {
                    let context = TransformContext::new(&allocator, source, &html);
                    pipeline.run(&mut document, &context)?;
                    black_box(HtmlRenderer::with_options(html.clone()).render(&document));
                }
            }
            iterations += 1;
            if start.elapsed() >= budget {
                return Ok(iterations);
            }
        }
    }
}

/// Reads every `.md` file in `directory` in a stable order.
fn read_corpus(directory: &Path) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let mut sources = Vec::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.extension() == Some(OsStr::new("md")) {
            let name = path
                .file_stem()
                .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
            sources.push((name, fs::read_to_string(&path)?));
        }
    }
    sources.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(sources)
}

/// One arena and one renderer per document, as `transform` and one-shot calls
/// with options or with long Markdown use them.
fn train_fresh(
    source: &str,
    parser: &ParserOptions,
    html: &HtmlRendererOptions,
    budget: Duration,
) -> Result<u64, ParseError> {
    let start = Instant::now();
    let mut iterations = 0;
    loop {
        let allocator = Allocator::for_source_len(source.len());
        let document =
            Parser::with_options(&allocator, black_box(source), parser.clone()).parse()?;
        let mut renderer = HtmlRenderer::with_options(html.clone());
        black_box(renderer.render(&document));
        iterations += 1;
        if start.elapsed() >= budget {
            return Ok(iterations);
        }
    }
}

/// A retained arena reset per document and a retained renderer writing into its
/// own buffer, as the `Renderer` class and one-shot calls without options use
/// them.
fn train_reuse(
    source: &str,
    parser: &ParserOptions,
    html: &HtmlRendererOptions,
    budget: Duration,
) -> Result<u64, ParseError> {
    let mut allocator = Allocator::for_source_len(source.len());
    let mut renderer = HtmlRenderer::with_options(html.clone());
    let start = Instant::now();
    let mut iterations = 0;
    loop {
        allocator.reset();
        {
            let document =
                Parser::with_options(&allocator, black_box(source), parser.clone()).parse()?;
            black_box(renderer.render_borrowed(&document).len());
        }
        iterations += 1;
        if start.elapsed() >= budget {
            return Ok(iterations);
        }
    }
}
