import { highlightCode } from "ardo/vite";
import { foundryTheme } from "ferramenta-family/syntax";
import { writeFile } from "node:fs/promises";

import samples from "../app/data/homepage-samples.json" with { type: "json" };

async function highlight(text, language) {
  const rendered = await highlightCode(text, language, { theme: foundryTheme });
  const html = rendered.split("<code>")[1]?.split("</code>")[0];
  if (!html?.includes('style="color:'))
    throw new Error(`Missing Ferriki tokens for ${language}: ${text.slice(0, 40)}`);
  return html;
}

const { hello, trust, basic, ffm, code, mermaid, mdx, analysis } = samples;
const input = JSON.stringify(hello.markdown);
const output = hello.html.trimEnd();
const examples = {};
for (const sample of [basic, ffm, trust, mdx, analysis]) {
  const language = sample === mdx || sample === analysis ? "mdx" : "markdown";
  examples[sample.markdown] = await highlight(sample.markdown.trimEnd(), language);
}
// Markdown tokenizes the fence, but not every embedded language.
for (const { markdown } of [code, mermaid]) {
  const [opening, ...body] = markdown.trimEnd().split("\n");
  const closing = body.pop();
  if (closing !== "```" || !opening.startsWith("```"))
    throw new Error("Expected one fenced example");
  const fence = await highlight(markdown, "markdown");
  const lines = fence.split("\n");
  const inner = await highlight(body.join("\n"), opening.slice(3));
  examples[markdown] = [lines[0], inner, lines.at(-1)].join("\n");
}
for (const html of [trust.trusted, trust.untrusted])
  examples[html] = await highlight(html.trimEnd(), "html");
examples[mdx.jsx] = await highlight(mdx.jsx, "jsx");

// Realistic MDX example using pre-registered components directly inside prose (no imports).
const realMdxSource = `## Upgrading to v4

Run the prebuilt addon directly in **Node.js 22+**.

<Callout type="tip" title="Zero client JS">
  Mermaid diagrams and code fences render at build time.
</Callout>

<BenchmarkBadge speed="1.00×" baseline="20 libraries" />`;

const realMdxJsx = `<>
<h2 id={"upgrading-to-v4"}>{"Upgrading to v4"}</h2>
<p>{"Run the prebuilt addon directly in "}<strong>{"Node.js 22+"}</strong>{"."}</p>
<Callout type="tip" title="Zero client JS">
  <p>{"Mermaid diagrams and code fences render at build time."}</p>
</Callout>
<BenchmarkBadge speed="1.00×" baseline="20 libraries" />
</>`;

examples.mdxSource = await highlight(realMdxSource, "mdx");
examples.mdxJsx = await highlight(realMdxJsx, "jsx");

// The installation command sits above these cards; they show the first call.
examples.rust = await highlight(`let html = ferromark::to_html(${input})?;\n// ${output}`, "rust");
examples.node = await highlight(
  `import { toHtml } from "ferromark";\nconst html = toHtml(${input});\n// ${output}`,
  "javascript",
);

// Even a plain-text fallback can carry a foreground color.
for (const [source, html] of Object.entries(examples)) {
  if (new Set(html.match(/color:#[0-9a-f]{6}/gi)).size < 2)
    throw new Error(`Monochrome example: ${source.slice(0, 40)}`);
}

// eslint-disable-next-line security/detect-non-literal-fs-filename -- Fixed output path relative to this build script.
await writeFile(new URL("../app/data/syntax.json", import.meta.url), JSON.stringify(examples));
