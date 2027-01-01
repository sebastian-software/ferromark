# Manual comparison

## Manual comparison — macOS arm64

All 20 selected comparisons were remeasured on one host from the same committed
source revision. Factors mean Ferromark throughput relative to the library.
Native and Node.js calls have separate build and allocation contracts.

| Runtime | Project | Timed documents | Fresh | Reuse |
| --- | --- | ---: | ---: | ---: |
| Native | pulldown-cmark | 57/57 | 2.99× | 3.09× |
| Native | md4c* | 57/57 | 3.99× | 4.20× |
| Native | Bun MD* | 57/57 | 3.47× | 3.74× |
| Native | OX-Content* | 57/57 | 1.22× | 1.15× |
| Native | markdown-rs | 57/57 | 86.44× | 99.67× |
| Native | Comrak | 57/57 | 5.93× | 6.85× |
| Native | cmark | 57/57 | 7.64× | 8.87× |
| Native | cmark-gfm | 57/57 | 7.98× | 9.23× |
| Native | Goldmark* | 57/57 | 8.87× | 10.30× |
| Node.js | marked | 57/57 | 10.47× | 15.83× |
| Node.js | markdown-it* | 57/57 | 9.41× | 13.99× |
| Node.js | remark / unified* | 57/57 | 144.10× | 218.54× |
| Node.js | micromark* | 57/57 | 121.63× | 185.29× |
| Node.js | Showdown* | 57/57 | 62.44× | 94.32× |
| Node.js | commonmark.js | 57/57 | 6.27× | 9.70× |
| Node.js | Remarkable* | 57/57 | 5.37× | 8.20× |
| Node.js | Sätteri* | 57/57 | 1.56× | 2.35× |
| Node.js | MD4X* | 57/57 | 2.09× | 3.15× |
| Node.js | OX-Content* | 57/57 | 1.49× | 2.26× |
| Node.js | TanStack Markdown* | 57/57 | 6.59× | 10.01× |

Machine: Apple M5 Pro (Virtual), 24 GB RAM, macOS 26.6.1. Measurement dates: 2027-01-01, source `7a20dbc7`.

*Output differs for some inputs. Every factor includes all 57 frozen documents;
HTML agreement is retained as descriptive metadata, not a scoring filter or a
conformance test. Public syntax, output, allocator, runtime and GC contracts
remain documented; these figures compare the public APIs on the same inputs,
not identical implemented features. Timing profile: **balanced**; 3 process rounds,
3 alternating 10 ms windows and 30 ms warmup.
Equal-document geometric means use per-engine medians of round medians.
Rotating-document cache controls remain separate. Native and Node binding costs
remain distinct. Inspect round spread before making a performance claim; the
balanced profile has less timing evidence than standard.

Builds and downloads finish before verification and timing. Lanes run
sequentially with a cooldown; host observations and per-round ranges remain
in the raw evidence. Background system activity can still add noise. These
results describe this machine and corpus, with no significance claim. Other platforms
and earlier reports remain separate.

[Raw evidence](https://github.com/sebastian-software/ferromark/tree/main/docs/reports/2027-01-01-blacksmith-macos-arm64), [manual workflow](https://github.com/sebastian-software/ferromark/blob/main/benchmarks/manual-comparison/README.md).

[SHA256SUMS](SHA256SUMS) covers all retained evidence.
