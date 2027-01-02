import assert from "node:assert/strict";
import test from "node:test";

import { createLineHighlighter } from "../index.mjs";

/** A stand-in for Ferriki that returns `html`, and reports one token to transformers. */
function htmlHighlighter(html) {
  const calls = [];
  return {
    calls,
    codeToHtml(_code, { transformers }) {
      calls.push(transformers.length);
      transformers[0]?.tokens([[{ content: "from tokens" }]]);
      return html;
    },
  };
}

test("line highlighters take Ferriki's finished HTML apart", () => {
  const single = htmlHighlighter(
    '<pre class="shiki nord" style="background-color:#2e3440ff;color:#d8dee9ff" tabindex="0">' +
      '<code><span class="line"><span style="color:#81A1C1;font-weight:bold">a</span>' +
      '<span style="color:#A3BE8C"> "&#x3C;b>" &#x26;amp;</span><span> c></span><span></span></span>\n' +
      '<span class="line"></span></code></pre>',
  );
  assert.deepEqual(createLineHighlighter(single, { theme: "nord" })("a", "ts"), {
    lines: [
      '<span style="color:#81A1C1;font-weight:bold">a</span>' +
        '<span style="color:#A3BE8C"> "&lt;b&gt;" &amp;amp;</span> c&gt;',
      "",
    ],
    foreground: "#d8dee9ff",
    background: "#2e3440ff",
  });
  const themes = { light: "github-light", dark: "github-dark" };
  const pair = htmlHighlighter(
    '<pre class="shiki shiki-themes github-light github-dark" style="--shiki-light:#1f2328;' +
      '--shiki-dark:#e6edf3;--shiki-light-bg:#ffffff;--shiki-dark-bg:#0d1117" tabindex="0">' +
      '<code><span class="line"><span style="--shiki-light:#CF222E;--shiki-light-font-style:italic;' +
      '--shiki-dark:#FF7B72;--shiki-dark-font-style:inherit">a</span></span></code></pre>',
  );
  assert.deepEqual(createLineHighlighter(pair, { themes })("a", "ts"), {
    lines: [
      '<span style="color:#CF222E;--shiki-light:#CF222E;--shiki-dark:#FF7B72;' +
        'font-style:italic;--shiki-light-font-style:italic;--shiki-dark-font-style:normal">a</span>',
    ],
    foreground: "#1f2328",
    background: "#ffffff",
    darkForeground: "#e6edf3",
    darkBackground: "#0d1117",
  });
  // Ferriki skips its token objects only if there is no transformer at all.
  assert.deepEqual([...single.calls, ...pair.calls], [0, 0]);
});

/** One line of highlighter output in Ferriki's frame. */
function page(line) {
  return `<pre class="x"><code><span class="line">${line}</span></code></pre>`;
}

test("line highlighters read tokens when the HTML has another form", () => {
  const lines = (html, code = "a", options = { theme: "x" }) =>
    createLineHighlighter(htmlHighlighter(html), options)(code, "ts").lines;
  const themes = { light: "a", dark: "b" };
  const pair = (style) => lines(page(`<span style="${style}">a</span>`), "a", { themes });
  assert.deepEqual(lines(page("<span>a</span>")), ["a"]);
  assert.deepEqual(pair("--shiki-dark:blue"), ['<span style="--shiki-dark:blue">a</span>']);
  const declined = [
    lines(undefined),
    lines("a"),
    lines(`${page("<span>a</span>")}\n`),
    lines(page("a")),
    lines(page("<b>a</b>")),
    lines(page("<span><b>a</b></span>")),
    lines(page("<span>&quot;</span>")),
    lines(page('<span class="k">a</span>')),
    lines(page('<span style="color:&#x22;">a</span>')),
    lines(page('<span>a</span></span><span class="line">')),
    pair("color:red"),
    pair("--shiki-light:inherit;--shiki-dark:red"),
    // Rust and JavaScript disagree on whether these are whitespace.
    lines(page("<span>a</span>"), "a\u0085"),
    lines(page("<span>a</span>"), "\uFEFFa"),
  ];
  for (const [index, result] of declined.entries()) {
    assert.deepEqual(result, ["from tokens"], `case ${index}`);
  }
});
