# Native benchmark tables

Speed relative to Ferromark v2 in the same lifecycle: **higher is faster**; v2 = 1.00×.
Geometric mean of per-document time ratios; median of three process-round medians per engine/document.
All-workload aggregates include different HTML and are diagnostic. Strict agreement excludes heading-ID differences.
The configurable-five subset requires agreement among v2, v1, md4c, pulldown-cmark, and Bun; OX has no score in it.
Bun uses its fresh owned-output API in both lifecycle schedules.

## fresh

| Group | N | Ferromark v2 | OX-Content original | Ferromark v1 | md4c | pulldown-cmark | Bun native bun_md |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All-six HTML agreement (14 cases) | 14 | 1.00× | 0.81× | 0.51× | 0.20× | 0.34× | 0.32× |
| Configurable-five HTML agreement (50 cases) | 50 | 1.00× | — | 0.42× | 0.25× | 0.34× | 0.29× |
| All 57 native workloads (output differences included) | 57 | 1.00× | 0.82× | 0.41× | 0.25× | 0.33× | 0.29× |
| comments (five-engine agreement) | 11 | 1.00× | — | 0.53× | 0.20× | 0.40× | 0.36× |
| comments (all workloads) | 12 | 1.00× | 0.79× | 0.53× | 0.21× | 0.41× | 0.37× |
| encyclopedia (five-engine agreement) | 8 | 1.00× | — | 0.27× | 0.21× | 0.28× | 0.23× |
| encyclopedia (all workloads) | 12 | 1.00× | 0.81× | 0.29× | 0.22× | 0.27× | 0.23× |
| plain-prose (five-engine agreement) | 4 | 1.00× | — | 0.47× | 0.20× | 0.22× | 0.25× |
| plain-prose (all workloads) | 4 | 1.00× | 0.89× | 0.47× | 0.20× | 0.22× | 0.25× |
| readme (five-engine agreement) | 2 | 1.00× | — | 0.45× | 0.31× | 0.39× | 0.32× |
| readme (all workloads) | 2 | 1.00× | 0.81× | 0.45× | 0.31× | 0.39× | 0.32× |
| reference (five-engine agreement) | 4 | 1.00× | — | 0.47× | 0.35× | 0.47× | 0.35× |
| reference (all workloads) | 4 | 1.00× | 0.88× | 0.47× | 0.35× | 0.47× | 0.35× |
| syntax-guard (all workloads) | 1 | 1.00× | 0.74× | 0.37× | 0.18× | 0.55× | 0.49× |
| technical-docs (five-engine agreement) | 21 | 1.00× | — | 0.41× | 0.29× | 0.33× | 0.27× |
| technical-docs (all workloads) | 22 | 1.00× | 0.83× | 0.41× | 0.29× | 0.33× | 0.28× |
| commonmark (five-engine agreement) | 12 | 1.00× | — | 0.32× | 0.21× | 0.25× | 0.23× |
| commonmark (all workloads) | 17 | 1.00× | 0.82× | 0.33× | 0.21× | 0.27× | 0.24× |
| gfm (shared subset) (five-engine agreement) | 38 | 1.00× | — | 0.45× | 0.27× | 0.37× | 0.31× |
| gfm (shared subset) (all workloads) | 40 | 1.00× | 0.82× | 0.45× | 0.27× | 0.37× | 0.31× |
| <512 B (five-engine agreement) | 10 | 1.00× | — | 0.52× | 0.19× | 0.41× | 0.36× |
| <512 B (all workloads) | 12 | 1.00× | 0.78× | 0.50× | 0.20× | 0.42× | 0.37× |
| 512 B–2 KiB (five-engine agreement) | 9 | 1.00× | — | 0.39× | 0.25× | 0.32× | 0.27× |
| 512 B–2 KiB (all workloads) | 9 | 1.00× | 0.81× | 0.39× | 0.25× | 0.32× | 0.27× |
| 2–8 KiB (five-engine agreement) | 15 | 1.00× | — | 0.35× | 0.27× | 0.31× | 0.26× |
| 2–8 KiB (all workloads) | 15 | 1.00× | 0.82× | 0.35× | 0.27× | 0.31× | 0.26× |
| 8–32 KiB (five-engine agreement) | 9 | 1.00× | — | 0.45× | 0.34× | 0.38× | 0.31× |
| 8–32 KiB (all workloads) | 9 | 1.00× | 0.85× | 0.45× | 0.34× | 0.38× | 0.31× |
| 32–128 KiB (five-engine agreement) | 7 | 1.00× | — | 0.43× | 0.23× | 0.28× | 0.26× |
| 32–128 KiB (all workloads) | 12 | 1.00× | 0.86× | 0.40× | 0.24× | 0.28× | 0.25× |

