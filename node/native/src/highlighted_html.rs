//! Reads the lines of a code block out of Ferriki's finished HTML.
//!
//! `createLineHighlighter` gets a string from `@ferriki/core`, and Ferromark
//! needs one fragment per line with its own start tags and escapes. Without
//! transformers Ferriki renders that string in Rust, several times faster than
//! it hands tokens to JavaScript. So the addon takes the string apart too, and
//! for its own renderer the lines never become JavaScript values.
//!
//! The result is the same as JavaScript makes of Ferriki's tokens. Any markup
//! Ferriki does not write for tokens gives `None`, and the facade reads the
//! tokens instead.

use std::cell::Cell;
use std::fmt::Write as _;

use napi::bindgen_prelude::{External, Result};
use napi_derive::napi;

use crate::code_callback::CodeHookResult;
use crate::input::Utf8Input;

/// Lines that wait in JavaScript for the renderer that asked for them.
pub(crate) type PendingLines = External<Cell<Option<CodeHookResult>>>;

/// Takes the lines out of highlighted HTML and keeps them in the addon, as the
/// result of the facade's highlighting stage.
#[napi(ts_return_type = "object | null")]
pub fn read_highlighted_html(
    #[napi(ts_arg_type = "string")] html: Utf8Input<'_>,
    dual: bool,
) -> Result<Option<PendingLines>> {
    let block = lines_from_html(html.try_as_str()?, dual)
        .and_then(|(lines, style)| block_colors(lines, style, dual));
    Ok(block.map(|block| External::new(Cell::new(Some(block)))))
}

/// The lines of highlighted HTML and the style of its `<pre>`.
#[napi(object, object_from_js = false)]
pub struct HighlightedHtml {
    pub lines: Vec<String>,
    pub style: String,
}

/// Takes the lines out of highlighted HTML for a caller in JavaScript. The
/// facade reads the block colors, which gives the same object as its tokens.
#[napi]
pub fn highlighted_html_lines(
    #[napi(ts_arg_type = "string")] html: Utf8Input<'_>,
    dual: bool,
) -> Result<Option<HighlightedHtml>> {
    let block = lines_from_html(html.try_as_str()?, dual);
    Ok(block.map(|(lines, style)| HighlightedHtml {
        lines,
        style: style.to_owned(),
    }))
}

const CODE_START: &str = "<code><span class=\"line\">";
const LINE_BREAK: &str = "</span>\n<span class=\"line\">";
const CODE_END: &str = "</span></code></pre>";

/// Start tags to remember. A theme has few styles, so a list is searched faster
/// than a map, and starting over when it is full keeps that search short.
const MAX_START_TAGS: usize = 64;

/// Returns the lines and the style of the `<pre>`. `dual` tells whether a light
/// and a dark theme were requested.
fn lines_from_html(html: &str, dual: bool) -> Option<(Vec<String>, &str)> {
    let (_class, rest) = html.strip_prefix("<pre class=\"")?.split_once('"')?;
    let (attributes, rest) = rest.split_once('>')?;
    if attributes.contains('&') {
        return None;
    }
    let mut rest = rest.strip_prefix(CODE_START)?.strip_suffix(CODE_END)?;

    let mut lines = Vec::new();
    let mut line = String::new();
    let mut start_tags: Vec<(&str, String)> = Vec::new();
    while !rest.is_empty() {
        let Some(token) = rest.strip_prefix("<span") else {
            rest = rest.strip_prefix(LINE_BREAK)?;
            lines.push(line.clone());
            line.clear();
            continue;
        };
        let (attributes, token) = token.split_once('>')?;
        let known = start_tags.iter().position(|(key, _)| *key == attributes);
        let index = if let Some(index) = known {
            index
        } else {
            if start_tags.len() == MAX_START_TAGS {
                start_tags.clear();
            }
            start_tags.push((attributes, start_tag(attributes, dual)?));
            start_tags.len() - 1
        };
        let tag = start_tags[index].1.as_str();
        let start = line.len();
        line.push_str(tag);
        rest = push_text(&mut line, token)?.strip_prefix("</span>")?;
        if line.len() == start + tag.len() {
            line.truncate(start);
        } else if !tag.is_empty() {
            line.push_str("</span>");
        }
    }
    lines.push(line);

    let style = attributes
        .split_once(" style=\"")
        .and_then(|(_, style)| style.split_once('"'))
        .map_or("", |(style, _)| style);
    Some((lines, style))
}

