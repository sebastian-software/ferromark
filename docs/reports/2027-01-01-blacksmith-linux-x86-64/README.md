# Manual comparison

## Manual comparison — Linux x86-64

All 20 selected comparisons were remeasured on one host from the same committed
source revision. Factors mean Ferromark throughput relative to the library.
Native and Node.js calls have separate build and allocation contracts.

| Runtime | Project | Timed documents | Fresh | Reuse |
| --- | --- | ---: | ---: | ---: |
| Native | pulldown-cmark | 57/57 | 2.48× | 2.60× |
| Native | md4c* | 57/57 | 3.24× | 3.40× |
| Native | Bun MD* | 57/57 | 2.87× | 3.13× |
| Native | OX-Content* | 57/57 | 1.17× | 1.11× |
| Native | markdown-rs | 57/57 | 117.04× | 127.76× |
| Native | Comrak | 57/57 | 4.93× | 5.38× |
| Native | cmark | 57/57 | 6.09× | 6.66× |
| Native | cmark-gfm | 57/57 | 6.70× | 7.30× |
| Native | Goldmark* | 57/57 | 8.72× | 9.51× |
| Node.js | marked | 57/57 | 10.19× | 15.45× |
| Node.js | markdown-it* | 57/57 | 9.49× | 14.26× |
| Node.js | remark / unified* | 57/57 | 156.79× | 242.18× |
| Node.js | micromark* | 57/57 | 132.26× | 196.85× |
| Node.js | Showdown* | 57/57 | 63.51× | 95.37× |
| Node.js | commonmark.js | 57/57 | 6.13× | 9.38× |
| Node.js | Remarkable* | 57/57 | 5.17× | 7.91× |
| Node.js | Sätteri* | 57/57 | 1.37× | 2.06× |
| Node.js | MD4X* | 57/57 | 1.82× | 2.77× |
| Node.js | OX-Content* | 57/57 | 1.38× | 2.09× |
| Node.js | TanStack Markdown* | 57/57 | 7.35× | 11.04× |

Machine: AMD EPYC, 15.4 GB RAM, Linux 6.6.141. Measurement dates: 2027-01-01, source `7a20dbc7`.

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

[Raw evidence](https://github.com/sebastian-software/ferromark/tree/main/docs/reports/2027-01-01-blacksmith-linux-x86-64), [manual workflow](https://github.com/sebastian-software/ferromark/blob/main/benchmarks/manual-comparison/README.md).

[SHA256SUMS](SHA256SUMS) covers all retained evidence.
