import { highlightCode } from "ardo/vite";
import { paperTheme } from "ferramenta-family/syntax";
import { writeFile } from "node:fs/promises";

import samples from "../app/data/homepage-samples.json" with { type: "json" };

// Paper normally leaves Markdown punctuation in ink. Distinguish the
// quote, table boundaries, emphasis and fence markers in the source column.
const theme = {
  ...paperTheme,
  name: "ferromark-paper",
  tokenColors: [
    ...paperTheme.tokenColors,
    {
      scope: "punctuation.definition, punctuation.separator.table, markup.italic, markup.bold",
      settings: {
        foreground: paperTheme.tokenColors.find((rule) => rule.scope === "keyword.operator.link")
          .settings.foreground,
      },
    },
    {
      scope: "markup.quote, fenced_code.block.language",
      settings: {
        foreground: paperTheme.tokenColors.find((rule) => rule.scope === "keyword.control").settings
          .foreground,
      },
    },
  ],
};
async function highlight(text, language) {
  const rendered = await highlightCode(text, language, { theme });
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

// Keep the shell prompt out of the Rust and JavaScript grammars.
async function runtime(command, source, language) {
  return `$ ${await highlight(command, "shellscript")}\n\n${await highlight(source, language)}`;
}
examples.rust = await runtime(
  "cargo add ferromark",
  `let html = ferromark::to_html(${input})?;\n// ${output}`,
  "rust",
);
examples.node = await runtime(
  "npm install ferromark",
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
