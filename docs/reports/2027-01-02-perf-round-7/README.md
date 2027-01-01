# Optimization round 7: escaping, autolinks, JSX, and the Node boundary — 2027-01

Rounds 1 to 6 worked on parsing and HTML rendering. This round started when a
fresh comparison showed that OX-Content 3.16 had closed most of the gap to
Ferromark. It had moved to escaping in one pass and to finding bare URLs while
escaping. Ferromark now does both. The round then went through the paths that
had grown since round 6: compiling to JSX, text extraction, projection,
typography, references, and the Node boundary.

Every change kept its output byte for byte, or the pull request says what
changed and why. Each pull request holds its own tables, the slowest case, and
what was tried without success. This report collects them.

## How it was measured

- **Apple Silicon.** Apple M1 Ultra, Rust 1.95.0, fat LTO, no PGO unless noted.
  Rust changes are timed in CPU cycles on the 57 broad documents. The same source
  built at another path can differ by up to 10% on the smallest documents, so
  the parser and HTML changes compare the mean of four builds per side.
- **x86-64.** The `x86-64 paired benchmark` workflow on three GitHub-hosted
  machines per change, with the same documents and five pairs per round.
- **Node.js.** Node 24 on the M1 Ultra, both addons built the same way. #693 is the
  exception: it ran on Node 22 in an Alpine container for arm64.

Ratios are the old time divided by the new time. **Above 1.00 is faster.**

## The whole round