/// Appends the text before the next `<` with Ferromark's escapes, and returns
/// what follows. Ferriki writes two escapes and leaves `>` as it is.
fn push_text<'a>(line: &mut String, source: &'a str) -> Option<&'a str> {
    let mut rest = source;
    loop {
        let end = rest
            .bytes()
            .position(|byte| matches!(byte, b'<' | b'>' | b'&'))?;
        let (plain, special) = rest.split_at(end);
        line.push_str(plain);
        let (source, escaped) = match special.as_bytes()[0] {
            b'<' => return Some(special),
            b'>' => (">", "&gt;"),
            _ => [
                ("&#x3C;", "&lt;"),
                ("&#x26;", "&amp;"),
                ("&lt;", "&lt;"),
                ("&amp;", "&amp;"),
                ("&gt;", "&gt;"),
            ]
            .into_iter()
            .find(|(source, _)| special.starts_with(source))?,
        };
        line.push_str(escaped);
        rest = &special[source.len()..];
    }
}

/// The start tag Ferromark writes for a token, or `""` for one without style.
fn start_tag(attributes: &str, dual: bool) -> Option<String> {
    if attributes.is_empty() {
        return Some(String::new());
    }
    let style = attributes.strip_prefix(" style=\"")?.strip_suffix('"')?;
    if style.is_empty() || style.contains(['"', '&', '\'']) {
        return None;
    }
    let css = if dual {
        pair_style(style)?
    } else {
        style.to_owned()
    };
    Some(format!("<span style=\"{}\">", css.replace('<', "&lt;")))
}

/// What one theme of a pair sets for a token.
#[derive(Default)]
struct Variant<'a> {
    color: &'a str,
    font_style: &'a str,
    font_weight: &'a str,
    text_decoration: &'a str,
}

const ITALIC: u8 = 1;
const BOLD: u8 = 2;
const UNDERLINE: u8 = 4;
const STRIKETHROUGH: u8 = 8;

impl Variant<'_> {
    /// `TextMate` font style flags.
    fn font(&self) -> u8 {
        [self.font_style, self.font_weight, self.text_decoration]
            .into_iter()
            .map(|value| match value {
                "italic" => ITALIC,
                "bold" => BOLD,
                "underline" => UNDERLINE,
                "line-through" => STRIKETHROUGH,
                "underline line-through" => UNDERLINE | STRIKETHROUGH,
                _ => 0,
            })
            .fold(0, |flags, flag| flags | flag)
    }
}

/// Turns Ferriki's variables for a theme pair into the style that
/// `dualTokenStyle` in `index.mjs` writes.
fn pair_style(style: &str) -> Option<String> {
    let mut light = Variant::default();
    let mut dark = Variant::default();
    for (name, value) in declarations(style)? {
        let name = name.to_ascii_lowercase();
        let (theme, property) = match name.strip_prefix("--shiki-light") {
            Some(property) => (&mut light, property),
            None => (&mut dark, name.strip_prefix("--shiki-dark")?),
        };
        match property {
            // Ferriki writes `inherit` for a property that only the other
            // theme sets. As a color it may also be the theme's own value.
            "" if value == "inherit" => return None,
            "" => theme.color = value,
            "-font-style" => theme.font_style = value,
            "-font-weight" => theme.font_weight = value,
            "-text-decoration" => theme.text_decoration = value,
            _ => return None,
        }
    }

    let mut css = Css::default();
    if !light.color.is_empty() {
        css.declare("color", light.color);
        css.declare("--shiki-light", light.color);
    }
    if !dark.color.is_empty() {
        css.declare("--shiki-dark", dark.color);
    }
    let (light, dark) = (light.font(), dark.font());
    for (flag, property, on) in [
        (ITALIC, "font-style", "italic"),
        (BOLD, "font-weight", "bold"),
    ] {
        if (light | dark) & flag != 0 {
            let value = |font: u8| if font & flag != 0 { on } else { "normal" };
            css.declare_pair(property, value(light), value(dark));
        }
    }
    let (light, dark) = (text_decoration(light), text_decoration(dark));
    if [light, dark] != ["none"; 2] {
        css.declare_pair("text-decoration", light, dark);
    }
    // Tokens without a style get no tag.
    (!css.0.is_empty()).then_some(css.0)
}

const fn text_decoration(font: u8) -> &'static str {
    match (font & UNDERLINE != 0, font & STRIKETHROUGH != 0) {
        (true, true) => "underline line-through",
        (true, false) => "underline",
        (false, true) => "line-through",
        (false, false) => "none",
    }
}

#[derive(Default)]
struct Css(String);

impl Css {
    fn declare(&mut self, name: &str, value: &str) {
        let separator = if self.0.is_empty() { "" } else { ";" };
        // Writing to a `String` does not fail.
        let _ = write!(self.0, "{separator}{name}:{value}");
    }

