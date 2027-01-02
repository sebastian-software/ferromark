import assert from "node:assert/strict";
import { cp, readFile, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const [casesPath, facadePath, output, assetRoot, peerRoot] = process.argv.slice(2);
const require = createRequire(
  peerRoot ? pathToFileURL(join(peerRoot, "package.json")) : import.meta.url,
);
const peerUrl = pathToFileURL(require.resolve("@ferriki/core")).href;
const { createHighlighterCoreSync, ferrikiVersion } = await import(peerUrl);
const cases = JSON.parse(await readFile(casesPath, "utf8"));
assert.equal(ferrikiVersion(), cases.ferrikiVersion, "published native version");
const { createLineHighlighter, toHtmlWithHighlighter } = await import(
  pathToFileURL(facadePath).href
);
const cacheDir = join(assetRoot, "by-digest");
const highlighter = createHighlighterCoreSync({
  assets: { remote: false, cacheDir },
});
highlighter.loadLanguageSync(cases.customLanguage);
highlighter.loadThemeSync(cases.customTheme);

function highlightingCase(case_) {
  const { id, code, lang, theme } = case_;
  try {
    return { id, html: highlighter.codeToHtml(code, { lang, theme }) };
  } catch (error) {
    if (error.code !== "ERR_UNSUPPORTED") throw error;
    return { id, error: error.code };
  }
}

function markdownCase(case_) {
  const errors = [];
  const html = toHtmlWithHighlighter(case_.source, highlighter, {
    theme: case_.theme,
    onHighlightError: (error) => errors.push(error.code),
  });
  return { id: case_.id, html, errors };
}

function pass() {
  return {
    highlighting: cases.tokens.map(highlightingCase),
    markdown: cases.markdown.map(markdownCase),
  };
}

const result = pass();
const languages = highlighter.getLoadedLanguages().sort();
const themes = highlighter.getLoadedThemes().sort();
assert.deepEqual(pass(), result, "reuse must preserve HTML and Markdown output");
assert.deepEqual(highlighter.getLoadedLanguages().sort(), languages);
assert.deepEqual(highlighter.getLoadedThemes().sort(), themes);
result.reuse = { equal: true };

// Dual-theme HTML remains part of the public Node contract. This is not a
// Rust parity claim because the Rust API accepts one theme at a time.
const dual = cases.nodeDualTheme;
result.dualThemeHtml = highlighter.codeToHtml(dual.code, {
  lang: dual.lang,
  themes: dual.themes,
});
assert.match(result.dualThemeHtml, /--shiki-dark/);

// A theme pair carries font styles differently from a single theme.
const { lines: pairLines } = createLineHighlighter(highlighter, { themes: dual.themes })(
  "**b**",
  "markdown",
);
assert.match(pairLines[0], /font-weight:bold;--shiki-light-font-weight:bold/);

// The line highlighter takes Ferriki's HTML apart and only reads tokens when
// that fails. Hiding the HTML forces the tokens; both must agree.
const tokensOnly = {
  codeToHtml(code, options) {
    const html = highlighter.codeToHtml(code, options);
    return options.transformers.length > 0 ? html : "";
  },
};
const htmlOnly = {
  codeToHtml(code, options) {
    assert.equal(options.transformers.length, 0, "Ferriki's HTML must be readable");
    return highlighter.codeToHtml(code, options);
  },
};
function lineFragments(peer, options) {
  const onHighlightError = (error) => {
    if (error.code !== "ERR_UNSUPPORTED") throw error;
  };
  const highlight = createLineHighlighter(peer, { ...options, onHighlightError });
  return cases.tokens.map(({ code, lang }) => highlight(code, lang));
}
for (const options of [{ theme: "nord" }, { theme: cases.customTheme.name }, dual]) {
  const { theme, themes } = options;
  const fragments = lineFragments(htmlOnly, { theme, themes });
  assert.ok(fragments.some((fragment) => fragment?.lines[0]?.startsWith("<span style=")));
  assert.deepEqual(fragments, lineFragments(tokensOnly, { theme, themes }));
}

// Exercise the public offline cache contract. The main peer run uses a fresh
// cache populated only after each CDN payload matches the release manifest.
const release = JSON.parse(await readFile(join(assetRoot, "release-manifest.json"), "utf8"));
const nord = release.assets["themes/nord.fktheme"];

async function assetError(name, corrupt) {
  const isolatedCache = join(output, "node-cache", name);
  await cp(cacheDir, isolatedCache, { recursive: true });
  const nordPath = join(isolatedCache, nord.sha256);
  if (corrupt) {
    const payload = await readFile(join(assetRoot, "themes/nord.fktheme"));
    payload[0] ^= 0xff;
    await writeFile(nordPath, payload);
  } else {
    await rm(nordPath);
  }
  const api = await import(peerUrl);
  const failing = api.createHighlighterCoreSync({
    assets: { remote: false, cacheDir: isolatedCache },
  });
  let observed;
  const html = toHtmlWithHighlighter("```rust\n<code> & text\n```", failing, {
    theme: "nord",
    onHighlightError: (error) => {
      observed = error;
    },
  });
  assert.ok(observed, `${name} must fail rather than highlight`);
  assert.equal(observed.code, "ERR_ASSET");
  assert.match(html, /&lt;code&gt; &amp; text/);
  failing.dispose();
  return { html, code: observed.code };
}

result.assetErrors = {
  missingCache: await assetError("missing", false),
  corruptCache: await assetError("corrupt", true),
};
assert.match(highlighter.codeToHtml("fn main() {}", { lang: "rust", theme: "nord" }), /<span/);
highlighter.dispose();
console.log(JSON.stringify(result, null, 2));
