# Feature timing matrix

Every percentage is `(changed time / baseline time - 1) × 100`, using
the median of paired ratios. Positive values mean more time. Changed means
the option is enabled. `parser.allow_link_refs` is on by default, so its row
measures switching it off. The primary
stage is parse-only for parser options and render-only for renderer options.
Plain prose reveals idle checks; active probes repeat feature syntax. Their
different output is intentional and is not an optimization comparison.

Sizes name approximate input targets; exact byte counts, absolute times,
pair ranges, and round medians are in `summary.csv` and `summary.json`.
Treat small changes as noise unless confirmed by longer independent runs.

| Feature | Plain ~300 B | Plain ~4 KiB | Plain ~64 KiB | Active ~300 B | Active ~4 KiB | Active ~64 KiB | Active ~4 KiB parse + render, reuse |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `parser.footnotes` | -0.0% | +0.1% | -0.7% | +24.8% | +51.6% | +53.0% | +73.6% |
| `parser.highlight` | +1.8% | +1.5% | +2.1% | +77.4% | +81.2% | +78.5% | +71.7% |
| `parser.inline_footnotes` | +1.8% | +2.3% | +1.7% | +85.1% | +79.6% | +82.8% | +138.4% |
| `parser.allow_link_refs` switched off | -4.5% | -5.9% | -6.8% | -62.4% | -46.6% | -44.6% | -41.1% |
| `parser.task_lists` | -0.1% | +1.8% | -0.1% | -28.1% | -26.8% | -26.3% | -24.1% |
| `parser.tables` | -0.5% | +11.3% | +11.5% | +114.1% | +117.8% | +124.7% | +118.5% |
| `parser.merged_table_cells` | +0.1% | +0.0% | -0.1% | -2.8% | -2.3% | -2.0% | +0.3% |
| `parser.table_attributes` | -0.0% | +0.3% | -0.3% | +17.5% | +18.6% | +19.5% | +26.7% |
| `parser.image_attributes` | -0.0% | -0.6% | -0.4% | +75.4% | +80.4% | +79.3% | +107.9% |
| `parser.image_alt_content` | +0.1% | -0.1% | +0.1% | +0.5% | -0.1% | +0.7% | +0.5% |
| `parser.image_captions` | +0.0% | +0.1% | +0.4% | +25.0% | +22.2% | +23.9% | +15.8% |
| `parser.blockquote_attributions` | -0.7% | +0.1% | +0.2% | -30.8% | -31.3% | -31.5% | -25.9% |
| `parser.line_comments` | +2.5% | +3.4% | +3.0% | +71.8% | +73.8% | +75.0% | +62.6% |
| `parser.front_matter` | +0.8% | +0.2% | +0.1% | -19.7% | +13.4% | +19.7% | +7.8% |
| `parser.strikethrough` | +0.0% | -0.3% | -0.2% | +79.1% | +81.5% | +84.1% | +38.8% |
| `parser.insertions` | +1.1% | +1.5% | +2.2% | +280.4% | +313.0% | +308.6% | +278.4% |
| `parser.autolinks` | +17.9% | +24.4% | +26.0% | +1138.5% | +1400.4% | +1436.5% | +1199.9% |
| `parser.superscript` | +0.7% | +1.8% | +1.6% | +98.9% | +113.6% | +114.5% | +126.5% |
| `parser.subscript` | -0.1% | -0.0% | -0.3% | +1.3% | -0.9% | -1.6% | -3.7% |
| `parser.math` | +2.3% | +1.3% | +1.7% | +6.3% | +6.8% | -11.5% | +36.9% |
| `parser.definition_lists` | +11.0% | +12.0% | +11.6% | +184.9% | +185.1% | +185.9% | +155.3% |
| `parser.heading_attributes` | +1.3% | +0.6% | +0.2% | +85.4% | +94.4% | +94.9% | +30.8% |
| `parser.extended_attributes` | -0.3% | +0.2% | +0.1% | +88.1% | +93.3% | +93.7% | +86.8% |
| `parser.bracketed_spans` | +0.1% | +0.2% | -0.1% | +31.8% | +27.9% | +30.6% | +28.2% |
| `parser.guillemet_digraphs` | -0.1% | +0.5% | -0.1% | -52.4% | -54.1% | -53.6% | -43.7% |
| `parser.cjk_emphasis` | -0.2% | +0.0% | +0.0% | +15.4% | +20.7% | +15.4% | +12.9% |
| `parser.mdx` | +1.7% | +1.5% | +2.0% | +55.9% | +59.4% | +59.4% | +297.9% |
| `renderer.xhtml` | -0.1% | +0.0% | +0.3% | +0.7% | +1.4% | -0.1% | +0.2% |
| `renderer.sanitize` | -0.1% | -0.6% | -0.1% | +102.9% | +94.1% | +112.5% | +24.1% |
| `renderer.disallow_raw_html` | -0.7% | -0.2% | -0.0% | +266.9% | +312.3% | +316.3% | +60.8% |
| `renderer.convert_md_links` | +0.2% | -0.1% | -0.1% | +400.6% | +424.6% | +431.1% | +103.8% |
| `renderer.code_fence_metadata` | -1.0% | -0.1% | +0.2% | +69.8% | +76.8% | +77.9% | +12.6% |
| `renderer.code_annotations` | +1.0% | +1.3% | -0.7% | +1819.2% | +2031.0% | +2193.6% | +260.2% |
| `renderer.code_annotation_default_line_numbers` | +0.1% | +0.5% | -0.5% | +52.6% | +52.6% | +51.8% | +39.5% |
| `renderer.autolink_urls` | +2.1% | +3.6% | +3.2% | +625.4% | +674.6% | +684.1% | +173.8% |
| `renderer.autolink_target_blank` | +0.1% | -0.2% | +0.2% | +1.6% | +2.6% | +2.3% | +1.4% |
| `renderer.link_target_blank` | +0.1% | -0.6% | -0.1% | +4.2% | +2.5% | +1.9% | +1.5% |
| `renderer.semantic_footnotes` | -0.7% | +0.3% | +0.0% | +7.9% | -2.7% | +5.1% | -0.7% |
| `renderer.heading_permalinks` | +0.3% | +0.2% | -0.4% | +25.2% | +24.2% | +24.7% | +12.4% |
| `renderer.source_spans` | +147.5% | +178.3% | +186.5% | +236.5% | +263.7% | +269.6% | +49.7% |
| `renderer.heading_ids` | -0.1% | +0.2% | -0.2% | +205.4% | +249.6% | +243.3% | +54.9% |
| `renderer.callouts` | +0.0% | +0.3% | -0.0% | +140.5% | +146.7% | +144.0% | +16.2% |
| `renderer.table_colgroup` | +0.2% | -0.2% | -0.5% | +44.8% | +48.5% | +44.3% | +7.6% |
| `renderer.table_column_names` | +0.1% | +0.1% | -0.2% | +263.8% | +270.7% | +268.8% | +55.8% |
| `renderer.soft_break` | +82.4% | +112.8% | +116.9% | +295.7% | +386.0% | +368.8% | +69.2% |
| `renderer.hard_break` | +0.5% | -0.3% | -0.4% | -4.3% | -3.7% | -4.3% | -1.2% |

`source_spans` changes even plain-prose HTML. All other plain-probe
equality results are recorded rather than assumed.
