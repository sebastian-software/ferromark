# Runtime feature costs after optimization round 7

This repeats the [study of September 2026](../2026-09-14-runtime-profiles/README.md)
on the current core: what does an option cost when the document doesn't use it, what
does it cost when the document is full of it, and how much does a tailored
profile save?

Most options cost nothing measurable on plain prose, or up to 4% of their stage.
Three parser options cost more: GFM autolinks, definition lists, and tables. In
the renderer, a soft break other than a line feed does. Tailored profiles save
less than in the first study, which fits the cheaper checks for unused syntax.

Read the [guide](../../runtime-profiles.md) for what this means when choosing
options, and the [cost map](../../runtime-feature-costs.md) for where the work
happens.

- [All 46 options on plain and active text at three sizes](FEATURES.md)
- [Profiles on mixed documents, and the four ablations](PROFILES.md)
- [Longer confirmation runs, and both autolink options together](CONFIRMATION.md)
- [Time per byte at three sizes](SCALING.md)

## How it was measured

- **Core:** `1a3f0af5`, after the last HTML and parser change of
  [round 7](../2027-01-02-perf-round-7/README.md).
- **Build:** one worker with every option chosen at run time. Rust 1.95, `opt-level = 3`,
  fat LTO, one codegen unit, `target-cpu=generic`, no PGO. See
  [build.json](build.json), [build.log](build.log), and the
  [worker's lockfile](worker-Cargo.lock).
- **Host:** Apple M1 Ultra, macOS 27.3.1, on AC power. It is a shared workstation
  without pinned cores. Load averages are in [run.json](run.json).
- **Main sweep:** 361 cases and 1,368 timed case and stage pairs, in two rounds
  with three alternating pairs and 20 ms windows. That makes 8,208 paired
  measurements.
- **Confirmation:** 24 cases, three rounds, three pairs, and 50 ms windows, 801
  paired measurements. Six more cases test both autolink options together, with
  216. The guide quotes these runs.

The CommonMark profile measured against itself shows the noise. Its 52 rows lie
between 0.98 and 1.06, so a difference of a few percent in the main sweep alone
means little.

Every configuration had to give the same HTML and AST in all four lifecycles
before it was timed. Every active probe had to change its output, and every
ablation had to keep both HTML and AST. The output was checked again after each
timing. This shows that the measurement is consistent, not that an extension is
correct.

## Data

| | Main sweep | Confirmation | Both autolink options |
| --- | --- | --- | --- |
| Inputs, options, and origins | [corpus](corpus.json.gz) | [corpus](confirmation/corpus.json.gz) | [corpus](interactions/corpus.json.gz) |
| HTML and AST of every case | [verification](verification.json.xz) | [verification](confirmation/verification.json.xz) | [verification](interactions/verification.json.xz) |
| Single measurements | [samples](samples.json.gz) | [samples](confirmation/samples.json.gz) | [samples](interactions/samples.json.gz) |
| Times, ratios, and ranges | [JSON](summary.json), [CSV](summary.csv) | [JSON](confirmation/summary.json), [CSV](confirmation/summary.csv) | [JSON](interactions/summary.json), [CSV](interactions/summary.csv) |
| Host and timing settings | [run](run.json) | [run](confirmation/run.json) | [run](interactions/run.json) |

`older-cores/` holds a short run of nine plain-prose cases with
[4.1.0](older-cores/v4.1.0.json) and with
[the core before round 7](older-cores/24ddf69c.json), on the same host with the
timings of the main sweep.

The [harness](../../../benchmarks/runtime-profiles/README.md) describes how to
repeat this. `verification.json` is stored with xz instead of gzip, which makes
it about six times smaller. Local paths in `build.json` and `build.log` are
shortened.

The sources and licenses of the documents are part of the corpus. See the
[project documents](../../../benchmarks/broad-comparison/licenses/ATTRIBUTION.md)
and [Wikipedia](../../../benchmarks/broad-comparison/WIKIPEDIA-ATTRIBUTION.md)
attribution. The HTML and AST files are mechanical transformations of them.
