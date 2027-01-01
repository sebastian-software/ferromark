# Longer confirmation and interaction runs

The findings quoted in the guide were measured again with three process rounds,
three alternating pairs per round, and 50 ms windows. Percentages are time
changes, not throughput multipliers. All rows and ranges are in the adjacent
machine-readable result directories.

## Options that plain prose does not use

4,125 bytes of plain prose, except for the unclosed front matter (4,129 bytes).
HTML and AST are the same with and without the option. Only source spans change the HTML.

| Changed option | Stage | Stage time change | Complete change, reuse | Reuse change in each round |
| --- | --- | ---: | ---: | --- |
| Parser GFM autolinks | parse | +24.7% | +18.4% | +19.0%, +17.8%, +18.5% |
| Definition lists | parse | +11.9% | +8.3% | +8.5%, +8.0%, +8.3% |
| Tables | parse | +11.5% | +8.3% | +8.3%, +8.2%, +9.5% |
| Line comments | parse | +3.4% | +2.3% | +2.3%, +2.3%, +1.8% |
| Highlight | parse | +1.8% | +1.4% | +1.4%, +1.3%, +1.4% |
| Inline footnotes | parse | +1.6% | +1.1% | +1.0%, +1.2%, -0.1% |
| Superscript | parse | +1.7% | +1.2% | +1.1%, +1.2%, +1.2% |
| Math | parse | +1.7% | +1.3% | +1.3%, +1.1%, +2.0% |
| MDX | parse | +1.7% | +1.2% | +1.3%, +1.2%, +1.2% |
| Renderer URL autolinks | render | +3.5% | +0.9% | +0.9%, +1.0%, -0.4% |
| Link references switched off | parse | -6.7% | -5.0% | -5.2%, -3.7%, -5.0% |
| Front matter that never closes | parse | +57.5% | +42.5% | +42.5%, +41.5%, +42.6% |
| Soft break set to a space | render | +113.7% | +30.3% | +30.5%, +29.9%, +30.4% |
| Source spans | render | +177.9% | +47.2% | +46.8%, +47.3%, +47.7% |

## Text full of the feature

About 4 KiB of short repeated blocks. The output differs, so this is the price of
the feature, not overhead.

| Enabled option | Input bytes | Complete change, reuse | Change in each round |
| --- | ---: | ---: | --- |
| Parser GFM autolinks, only URLs | 4160 | +1193.3% | +1190.5%, +1193.8%, +1191.9% |
| Code annotations | 4108 | +259.9% | +254.3%, +260.4%, +260.5% |
| Heading IDs | 4161 | +55.7% | +55.7%, +55.9%, +55.5% |
| Table column names | 4108 | +56.4% | +55.3%, +56.4%, +56.5% |
| Table colgroups | 4108 | +8.0% | +7.1%, +7.2%, +8.1% |

## Tailored parser configurations, identical output

| Recipe | Input bytes | Fresh time change | Reuse time change | Reuse change in each round |
| --- | ---: | ---: | ---: | --- |
| comments | 345 | -4.2% | -3.9% | -3.1%, -3.9%, -4.2% |
| article | 4308 | -8.3% | -10.5% | -10.8%, -11.0%, -9.9% |
| docs | 65749 | -6.4% | -6.7% | -6.1%, -7.1%, -6.6% |
| mdx-docs | 4163 | -0.5% | +0.0% | -0.3%, -0.2%, +0.6% |

## Renderer URL scanning after parser GFM autolinking

Parser GFM autolinks stay enabled. Only renderer `autolink_urls` is toggled;
link-target policies stay off. Every input keeps identical HTML and AST.

| Input | Bytes | Render change | Reuse time change | Reuse change in each round |
| --- | ---: | ---: | ---: | --- |
| plain | 330 | +2.2% | +0.4% | +0.4%, -0.1%, +0.6% |
| urls | 354 | +2.0% | +1.0% | +1.3%, +0.8%, +0.5% |
| plain | 4125 | +3.5% | +0.8% | +0.9%, +0.8%, +0.8% |
| urls | 4130 | +1.5% | -0.5% | -0.9%, +0.3%, -0.5% |
| plain | 65670 | +3.2% | +0.8% | +0.5%, +0.9%, +0.8% |
| urls | 65549 | +0.5% | +0.5% | +1.5%, +0.3%, +0.5% |