    fn declare_pair(&mut self, property: &str, light: &str, dark: &str) {
        self.declare(property, light);
        self.declare(&format!("--shiki-light-{property}"), light);
        self.declare(&format!("--shiki-dark-{property}"), dark);
    }
}

/// Adds the block colors from the style of Ferriki's `<pre>`.
fn block_colors(lines: Vec<String>, style: &str, dual: bool) -> Option<CodeHookResult> {
    let mut block = CodeHookResult {
        html: None,
        lines: Some(lines),
        foreground: None,
        background: None,
        dark_foreground: None,
        dark_background: None,
    };
    for (name, value) in declarations(style)? {
        let field = match (dual, name.to_ascii_lowercase().as_str()) {
            (false, "color") | (true, "--shiki-light") => &mut block.foreground,
            (false, "background-color") | (true, "--shiki-light-bg") => &mut block.background,
            (true, "--shiki-dark") => &mut block.dark_foreground,
            (true, "--shiki-dark-bg") => &mut block.dark_background,
            _ => continue,
        };
        *field = Some(value.to_owned());
    }
    Some(block)
}

/// The declarations of a style attribute, of which later ones win.
///
/// Rust and JavaScript do not agree on all whitespace outside ASCII, so a style
/// with other characters is left to the tokens.
fn declarations(style: &str) -> Option<impl Iterator<Item = (&str, &str)>> {
    style.is_ascii().then(|| {
        style
            .split(';')
            .filter_map(|declaration| declaration.split_once(':'))
            .filter(|(name, _)| !name.is_empty())
            .map(|(name, value)| (name.trim(), value.trim()))
    })
}

#[cfg(test)]
mod tests {
    use super::{MAX_START_TAGS, lines_from_html};

    fn lines(body: &str, dual: bool) -> Option<Vec<String>> {
        let html =
            format!("<pre class=\"x\"><code><span class=\"line\">{body}</span></code></pre>");
        Some(lines_from_html(&html, dual)?.0)
    }

    #[test]
    fn text_keeps_its_characters_and_gets_ferromarks_escapes() {
        for (source, expected) in [
            ("a > b", "a &gt; b"),
            ("&#x3C;ü&#x26;amp;日", "&lt;ü&amp;amp;日"),
            ("&lt;&amp;&gt;", "&lt;&amp;&gt;"),
            ("", ""),
        ] {
            let line = lines(&format!("<span>{source}</span>"), false);
            assert_eq!(line, Some(vec![expected.to_owned()]), "{source:?}");
        }
        assert_eq!(lines("<span>&#x22;</span>", false), None);
        assert_eq!(lines("<span>&", false), None);
    }

    #[test]
    fn empty_tokens_leave_no_tag_behind() {
        let body = "<span style=\"color:red\"></span><span style=\"color:red\">a</span>\
                    </span>\n<span class=\"line\">";
        let expected = ["<span style=\"color:red\">a</span>", ""];
        assert_eq!(
            lines(body, false).as_deref(),
            Some(&expected.map(str::to_owned)[..])
        );
    }

    #[test]
    fn more_styles_than_a_theme_has_keep_their_tags() {
        let body = (0..MAX_START_TAGS * 2 + 1)
            .chain([0, 1, 0])
            .map(|index| format!("<span style=\"color:#{index:06}\">x</span>"))
            .collect::<Vec<_>>()
            .concat();
        assert_eq!(lines(&body, false), Some(vec![body]));
    }

    #[test]
    fn a_pair_writes_every_font_property_for_both_themes() {
        let style = "--shiki-light:#111;--shiki-light-text-decoration:underline line-through;\
                     --shiki-dark:#eee;--shiki-dark-font-weight:bold";
        let expected = "<span style=\"color:#111;--shiki-light:#111;--shiki-dark:#eee;\
                        font-weight:normal;--shiki-light-font-weight:normal;\
                        --shiki-dark-font-weight:bold;text-decoration:underline line-through;\
                        --shiki-light-text-decoration:underline line-through;\
                        --shiki-dark-text-decoration:none\">a</span>";
        let body = format!("<span style=\"{style}\">a</span>");
        assert_eq!(lines(&body, true), Some(vec![expected.to_owned()]));
        for style in [
            "--shiki-light:inherit",
            "--shiki-lighter:red",
            "--shiki-light-font-size:1",
            "color:red",
            "--shiki-light:\u{85}red",
            "--shiki-dark-font-style:inherit",
        ] {
            assert_eq!(
                lines(&format!("<span style=\"{style}\">a</span>"), true),
                None,
                "{style}"
            );
        }
    }
}
