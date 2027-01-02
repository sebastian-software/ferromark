import assert from "node:assert/strict";
import test from "node:test";

import {
  compileJsx,
  composeCodeHooks,
  createLineHighlighter,
  toHtmlWithCodeRenderer,
} from "../index.mjs";

/** A stand-in for Ferriki that returns `html`, and reports `tokens` to transformers. */
function htmlHighlighter(html, tokens = [[{ content: "from tokens" }]]) {
  const calls = [];
  return {
    calls,
    codeToHtml(_code, { transformers }) {
      calls.push(transformers.length);
      transformers[0]?.tokens(tokens);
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
    // No property is left over, and tokens without a style get no tag.
    pair("--shiki-dark-font-style:inherit"),
    // The addon would replace a lone surrogate.
    lines(page("<span>\uD800</span>")),
    // Rust and JavaScript disagree on whether these are whitespace.
    lines(page("<span>a</span>"), "a\u0085"),
    lines(page("<span>a</span>"), "\uFEFFa"),
  ];
  for (const [index, result] of declined.entries()) {
    assert.deepEqual(result, ["from tokens"], `case ${index}`);
  }
});

test("a theme without block colors still gives every property", () => {
  const html = page("<span>a</span>");
  const colors = { foreground: undefined, background: undefined };
  const lines = ["a"];
  assert.deepEqual(createLineHighlighter(htmlHighlighter(html), { theme: "x" })("a", "ts"), {
    lines,
    ...colors,
  });
  assert.deepEqual(
    createLineHighlighter(htmlHighlighter(html), { themes: { light: "a", dark: "b" } })("a", "ts"),
    { lines, ...colors, darkForeground: undefined, darkBackground: undefined },
  );
});

test("the addon's own renderer writes what JavaScript gets from the hook", () => {
  const themes = { light: "a", dark: "b" };
  const style =
    "--shiki-light:#111;--shiki-light-font-weight:bold;--shiki-dark:#eee;--shiki-dark-font-weight:inherit";
  // The last line of a fence ends in a line break, so the code has one more.
  const end = '</span>\n<span class="line">';
  const tokens = [[{ content: "from tokens" }], []];
  const pages = [
    [page(`<span style="color:red">a &#x3C; "ü"</span><span> > b</span>${end}`), { theme: "x" }],
    [page(`<span style="${style}">a</span><span></span>${end}`), { themes }],
    // The addon leaves these to the tokens.
    [page(`<b>a</b>${end}`), { theme: "x" }],
    [page(`<span class="k">a</span>${end}`), { themes }],
  ];
  for (const [html, options] of pages) {
    const colored = html.replace('class="x"', 'class="x" style="color:#111;--shiki-light:#111"');
    const hook = createLineHighlighter(htmlHighlighter(colored, tokens), options);
    const wrapped = (...block) => hook(...block);
    assert.ok(hook("a", "ts").lines.length > 0);
    for (const render of [
      (highlightCodeBlock) => toHtmlWithCodeRenderer("```ts\na\n```\n", { highlightCodeBlock }),
      (highlightCodeBlock) => compileJsx("```ts\na\n```\n", {}, { highlightCodeBlock }).body,
      (highlightCodeBlock) =>
        toHtmlWithCodeRenderer(
          "```ts\na\n```\n",
          composeCodeHooks({ highlightCodeBlock: () => null }, { highlightCodeBlock }),
        ),
    ]) {
      assert.notEqual(
        render(hook),
        render(() => null),
      );
      assert.equal(render(hook), render(wrapped));
    }
  }
});

test("lines from tokens are checked like those of any other hook", () => {
  const tokens = Object.assign([[{ content: "a" }], []], { map: () => [42, ""] });
  const highlightCodeBlock = createLineHighlighter(htmlHighlighter("", tokens), { theme: "x" });
  for (const hooks of [{ highlightCodeBlock }, composeCodeHooks({ highlightCodeBlock })]) {
    for (const render of [toHtmlWithCodeRenderer, (source, hook) => compileJsx(source, {}, hook)]) {
      assert.throws(() => render("```ts\na\n```\n", hooks), TypeError);
    }
  }
});

test("line highlighters report errors and keep the plain block", () => {
  const errors = [];
  const highlightCodeBlock = createLineHighlighter(
    {
      codeToHtml() {
        throw new Error("no grammar");
      },
    },
    { theme: "x", onHighlightError: (error, context) => errors.push([error.message, context]) },
  );
  const html = toHtmlWithCodeRenderer("```ts\na\n```\n", { highlightCodeBlock });
  assert.equal(
    html,
    toHtmlWithCodeRenderer("```ts\na\n```\n", () => null),
  );
  assert.deepEqual(errors, [["no grammar", { lang: "ts", start: 0, end: 12 }]]);
});
