# Three trials per platform, January 2027

The comparison on the homepage ran three times on each platform, every time on a
new Blacksmith VM, from commit `7a20dbc7`
([workflow](https://github.com/sebastian-software/ferromark/actions/runs/53203508513)).
Ferromark was faster than every library in all six trials, with fresh calls and
with reuse. OX-Content's native core comes closest: Ferromark is 1.17 to 1.23 times
as fast with fresh calls, and 1.10 to 1.16 times with reuse.

## Which trial is published

The homepage shows one trial per platform. Averaging three would mix machines, and
taking the fastest would flatter Ferromark. The published trial is the typical one.
Every trial has 40 factors, 20 with fresh calls and 20 with reuse. For each of them,
the table takes the distance from the median of the three trials in percent, and
averages the 40 distances. The smallest average wins:

| Platform | Trial 1 | Trial 2 | Trial 3 | Published |
| --- | ---: | ---: | ---: | --- |
| macOS arm64 | 2.01% | 0.76% | **0.68%** | [Trial 3](../2027-01-01-blacksmith-macos-arm64/README.md) |
| Linux x86-64 | 0.87% | **0.39%** | 3.39% | [Trial 2](../2027-01-01-blacksmith-linux-x86-64/README.md) |

The rule was set when the three Mac trials and the first Linux trial were known, and
before the other two Linux trials finished.

Half of the factors differ by less than 1.8% between the three Mac trials. The
slowest JavaScript libraries and Goldmark vary the most, micromark by up to 16%.

On Linux, trials 1 and 2 ran on an AMD EPYC and trial 3 on an Intel Xeon.
The runner label doesn't fix the processor. Single factors on the Xeon are up to
11% away from an EPYC trial, but no library overtakes Ferromark there either.

The JSON files next to this page hold the factors of all six trials. Only the two
published ones are archived with their raw measurements.

## What changed since October

The [October campaign](../2026-10-01-blacksmith-macos-arm64/README.md) measured
Ferromark at `9af95fc3`, when the crate was at 2.4.0. The new one measures the
state after 4.1.0, including [optimization round 7](../2027-01-02-perf-round-7/README.md).

Nine libraries are the same version as in October. Against the three native ones
(md4c, cmark, and markdown-rs), Ferromark's factors are 6 to 19% higher. Against the
six for Node.js (remark, micromark, Showdown, commonmark.js, Remarkable, and MD4X),
they are 18 to 44% higher.

The others are newer versions now. Factors with fresh calls, in the published
trials:

| Library | October | January | macOS arm64 | Linux x86-64 |
| --- | --- | --- | ---: | ---: |
| OX-Content, native | 3.2.13 | 3.16.4 | 1.34 → 1.22 | 1.40 → 1.17 |
| OX-Content, Node.js | 3.2.13 | 3.16.4 | 1.35 → 1.49 | 1.27 → 1.38 |
| Bun MD | 1.4.2 | 1.5.0 | 6.05 → 3.47 | 4.74 → 2.87 |
| pulldown-cmark | 0.13.4 | 0.13.6 | 2.72 → 2.99 | 2.35 → 2.48 |
| Comrak | 0.55.0 | 1.5.0 | 7.14 → 5.93 | 5.10 → 4.93 |
| cmark-gfm | 0.29.0.gfm.13 | 0.29.0.gfm.14 | 7.10 → 7.98 | 6.15 → 6.70 |
| Goldmark | 2.1.6 | 2.2.1 | 9.75 → 8.87 | 8.77 → 8.72 |
| marked | 18.0.14 | 18.4.5 | 9.49 → 10.47 | 9.74 → 10.19 |
| markdown-it | 15.0.2 | 15.3.0 | 10.46 → 9.41 | 10.49 → 9.49 |
| Sätteri | 0.10.5 | 0.12.0 | 1.83 → 1.56 | 1.68 → 1.37 |
| TanStack Markdown | 1.0.0 | 1.2.5 | 4.82 → 6.59 | 5.72 → 7.35 |

This isn't a clean before and after. The Mac processor changed from an M4 Pro to an
M5 Pro. The executable that Ferromark shares with OX-Content, md4c, pulldown-cmark,
and Bun moved to a newer compiler and to Bun's new allocator. The round 7 report
compares Ferromark with itself on the same machine.

## All factors

How many times as fast as each library Ferromark is. Bold marks the published
trial.

### macOS arm64

| Runtime | Library | Fresh: 1 | 2 | 3 | Reuse: 1 | 2 | 3 | October, fresh | October, reuse |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Native | pulldown-cmark | 3.01 | 3.01 | **2.99** | 3.08 | 3.13 | **3.09** | 2.72 | 2.77 |
| Native | md4c | 3.97 | 3.95 | **3.99** | 4.10 | 4.16 | **4.20** | 3.50 | 3.64 |
| Native | Bun MD | 3.50 | 3.52 | **3.47** | 3.73 | 3.81 | **3.74** | 6.05 | 6.50 |
| Native | OX-Content | 1.23 | 1.23 | **1.22** | 1.15 | 1.16 | **1.15** | 1.34 | 1.30 |
| Native | markdown-rs | 87.36 | 86.94 | **86.44** | 100.71 | 101.07 | **99.67** | 72.58 | 87.60 |
| Native | Comrak | 6.04 | 5.99 | **5.93** | 6.96 | 6.92 | **6.85** | 7.14 | 8.45 |
| Native | cmark | 7.68 | 7.73 | **7.64** | 8.86 | 8.87 | **8.87** | 6.66 | 8.00 |
| Native | cmark-gfm | 8.02 | 7.94 | **7.98** | 9.26 | 9.21 | **9.23** | 7.10 | 8.42 |
| Native | Goldmark | 9.80 | 8.77 | **8.87** | 11.18 | 10.30 | **10.30** | 9.75 | 11.73 |
| Node.js | marked | 10.68 | 10.55 | **10.47** | 16.04 | 15.83 | **15.83** | 9.49 | 14.03 |
| Node.js | markdown-it | 9.54 | 9.31 | **9.41** | 14.64 | 14.38 | **13.99** | 10.46 | 15.95 |
| Node.js | remark / unified | 151.81 | 141.68 | **144.10** | 235.81 | 214.24 | **218.54** | 110.57 | 172.85 |
| Node.js | micromark | 140.46 | 123.60 | **121.63** | 214.97 | 185.60 | **185.29** | 97.87 | 146.97 |
| Node.js | Showdown | 62.53 | 58.66 | **62.44** | 98.01 | 88.28 | **94.32** | 43.32 | 65.32 |
| Node.js | commonmark.js | 6.02 | 5.95 | **6.27** | 9.22 | 9.07 | **9.70** | 4.51 | 6.87 |
| Node.js | Remarkable | 5.39 | 5.37 | **5.37** | 8.21 | 8.14 | **8.20** | 3.96 | 5.93 |
| Node.js | Sätteri | 1.55 | 1.56 | **1.56** | 2.34 | 2.35 | **2.35** | 1.83 | 2.79 |
| Node.js | MD4X | 2.04 | 2.08 | **2.09** | 3.13 | 3.13 | **3.15** | 1.51 | 2.24 |
| Node.js | OX-Content | 1.48 | 1.49 | **1.49** | 2.25 | 2.25 | **2.26** | 1.35 | 2.03 |
| Node.js | TanStack Markdown | 6.49 | 6.42 | **6.59** | 9.85 | 9.82 | **10.01** | 4.82 | 7.22 |

### Linux x86-64

| Runtime | Library | Fresh: 1 | 2 | 3 | Reuse: 1 | 2 | 3 | October, fresh | October, reuse |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Native | pulldown-cmark | 2.48 | **2.48** | 2.55 | 2.64 | **2.60** | 2.60 | 2.35 | 2.43 |
| Native | md4c | 3.22 | **3.24** | 3.44 | 3.41 | **3.40** | 3.62 | 2.95 | 3.06 |
| Native | Bun MD | 3.06 | **2.87** | 2.87 | 3.34 | **3.13** | 3.10 | 4.74 | 5.15 |
| Native | OX-Content | 1.17 | **1.17** | 1.20 | 1.10 | **1.11** | 1.13 | 1.40 | 1.37 |
| Native | markdown-rs | 118.13 | **117.04** | 106.22 | 128.49 | **127.76** | 114.98 | 106.55 | 118.08 |
| Native | Comrak | 4.94 | **4.93** | 5.11 | 5.38 | **5.38** | 5.54 | 5.10 | 5.51 |
| Native | cmark | 6.09 | **6.09** | 5.79 | 6.66 | **6.66** | 6.33 | 5.70 | 6.25 |
| Native | cmark-gfm | 6.70 | **6.70** | 6.35 | 7.32 | **7.30** | 6.89 | 6.15 | 6.67 |
| Native | Goldmark | 8.73 | **8.72** | 8.40 | 9.51 | **9.51** | 9.10 | 8.77 | 9.49 |
| Node.js | marked | 10.24 | **10.19** | 9.73 | 15.35 | **15.45** | 15.01 | 9.74 | 14.46 |
| Node.js | markdown-it | 9.31 | **9.49** | 9.01 | 13.97 | **14.26** | 13.92 | 10.49 | 15.63 |
| Node.js | remark / unified | 160.06 | **156.79** | 147.01 | 243.62 | **242.18** | 229.49 | 132.49 | 192.30 |
| Node.js | micromark | 130.83 | **132.26** | 121.38 | 195.67 | **196.85** | 188.81 | 108.26 | 165.69 |
| Node.js | Showdown | 62.99 | **63.51** | 64.56 | 94.02 | **95.37** | 98.55 | 47.32 | 69.00 |
| Node.js | commonmark.js | 6.20 | **6.13** | 5.96 | 9.29 | **9.38** | 9.29 | 4.76 | 7.02 |
| Node.js | Remarkable | 5.18 | **5.17** | 4.94 | 7.94 | **7.91** | 7.70 | 3.88 | 5.77 |
| Node.js | Sätteri | 1.33 | **1.37** | 1.34 | 2.00 | **2.06** | 2.07 | 1.68 | 2.49 |
| Node.js | MD4X | 1.77 | **1.82** | 1.77 | 2.66 | **2.77** | 2.74 | 1.33 | 1.96 |
| Node.js | OX-Content | 1.41 | **1.38** | 1.33 | 2.12 | **2.09** | 2.07 | 1.27 | 1.86 |
| Node.js | TanStack Markdown | 7.29 | **7.35** | 6.93 | 11.01 | **11.04** | 10.68 | 5.72 | 8.53 |
