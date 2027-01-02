use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use ferromark::allocator::Allocator;
use ferromark::parser::Parser;
use ferromark::renderer::{HtmlRenderer, HtmlRendererOptions};

const MARKDOWN: &str = r"# Renderer benchmark

> [!NOTE]
> Visit https://example.com and use **care**.

This paragraph contains *emphasis*, `code`, and a [link](/guide.md).
";

fn bench_fresh_renderer(c: &mut Criterion) {
    let allocator = Allocator::for_source_len(MARKDOWN.len());
    let document = Parser::new(&allocator, MARKDOWN).parse().unwrap();
    let mut group = c.benchmark_group("fresh_renderer");
    group.throughput(Throughput::Bytes(MARKDOWN.len() as u64));

    group.bench_function("static_defaults", |b| {
        b.iter(|| {
            let html = HtmlRenderer::new().render(black_box(&document));
            black_box(html);
        });
    });
    group.bench_function("owned_defaults", |b| {
        b.iter(|| {
            let html = HtmlRenderer::with_options(HtmlRendererOptions::default())
                .render(black_box(&document));
            black_box(html);
        });
    });

    group.finish();
}

/// Raw HTML as documents have it: a table of short cells, inline tags between
/// words, and a long comment without a tag.
fn bench_disallowed_raw_html(c: &mut Criterion) {
    let row = "<tr>\n  <td><code>allowJs</code></td>\n  <td>\n    <p><code>boolean</code></p>\n  \
               </td>\n  <td>Allow JavaScript files to be a part of your program.</td>\n</tr>\n";
    let inputs = [
        (
            "table",
            format!("<table><tbody>\n{}</tbody></table>\n", row.repeat(100)),
        ),
        (
            "inline",
            "Press <kbd>Ctrl</kbd> and <b>wait</b>,<br>then read on.\n\n".repeat(200),
        ),
        (
            "comment",
            format!("<!--\n{}-->\n", "Nothing but words in here.\n".repeat(400)),
        ),
    ];
    let mut group = c.benchmark_group("raw_html");
    for (name, markdown) in &inputs {
        let allocator = Allocator::for_source_len(markdown.len());
        let document = Parser::new(&allocator, markdown).parse().unwrap();
        group.throughput(Throughput::Bytes(markdown.len() as u64));
        for disallow_raw_html in [false, true] {
            let mut renderer = HtmlRenderer::with_options(HtmlRendererOptions {
                disallow_raw_html,
                ..HtmlRendererOptions::new()
            });
            let filter = if disallow_raw_html {
                "filtered"
            } else {
                "as_is"
            };
            group.bench_function(format!("{name}/{filter}"), |b| {
                b.iter(|| {
                    black_box(renderer.render_borrowed(black_box(&document)));
                });
            });
        }
    }
    group.finish();
}

criterion_group!(benches, bench_fresh_renderer, bench_disallowed_raw_html);
criterion_main!(benches);
