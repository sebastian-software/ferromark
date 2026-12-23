import type { ArdoMetaFunction } from "ardo/runtime";

import { MonoActions, MonoHeroInstall, MonoProductPage } from "ferramenta-family/monografie";
import { banner, opening } from "ferramenta-family/photography/ferromark";

import { AtWork, Capabilities, PipelineAndSafety, Questions } from "../components/feature-sections";
import { RuntimeCards } from "../components/homepage-cards";
import { libraryCount, measured, ownAgreement } from "../components/homepage-data";
import { Correctness, Explainer, Inside, Speed } from "../components/story-sections";
import { nodeVersion, releaseLine, rustVersion } from "../version";

export const handle = { layout: "bare" };
const title = "Ferromark — Markdown for Rust and Node.js";
const description =
  "Render Markdown to HTML in Rust or Node.js. Compare measured performance, explore CommonMark and GFM support, and try optional typography and publishing extensions.";
export const meta: ArdoMetaFunction = () => [
  { title },
  { name: "description", content: description },
  { property: "og:title", content: title },
  { property: "og:description", content: description },
  { property: "og:url", content: "https://ferromark.dev/" },
  { property: "og:type", content: "website" },
];

const heroCommands = [
  { id: "node", label: "Node.js", command: "npm install ferromark" },
  { id: "rust", label: "Rust", command: "cargo add ferromark" },
] as const;

const installation = {
  label: "Installation",
  title: "Render your first page.",
  lead: (
    <p>
      Start with one function call in Node.js or Rust. Turn on Ferromark Flavored Markdown, compiled
      transforms, Ferriki highlighting, Ferrigura Mermaid SVGs, or single-parse MDX whenever your
      site needs them.
    </p>
  ),
  after: <RuntimeCards />,
  commands: [
    {
      value: "node",
      label: "Node.js",
      command: "npm install ferromark",
      note: `Requires Node.js ${nodeVersion} or newer.`,
    },
    {
      value: "rust",
      label: "Rust",
      command: "cargo add ferromark",
      note: `Requires Rust ${rustVersion} or newer.`,
    },
  ],
};

const heroFigures = [
  {
    value: `#1 of ${libraryCount}`,
    label: `fastest measured renderer across ${measured.documents} files on macOS and Linux`,
    href: "#speed",
  },
  {
    value: `${ownAgreement.commonmark.passed} / ${ownAgreement.commonmark.total}`,
    label: `CommonMark examples matched, plus all ${ownAgreement.gfm.total} / ${ownAgreement.gfm.total} GFM extensions`,
    href: "#correctness",
  },
  {
    value: "16 + 4",
    label: "opt-in FFM constructs plus compiled Rust transforms, highlighting & SVGs",
    href: "#ffm",
  },
  {
    value: "1 parse",
    label: "HTML, JSX/MDX, link inventory, search sections & static Markdown",
    href: "#trust",
  },
];

export default function HomePage() {
  return (
    <MonoProductPage
      hero={{
        product: "ferromark",
        photo: opening,
        banner,
        instrumentLabel:
          "A typesetting press turns the Markdown line '# Field Notes' into the printed heading 'Field Notes'.",
        kicker: `Markdown · Rust & Node.js · ${releaseLine}\u00a0·\u00a0MIT`,
        title: "Ferromark",
        subtitle: "The fastest, most feature-rich Markdown engine.",
        pitch: (
          <>
            <p>
              Built in Rust for Rust and Node.js—fastest of all {libraryCount} compared libraries,
              with 100% CommonMark &amp; GFM, opt-in publishing syntax, compiled transforms, Ferriki
              highlighting, static Mermaid SVGs, and MDX. <a href="#speed">Benchmarks&nbsp;↓</a>
            </p>
            <MonoHeroInstall commands={heroCommands} />
          </>
        ),
        figures: heroFigures,
      }}
      guide="/guide/getting-started"
      install={installation}
      links={
        <MonoActions>
          <a href="/rust/getting-started">Start with Rust</a>
          <a href="/node/getting-started">Start with Node.js</a>
          <a href="/guide/getting-started">Documentation</a>
        </MonoActions>
      }
      finale={<AtWork />}
    >
      <Explainer />
      <Speed />
      <Inside />
      <Correctness />
      <Capabilities />
      <PipelineAndSafety />
      <Questions />
    </MonoProductPage>
  );
}
