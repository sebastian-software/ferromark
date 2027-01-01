# Native benchmark tables

Speed relative to Ferromark v2 in the same lifecycle: **higher is faster**; v2 = 1.00×.
Geometric mean of per-document time ratios; median of three process-round medians per engine/document.
All-workload aggregates include different HTML and are diagnostic. Strict agreement excludes heading-ID differences.
The configurable-five subset requires agreement among v2, v1, md4c, pulldown-cmark, and Bun; OX has no score in it.
Bun uses its fresh owned-output API in both lifecycle schedules.

## fresh

| Group | N | Ferromark v2 | OX-Content original | Ferromark v1 | md4c | pulldown-cmark | Bun native bun_md |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All-six HTML agreement (14 cases) | 14 | 1.00× | 0.80× | 0.58× | 0.23× | 0.40× | 0.41× |
| Configurable-five HTML agreement (50 cases) | 50 | 1.00× | — | 0.49× | 0.31× | 0.40× | 0.35× |
| All 57 native workloads (output differences included) | 57 | 1.00× | 0.85× | 0.48× | 0.31× | 0.40× | 0.35× |
| comments (five-engine agreement) | 11 | 1.00× | — | 0.59× | 0.25× | 0.50× | 0.46× |
| comments (all workloads) | 12 | 1.00× | 0.79× | 0.59× | 0.26× | 0.51× | 0.46× |
| encyclopedia (five-engine agreement) | 8 | 1.00× | — | 0.36× | 0.30× | 0.40× | 0.32× |
| encyclopedia (all workloads) | 12 | 1.00× | 0.86× | 0.37× | 0.29× | 0.37× | 0.31× |
| plain-prose (five-engine agreement) | 4 | 1.00× | — | 0.60× | 0.20× | 0.24× | 0.31× |
| plain-prose (all workloads) | 4 | 1.00× | 0.86× | 0.60× | 0.20× | 0.24× | 0.31× |
| readme (five-engine agreement) | 2 | 1.00× | — | 0.54× | 0.41× | 0.48× | 0.38× |
| readme (all workloads) | 2 | 1.00× | 0.89× | 0.54× | 0.41× | 0.48× | 0.38× |
| reference (five-engine agreement) | 4 | 1.00× | — | 0.49× | 0.38× | 0.49× | 0.36× |
| reference (all workloads) | 4 | 1.00× | 0.91× | 0.49× | 0.38× | 0.49× | 0.36× |
| syntax-guard (all workloads) | 1 | 1.00× | 0.77× | 0.35× | 0.23× | 0.62× | 0.56× |
| technical-docs (five-engine agreement) | 21 | 1.00× | — | 0.47× | 0.36× | 0.38× | 0.31× |
| technical-docs (all workloads) | 22 | 1.00× | 0.88× | 0.47× | 0.36× | 0.38× | 0.31× |
| commonmark (five-engine agreement) | 12 | 1.00× | — | 0.42× | 0.26× | 0.34× | 0.32× |
| commonmark (all workloads) | 17 | 1.00× | 0.86× | 0.41× | 0.27× | 0.35× | 0.32× |
| gfm (shared subset) (five-engine agreement) | 38 | 1.00× | — | 0.51× | 0.33× | 0.43× | 0.36× |
| gfm (shared subset) (all workloads) | 40 | 1.00× | 0.85× | 0.51× | 0.33× | 0.43× | 0.36× |
| <512 B (five-engine agreement) | 10 | 1.00× | — | 0.56× | 0.23× | 0.49× | 0.44× |
| <512 B (all workloads) | 12 | 1.00× | 0.76× | 0.54× | 0.24× | 0.51× | 0.45× |
| 512 B–2 KiB (five-engine agreement) | 9 | 1.00× | — | 0.49× | 0.35× | 0.45× | 0.38× |
| 512 B–2 KiB (all workloads) | 9 | 1.00× | 0.87× | 0.49× | 0.35× | 0.45× | 0.38× |
| 2–8 KiB (five-engine agreement) | 15 | 1.00× | — | 0.43× | 0.34× | 0.38× | 0.31× |
| 2–8 KiB (all workloads) | 15 | 1.00× | 0.87× | 0.43× | 0.34× | 0.38× | 0.31× |
| 8–32 KiB (five-engine agreement) | 9 | 1.00× | — | 0.51× | 0.40× | 0.42× | 0.34× |
| 8–32 KiB (all workloads) | 9 | 1.00× | 0.92× | 0.51× | 0.40× | 0.42× | 0.34× |
| 32–128 KiB (five-engine agreement) | 7 | 1.00× | — | 0.49× | 0.23× | 0.29× | 0.28× |
| 32–128 KiB (all workloads) | 12 | 1.00× | 0.88× | 0.46× | 0.26× | 0.31× | 0.29× |

