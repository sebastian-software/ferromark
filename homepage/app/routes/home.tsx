import type { ArdoMetaFunction } from "ardo/runtime";

import { MonoActions, MonoProductPage } from "ferramenta-family/monografie";
import { banner, opening } from "ferramenta-family/photography/ferromark";

import {
  AtWork,
  Code,
  Ffm,
  Mdx,
  Questions,
  Trust,
  Typography,
} from "../components/feature-sections";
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

const installation = {
  label: "Installation",
  bridge: "One command gets you from here to a rendered page.",
  title: "Render your first page.",
  lead: (
    <>
      <p>
        In Rust you can walk the document tree and run ordered transforms before rendering. In
        Node.js you get a typed JavaScript API backed by the same native engine.
      </p>
      <p>
        Both start with one call. The guides take it from there: configuration, trust policies,
        highlighting and MDX.
      </p>
    </>
  ),
  after: <RuntimeCards />,
  commands: [
    {
      value: "rust",
      label: "Rust",
      command: "cargo add ferromark",
      note: `Requires Rust ${rustVersion} or newer.`,
    },
    {
      value: "node",
      label: "Node.js",
      command: "npm install ferromark",
      note: `Requires Node.js ${nodeVersion} or newer.`,
    },
  ],
};

export default function HomePage() {
  return (
    <MonoProductPage
      hero={{
        product: "ferromark",
        photo: opening,
        banner,
        instrumentLabel:
          "A typesetting press turns the Markdown line '# Field Notes' into the printed heading 'Field Notes'.",
        kicker: `Markdown · Rust & Node.js · ${releaseLine} · MIT`,
        title: "Ferromark",
        subtitle: "A preview that keeps up with you.",
        pitch: (
          <>
            See your Markdown take shape as you type, right down to the photo captions and curly
            quotes. In our tests, Ferromark turned {measured.documents} Markdown files into HTML
            faster than any of the {libraryCount} other renderers we tried.{" "}
            <a href="#speed">See&nbsp;the&nbsp;benchmark&nbsp;↓</a>
          </>
        ),
        figures: [
          {
            value: measured.documents,
            label: `Markdown files, rendered faster than by any of ${libraryCount} other renderers`,
            href: "#speed",
          },
          {
            value: `${ownAgreement.commonmark.passed} / ${ownAgreement.commonmark.total}`,
            label: `CommonMark examples matched, plus all ${ownAgreement.gfm.total} GFM extension examples`,
            href: "#correctness",
          },
          {
            value: 15,
            label: "languages with their own quotation marks and dashes",
            href: "#typography",
          },
          { value: 2, label: "runtimes, Rust and Node.js, on one native engine", href: "#install" },
        ],
      }}
      close={{
        line: "Write Markdown. Ship the page the author meant.",
        text: "One call in Rust or Node.js renders the page. The guides cover the rest: configuration, trust policies, highlighting and MDX.",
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
    >
      <Explainer />
      <Speed />
      <Inside />
      <Correctness />
      <Ffm />
      <Typography />
      <Trust />
      <Code />
      <Mdx />
      <AtWork />
      <Questions />
    </MonoProductPage>
  );
}