## reuse

| Group | N | Ferromark v2 | OX-Content original | Ferromark v1 | md4c | pulldown-cmark | Bun native bun_md |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All-six HTML agreement (14 cases) | 14 | 1.00× | 0.94× | 0.52× | 0.17× | 0.30× | 0.26× |
| Configurable-five HTML agreement (50 cases) | 50 | 1.00× | — | 0.43× | 0.24× | 0.32× | 0.27× |
| All 57 native workloads (output differences included) | 57 | 1.00× | 0.87× | 0.43× | 0.24× | 0.32× | 0.27× |
| comments (five-engine agreement) | 11 | 1.00× | — | 0.53× | 0.16× | 0.35× | 0.28× |
| comments (all workloads) | 12 | 1.00× | 0.95× | 0.53× | 0.17× | 0.35× | 0.28× |
| encyclopedia (five-engine agreement) | 8 | 1.00× | — | 0.28× | 0.21× | 0.27× | 0.22× |
| encyclopedia (all workloads) | 12 | 1.00× | 0.82× | 0.30× | 0.22× | 0.27× | 0.22× |
| plain-prose (five-engine agreement) | 4 | 1.00× | — | 0.53× | 0.20× | 0.22× | 0.25× |
| plain-prose (all workloads) | 4 | 1.00× | 0.90× | 0.53× | 0.20× | 0.22× | 0.25× |
| readme (five-engine agreement) | 2 | 1.00× | — | 0.47× | 0.31× | 0.40× | 0.31× |
| readme (all workloads) | 2 | 1.00× | 0.81× | 0.47× | 0.31× | 0.40× | 0.31× |
| reference (five-engine agreement) | 4 | 1.00× | — | 0.48× | 0.35× | 0.48× | 0.35× |
| reference (all workloads) | 4 | 1.00× | 0.88× | 0.48× | 0.35× | 0.48× | 0.35× |
| syntax-guard (all workloads) | 1 | 1.00× | 0.97× | 0.41× | 0.14× | 0.46× | 0.35× |
| technical-docs (five-engine agreement) | 21 | 1.00× | — | 0.43× | 0.29× | 0.33× | 0.27× |
| technical-docs (all workloads) | 22 | 1.00× | 0.84× | 0.43× | 0.29× | 0.33× | 0.27× |
| commonmark (five-engine agreement) | 12 | 1.00× | — | 0.34× | 0.21× | 0.25× | 0.23× |
| commonmark (all workloads) | 17 | 1.00× | 0.85× | 0.35× | 0.21× | 0.26× | 0.23× |
| gfm (shared subset) (five-engine agreement) | 38 | 1.00× | — | 0.46× | 0.25× | 0.35× | 0.28× |
| gfm (shared subset) (all workloads) | 40 | 1.00× | 0.88× | 0.46× | 0.25× | 0.35× | 0.28× |
| <512 B (five-engine agreement) | 10 | 1.00× | — | 0.52× | 0.15× | 0.35× | 0.27× |
| <512 B (all workloads) | 12 | 1.00× | 0.95× | 0.50× | 0.16× | 0.36× | 0.28× |
| 512 B–2 KiB (five-engine agreement) | 9 | 1.00× | — | 0.41× | 0.24× | 0.31× | 0.25× |
| 512 B–2 KiB (all workloads) | 9 | 1.00× | 0.84× | 0.41× | 0.24× | 0.31× | 0.25× |
| 2–8 KiB (five-engine agreement) | 15 | 1.00× | — | 0.37× | 0.27× | 0.31× | 0.25× |
| 2–8 KiB (all workloads) | 15 | 1.00× | 0.83× | 0.37× | 0.27× | 0.31× | 0.25× |
| 8–32 KiB (five-engine agreement) | 9 | 1.00× | — | 0.46× | 0.34× | 0.38× | 0.31× |
| 8–32 KiB (all workloads) | 9 | 1.00× | 0.86× | 0.46× | 0.34× | 0.38× | 0.31× |
| 32–128 KiB (five-engine agreement) | 7 | 1.00× | — | 0.46× | 0.23× | 0.28× | 0.26× |
| 32–128 KiB (all workloads) | 12 | 1.00× | 0.86× | 0.42× | 0.24× | 0.28× | 0.25× |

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
| comment-ack | 37 | gfm | yes | yes | 0.073 | 0.101 | 0.105 | 0.481 | 0.115 | 0.140 |
| comment-question | 160 | gfm | yes | yes | 0.079 | 0.107 | 0.116 | 0.541 | 0.188 | 0.196 |
| comment-review | 282 | gfm | yes | yes | 0.102 | 0.137 | 0.197 | 0.661 | 0.300 | 0.305 |
| comment-links | 278 | gfm | yes | yes | 0.174 | 0.222 | 0.427 | 0.895 | 0.470 | 0.591 |
| comment-checklist | 287 | gfm | no | no | 0.264 | 0.326 | 0.540 | 0.976 | 0.567 | 0.651 |
| comment-quote | 290 | gfm | yes | yes | 0.139 | 0.170 | 0.224 | 0.724 | 0.368 | 0.355 |
| comment-unicode | 327 | gfm | yes | yes | 0.219 | 0.270 | 0.435 | 0.847 | 0.501 | 0.564 |
| comment-inline-code | 285 | gfm | yes | yes | 0.134 | 0.178 | 0.372 | 0.764 | 0.416 | 0.458 |
| comment-reproduction | 298 | gfm | yes | yes | 0.140 | 0.169 | 0.305 | 0.833 | 0.368 | 0.502 |
| comment-table | 310 | gfm | yes | yes | 0.429 | 0.538 | 0.606 | 1.339 | 0.737 | 0.884 |
| comment-review-long | 957 | gfm | yes | yes | 0.319 | 0.364 | 0.684 | 1.383 | 1.091 | 1.090 |
| comment-incident | 1124 | gfm | no | yes | 0.584 | 0.673 | 1.006 | 1.794 | 1.448 | 1.482 |
| guard-angle-link | 41 | commonmark | no | no | 0.112 | 0.151 | 0.299 | 0.610 | 0.205 | 0.228 |
| legacy-contributing | 9323 | gfm | no | yes | 5.050 | 5.699 | 10.715 | 14.062 | 13.780 | 16.062 |
| legacy-node-ferromark-readme | 9075 | gfm | no | yes | 4.659 | 5.541 | 11.484 | 15.743 | 13.799 | 16.363 |
| legacy-docs-migration-0-2 | 1985 | gfm | no | yes | 0.929 | 1.188 | 2.610 | 3.486 | 2.998 | 3.690 |
| legacy-docs-migration-0-3 | 2379 | gfm | no | yes | 1.277 | 1.485 | 2.894 | 4.132 | 3.332 | 4.163 |
| legacy-docs-migration-0-4 | 7045 | gfm | no | yes | 3.349 | 3.885 | 9.289 | 11.791 | 10.174 | 13.907 |
| legacy-docs-migration-0-8 | 2374 | gfm | no | yes | 1.245 | 1.487 | 3.301 | 4.460 | 3.647 | 4.761 |
| legacy-docs-releasing | 4141 | gfm | no | yes | 2.452 | 2.961 | 6.581 | 6.873 | 7.248 | 8.230 |
| legacy-docs-readme-theme | 2848 | gfm | no | yes | 1.142 | 1.354 | 2.908 | 4.282 | 3.953 | 4.656 |
| legacy-docs-markdown-extensions | 3707 | gfm | no | yes | 1.780 | 2.144 | 4.786 | 5.894 | 5.939 | 6.917 |
| legacy-docs-mdx | 7422 | gfm | no | yes | 3.346 | 4.105 | 8.830 | 12.270 | 10.014 | 13.175 |
| legacy-docs-readme | 1825 | gfm | no | yes | 1.825 | 2.351 | 3.665 | 5.648 | 4.007 | 4.998 |
| legacy-docs-adr-readme-theme-composition | 1532 | gfm | no | yes | 0.641 | 0.835 | 1.558 | 2.392 | 2.174 | 2.571 |
| rust-book-ch03-04-comments | 393 | gfm | no | yes | 0.260 | 0.332 | 0.642 | 1.235 | 0.797 | 0.970 |
| rust-book-appendix-02-operators | 22595 | gfm | no | yes | 19.670 | 24.569 | 35.851 | 46.169 | 36.689 | 45.200 |
| rust-book-ch00-00-introduction | 10839 | gfm | no | yes | 7.096 | 7.730 | 10.716 | 14.794 | 16.058 | 17.431 |
| rust-book-ch17-00-async-await | 9734 | gfm | no | yes | 4.200 | 4.542 | 8.149 | 11.052 | 11.291 | 12.705 |
| vue-docs-ways-of-using-vue | 5883 | gfm | no | yes | 2.160 | 2.867 | 4.824 | 7.916 | 7.284 | 7.664 |
| vue-docs-suspense | 8291 | gfm | no | yes | 4.156 | 5.191 | 13.052 | 13.896 | 12.669 | 15.838 |
| vue-docs-slots | 24211 | gfm | no | yes | 10.088 | 12.540 | 34.392 | 49.499 | 36.503 | 50.156 |
| vue-docs-reactivity-in-depth | 24001 | gfm | no | yes | 9.421 | 11.661 | 26.748 | 40.171 | 32.522 | 41.894 |
| vite-docs-philosophy | 3575 | gfm | no | yes | 1.335 | 1.812 | 3.000 | 5.161 | 4.587 | 4.888 |
| vite-docs-performance | 8184 | gfm | no | yes | 3.779 | 4.606 | 8.470 | 12.253 | 11.490 | 12.721 |
| vite-docs-api-plugin | 31890 | gfm | no | yes | 28.746 | 31.883 | 47.432 | 63.391 | 53.444 | 71.119 |
| vite-docs-features | 39739 | gfm | no | no | 24.553 | 28.601 | 56.202 | 77.073 | 68.326 | 78.091 |
| typescript-handbook-the-handbook | 5337 | gfm | no | yes | 2.194 | 2.642 | 3.808 | 6.782 | 6.103 | 6.080 |
| typescript-handbook-advanced-types | 36745 | gfm | no | yes | 21.994 | 24.084 | 45.305 | 64.267 | 51.635 | 68.886 |
| typescript-handbook-compiler-options | 54026 | gfm | no | yes | 13.103 | 14.638 | 43.222 | 59.802 | 32.072 | 47.172 |
| typescript-handbook-typescript-5-0 | 50714 | gfm | no | yes | 23.928 | 27.687 | 62.118 | 88.414 | 71.767 | 100.960 |
| wiki-rainbow-first-paragraph | 859 | commonmark | no | yes | 0.483 | 0.591 | 1.326 | 2.278 | 1.600 | 1.929 |
| wiki-rainbow-lead | 1859 | commonmark | no | yes | 0.758 | 0.962 | 2.054 | 3.601 | 2.807 | 3.399 |
| wiki-rainbow-article-body | 48422 | commonmark | no | no | 16.198 | 19.847 | 42.931 | 68.314 | 63.117 | 69.086 |
| wiki-rainbow-plain-prose | 38800 | commonmark | yes | yes | 5.003 | 5.662 | 10.440 | 26.931 | 24.817 | 21.218 |
| wiki-tea-first-paragraph | 1126 | commonmark | no | yes | 0.847 | 1.055 | 3.313 | 3.768 | 2.668 | 3.515 |
| wiki-tea-lead | 6363 | commonmark | no | yes | 3.977 | 4.893 | 23.536 | 17.086 | 13.539 | 17.296 |
| wiki-tea-article-body | 58814 | commonmark | no | no | 25.973 | 32.034 | 84.253 | 105.452 | 96.272 | 106.604 |
| wiki-tea-plain-prose | 40577 | commonmark | yes | yes | 5.773 | 6.559 | 12.733 | 29.059 | 26.818 | 23.443 |
| wiki-chess-first-paragraph | 1190 | commonmark | no | yes | 0.650 | 0.835 | 2.217 | 3.207 | 2.331 | 2.827 |
| wiki-chess-lead | 4125 | commonmark | no | yes | 1.942 | 2.469 | 6.775 | 9.505 | 7.702 | 8.945 |
| wiki-chess-article-body | 113609 | commonmark | no | no | 47.374 | 58.475 | 137.079 | 200.184 | 184.286 | 198.975 |
| wiki-chess-plain-prose | 80966 | commonmark | yes | yes | 12.911 | 14.389 | 26.773 | 60.552 | 56.550 | 48.699 |
| wiki-volcano-first-paragraph | 2644 | commonmark | no | yes | 1.168 | 1.389 | 5.438 | 5.789 | 4.538 | 5.699 |
| wiki-volcano-lead | 4232 | commonmark | no | yes | 1.584 | 1.919 | 6.692 | 7.862 | 6.414 | 7.520 |
| wiki-volcano-article-body | 69241 | commonmark | no | no | 28.438 | 35.340 | 87.777 | 127.102 | 115.129 | 137.157 |
| wiki-volcano-plain-prose | 47303 | commonmark | yes | yes | 7.274 | 8.168 | 15.254 | 34.812 | 33.119 | 28.537 |

