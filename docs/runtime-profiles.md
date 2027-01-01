# Runtime profiles

Feature cost depends on the document and the integration lifecycle. An enabled
option can add a cheap local branch, a scan even when its syntax is absent, or
substantial work only when a matching construct occurs. A useful profile therefore
defines both accepted syntax and generated HTML before selecting options.

The current numbers come from the
[January 2027 study](reports/2027-01-01-runtime-profiles/README.md) of the core at
`1a3f0af5`, after [optimization round 7](reports/2027-01-02-perf-round-7/README.md).
It measures 46 options at three sizes and six profiles on 13 mixed documents from
37 B to 113,609 B, on an Apple M1 Ultra. Parsing, rendering, fresh complete
processing, and retained complete processing are separate measurements. The
[source cost map](runtime-feature-costs.md) explains every public option and its
dependencies; the [harness](../benchmarks/runtime-profiles/README.md) records the
method and exact configurations.

## Options the document doesn't use

These options add work to 4,125 bytes of plain prose, although their syntax never
occurs. HTML and AST are identical with and without them:

| Enabled option | Parsing or rendering | Complete processing with reuse | Parsing or rendering, September 2026 |
| --- | ---: | ---: | ---: |
| Parser GFM autolinks | Parser +25% | +18% | +43% |
| Definition lists | Parser +12% | +8% | +217% |
| Tables | Parser +12% | +8% | +5% |
| Line comments | Parser +3% | +2% | +23% |
| Renderer URL autolinks | Renderer +4% | +1% | +55% |
| A soft break other than a line feed | Renderer +114% | +30% | Ignored |

Highlights, inline footnotes, superscript, math, and MDX add about 2% to parsing
each. They share one scan for inline markers, so another marker doesn't mean
another pass. The other options are within the noise. Plain prose shows such
checks most clearly, because there is little else to do.