The 57 broad documents before (`24ddf69c`) and after (`1a3f0af5`), in three
setups. The M1 column is elapsed time with four builds per side. The x86-64 column
comes from the workflow runs for the
[library options](https://github.com/sebastian-software/ferromark/actions/runs/53198979749),
[autolinks](https://github.com/sebastian-software/ferromark/actions/runs/53200437533), and
[Node defaults](https://github.com/sebastian-software/ferromark/actions/runs/53201410911).
The HTML is identical for every document:

| Setup | Stage | M1 | x86-64, three hosts |
| --- | --- | ---: | ---: |
| The options of the library comparison | render | 1.30 | 1.16–1.17 |
| | parse + render, fresh | 1.12 | 1.09–1.10 |
| | parse + render, reused | 1.13 | 1.09–1.10 |
| CommonMark with renderer autolinks | render | 1.69 | 1.40–1.51 |
| | parse + render, fresh | 1.17 | 1.11–1.14 |
| | parse + render, reused | 1.19 | 1.10–1.14 |
| The defaults of the Node package | render | 1.58 | 1.35–1.47 |
| | parse + render, fresh | 1.18 | 1.11–1.16 |
| | parse + render, reused | 1.20 | 1.11–1.16 |

The factors are geometric means over the documents. No document got
measurably slower on the M1: the smallest factor for complete processing is 1.00. On the x86-64 hosts, a
few short documents scatter between 0.94 and 1.00.

The other ways to read a parsed document gained more. These are mean times per
document on the M1 without parsing, before (`24ddf69c`) and after (`cd7e19af`):

| Call | Documents | Before | After | Speedup |
| --- | --- | ---: | ---: | ---: |
| `JsxRenderer::render` | 57 broad | 83.9 µs | 21.9 µs | 3.8 |
| `JsxRenderer::render` | 22 MDX | 16.1 µs | 7.7 µs | 2.1 |
| `extract_text` | 57 broad | 38.0 µs | 11.4 µs | 3.3 |
| `project_markdown` | 57 broad | 18.5 µs | 7.7 µs | 2.4 |
| `project_markdown` | 22 MDX | 6.2 µs | 2.0 µs | 3.1 |
| `collect_references` | 57 broad | 8.2 µs | 4.1 µs | 2.0 |

### Against release 4.1.0

Some work landed between 4.1.0 and the start of this round, so the distance to
the published release is larger. In Rust on the M1, parsing and rendering the same
documents is 1.14, 1.22, and 1.19 times as fast with a fresh arena in the three
setups above. With a reused one it is 1.15, 1.21, and 1.21 times.

For the Node package, the addon from npm runs against one built from
`cd7e19af` with the same kind of profile-guided build, on Node 24 and the M1. Both
return the same result for every document:

| Call without options | Documents | 4.1.0 / now | Smallest | Largest |
| --- | --- | ---: | ---: | ---: |
| `toHtml` | 57 | 1.55 | 1.05 | 4.5 |
| | 30 in plain ASCII | 1.15 | 1.05 | 1.6 |
| | 27 with other characters | 2.15 | 1.09 | 4.5 |
| `transform` | 57 | 1.44 | 1.02 | 4.5 |
| `compileJsx` | 57 | 5.0 | 1.30 | 16.8 |

Text outside ASCII gains the most from `toHtml`, because the result no longer goes
through N-API's UTF-8 decoder (#680).

The single values behind these tables are in [`totals/`](totals): the
[M1 before and after, and against 4.1.0](totals/m1-html.json), the
[three x86-64 workflow runs](totals/x86-64.json), the
[other calls](totals/m1-analysis.json), and the
[Node package](totals/m1-node-4.1.0.json).

## HTML parsing and rendering

The single changes are measured on the documents and options they affect, so
these factors don't multiply to the table above. #689 and #690 run with autolinks
on, for example.

| Change | M1 | x86-64 |
| --- | --- | --- |
| Escape text, attributes, and URLs in one pass (#687) | render 1.36, complete 1.08 | render 1.14–1.15, complete 1.04–1.05 |
| Find bare URLs while escaping (#689) | render 1.34, complete 1.07 | render 1.28–1.33, complete 1.06–1.08 |
| Rule out autolinks with one search (#690) | parse 1.08, complete 1.05 | parse 1.07–1.08, complete 1.05 |
| Keep what the first look at a table row finds (#692) | tables 1.06–1.17 | tables 1.07–1.21 |
| Check sanitized URLs with fewer passes (#678) | render 1.17 with the Node defaults | not measured |

"Complete" is parsing and rendering with a fresh arena.

Some inputs took quadratic time and no longer do: script spans (#691), raw HTML
in the transform passes (#674), and backtick runs without a partner (#695). A
paragraph of 1 MB with such runs went from 265 ms to 1.4 ms.

## JSX and MDX

| Change | Before | After |
| --- | --- | --- |
| Source positions in linear time (#672), broad documents | 5.79 ns/B | 3.36 ns/B |
| Static markup and plain text without rescanning (#673) | 3.36 ns/B | 2.66 ns/B |
| JavaScript strings in one pass (#700), broad documents | 34.2 µs | 32.5 µs |
| Raw HTML (#701), a large HTML table | 622 µs | 241 µs |
| Tags, line feeds, and code lines (#702), broad documents | 34.7 µs | 30.9 µs |
| Skip plain text when looking for a paragraph's end (#677), MDX parsing | 2.28 ns/B | 1.67 ns/B |

#700, #701, and #702 are each measured against `main` at the time, so their times
don't form a chain. Text outside ASCII gains most from #700: a paragraph made of one
repeated sentence is 8 times as fast in German, 12 times in Japanese, and 19 times in
Russian.

## Text, projection, references, and transforms

| Change | Before | After |
| --- | --- | --- |
| `extract_text`, copy runs (#676) | 2.97 ns/B | 1.85 ns/B |
| `extract_text`, ASCII words eight bytes at a time (#699), broad documents | 23.5 µs | 11.4 µs |
| Projection, Markdown (#698) | 18.9 µs | 8.5 µs |
| Projection, MDX (#698) | 5.6 µs | 2.3 µs |
| Collecting references (#703) | 8.3 µs | 4.0 µs |
| Typography, German rules (#675) | 4.72 ns/B | 3.44 ns/B |
| Abbreviations (#679) | 1.48 ns/B | 1.26 ns/B |

Generated texts made of single letters are about 20% slower in `extract_text`
(#699).

## Node.js

| Change | Effect |
| --- | --- |
| HTML outside ASCII returns without N-API's decoder (#680) | 96.3 → 65.6 µs for large Latin-1 documents |
| Mostly ASCII input skips N-API's encoder (#681) | 147.0 → 98.2 µs on Node 24 |
| JavaScript strings outside ASCII (#697) | `transform` 1.39, `compileJsx` 1.23 on such documents |
| Source maps as one array (#696) | `compileJsx` with mappings 182 → 77 µs |
| The musl addons train for their own triple (#693) | `toHtml` 1.13–1.14 on Alpine for arm64; x64 not timed |
| The addons train on JSX, MDX, text, and passes (#694) | typography 1.19, modules 1.12–1.15 |

A document whose first character outside ASCII comes late is about 10% slower
to read with #697.

## Tried and dropped

- **Folding the autolink search into the inline marker scan.** Two versions,
  neither faster overall (#690). Without any autolink work, parsing would be 1.21
  times as fast as before #690, so about 12% is still left.
- **Reserving table rows up front.** 1 to 3% on table documents, paid for with
  memory in every small table (#692).
- **A shuffle-based check for short link destinations on x86-64.** It slowed
  parsing by up to 2% (#665).

