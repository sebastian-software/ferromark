# ferromark v4 for Node.js

Native Node.js bindings for the [Ferromark](https://github.com/sebastian-software/ferromark) Markdown-to-HTML compiler.

[Documentation site](https://ferromark.dev/) ·
[Rust crate](https://crates.io/crates/ferromark)

Upgrading from v3? Follow the [v3-to-v4 migration guide](https://github.com/sebastian-software/ferromark/blob/main/docs/migration-v4.md)
for explicit engine setup, callback locations, and diagram result changes.

## Measured performance

<!-- native-benchmarks -->

Ferromark leads every measured Node.js library in our 57-document comparison on
Linux x86-64 and macOS arm64. CommonMark and GFM, plus opt-in publishing
features for richer documents. Extra syntax adds parsing work.

Measured 2027-01-01, using the recorded profiles, fresh calls and all 57 frozen
inputs, including different outputs. Node.js measurements include native binding
overhead. Syntax and API contracts differ.
[Machines, versions, methods, and raw data](https://ferromark.dev/guide/benchmarks).

<!-- /native-benchmarks -->

## Framework-neutral JSX

Compile trusted authored Markdown or MDX into JSX for your application's build
pipeline. Ferromark preserves expressions and module statements; your JSX
transform compiles the result and your application supplies components.
The HTML API's untrusted render policy does not apply to JSX compilation.

The standard addon contains no highlighting or diagram engine. Pass
[code hooks](#highlighting-and-mermaid-diagrams) to highlight code and render
Mermaid diagrams in the JSX output.

| Your task                                                             | API                                                       |
| --------------------------------------------------------------------- | --------------------------------------------------------- |
| Compile one document                                                  | `compileJsx(source, options?)`                            |
| Highlight code and render diagrams                                    | `compileJsx(source, options, hooks)`                      |
| Emit a complete MDX module and source map                             | `compileJsx(source, { output: "module", ...options })`    |
| Use plugins compiled into a custom bundle                             | `new CodeCompiler({ plugins }).compile(source, options?)` |
| Read metadata before choosing output, or render a document repeatedly | `compiler.prepare(source, preparationOptions?)`           |
| Render code outside a Markdown document                               | `compiler.renderCodeBlock({ code, language?, meta? })`    |

```js
import { compileJsx } from "ferromark";

const result = compileJsx("# Hello\n\n<Badge>Native MDX</Badge>", { format: "mdx" });
console.log(result.headings.map(({ id }) => id)); // ["hello"]
// result.body is a JSX fragment; result.esm contains authored module statements.
```

`format` defaults to `"md"`; `"mdx"` enables strict JavaScript/JSX validation.
Module output supplies the content function and default export and still needs
your JSX transform. Body output leaves module composition to your application.

### Prepare once, render more than once

```js
import { CodeCompiler } from "ferromark";

const compiler = new CodeCompiler();
const prepared = compiler.prepare("# Guide\n\n## Usage\n", { format: "mdx" });
console.log(prepared.metadata.outline.map(({ id }) => id)); // ["guide", "usage"]

const body = prepared.render({ omitTitleHeading: "Guide", headingIdPrefix: "docs-" });
console.log(body.headings.map(({ id }) => id)); // ["docs-usage"]
const module = prepared.renderModule({ filename: "guide.mdx", omitTitleHeading: "Guide" });
// module.code is a complete module containing JSX; module.map maps to guide.mdx.
```

Preparation copies the source, parses and runs native passes once, and returns
an immutable handle with frozen metadata. Reading it does not highlight code.
Use final result `headings` for navigation: the preparation-time `outline`
does not account for later title omission or heading settings. Parser and pass
options belong to `prepare`; component, title, heading, and callout choices
belong to each render. Modules use `_components` for generated Markdown tags.

Repeated renders leave the tree unchanged and rerun code hooks and plugins;
pass hooks as `prepared.render(options, hooks)`. The handle retains native
plugins even after the compiler object is collected. One-shot `compileJsx` and `compiler.compile` keep their combined-options
APIs. Their source spans count UTF-8 bytes; source-map columns count UTF-16 units.

`prepared.projectMarkdown()` exports original static Markdown and code with
omission diagnostics, without rendering or highlighting. See the
[static Markdown projection guide](../../docs/markdown-projection.md) for its
component, expression, front matter, and title policies.

### Render a standalone code block

Using the same compiler:

```js
const block = compiler.renderCodeBlock({
  code: "const ready = true;\n",
  language: "typescript",
  meta: '[example] title="ready.ts" {1} :line-numbers=4',
});
console.log(block.title); // "ready.ts"
// block.jsx contains intrinsic <pre><code> JSX without a document fragment.
```

Standalone rendering shares fence metadata and markup with document code
blocks. It uses intrinsic tags without component mappings. Pass code hooks as a
second argument to highlight it, as in `compiler.renderCodeBlock(input, {
highlightCodeBlock })`; only the highlighting stage applies. Without hooks or
native plugins, the code stays escaped plain text.

The [Node JSX guide](https://github.com/sebastian-software/ferromark/blob/main/docs/jsx-node.md)
provides complete offline examples, stage-specific options, module/provider
behavior, fence metadata, asset configuration, ownership, and error recovery.
See the [public types](./index.d.mts) for the complete API.

Use `prepared.extractText()` for static text and final sections from the same
native tree. See the [text extraction guide](https://github.com/sebastian-software/ferromark/blob/main/docs/text-extraction.md)
for the content policy, source spans, and normalized UTF-8 text offsets.

## Install

```sh
npm install ferromark
```

To build from source, check out this repository and run from `node/`:

```sh
pnpm install --frozen-lockfile
pnpm build
pnpm test
```

For breaking changes when upgrading from v2, see the
[v2-to-v3 migration guide](https://github.com/sebastian-software/ferromark/blob/main/docs/migration-v3.md). If you are upgrading
from v1, follow the [v1-to-v2 migration guide](https://github.com/sebastian-software/ferromark/blob/main/docs/migration-v2.md)
first, then the v2-to-v3 guide.

The parser uses an arena AST and retains upstream MIT attribution in `LICENSE`.

Removed options `tableColumnWidths` and `indentedCodeBlocks` throw an unknown-option error. `tableColgroup`,
`tableColumnNames`, `tableAttributes`, `imageAttributes`, `imageCaptions`,
`extendedAttributes`, `bracketedSpans`, `blockquoteAttributions`,
`headingAttributes`, `cjkEmphasis`, and `mdx` expose features introduced in v2.
Optional `highlight` (`==text==`) and `inlineFootnotes` (`^[note]`) default off.
`allowLinkRefs` defaults on; disabling it keeps reference definitions visible.
See [optional writing syntax](../../docs/optional-writing.md).
See [image captions](../../docs/image-captions.md) for image suffixes and
separate figure captions, and [block quote attributions](../../docs/blockquote-attributions.md)
for visible quote sources. The enabled table extension also accepts plain
captions without attributes.
See [shared attributes](../../docs/shared-attributes.md) for bracketed spans,
key/value metadata, and automatic `data-*` mapping.
Heading slugs and extension HTML retain v2 behavior. `linkBasePath` enables v2 site routing:
root-absolute links, images, and raw HTML URLs use the base, and Markdown links
become index.html routes. Highlighters receive fenced and indented code blocks.

The package requires Node.js 22.12 or newer. It installs one platform-specific
native package for glibc or musl Linux, macOS, and Windows on x64 and arm64;
musl support includes Alpine Linux. GNU Linux binaries target glibc 2.17 or
newer, although the installed Node.js runtime may impose a newer requirement.
There is no WASM fallback.

Consumers and contributors have different floors on purpose. The published
package supports Node.js 22.12.0 and newer, while the repository's `node/`
development workspace declares Node.js 22.13.0 for its pinned pnpm toolchain.
The `node-floor` CI job therefore builds the addon on the workspace version and
then runs the package tests on 22.12.0, so the published floor stays the one
that is actually verified.

```js
import { toHtml } from "ferromark";

const html = toHtml("# Hello");
```

Both ESM `import` and CommonJS `require()` work on supported Node.js versions:

```js
const { toHtml } = require("ferromark");
```

## Optional writing syntax

```js
import { toHtml } from "ferromark";

const html = toHtml("This is ==important==^[An explanatory *note*.].", {
  highlight: true,
  inlineFootnotes: true,
});

// Reference definitions stay visible; ordinary inline links still work.
const literalReferences = toHtml("[name]\n\n[name]: /target", {
  allowLinkRefs: false,
});
```

`highlight` and `inlineFootnotes` default to `false`; `allowLinkRefs` defaults to
`true`. The same options work with `Renderer`, buffer output, transforms, and
highlighter helpers. Inline notes do not require `footnotes: true`. Their output
uses v2's existing footnote markup. Marked text does not enable code highlighting.

## Optional technical abbreviation markup

Set `autoAbbreviations: true` to wrap complete uppercase technical terms in
`<abbr>` elements. Known terms use a built-in title; unknown candidates receive
a bare wrapper. Use `abbreviations` to add an exact mixed-case term, provide a
custom title, force a bare wrapper with `""`, or suppress a false positive with
`null`. The map does not enable matching on its own.

```js
import { Renderer } from "ferromark";

const renderer = new Renderer({
  autoAbbreviations: true,
  abbreviations: { API: "Custom expansion", GraphQL: "", README: null },
});
const html = renderer.toHtml("API and GraphQL appear in the README.");
```

The matcher is built once for the renderer. It processes prose inside emphasis
and link labels while leaving code, math, raw HTML, MDX attributes, URLs,
destinations, and image alt text alone. It does not change `transform()` heading
metadata. See the [technical abbreviation guide](../../docs/abbreviations.md)
for matching boundaries, the initial built-in dictionary, and limitations.

## Optional typography

Typography is an explicit post-parse pass. Set `typography.language` to one of
`cs`, `da`, `de`, `en`, `es`, `fi`, `fr`, `it`, `nb`, `nl`, `pl`, `pt`,
`ru`, `sv`, or `uk` to convert prose punctuation after parsing. It remains off
when the option is omitted, and the core parser does not infer a language. See the
[typography guide](../../docs/typography.md) for quote, spacing, dash, and
ellipsis rules and protection boundaries.

```js
import { toHtml } from "ferromark";

const html = toHtml('"A *quoted* phrase"...', {
  typography: { language: "en" },
});
```

## Ordered native transform passes

`passes` composes optional built-in transformations after parsing. The array
order determines how they see the document. It supports GitHub references with
an explicit repository and the pinned emoji shortcode map; typography can also
appear as a `kind: "typography"` pass. Do not combine `passes` with the legacy
top-level `typography` option.

```js
import { toHtml } from "ferromark";

const html = toHtml("Fixes #42 :rocket:", {
  passes: [{ kind: "githubReferences", repository: "acme/widgets" }, { kind: "emojiShortcodes" }],
});
```

GitHub references never infer the repository or access the network. Emoji
shortcodes are case-sensitive; unknown names stay unchanged. Both are opt-in,
preserve protected syntax and raw HTML, and use the regular renderer URL and
escaping policy. The [native transform guide](../../transforms/README.md) and
[reference decision](../../docs/decisions/2026-09-26-native-github-and-emoji-passes.md)
describe supported forms and intentional differences from Remark plugins.

Keep writing extensions off when their syntax is not needed. Disabled-option
measurements were close to the pre-feature core; enabling unused syntax still
costs several percent on ordinary documents and more on marker-heavy inputs.
Reference-link savings depend on the profile and input. See the
[syntax contract](../../docs/optional-writing.md) and
[measured costs](../../docs/reports/2026-09-15-optional-writing/README.md).

## Repeated rendering

Create a `Renderer` when processing many documents with the same options. It
retains native parser scratch allocations between calls while keeping each
document's headings, references, and footnotes isolated.

```js
import { Renderer } from "ferromark";

const renderer = new Renderer({ headingIds: true });
const first = renderer.toHtml("# First");
const second = renderer.toHtml("# Second");
```

Create one renderer per worker; its options are fixed at construction.

## Many documents in the background

The other calls are synchronous: the event loop waits while they render. To
build a whole site, hand a `Renderer` all documents at once. It renders them on
background threads and returns a promise:

```js
import { Renderer } from "ferromark";

const renderer = new Renderer({ headingIds: true });

// Reads and renders the files without bringing the Markdown into JavaScript.
const pages = await renderer.toHtmlFiles(["guide.md", "api.md"]);

// The same for Markdown you already have, as strings or UTF-8 bytes.
const html = await renderer.toHtmlBatch(["# First", "# Second"]);
```

Both resolve to one HTML string per document, in the order you passed them, and
each is what `renderer.toHtml()` returns for that document. If documents fail,
the promise rejects with the error of the first one, which names its path or
index. `toHtmlFiles()` takes paths and file URLs, and reads files as UTF-8.
Relative paths start at the working directory at the time of the call.

A batch uses up to four threads, and small batches use fewer. Lower the limit
when a bundler needs the cores, or raise it for a large `toHtmlBatch()`:

```js
await renderer.toHtmlBatch(documents, { concurrency: 8 });
```

Reading many small files with more than about six threads can be slower again,
so measure before you raise it for `toHtmlFiles()`. For a single small document,
use `toHtml()`: it has no thread to wait for.

Batches return HTML only. Use `transform()` for headings and front matter, and
worker threads to move `transform()`, `compileJsx()` or code hooks off the main
thread.

## Buffer output

Use `toHtmlBuffer()` when the rendered HTML goes directly to a byte-oriented
consumer such as an HTTP response. It returns a UTF-8 Node.js `Buffer` copied
from the rendered bytes, which skips the JavaScript string transcode.

```js
import { toHtmlBuffer } from "ferromark";

response.end(toHtmlBuffer("# Hello"));
```

Reusable renderers provide the same output path through
`renderer.toHtmlBuffer(markdown)`.

## Bytes input

Every function and `Renderer` method that takes Markdown also accepts it as
UTF-8 bytes: a `Uint8Array`, which includes a Node.js `Buffer`. A file read
without an encoding goes in as it is, and no JavaScript string is built for it.

```js
import { readFile } from "node:fs/promises";
import { toHtml, toHtmlBuffer } from "ferromark";

const html = toHtml(await readFile("guide.md"));

// Bytes in, bytes out.
response.end(toHtmlBuffer(await readFile("guide.md")));
```

Without `await`, `readFile("guide.md")` is a `Promise`, not bytes, so passing it
to `toHtml()` fails with a `TypeError`. The less obvious mistake is starting a
read into an existing `Buffer` and rendering it before the read finishes. With
the `file` and `buffer` from the example below, this order is unsafe:

```js
// Wrong: file.read() may still be writing into buffer.
const pendingRead = file.read(buffer, 0, buffer.length, 0);
const html = toHtml(buffer);
await pendingRead;
```

Wait for the read to finish, then render only the bytes it returned. For a
single read from an open file:

```js
import { open } from "node:fs/promises";
import { toHtml } from "ferromark";

const file = await open("guide.md");
try {
  const buffer = Buffer.alloc(64 * 1024);
  const { bytesRead } = await file.read(buffer, 0, buffer.length, 0);
  const html = toHtml(buffer.subarray(0, bytesRead));
  console.log(html);
} finally {
  await file.close();
}
```

Bytes render exactly like the string `buffer.toString("utf8")` returns, so a
file read as a `Buffer` gives the same HTML as the same file read with
`"utf8"`. Invalid UTF-8 becomes U+FFFD the way Node.js decodes it, and a
leading byte order mark is handled as it is in a string. An empty or detached
view renders like `""`. Any other value, including an `ArrayBuffer`, another
typed array or a `DataView`, throws a `TypeError` with the code
`ERR_INVALID_ARG_TYPE`; wrap an `ArrayBuffer` in a `Uint8Array` first. A byte
view or decoded text above the parser's `u32` offset limit throws a `RangeError`
with the code `ERR_OUT_OF_RANGE`.

Each call copies the bytes once, after it has read the options, and renders
from that copy. A highlighter passed to `toHtmlWithHighlighter()` or
`transformWithHighlighter()` can change the input after the copy without
affecting the call. A worker may write a `SharedArrayBuffer` during the copy
only with `Atomics` operations; the copied text may reflect bytes from before
and after those writes. Native code must finish writing any input before the
call, whether its backing store is an ordinary or shared buffer. For example,
wait for an asynchronous `fs.read()` callback or promise to settle before
passing its `Buffer`; atomic reads in Ferromark do not make a concurrent native
write safe.

## Untrusted by default

`toHtml()` and `transform()` default to `renderPolicy: 'untrusted'`. Raw HTML
is escaped, and unsafe link and image URL schemes (such as `javascript:`) are
removed from the rendered attributes. Use this default for Markdown from users
or other untrusted sources.

With the optional image and table attribute syntax enabled, authored `id`
values are escaped but emitted without a namespace even under this policy.
Avoid relying on IDs from untrusted Markdown as safe DOM property names.
When extended attributes are enabled, `style`, URL-bearing names, `name`, and
other active HTML attributes become inert `data-*` metadata under the
untrusted policy. A small set of presentation and accessibility names remains
unchanged; see the shared attribute documentation for that list.

```js
toHtml("<img src=x onerror=alert(1)>");
// '&lt;img src=x onerror=alert(1)&gt;'
```

Set `renderPolicy: 'trusted'` only when the Markdown source is trusted. Trusted
mode permits arbitrary URL schemes and ordinary raw HTML. The default
`disallowedRawHtml` filter still removes GFM-disallowed tags; set it to `false`
only when trusted content needs those tags. Trusted mode is not appropriate for
untrusted user content.

```js
toHtml('<span class="note">Internal note</span>', {
  renderPolicy: "trusted",
});
// '<p><span class="note">Internal note</span></p>\n'
```

See [`Options`](./index.d.mts) for the complete optional syntax and rendering
configuration. `transform()` also returns headings and optional front matter;
the highlighter helpers below accept trusted highlighter HTML.

## Options reference

Every `Options` property is optional; omitted values use the Node binding defaults. The TypeScript declaration is the complete, editor-linked reference. Defaults on: `allowHtml`, `tables`, `strikethrough`, `taskLists`, `disallowedRawHtml`, `headingIds`, and `callouts`. All other boolean syntax extensions, including `insertions` and `autoAbbreviations`, default off; `headingOffset` defaults to `0`, `renderPolicy` defaults to `'untrusted'`, and `headingIdPrefix` and `linkBasePath` are unset.

Unknown option names throw a `TypeError` that identifies the rejected key, so
misspellings such as `taskList` cannot silently change rendered output.

Set `headingIdPrefix` to namespace generated and explicit heading IDs, their
permalinks, and `transform()` heading metadata. For example,
`toHtml("# Intro", { headingIdPrefix: "docs-" })` emits `id="docs-intro"`.
Prefixes accept ASCII letters, digits, underscores, and hyphens. Authored
fragment links and footnote IDs are unchanged.

`mergedTableCells`, `tableColgroup`, and `tableColumnNames` require `tables`. `disallowedRawHtml` only filters a narrow GFM tag list in trusted mode and is not a sanitizer. `renderPolicy: 'trusted'` permits raw HTML and unrestricted URL schemes, so use it only for trusted Markdown. See [`Options`](./index.d.mts) for each field's semantics and examples above for `frontMatter` and `linkBasePath`.

`headingOffset` shifts rendered `h1`–`h6` elements and the `level` returned in
`transform()` metadata by the same amount. Positive values move toward `h6`,
negative values toward `h1`, and out-of-range levels clamp to that range. Pass
an integer in the signed 32-bit range. It does not change generated IDs or
fragment links. The setting applies to every document rendered by a reusable
`Renderer` and to each Rust incremental fragment.

## Input size limit

Ferromark stores source positions as compact `u32` offsets, so the parser
addresses just under 4 GB of Markdown. Node.js strings stop far below that
(`buffer.constants.MAX_STRING_LENGTH`), so no string can reach the limit.
Bytes can: a `Uint8Array` of more than 4,294,967,295 bytes throws a
`RangeError` with the code `ERR_OUT_OF_RANGE` before any of it is read.

## Highlighting and Mermaid diagrams

Highlight code with [Ferriki](https://github.com/sebastian-software/ferriki) and
render Mermaid fences as static SVG with
[Ferrigura](https://github.com/sebastian-software/ferrigura). Your application
installs and initializes both engines and passes them to Ferromark as code
hooks; Ferromark pins neither.

```sh
npm install ferromark @ferriki/core @ferrigura/core
```

````js
import { Renderer } from "@ferrigura/core";
import { createHighlighter } from "@ferriki/core";
import {
  compileJsx,
  composeCodeHooks,
  createDiagramCodeRenderer,
  createLineHighlighter,
  toHtmlWithCodeRenderer,
} from "ferromark";

const themes = { light: "github-light-default", dark: "github-dark-default" };
const highlighter = await createHighlighter({ themes: Object.values(themes), langs: ["rust"] });

const hooks = composeCodeHooks(createDiagramCodeRenderer(new Renderer(), { colorScheme: "auto" }), {
  highlightCodeBlock: createLineHighlighter(highlighter, { themes }),
});

const markdown = "```rust\nfn main() {}\n```\n\n```mermaid\nflowchart LR\nA --> B\n```";
const html = toHtmlWithCodeRenderer(markdown, hooks);
const jsx = compileJsx(markdown, { codeBlockComponent: "CodeBlock" }, hooks);
````

Code blocks pass through two stages. `renderCodeBlock` replaces a whole block,
as the diagram renderer does. `highlightCodeBlock` returns one fragment per line,
and Ferromark keeps its wrapper, line annotations, title, and
`codeBlockComponent`. Both receive the block's UTF-8 byte range. JSX output
converts diagram SVG to JSX.

Failed diagrams and languages the highlighter has not loaded keep escaped code;
`onRenderError` and `onHighlightError` observe them with the byte range. Hook
output is inserted as trusted HTML. The
[highlighting and diagrams guide](https://ferromark.dev/guide/code-rendering)
shows how to load languages before rendering, and the
[hook contract](../../docs/code-block-renderers.md) covers ordering, result
checks, and custom engines.

Code hooks arrive with Ferromark 4.0. `toHtmlWithHighlighter(markdown,
highlighter, { theme })` and `transformWithHighlighter()` remain a single-theme
HTML shortcut that inserts each block's complete `codeToHtml()` output; fence
metadata after the language reaches it as Shiki-style `meta.__raw`.

To keep code rendering entirely in Rust, `CodeCompiler` runs plugins compiled
into a custom addon. See [installable plugin bundles](../../docs/plugin-bundles.md)
and the [native plugin guide](../../docs/native-code-plugins.md); the native
[Ferrigura integration](../../docs/ferrigura.md) adds a static SVG policy and
`takeDiagnostics()`.

## Document metadata for docs pipelines

`transform()` returns HTML together with the data documentation tooling needs — headings for application-owned navigation and the raw front matter block:

```js
import { transform } from "ferromark";

const { html, headings, frontMatter } = transform(source, { frontMatter: true });
// headings: [{ level: 2, id: 'getting-started', text: 'Getting Started' }, …]
// frontMatter: raw text between the --- delimiters (parse with your YAML library)
```

`transformWithCodeRenderer()` combines this with code hooks in the same native pass.

For sites deployed under a subpath (e.g. GitHub Pages), `linkBasePath` prefixes internal absolute link destinations natively. A trailing slash is optional:

```js
toHtml("[guide](/guide) ![logo](/logo.png)", { linkBasePath: "/docs" });
// <p><a href="/docs/guide">guide</a> <img src="/docs/logo.png" alt="logo"></p>
```

Image sources take the same base, as do root-absolute URLs in raw HTML under
`renderPolicy: 'trusted'`, where raw HTML is written instead of escaped.
Absolute URLs, including autolinks, keep their destination.

## Troubleshooting native loading

The native binding loads when constructing `Renderer` or on the first call to
`toHtml()`, `toHtmlBuffer()`, `transform()`, or a highlighter helper. If that
load fails:

| Message or environment                       | Resolution                                                                                                                                                                                                                                                                                                                                                       |
| -------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Node.js below 22.12                          | Upgrade to Node.js 22.12 or newer; this is the package's declared engine requirement and the first Node 22 release with unflagged `require(esm)` support.                                                                                                                                                                                                        |
| Unsupported platform or architecture         | Use macOS on Apple Silicon, Windows, or glibc/musl Linux on x64 or arm64.                                                                                                                                                                                                                                                                                        |
| `could not load the optional native package` | Reinstall without `--omit=optional` and verify that your lockfile includes Ferromark's package for the current platform.                                                                                                                                                                                                                                         |
| `ERR_DLOPEN_FAILED`                          | Read the wrapped loader message for the exact binary and platform. On GNU Linux, verify glibc 2.17 or newer and required shared libraries; on Windows, install or repair the Microsoft Visual C++ Redistributable; on macOS, check architecture, OS compatibility, quarantine, and code-signing policy. The original loader error is available as `error.cause`. |

This package does not include a WASM fallback, so unsupported environments need
one of the supported native runtimes rather than a JavaScript fallback.

## Native build profile

The native addon is built with Cargo's workspace-level `release-node` profile. It
keeps the optimized release settings while enabling panic unwinding, allowing
N-API to translate a Rust panic into a JavaScript exception instead of aborting
the Node.js process.

<!-- ferramenta-family:start -->

**ferromark** is part of the [Ferramenta](https://ferramenta.dev) family — A family of Rust tools.

Siblings: [ferroni](https://ferroni.dev) — Oniguruma-compatible regex engine · [ferriki](https://ferriki.dev) — Shiki-compatible syntax highlighting · [ferrolex](https://github.com/sebastian-software/ferrolex) — Spell checking for text and code · [ferrocat](https://ferrocat.dev) — Translation catalog engine · [ferralk](https://github.com/sebastian-software/ferralk) — Glob matching and parallel filesystem walking · [ferrugo](https://github.com/sebastian-software/ferrugo) — PDF previews for untrusted files · [palamedes](https://palamedes.dev) — Internationalization for TypeScript applications · [dalo](https://dalo.sh) — Your team's agent setup, versioned like code.

<!-- ferramenta-family:end -->

## Link and asset inventories

Use `prepareDocument` to parse once without loading highlighting assets:

```js
import { prepareDocument } from "ferromark";

const document = prepareDocument("[Guide](/guide) ![Logo](./logo.svg)");
console.log(document.collectReferences().map(({ kind, destination }) => ({ kind, destination })));
// [{ kind: "link", destination: "/guide" }, { kind: "image", destination: "./logo.svg" }]
```

Existing `CodeCompiler.prepare` handles also expose `collectReferences()`.
With native passes, set `trackReferences: true` during preparation; collection
otherwise throws. It defaults off to avoid provenance work during ordinary
preparation, and is unnecessary when no passes are configured.
Results are immutable occurrences with half-open original UTF-8 byte ranges;
pass-generated or changed values have explicit provenance. The
[reference guide](https://github.com/sebastian-software/ferromark/blob/main/docs/references.md)
explains MDX literal attributes, transform provenance, and excluded raw HTML
and dynamic expressions. Your application supplies destination resolution.