### reuse

| Document | Bytes | Profile | Agree 6 | Agree 5 | Ferromark v2 | OX-Content original | Ferromark v1 | md4c | pulldown-cmark | Bun native bun_md |
| --- | ---: | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| comment-ack | 37 | gfm | yes | yes | 0.042 | 0.040 | 0.070 | 0.462 | 0.092 | 0.141 |
| comment-question | 160 | gfm | yes | yes | 0.045 | 0.046 | 0.082 | 0.520 | 0.167 | 0.197 |
| comment-review | 282 | gfm | yes | yes | 0.069 | 0.072 | 0.141 | 0.628 | 0.269 | 0.305 |
| comment-links | 278 | gfm | yes | yes | 0.143 | 0.155 | 0.327 | 0.840 | 0.416 | 0.593 |
| comment-checklist | 287 | gfm | no | no | 0.231 | 0.257 | 0.457 | 0.919 | 0.519 | 0.663 |
| comment-quote | 290 | gfm | yes | yes | 0.107 | 0.103 | 0.169 | 0.671 | 0.317 | 0.355 |
| comment-unicode | 327 | gfm | yes | yes | 0.185 | 0.205 | 0.289 | 0.818 | 0.464 | 0.568 |
| comment-inline-code | 285 | gfm | yes | yes | 0.101 | 0.110 | 0.290 | 0.708 | 0.360 | 0.456 |
| comment-reproduction | 298 | gfm | yes | yes | 0.106 | 0.103 | 0.250 | 0.774 | 0.326 | 0.492 |
| comment-table | 310 | gfm | yes | yes | 0.388 | 0.462 | 0.534 | 1.287 | 0.674 | 0.885 |
| comment-review-long | 957 | gfm | yes | yes | 0.277 | 0.298 | 0.551 | 1.331 | 1.042 | 1.083 |
| comment-incident | 1124 | gfm | no | yes | 0.552 | 0.599 | 0.892 | 1.721 | 1.376 | 1.510 |
| guard-angle-link | 41 | commonmark | no | no | 0.081 | 0.084 | 0.198 | 0.579 | 0.176 | 0.231 |
| legacy-contributing | 9323 | gfm | no | yes | 4.967 | 5.546 | 10.350 | 13.897 | 13.606 | 16.140 |
| legacy-node-ferromark-readme | 9075 | gfm | no | yes | 4.602 | 5.493 | 10.979 | 15.279 | 13.534 | 16.494 |
| legacy-docs-migration-0-2 | 1985 | gfm | no | yes | 0.898 | 1.102 | 2.414 | 3.314 | 2.901 | 3.742 |
| legacy-docs-migration-0-3 | 2379 | gfm | no | yes | 1.259 | 1.401 | 2.711 | 4.010 | 3.219 | 4.156 |
| legacy-docs-migration-0-4 | 7045 | gfm | no | yes | 3.301 | 3.792 | 8.896 | 11.549 | 9.977 | 13.912 |
| legacy-docs-migration-0-8 | 2374 | gfm | no | yes | 1.197 | 1.408 | 3.095 | 4.412 | 3.540 | 4.748 |
| legacy-docs-releasing | 4141 | gfm | no | yes | 2.392 | 2.860 | 6.186 | 6.620 | 6.997 | 8.137 |
| legacy-docs-readme-theme | 2848 | gfm | no | yes | 1.111 | 1.299 | 2.686 | 4.135 | 3.850 | 4.634 |
| legacy-docs-markdown-extensions | 3707 | gfm | no | yes | 1.728 | 2.055 | 4.581 | 5.787 | 5.766 | 6.999 |
| legacy-docs-mdx | 7422 | gfm | no | yes | 3.362 | 4.019 | 8.432 | 12.208 | 9.819 | 13.424 |
| legacy-docs-readme | 1825 | gfm | no | yes | 1.793 | 2.271 | 3.407 | 5.551 | 3.887 | 5.067 |
| legacy-docs-adr-readme-theme-composition | 1532 | gfm | no | yes | 0.607 | 0.758 | 1.381 | 2.289 | 2.076 | 2.512 |
| rust-book-ch03-04-comments | 393 | gfm | no | yes | 0.225 | 0.260 | 0.531 | 1.193 | 0.730 | 0.953 |
| rust-book-appendix-02-operators | 22595 | gfm | no | yes | 19.741 | 24.522 | 35.195 | 46.429 | 37.157 | 45.476 |
| rust-book-ch00-00-introduction | 10839 | gfm | no | yes | 7.058 | 7.657 | 9.819 | 14.502 | 15.688 | 17.305 |
| rust-book-ch17-00-async-await | 9734 | gfm | no | yes | 4.116 | 4.390 | 7.524 | 10.935 | 11.080 | 12.699 |
| vue-docs-ways-of-using-vue | 5883 | gfm | no | yes | 2.131 | 2.773 | 4.508 | 7.777 | 7.053 | 7.662 |
| vue-docs-suspense | 8291 | gfm | no | yes | 4.119 | 5.076 | 12.181 | 13.612 | 12.280 | 15.823 |
| vue-docs-slots | 24211 | gfm | no | yes | 10.182 | 12.540 | 34.171 | 48.844 | 37.309 | 50.627 |
| vue-docs-reactivity-in-depth | 24001 | gfm | no | yes | 9.488 | 11.575 | 26.171 | 40.092 | 31.955 | 41.386 |
| vite-docs-philosophy | 3575 | gfm | no | yes | 1.294 | 1.729 | 2.795 | 5.102 | 4.421 | 4.927 |
| vite-docs-performance | 8184 | gfm | no | yes | 3.747 | 4.512 | 7.975 | 12.098 | 11.127 | 12.578 |
| vite-docs-api-plugin | 31890 | gfm | no | yes | 28.738 | 31.802 | 45.909 | 63.295 | 52.749 | 69.887 |
| vite-docs-features | 39739 | gfm | no | no | 24.050 | 28.498 | 54.560 | 76.486 | 67.975 | 79.226 |
| typescript-handbook-the-handbook | 5337 | gfm | no | yes | 2.185 | 2.561 | 3.508 | 6.575 | 5.919 | 6.135 |
| typescript-handbook-advanced-types | 36745 | gfm | no | yes | 21.753 | 23.921 | 44.092 | 63.402 | 50.815 | 68.560 |
| typescript-handbook-compiler-options | 54026 | gfm | no | yes | 13.054 | 14.672 | 41.426 | 59.216 | 31.689 | 47.999 |
| typescript-handbook-typescript-5-0 | 50714 | gfm | no | yes | 23.886 | 27.537 | 61.104 | 87.937 | 71.783 | 103.230 |
| wiki-rainbow-first-paragraph | 859 | commonmark | no | yes | 0.434 | 0.516 | 1.135 | 2.181 | 1.517 | 2.007 |
| wiki-rainbow-lead | 1859 | commonmark | no | yes | 0.717 | 0.880 | 1.831 | 3.499 | 2.684 | 3.326 |
| wiki-rainbow-article-body | 48422 | commonmark | no | no | 15.982 | 19.544 | 40.236 | 67.830 | 61.398 | 67.324 |
| wiki-rainbow-plain-prose | 38800 | commonmark | yes | yes | 4.982 | 5.581 | 9.100 | 26.432 | 24.461 | 21.428 |
| wiki-tea-first-paragraph | 1126 | commonmark | no | yes | 0.818 | 0.986 | 3.057 | 3.669 | 2.587 | 3.524 |
| wiki-tea-lead | 6363 | commonmark | no | yes | 3.913 | 4.794 | 23.529 | 16.930 | 13.347 | 17.238 |
| wiki-tea-article-body | 58814 | commonmark | no | no | 25.947 | 31.767 | 81.439 | 105.571 | 94.950 | 108.418 |
| wiki-tea-plain-prose | 40577 | commonmark | yes | yes | 5.731 | 6.508 | 11.464 | 28.430 | 26.433 | 23.429 |
| wiki-chess-first-paragraph | 1190 | commonmark | no | yes | 0.615 | 0.758 | 1.990 | 3.088 | 2.249 | 2.816 |
| wiki-chess-lead | 4125 | commonmark | no | yes | 1.915 | 2.393 | 6.416 | 9.392 | 7.381 | 9.121 |
| wiki-chess-article-body | 113609 | commonmark | no | no | 47.178 | 57.438 | 129.871 | 195.594 | 181.031 | 196.533 |
| wiki-chess-plain-prose | 80966 | commonmark | yes | yes | 12.917 | 14.225 | 24.226 | 59.571 | 56.196 | 49.322 |
| wiki-volcano-first-paragraph | 2644 | commonmark | no | yes | 1.131 | 1.330 | 5.182 | 5.616 | 4.375 | 5.750 |
| wiki-volcano-lead | 4232 | commonmark | no | yes | 1.552 | 1.841 | 6.245 | 7.692 | 6.215 | 7.493 |
| wiki-volcano-article-body | 69241 | commonmark | no | no | 28.262 | 35.040 | 84.103 | 124.276 | 112.911 | 124.731 |
| wiki-volcano-plain-prose | 47303 | commonmark | yes | yes | 7.236 | 8.034 | 13.859 | 34.372 | 33.025 | 28.263 |

## Rotating batches

Microseconds for a complete batch of all inputs in the named profile; lower is faster.
This total weights large documents more heavily and is not included in per-document geometric means.

| Batch | Mode | Documents | Ferromark v2 | OX-Content original | Ferromark v1 | md4c | pulldown-cmark | Bun native bun_md |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| rotating-commonmark | fresh | 17 | 190.81 | 239.59 | 585.20 | 762.06 | 690.36 | 719.61 |
| rotating-commonmark | reuse | 17 | 191.85 | 233.81 | 556.60 | 747.97 | 672.17 | 716.83 |
| rotating-gfm | fresh | 40 | 305.67 | 336.25 | 743.10 | 858.46 | 710.30 | 862.36 |
| rotating-gfm | reuse | 40 | 292.57 | 345.22 | 716.63 | 850.87 | 697.78 | 858.25 |