## reuse

| Group | N | Ferromark v2 | OX-Content original | Ferromark v1 | md4c | pulldown-cmark | Bun native bun_md |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All-six HTML agreement (14 cases) | 14 | 1.00× | 0.92× | 0.68× | 0.20× | 0.36× | 0.34× |
| Configurable-five HTML agreement (50 cases) | 50 | 1.00× | — | 0.52× | 0.30× | 0.38× | 0.32× |
| All 57 native workloads (output differences included) | 57 | 1.00× | 0.90× | 0.52× | 0.29× | 0.39× | 0.32× |
| comments (five-engine agreement) | 11 | 1.00× | — | 0.69× | 0.21× | 0.43× | 0.36× |
| comments (all workloads) | 12 | 1.00× | 0.94× | 0.69× | 0.22× | 0.44× | 0.36× |
| encyclopedia (five-engine agreement) | 8 | 1.00× | — | 0.36× | 0.28× | 0.37× | 0.29× |
| encyclopedia (all workloads) | 12 | 1.00× | 0.87× | 0.38× | 0.28× | 0.36× | 0.29× |
| plain-prose (five-engine agreement) | 4 | 1.00× | — | 0.67× | 0.20× | 0.24× | 0.31× |
| plain-prose (all workloads) | 4 | 1.00× | 0.87× | 0.67× | 0.20× | 0.24× | 0.31× |
| readme (five-engine agreement) | 2 | 1.00× | — | 0.56× | 0.41× | 0.47× | 0.36× |
| readme (all workloads) | 2 | 1.00× | 0.90× | 0.56× | 0.41× | 0.47× | 0.36× |
| reference (five-engine agreement) | 4 | 1.00× | — | 0.50× | 0.39× | 0.49× | 0.36× |
| reference (all workloads) | 4 | 1.00× | 0.91× | 0.50× | 0.39× | 0.49× | 0.36× |
| syntax-guard (all workloads) | 1 | 1.00× | 1.09× | 0.52× | 0.18× | 0.55× | 0.43× |
| technical-docs (five-engine agreement) | 21 | 1.00× | — | 0.49× | 0.35× | 0.37× | 0.30× |
| technical-docs (all workloads) | 22 | 1.00× | 0.90× | 0.49× | 0.36× | 0.37× | 0.30× |
| commonmark (five-engine agreement) | 12 | 1.00× | — | 0.45× | 0.25× | 0.32× | 0.30× |
| commonmark (all workloads) | 17 | 1.00× | 0.88× | 0.44× | 0.26× | 0.34× | 0.30× |
| gfm (shared subset) (five-engine agreement) | 38 | 1.00× | — | 0.55× | 0.31× | 0.41× | 0.32× |
| gfm (shared subset) (all workloads) | 40 | 1.00× | 0.91× | 0.55× | 0.31× | 0.41× | 0.33× |
| <512 B (five-engine agreement) | 10 | 1.00× | — | 0.68× | 0.19× | 0.43× | 0.35× |
| <512 B (all workloads) | 12 | 1.00× | 0.95× | 0.66× | 0.20× | 0.45× | 0.36× |
| 512 B–2 KiB (five-engine agreement) | 9 | 1.00× | — | 0.50× | 0.32× | 0.41× | 0.33× |
| 512 B–2 KiB (all workloads) | 9 | 1.00× | 0.87× | 0.50× | 0.32× | 0.41× | 0.33× |
| 2–8 KiB (five-engine agreement) | 15 | 1.00× | — | 0.45× | 0.34× | 0.37× | 0.30× |
| 2–8 KiB (all workloads) | 15 | 1.00× | 0.89× | 0.45× | 0.34× | 0.37× | 0.30× |
| 8–32 KiB (five-engine agreement) | 9 | 1.00× | — | 0.53× | 0.41× | 0.42× | 0.34× |
| 8–32 KiB (all workloads) | 9 | 1.00× | 0.92× | 0.53× | 0.41× | 0.42× | 0.34× |
| 32–128 KiB (five-engine agreement) | 7 | 1.00× | — | 0.52× | 0.24× | 0.29× | 0.28× |
| 32–128 KiB (all workloads) | 12 | 1.00× | 0.88× | 0.48× | 0.26× | 0.31× | 0.29× |