The last column comes from the [first study](#earlier-studies) of a revision before
2.0, which still ignored the soft break option. Among the options that worked in
both studies, tables are the only row that grew. A short run with
[4.1.0](reports/2027-01-01-runtime-profiles/older-cores/v4.1.0.json) already showed
10% on the same probe, so the change is older than round 7.

A file that doesn't start with front matter pays nothing for the option. If front
matter is opened and never closed, the search for its end reads the whole file
before parsing starts. That adds 43% to complete retained processing at 4 KiB.

Source spans write an attribute on every block, so they also cost something on
plain prose: 47% of complete retained processing.

## Options the document is full of

Enabling an option on text made only of its syntax shows the price of the
feature. The output differs, so this is not overhead. Complete retained
processing of about 4 KiB, with the option divided by without it:

| Enabled option | Repeated content | Time, on / off |
| --- | --- | ---: |
| Parser GFM autolinks | Bare URLs and email addresses | 12.93× |
| Code annotations | Short annotated code blocks | 3.60× |
| Table column names | Small tables, colgroups already on | 1.56× |
| Heading IDs | Short headings | 1.56× |
| Table colgroups | Small tables | 1.08× |

Don't apply these factors to an article with two headings, a single table, or
one code block without annotations.

Enabling a feature can also shorten parsing, because a whole construct is
recognized at once instead of being handled as ordinary Markdown. The negative
values for task lists or guillemets in the
[full table](reports/2027-01-01-runtime-profiles/FEATURES.md) come from that.
They are not an optimization with the same output.

The time per byte of the active probes stays about the same between 4 KiB and
64 KiB. That fits linear work on these shapes. It doesn't prove linear time for
malformed delimiters or deep nesting.

## What a tailored profile saves

Here only parser extensions are removed that the document doesn't use. HTML
**and AST** stay exactly equal, including front matter and source spans:

| Tailored recipe | Input bytes | Fresh processing time saved | Reused processing time saved | Reused, September 2026 |
| --- | ---: | ---: | ---: | ---: |
| Comments | 345 | 4% | 4% | 18% |
| Article | 4,308 | 8% | 11% | 41% |
| Docs | 65,749 | 6% | 7% | 9% |
| MDX docs | 4,163 | None | None | 14% |

Each row is one synthetic document, made of repeated snippets for that use case, not
an average for its kind. The savings are smaller than in the first study. That fits
the cheaper checks for unused syntax above, but the two studies don't isolate the
cause: the broad configuration has gained options since then, and the processor of
the first host wasn't recorded. Choose a profile for the syntax and HTML you want.
Speed is now a minor reason.

On eleven of the 13 mixed documents, reused processing with the GFM recipe takes
3 to 25% longer than with strict CommonMark. The other two take much longer, for
different reasons. In a short comment with a table, the table becomes a table
(3.3×). A reference page that is one large HTML table keeps the same HTML, but
the GFM tag filter checks each of its tags (2.7×). The [profile
tables](reports/2027-01-01-runtime-profiles/PROFILES.md) list all recipes and
document groups.

## Autolinks in the parser and the renderer

Both options look for bare URLs, with different rules. The parser follows GFM: the
domain needs a dot, and only certain characters may stand in front of the URL. The
renderer also links `http://localhost`, and a URL behind a comma or a square bracket.

On the six probes of the study, enabling both gave the same HTML and AST as the
parser option alone. The second search used to add 13% to retained processing of
plain prose. Round 7 moved it into the escaping pass, and it now adds 1% or less on
all six probes. The recipes below leave the renderer's `autolink_urls` off and
follow the GFM rules. Turn it on if you need its wider rules or custom URL
patterns.

## Candidate use-case recipes

These recipes are measured configurations, not new public constructors or changed
defaults. They start from the explicit CommonMark parser and renderer profiles.
The current `ParserOptions::gfm()` convenience preset includes footnotes;
`gfm_spec()` excludes them. Renderer `Default` separately enables heading IDs,
callouts, fence metadata, and renderer URL autolinking.

| Recipe | Parser additions | Renderer additions | Intended use |
| --- | --- | --- | --- |
| CommonMark | None | None | Basic Markdown with explicitly authored links; a narrow formatting contract |
| GFM spec | Tables, tasks, strikethrough, GFM autolinks | GFM tagfilter | Specification-oriented GFM serialization |
| Comments | Same GFM syntax | Escape raw HTML and validate Markdown link/image URLs | GitHub-style application comments without document metadata or navigation |
| Article | Footnotes, frontmatter, heading attributes | Heading IDs, semantic footnotes | Prose-led publication with metadata and citations |
| Docs | GFM syntax, footnotes, frontmatter, line comments, heading attributes | Tagfilter, heading IDs, callouts, fence metadata, semantic footnotes | Documentation with application-owned navigation and code examples |
| MDX docs | Docs plus MDX | Same as Docs; MDX nodes render automatically | Authored Markdown with component/expression syntax |

The article recipe deliberately assumes that tables and bare-URL recognition are
not part of the authoring contract. Add them when they are needed. A plain-comment
recipe could similarly use CommonMark syntax plus the same HTML policy; removing
GFM features from an application promising GFM would change its behavior.

Definition lists, math, superscript/subscript, annotated code,
permalinks, source-span attributes, and table layout classes remain explicit
additions. Annotations require fence metadata and the appropriate annotation
syntax. Applications that need navigation should consume heading data through
the outline extension rather than reserving a Markdown paragraph for it.

An article configuration can be written with the existing public API:

```rust
use ferromark::{Allocator, HtmlRenderer, HtmlRendererOptions, Parser, ParserOptions};

let parser_options = ParserOptions {
    footnotes: true,
    front_matter: true,
    heading_attributes: true,
    ..ParserOptions::commonmark()
};
let renderer_options = HtmlRendererOptions {
    heading_ids: true,
    semantic_footnotes: true,
    ..HtmlRendererOptions::commonmark()
};
let source = "---\ntitle: Article\n---\n# Article\n\nA claim[^n].\n\n[^n]: Evidence.\n";
let allocator = Allocator::for_source_len(source.len());
let document = Parser::with_options(&allocator, source, parser_options).parse().unwrap();
let html = HtmlRenderer::with_options(renderer_options).render(&document);
assert!(document.front_matter.is_some());
assert!(html.contains("id=\"article\""));
assert!(html.contains("class=\"footnotes\""));
```

## What profile tuning can and cannot remove

Switching off an unused feature preserves output only when that input does not
depend on it. The study checks identical HTML **and AST** for its four controlled
profile ablations. Other active-feature and mixed-profile comparisons often
produce different output; they describe a feature budget rather than equivalent
implementations getting faster.

Retained processing resets the arena and renders into a retained borrowed output
buffer. Fresh processing includes owned option construction/cloning, allocation,
and teardown. This matters on short inputs.

Profiles do not remove baseline CommonMark reference discovery or source
normalization. Nesting limits stay enabled. HTML policy and syntax support
remain product decisions, not settings to remove solely for a score.

## Next implementation targets

1. Parser autolinks, definition lists, and tables are the three unused features
   that still cost more than 4% of parsing.
2. Text made of bare URLs takes the parser about 5 ns per byte, 15 times as long
   as without autolinks. Round 7 made it faster to see that a text holds no URL,
   not to turn a URL into a link.
3. The GFM tag filter searches raw HTML from one `<` to the next. On the HTML
   table above, that takes 35 µs for 54 KB, 18 times the rest of rendering.
4. A soft break other than a line feed searches all text a second time. The
   escaping pass could look for line endings, as it now does for URLs.
5. Front matter that never closes is searched to the end of the file.
6. Once the contract of each use case is settled, a named profile could pair
   parser and renderer settings. It would keep its documented syntax and output
   policy while the implementation changes underneath.

No defaults, parsing rules, or public profiles changed for this study.

## Earlier studies

The first study, in September 2026, measured the core at `c57ef45`, before the 2.0
release. Its
[report](reports/2026-09-14-runtime-profiles/README.md) holds the original
numbers, including options that no longer exist. Two follow-ups reduced what it
found: the
[feature scans](reports/2026-09-14-feature-scan-optimization/README.md) for
definition lists and line comments, and the
[line-comment dispatch](reports/2026-09-14-line-comment-dispatch/README.md).
