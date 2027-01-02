// Markdown documents shared by the tests that compare rendering entries.

import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";

const repoRoot = new URL("../../../", import.meta.url);

/** The 57 documents of the frozen broad benchmark corpus. */
export function broadCorpus() {
  const corpus = new URL(
    "docs/reports/2026-09-14-optimization-rounds/broad-corpus.json.gz",
    repoRoot,
  );
  const { cases } = JSON.parse(gunzipSync(readFileSync(corpus)).toString("utf8"));
  return cases.map((entry) => entry.input);
}

/**
 * The Markdown of every example in a vendored specification: the lines
 * between an example fence and its `.` line, with `→` standing for a tab.
 * @param name File name under `tests/spec_fixtures/`.
 */
export function specExamples(name) {
  const text = readFileSync(new URL(`tests/spec_fixtures/${name}`, repoRoot), "utf8");
  const fence = "`".repeat(32);
  return text
    .split(`${fence} example`)
    .slice(1)
    .map((block) => {
      const start = block.indexOf("\n") + 1;
      const markdown = block.slice(start, block.indexOf("\n.\n", start - 1) + 1);
      return markdown.replaceAll("→", "\t");
    });
}
