# Candidate profile timings

Ratios compare each recipe with strict CommonMark on the same documents.
Features and HTML policy differ: this table is a cost budget, not a ranking
of equivalent renderers. Category values are unweighted geometric means
of per-document paired median ratios. Exact configurations are in the corpus.

| Candidate | Document group | Count | Fresh time ratio | Reused time ratio | Identical HTML / AST |
| --- | --- | ---: | ---: | ---: | ---: |
| commonmark | comments | 4 | 1.003× | 0.997× | 4/4 |
| commonmark | technical-docs | 2 | 0.992× | 1.003× | 2/2 |
| commonmark | readme | 1 | 0.997× | 0.995× | 1/1 |
| commonmark | reference | 2 | 1.007× | 1.004× | 2/2 |
| commonmark | encyclopedia | 3 | 1.003× | 1.005× | 3/3 |
| commonmark | plain-prose | 1 | 0.994× | 1.001× | 1/1 |
| gfm-spec | comments | 4 | 1.331× | 1.412× | 3/4 |
| gfm-spec | technical-docs | 2 | 1.074× | 1.072× | 2/2 |
| gfm-spec | readme | 1 | 1.132× | 1.122× | 0/1 |
| gfm-spec | reference | 2 | 1.674× | 1.684× | 1/2 |
| gfm-spec | encyclopedia | 3 | 1.133× | 1.141× | 3/3 |
| gfm-spec | plain-prose | 1 | 1.247× | 1.251× | 1/1 |
| ffm | comments | 4 | 1.616× | 1.752× | 2/4 |
| ffm | technical-docs | 2 | 1.480× | 1.390× | 0/2 |
| ffm | readme | 1 | 1.366× | 1.315× | 0/1 |
| ffm | reference | 2 | 1.204× | 1.159× | 0/2 |
| ffm | encyclopedia | 3 | 1.388× | 1.357× | 0/3 |
| ffm | plain-prose | 1 | 1.378× | 1.378× | 1/1 |
| comments | comments | 4 | 1.330× | 1.424× | 3/4 |
| comments | technical-docs | 2 | 1.086× | 1.098× | 2/2 |
| comments | readme | 1 | 1.157× | 1.155× | 0/1 |
| comments | reference | 2 | 1.656× | 1.668× | 0/2 |
| comments | encyclopedia | 3 | 1.252× | 1.275× | 3/3 |
| comments | plain-prose | 1 | 1.248× | 1.245× | 1/1 |
| article | comments | 4 | 1.036× | 1.026× | 3/4 |
| article | technical-docs | 2 | 1.188× | 1.075× | 0/2 |
| article | readme | 1 | 1.105× | 1.044× | 0/1 |
| article | reference | 2 | 1.050× | 1.028× | 0/2 |
| article | encyclopedia | 3 | 1.060× | 1.024× | 0/3 |
| article | plain-prose | 1 | 1.004× | 1.007× | 1/1 |
| docs | comments | 4 | 1.490× | 1.592× | 2/4 |
| docs | technical-docs | 2 | 1.255× | 1.153× | 0/2 |
| docs | readme | 1 | 1.244× | 1.187× | 0/1 |
| docs | reference | 2 | 1.772× | 1.770× | 0/2 |
| docs | encyclopedia | 3 | 1.226× | 1.171× | 0/3 |
| docs | plain-prose | 1 | 1.250× | 1.285× | 1/1 |

## Same-output parser ablations

Here only unused parser extensions are removed. Renderer policy is fixed,
and both HTML and AST must match exactly. Negative change means the
tailored recipe took less time than broad options on this input.

| Recipe | Input bytes | Broad fresh µs | Tailored fresh µs | Fresh change | Broad reuse µs | Tailored reuse µs | Reuse change |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| comments | 345 | 1.734 | 1.645 | -4.8% | 1.492 | 1.430 | -3.6% |
| article | 4308 | 10.123 | 9.255 | -8.9% | 9.060 | 8.097 | -10.1% |
| docs | 65749 | 317.250 | 297.865 | -6.4% | 307.923 | 290.179 | -5.2% |
| mdx-docs | 4163 | 32.083 | 32.277 | -0.4% | 31.575 | 31.509 | -0.3% |