## HTML agreement with v2

| Engine | Exact | Serialization equivalent | Heading IDs only | Other |
| --- | ---: | ---: | ---: | ---: |
| Ferromark v2 | 57 | 0 | 0 | 0 |
| OX-Content original | 16 | 0 | 39 | 2 |
| Ferromark v1 | 18 | 34 | 0 | 5 |
| md4c | 19 | 33 | 0 | 5 |
| pulldown-cmark | 14 | 43 | 0 | 0 |
| Bun native bun_md | 16 | 40 | 0 | 1 |

## Per-document timings

Microseconds per complete Markdown→HTML operation; lower is faster. Agreement columns show the six/five-engine sets.
Original input sizes are UTF-8 bytes. “gfm” is the shared subset described in the harness README.

### fresh

| Document | Bytes | Profile | Agree 6 | Agree 5 | Ferromark v2 | OX-Content original | Ferromark v1 | md4c | pulldown-cmark | Bun native bun_md |
| --- | ---: | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| comment-ack | 37 | gfm | yes | yes | 0.086 | 0.127 | 0.097 | 0.518 | 0.120 | 0.150 |
| comment-question | 160 | gfm | yes | yes | 0.092 | 0.133 | 0.109 | 0.589 | 0.202 | 0.191 |
| comment-review | 282 | gfm | yes | yes | 0.126 | 0.168 | 0.194 | 0.700 | 0.291 | 0.299 |
| comment-links | 278 | gfm | yes | yes | 0.223 | 0.309 | 0.575 | 0.959 | 0.476 | 0.674 |
| comment-checklist | 287 | gfm | no | no | 0.342 | 0.469 | 0.594 | 1.001 | 0.609 | 0.712 |
| comment-quote | 290 | gfm | yes | yes | 0.171 | 0.216 | 0.259 | 0.750 | 0.397 | 0.385 |
| comment-unicode | 327 | gfm | yes | yes | 0.306 | 0.356 | 0.561 | 0.922 | 0.551 | 0.607 |
| comment-inline-code | 285 | gfm | yes | yes | 0.165 | 0.218 | 0.576 | 0.810 | 0.459 | 0.503 |
| comment-reproduction | 298 | gfm | yes | yes | 0.172 | 0.208 | 0.352 | 0.800 | 0.373 | 0.498 |
| comment-table | 310 | gfm | yes | yes | 0.576 | 0.698 | 0.712 | 1.384 | 0.782 | 0.771 |
| comment-review-long | 957 | gfm | yes | yes | 0.494 | 0.510 | 0.939 | 1.475 | 1.113 | 1.055 |
| comment-incident | 1124 | gfm | no | yes | 0.940 | 1.018 | 1.246 | 1.850 | 1.611 | 1.767 |
| guard-angle-link | 41 | commonmark | no | no | 0.157 | 0.202 | 0.441 | 0.671 | 0.252 | 0.277 |
| legacy-contributing | 9323 | gfm | no | yes | 5.920 | 6.137 | 11.110 | 13.345 | 14.817 | 17.749 |
| legacy-node-ferromark-readme | 9075 | gfm | no | yes | 5.464 | 6.067 | 11.518 | 14.587 | 14.541 | 18.558 |
| legacy-docs-migration-0-2 | 1985 | gfm | no | yes | 1.175 | 1.433 | 2.825 | 3.294 | 3.280 | 4.466 |
| legacy-docs-migration-0-3 | 2379 | gfm | no | yes | 1.592 | 1.838 | 3.148 | 3.949 | 3.640 | 4.804 |
| legacy-docs-migration-0-4 | 7045 | gfm | no | yes | 3.705 | 4.083 | 9.333 | 10.818 | 11.176 | 16.636 |
| legacy-docs-migration-0-8 | 2374 | gfm | no | yes | 1.387 | 1.633 | 3.569 | 4.104 | 4.002 | 5.567 |
| legacy-docs-releasing | 4141 | gfm | no | yes | 2.763 | 3.148 | 6.527 | 6.425 | 7.696 | 8.722 |
| legacy-docs-readme-theme | 2848 | gfm | no | yes | 1.473 | 1.564 | 3.145 | 4.282 | 3.940 | 4.825 |
| legacy-docs-markdown-extensions | 3707 | gfm | no | yes | 2.107 | 2.396 | 5.249 | 5.694 | 6.370 | 7.013 |
| legacy-docs-mdx | 7422 | gfm | no | yes | 4.070 | 4.737 | 8.828 | 11.669 | 10.599 | 15.112 |
| legacy-docs-readme | 1825 | gfm | no | yes | 2.533 | 2.870 | 4.113 | 5.701 | 4.197 | 5.114 |
| legacy-docs-adr-readme-theme-composition | 1532 | gfm | no | yes | 0.832 | 0.991 | 1.831 | 2.438 | 2.224 | 2.550 |
| rust-book-ch03-04-comments | 393 | gfm | no | yes | 0.379 | 0.482 | 0.880 | 1.265 | 0.840 | 0.985 |
| rust-book-appendix-02-operators | 22595 | gfm | no | yes | 23.905 | 26.480 | 34.998 | 45.678 | 38.302 | 42.618 |
| rust-book-ch00-00-introduction | 10839 | gfm | no | yes | 7.668 | 8.118 | 11.294 | 15.500 | 16.275 | 17.829 |
| rust-book-ch17-00-async-await | 9734 | gfm | no | yes | 4.462 | 4.780 | 8.723 | 11.470 | 11.510 | 12.468 |
| vue-docs-ways-of-using-vue | 5883 | gfm | no | yes | 2.836 | 3.504 | 4.991 | 8.244 | 6.898 | 7.649 |
| vue-docs-suspense | 8291 | gfm | no | yes | 4.933 | 5.553 | 13.404 | 12.958 | 13.156 | 17.054 |
| vue-docs-slots | 24211 | gfm | no | yes | 11.650 | 13.642 | 33.042 | 46.246 | 35.656 | 47.936 |
| vue-docs-reactivity-in-depth | 24001 | gfm | no | yes | 11.291 | 12.929 | 26.311 | 38.212 | 34.710 | 43.640 |
| vite-docs-philosophy | 3575 | gfm | no | yes | 1.838 | 2.284 | 3.213 | 5.286 | 4.450 | 5.012 |
| vite-docs-performance | 8184 | gfm | no | yes | 4.599 | 5.197 | 8.180 | 12.050 | 12.374 | 13.036 |
| vite-docs-api-plugin | 31890 | gfm | no | yes | 33.910 | 34.079 | 49.393 | 61.006 | 57.070 | 79.281 |
| vite-docs-features | 39739 | gfm | no | no | 28.759 | 30.308 | 59.470 | 75.555 | 72.639 | 89.062 |
| typescript-handbook-the-handbook | 5337 | gfm | no | yes | 2.811 | 3.207 | 3.982 | 6.984 | 5.990 | 6.028 |
| typescript-handbook-advanced-types | 36745 | gfm | no | yes | 21.560 | 23.927 | 47.339 | 60.327 | 55.724 | 84.535 |
| typescript-handbook-compiler-options | 54026 | gfm | no | yes | 11.620 | 13.651 | 42.875 | 57.206 | 29.953 | 43.103 |
| typescript-handbook-typescript-5-0 | 50714 | gfm | no | yes | 26.824 | 28.879 | 66.889 | 85.280 | 78.430 | 118.872 |
| wiki-rainbow-first-paragraph | 859 | commonmark | no | yes | 0.730 | 0.828 | 1.484 | 2.270 | 1.551 | 1.923 |
| wiki-rainbow-lead | 1859 | commonmark | no | yes | 1.061 | 1.309 | 2.139 | 3.631 | 2.678 | 3.226 |
| wiki-rainbow-article-body | 48422 | commonmark | no | no | 19.110 | 22.296 | 42.835 | 69.200 | 57.770 | 64.287 |
| wiki-rainbow-plain-prose | 38800 | commonmark | yes | yes | 5.121 | 6.015 | 8.544 | 28.475 | 22.359 | 17.894 |
| wiki-tea-first-paragraph | 1126 | commonmark | no | yes | 1.164 | 1.371 | 3.428 | 3.598 | 2.551 | 3.425 |
| wiki-tea-lead | 6363 | commonmark | no | yes | 5.045 | 5.683 | 22.451 | 16.044 | 12.643 | 16.145 |
| wiki-tea-article-body | 58814 | commonmark | no | no | 31.985 | 36.589 | 85.855 | 103.480 | 89.539 | 104.788 |
| wiki-tea-plain-prose | 40577 | commonmark | yes | yes | 6.410 | 7.445 | 10.905 | 31.683 | 25.403 | 20.071 |
| wiki-chess-first-paragraph | 1190 | commonmark | no | yes | 0.966 | 1.111 | 2.336 | 3.180 | 2.260 | 2.718 |
| wiki-chess-lead | 4125 | commonmark | no | yes | 2.528 | 3.104 | 6.514 | 9.323 | 7.226 | 8.839 |
| wiki-chess-article-body | 113609 | commonmark | no | no | 59.393 | 69.108 | 147.025 | 214.531 | 191.326 | 198.110 |
| wiki-chess-plain-prose | 80966 | commonmark | yes | yes | 14.270 | 16.351 | 22.408 | 66.124 | 66.173 | 43.364 |
| wiki-volcano-first-paragraph | 2644 | commonmark | no | yes | 1.549 | 1.676 | 5.557 | 5.549 | 4.162 | 5.285 |
| wiki-volcano-lead | 4232 | commonmark | no | yes | 2.021 | 2.304 | 6.603 | 7.710 | 6.026 | 7.331 |
| wiki-volcano-article-body | 69241 | commonmark | no | no | 35.526 | 40.436 | 90.689 | 121.717 | 108.726 | 121.273 |
| wiki-volcano-plain-prose | 47303 | commonmark | yes | yes | 7.964 | 9.459 | 13.403 | 36.526 | 30.033 | 24.581 |

