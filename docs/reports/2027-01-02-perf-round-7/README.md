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
- **Node.js.** Node 24 on the M1 Ultra, both addons built the same way.

Ratios are the old time divided by the new time. **Above 1.00 is faster.**

## HTML parsing and rendering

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

#700, #701, and #702 are measured one by one against the same base. Together
they take the 57 documents from 34.8 to 22.5 µs (1.55). Text outside ASCII gains
most from #700: 8 times as fast for German, 12 for Japanese, 19 for Russian.

## Text, projection, references, and transforms

| Change | Before | After |
| --- | --- | --- |
| `extract_text`, copy runs (#676) | 2.97 ns/B | 1.85 ns/B |
| `extract_text`, prose (#699) | 23.5 µs | 11.4 µs |
| Projection, Markdown (#698) | 18.9 µs | 8.5 µs |
| Projection, MDX (#698) | 5.6 µs | 2.3 µs |
| Collecting references (#703) | 8.3 µs | 4.0 µs |
| Typography, German rules (#675) | 4.72 ns/B | 3.44 ns/B |
| Abbreviations (#679) | 1.48 ns/B | 1.26 ns/B |

Generated texts made of single letters are about 20% slower in `extract_text`.
No real document looks like that.

## Node.js

| Change | Effect |
| --- | --- |
| HTML outside ASCII returns without N-API's decoder (#680) | 96.3 → 65.6 µs for large Latin-1 documents |
| Mostly ASCII input skips N-API's encoder (#681) | 147.0 → 98.2 µs on Node 24 |
| JavaScript strings outside ASCII (#697) | `transform` 1.39, `compileJsx` 1.23 on such documents |
| Source maps as one array (#696) | `compileJsx` with mappings 182 → 77 µs |
| The musl addons train for their own triple (#693) | `toHtml` 1.13–1.14 on Alpine |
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

