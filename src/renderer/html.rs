//! HTML renderer implementation.
//!
//! The renderer is organized as a small public facade with focused internal modules:
//! options, escaping, autolinking, code annotations, heading helpers, and visitor
//! rendering. This keeps each implementation file near a reviewable size while
//! preserving the crate-level `HtmlRenderer` API.

mod abbreviation;
mod autolink;
mod code_annotations;
mod escape;
#[cfg(feature = "ferriki")]
mod ferriki_integration;
mod heading;
mod html_attr;
mod mdx_payload;
mod options;
mod renderer;
mod tagfilter;

#[cfg(test)]
mod tests;

pub use autolink::{AutolinkMatcher, find_autolink_ranges};
pub(super) use escape::write_js_string_into;
#[cfg(feature = "ferriki")]
pub use ferriki_integration::FerrikiHighlightHooks;
pub use heading::claim_footnote_slug;
pub use heading::{
    HEADING_PERMALINK_CLASS, HeadingIdPlanner, InvalidHeadingIdPrefix, collect_heading_text,
    map_heading_level, slugify_heading,
};
pub use options::{AbbreviationOptions, CodeAnnotationSyntax, HtmlRendererOptions};
pub use renderer::{
    CodeHighlightInput, HighlightedCodeBlock, HtmlCodeBlockInput, HtmlRenderContext,
    HtmlRenderControl, HtmlRenderHooks, HtmlRenderer, NoHtmlRenderHooks,
};