### reuse

| Document | Bytes | Profile | Agree 6 | Agree 5 | Ferromark v2 | OX-Content original | Ferromark v1 | md4c | pulldown-cmark | Bun native bun_md |
| --- | ---: | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| comment-ack | 37 | gfm | yes | yes | 0.059 | 0.065 | 0.059 | 0.456 | 0.098 | 0.147 |
| comment-question | 160 | gfm | yes | yes | 0.063 | 0.063 | 0.071 | 0.561 | 0.185 | 0.187 |
| comment-review | 282 | gfm | yes | yes | 0.089 | 0.095 | 0.125 | 0.621 | 0.268 | 0.303 |
| comment-links | 278 | gfm | yes | yes | 0.183 | 0.196 | 0.357 | 0.896 | 0.410 | 0.670 |
| comment-checklist | 287 | gfm | no | no | 0.305 | 0.347 | 0.469 | 0.917 | 0.540 | 0.723 |
| comment-quote | 290 | gfm | yes | yes | 0.134 | 0.138 | 0.164 | 0.714 | 0.351 | 0.384 |
| comment-unicode | 327 | gfm | yes | yes | 0.249 | 0.251 | 0.321 | 0.864 | 0.523 | 0.605 |
| comment-inline-code | 285 | gfm | yes | yes | 0.130 | 0.136 | 0.309 | 0.733 | 0.407 | 0.505 |
| comment-reproduction | 298 | gfm | yes | yes | 0.133 | 0.135 | 0.243 | 0.754 | 0.329 | 0.495 |
| comment-table | 310 | gfm | yes | yes | 0.513 | 0.598 | 0.578 | 1.324 | 0.746 | 0.765 |
| comment-review-long | 957 | gfm | yes | yes | 0.370 | 0.413 | 0.704 | 1.357 | 1.067 | 1.069 |
| comment-incident | 1124 | gfm | no | yes | 0.845 | 0.888 | 1.063 | 1.744 | 1.565 | 1.759 |
| guard-angle-link | 41 | commonmark | no | no | 0.119 | 0.109 | 0.227 | 0.668 | 0.215 | 0.277 |
| legacy-contributing | 9323 | gfm | no | yes | 5.852 | 6.083 | 10.338 | 13.095 | 14.736 | 18.129 |
| legacy-node-ferromark-readme | 9075 | gfm | no | yes | 5.312 | 5.886 | 10.869 | 14.358 | 14.264 | 18.803 |
| legacy-docs-migration-0-2 | 1985 | gfm | no | yes | 1.043 | 1.260 | 2.523 | 3.202 | 3.196 | 4.465 |
| legacy-docs-migration-0-3 | 2379 | gfm | no | yes | 1.516 | 1.646 | 2.795 | 3.768 | 3.533 | 4.894 |
| legacy-docs-migration-0-4 | 7045 | gfm | no | yes | 3.630 | 3.865 | 8.893 | 10.501 | 10.964 | 16.647 |
| legacy-docs-migration-0-8 | 2374 | gfm | no | yes | 1.310 | 1.487 | 3.216 | 3.935 | 3.876 | 5.520 |
| legacy-docs-releasing | 4141 | gfm | no | yes | 2.702 | 3.026 | 6.121 | 6.295 | 7.518 | 8.885 |
| legacy-docs-readme-theme | 2848 | gfm | no | yes | 1.350 | 1.399 | 2.800 | 4.148 | 3.863 | 4.860 |
| legacy-docs-markdown-extensions | 3707 | gfm | no | yes | 1.963 | 2.189 | 4.861 | 5.595 | 6.218 | 7.091 |
| legacy-docs-mdx | 7422 | gfm | no | yes | 3.982 | 4.576 | 8.271 | 11.413 | 10.440 | 14.952 |
| legacy-docs-readme | 1825 | gfm | no | yes | 2.427 | 2.681 | 3.745 | 5.436 | 4.033 | 5.178 |
| legacy-docs-adr-readme-theme-composition | 1532 | gfm | no | yes | 0.753 | 0.857 | 1.472 | 2.282 | 2.110 | 2.522 |
| rust-book-ch03-04-comments | 393 | gfm | no | yes | 0.317 | 0.342 | 0.642 | 1.208 | 0.764 | 0.966 |
| rust-book-appendix-02-operators | 22595 | gfm | no | yes | 23.965 | 26.409 | 34.797 | 44.746 | 38.046 | 43.040 |
| rust-book-ch00-00-introduction | 10839 | gfm | no | yes | 7.627 | 7.976 | 10.469 | 14.633 | 16.017 | 17.828 |
| rust-book-ch17-00-async-await | 9734 | gfm | no | yes | 4.358 | 4.587 | 8.141 | 11.203 | 11.293 | 12.583 |
| vue-docs-ways-of-using-vue | 5883 | gfm | no | yes | 2.757 | 3.353 | 4.492 | 8.038 | 6.715 | 7.591 |
| vue-docs-suspense | 8291 | gfm | no | yes | 4.871 | 5.558 | 12.561 | 12.418 | 13.126 | 17.355 |
| vue-docs-slots | 24211 | gfm | no | yes | 11.521 | 13.524 | 31.803 | 45.617 | 35.152 | 49.107 |
| vue-docs-reactivity-in-depth | 24001 | gfm | no | yes | 11.267 | 12.906 | 25.193 | 37.723 | 34.330 | 42.908 |
| vite-docs-philosophy | 3575 | gfm | no | yes | 1.730 | 2.110 | 2.896 | 4.870 | 4.325 | 4.903 |
| vite-docs-performance | 8184 | gfm | no | yes | 4.554 | 5.090 | 7.824 | 11.762 | 12.217 | 13.050 |
| vite-docs-api-plugin | 31890 | gfm | no | yes | 33.992 | 34.181 | 48.376 | 59.424 | 56.117 | 79.797 |
| vite-docs-features | 39739 | gfm | no | no | 28.875 | 30.388 | 58.709 | 76.220 | 71.537 | 90.874 |
| typescript-handbook-the-handbook | 5337 | gfm | no | yes | 2.760 | 3.007 | 3.627 | 6.965 | 5.840 | 6.022 |
| typescript-handbook-advanced-types | 36745 | gfm | no | yes | 21.690 | 24.104 | 45.871 | 58.980 | 54.906 | 83.498 |
| typescript-handbook-compiler-options | 54026 | gfm | no | yes | 11.658 | 13.550 | 41.907 | 56.613 | 29.558 | 42.791 |
| typescript-handbook-typescript-5-0 | 50714 | gfm | no | yes | 26.689 | 29.469 | 65.716 | 84.276 | 79.725 | 119.938 |
| wiki-rainbow-first-paragraph | 859 | commonmark | no | yes | 0.595 | 0.733 | 1.263 | 2.199 | 1.465 | 1.913 |
| wiki-rainbow-lead | 1859 | commonmark | no | yes | 0.932 | 1.099 | 1.871 | 3.505 | 2.585 | 3.225 |
| wiki-rainbow-article-body | 48422 | commonmark | no | no | 19.214 | 21.883 | 40.317 | 67.257 | 57.658 | 64.043 |
| wiki-rainbow-plain-prose | 38800 | commonmark | yes | yes | 5.184 | 6.008 | 7.354 | 28.661 | 22.205 | 17.701 |
| wiki-tea-first-paragraph | 1126 | commonmark | no | yes | 1.088 | 1.294 | 3.000 | 3.442 | 2.472 | 3.416 |
| wiki-tea-lead | 6363 | commonmark | no | yes | 4.974 | 5.759 | 20.128 | 15.692 | 12.578 | 16.188 |
| wiki-tea-article-body | 58814 | commonmark | no | no | 31.534 | 36.353 | 84.139 | 101.353 | 89.165 | 104.774 |
| wiki-tea-plain-prose | 40577 | commonmark | yes | yes | 6.194 | 7.300 | 9.625 | 30.535 | 24.853 | 20.376 |
| wiki-chess-first-paragraph | 1190 | commonmark | no | yes | 0.830 | 0.976 | 2.064 | 3.024 | 2.175 | 2.710 |
| wiki-chess-lead | 4125 | commonmark | no | yes | 2.414 | 2.797 | 5.975 | 8.957 | 7.033 | 8.794 |
| wiki-chess-article-body | 113609 | commonmark | no | no | 58.862 | 67.631 | 144.072 | 209.790 | 188.373 | 200.102 |
| wiki-chess-plain-prose | 80966 | commonmark | yes | yes | 14.031 | 15.682 | 20.713 | 65.385 | 65.283 | 43.133 |
| wiki-volcano-first-paragraph | 2644 | commonmark | no | yes | 1.444 | 1.553 | 5.092 | 5.449 | 4.086 | 5.181 |
| wiki-volcano-lead | 4232 | commonmark | no | yes | 1.922 | 2.143 | 5.989 | 7.539 | 5.848 | 7.322 |
| wiki-volcano-article-body | 69241 | commonmark | no | no | 35.568 | 40.205 | 87.127 | 120.296 | 106.657 | 122.586 |
| wiki-volcano-plain-prose | 47303 | commonmark | yes | yes | 8.063 | 9.322 | 12.187 | 36.287 | 30.308 | 24.983 |

## Rotating batches

Microseconds for a complete batch of all inputs in the named profile; lower is faster.
This total weights large documents more heavily and is not included in per-document geometric means.

| Batch | Mode | Documents | Ferromark v2 | OX-Content original | Ferromark v1 | md4c | pulldown-cmark | Bun native bun_md |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| rotating-commonmark | fresh | 17 | 272.00 | 335.02 | 619.36 | 834.78 | 736.78 | 721.73 |
| rotating-commonmark | reuse | 17 | 265.45 | 331.33 | 587.49 | 826.48 | 728.19 | 718.46 |
| rotating-gfm | fresh | 40 | 411.57 | 467.18 | 861.15 | 989.99 | 777.86 | 987.77 |
| rotating-gfm | reuse | 40 | 410.08 | 455.40 | 821.59 | 965.75 | 765.66 | 985.24 |
