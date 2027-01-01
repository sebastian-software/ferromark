# Active-probe scaling

Primary-stage time with the changed option divided by original input bytes.
Every option is enabled, except where its row says otherwise. These are
repeated syntax shapes at three sizes, not proofs of worst-case complexity.
Frontmatter has a fixed prefix; that shape differs from the features
repeated throughout a document. Blank/escaped/near-miss
and adversarial inputs need separate studies before complexity claims.

| Feature | ~300 B ns/B | ~4 KiB ns/B | ~64 KiB ns/B | 64 KiB / 4 KiB time per byte |
| --- | ---: | ---: | ---: | ---: |
| `parser.footnotes` | 8.598 | 7.712 | 7.672 | 0.99× |
| `parser.highlight` | 4.431 | 4.206 | 4.125 | 0.98× |
| `parser.inline_footnotes` | 4.764 | 4.280 | 4.551 | 1.06× |
| `parser.allow_link_refs` switched off | 2.320 | 2.227 | 2.265 | 1.02× |
| `parser.task_lists` | 2.557 | 2.367 | 2.416 | 1.02× |
| `parser.tables` | 5.354 | 5.051 | 5.382 | 1.07× |
| `parser.merged_table_cells` | 5.353 | 4.921 | 5.035 | 1.02× |
| `parser.table_attributes` | 4.938 | 4.711 | 4.984 | 1.06× |
| `parser.image_attributes` | 3.352 | 3.265 | 3.201 | 0.98× |
| `parser.image_alt_content` | 4.028 | 3.757 | 3.793 | 1.01× |
| `parser.image_captions` | 4.321 | 4.207 | 4.177 | 0.99× |
| `parser.blockquote_attributions` | 3.667 | 3.491 | 3.493 | 1.00× |
| `parser.line_comments` | 2.079 | 1.932 | 1.942 | 1.01× |
| `parser.front_matter` | 0.406 | 0.283 | 0.269 | 0.95× |
| `parser.strikethrough` | 4.228 | 4.024 | 4.234 | 1.05× |
| `parser.insertions` | 3.281 | 3.082 | 3.083 | 1.00× |
| `parser.autolinks` | 5.535 | 5.273 | 5.197 | 0.99× |
| `parser.superscript` | 1.458 | 1.286 | 1.302 | 1.01× |
| `parser.subscript` | 1.444 | 1.295 | 1.330 | 1.03× |
| `parser.math` | 2.373 | 2.224 | 1.860 | 0.84× |
| `parser.definition_lists` | 8.680 | 8.597 | 8.580 | 1.00× |
| `parser.heading_attributes` | 2.883 | 2.685 | 2.641 | 0.98× |
| `parser.extended_attributes` | 2.726 | 2.646 | 2.638 | 1.00× |
| `parser.bracketed_spans` | 3.491 | 3.259 | 3.298 | 1.01× |
| `parser.guillemet_digraphs` | 1.043 | 0.922 | 0.978 | 1.06× |
| `parser.cjk_emphasis` | 5.404 | 5.439 | 5.266 | 0.97× |
| `parser.mdx` | 4.887 | 4.622 | 4.686 | 1.01× |
| `renderer.xhtml` | 0.862 | 0.853 | 0.840 | 0.98× |
| `renderer.sanitize` | 0.932 | 0.935 | 0.896 | 0.96× |
| `renderer.disallow_raw_html` | 1.155 | 1.179 | 1.194 | 1.01× |
| `renderer.convert_md_links` | 3.478 | 3.554 | 3.759 | 1.06× |
| `renderer.code_fence_metadata` | 0.660 | 0.611 | 0.618 | 1.01× |
| `renderer.code_annotations` | 5.530 | 5.534 | 5.414 | 0.98× |
| `renderer.code_annotation_default_line_numbers` | 8.831 | 9.031 | 9.248 | 1.02× |
| `renderer.autolink_urls` | 1.187 | 1.134 | 1.146 | 1.01× |
| `renderer.autolink_target_blank` | 1.134 | 1.121 | 1.109 | 0.99× |
| `renderer.link_target_blank` | 0.785 | 0.757 | 0.726 | 0.96× |
| `renderer.semantic_footnotes` | 2.668 | 2.256 | 2.492 | 1.10× |
| `renderer.heading_permalinks` | 2.611 | 2.800 | 2.842 | 1.01× |
| `renderer.source_spans` | 2.692 | 2.862 | 2.910 | 1.02× |
| `renderer.heading_ids` | 2.077 | 2.226 | 2.307 | 1.04× |
| `renderer.callouts` | 2.496 | 2.434 | 2.478 | 1.02× |
| `renderer.table_colgroup` | 1.387 | 1.349 | 1.353 | 1.00× |
| `renderer.table_column_names` | 4.930 | 4.921 | 4.823 | 0.98× |
| `renderer.soft_break` | 1.087 | 1.135 | 1.112 | 0.98× |
| `renderer.hard_break` | 0.744 | 0.711 | 0.707 | 1.00× |
