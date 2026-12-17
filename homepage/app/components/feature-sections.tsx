import {
  MonoActions,
  MonoApplications,
  MonoChapter,
  MonoCredit,
  MonoDisclosure,
  MonoPhotograph,
  MonoQuestions,
  MonoSpread,
  MonoTable,
} from "ferramenta-family/monografie";
import { index, revision, workshop } from "ferramenta-family/photography/ferromark";
import { WORKSHOP } from "ferramenta-family/registry";

import { nodeVersion, rustVersion } from "../version";
import { AnalysisCards, CodeCards, FfmFeatures, TrustCards } from "./homepage-cards";
import { samples } from "./homepage-data";
import { RenderedSheets } from "./rendered-sheets";
import { TypographyLoupe } from "./typography-loupe";

/* The homepage's later chapters: richer documents, typography, trust, code, MDX,
   the applications that run on Ferromark and the questions before installing. */

/** Where each API starts, and what keeps untrusted Markdown safe. */
function DefaultsTable() {
  return (
    <MonoTable caption="Rendering defaults by runtime">
      <thead>
        <tr>
          <th scope="col">API</th>
          <th scope="col">Default</th>
          <th scope="col">For untrusted Markdown</th>
        </tr>
      </thead>
      <tbody>
        <tr>
          <td>Rust</td>
          <td>Raw HTML passthrough</td>
          <td>
            <code>HtmlRendererOptions::sanitize</code>
          </td>
        </tr>
        <tr>
          <td>Node.js</td>
          <td>Escaped raw HTML, filtered URL schemes</td>
          <td>
            Keep <code>renderPolicy: &apos;untrusted&apos;</code>
          </td>
        </tr>
      </tbody>
    </MonoTable>
  );
}

export function Ffm() {
  return (
    <MonoChapter
      id="ffm"
      label="Ferromark Flavored Markdown"
      bridge="The specification covers the common page. Some pages need more than CommonMark describes."
      title="Put the credit where it belongs."
      lead={
        <>
          <p>
            A quotation needs a source. A price table needs a caption and sometimes a cell that
            spans two columns. Plain Markdown has no syntax for either, so authors fall back to raw
            HTML, and the source file stops being pleasant to read.
          </p>
          <p>
            Ferromark Flavored Markdown keeps those details beside the words they describe, in
            syntax an author can still read. Every extension is opt-in, so a file that doesn’t use
            them renders as plain CommonMark.
          </p>
        </>
      }
    >
      <RenderedSheets
        markdown={samples.ffm.markdown}
        html={samples.ffm.html}
        file="pricing.md"
        call={`toHtml(source, ${samples.ffm.options})`}
        captions
        caption={`Real output of ferromark ${samples.renderedWith.ferromark}. Compare the final price row, the caption below it and the inline note.`}
      />
      <MonoSpread>
        <div>
          <h3>Make an edit visible.</h3>
          <p>
            Write <code>First ++revised++ draft</code> and Ferromark wraps <em>revised</em> in an{" "}
            <code>&lt;ins&gt;</code> element. A pair of double equals signs marks a highlight. Your
            stylesheet can distinguish the revision from the words you want a reader to remember.
          </p>
          <p>
            Enable individual extensions or use the <code>ffm</code> preset. The extensions stay off
            by default.
          </p>
        </div>
        <MonoPhotograph
          {...revision}
          placement="side"
          alt="An editor inserts “revised” between “First” and “draft” on a printed proof."
        />
      </MonoSpread>
      <MonoDisclosure summary="Explore the extension syntax">
        <FfmFeatures />
      </MonoDisclosure>
    </MonoChapter>
  );
}

export function Typography() {
  return (
    <MonoChapter
      id="typography"
      label="Text processing"
      tone="graphite"
      align="end"
      bridge="After the structure comes the punctuation."
      title="Quotation marks travel."
      lead={
        <>
          <p>
            Authors type straight quotes, three dots and double hyphens, because that’s what the
            keyboard offers. A printed page uses curly quotes, an ellipsis and a dash, and the right
            quotes depend on the language. A German edition opens low, an English one opens high,
            and French adds narrow spaces inside the guillemets.
          </p>
          <p>
            Ferromark’s optional typography pass sets punctuation for 15 languages. You choose the
            language; Ferromark never guesses it. Code and link destinations stay untouched, and so
            does the source file. Choose a language to see the actual output.
          </p>
        </>
      }
    >
      <TypographyLoupe />
      <MonoDisclosure summary="When does the text change?">
        <p>
          In Rust, add the typography pass after parsing. In Node.js, set the typography option to
          one language. Dashes and ellipses can be switched off separately. Without the pass, the
          punctuation stays exactly as the author typed it.
        </p>
      </MonoDisclosure>
    </MonoChapter>
  );
}

export function Trust() {
  return (
    <MonoChapter
      id="trust"
      label="Rendering policy"
      bridge="So far the author has been you. Sometimes it is a stranger."
      title="Who wrote the comment?"
      lead={
        <>
          <p>
            A documentation author might need an HTML tag in the middle of a page. A public comment
            field must never pass one through: a single script link there would run in every
            visitor’s browser.
          </p>
          <p>
            Ferromark lets you choose the policy for each call. The Node.js package starts safe. It
            escapes raw HTML and filters unsafe link schemes until you mark content as trusted. The
            Rust crate starts from the specification, which passes HTML through, so turn on
            sanitizing for input you didn’t write. Compare the same comment under both settings.
          </p>
        </>
      }
    >
      <TrustCards />
      <DefaultsTable />
    </MonoChapter>
  );
}

export function Code() {
  return (
    <MonoChapter
      id="code"
      label="Code block hooks"
      align="end"
      bridge="Some blocks are not prose at all."
      title="One fence holds code. Another draws a diagram."
      lead={
        <>
          <p>
            A fenced block tells the renderer what it contains. Ferromark hands each fence to a
            hook, and the hook decides what the reader sees: highlighted Rust, a flow diagram, or
            HTML from your own code.
          </p>
          <p>
            Ferriki highlights code and Ferrigura draws Mermaid diagrams as static SVG, both while
            the page renders, so the reader’s browser receives finished markup. Both are optional.
            Without them, Ferromark contains no highlighting engine at all.
          </p>
        </>
      }
    >
      <CodeCards />
    </MonoChapter>
  );
}

export function Mdx() {
  return (
    <MonoChapter
      id="mdx"
      label="MDX and document analysis"
      bridge="Rendering is one job. A documentation build has several more."
      title="Read the document once."
      lead={
        <>
          <p>
            A documentation build needs more than a page. It needs links to check, sections to index
            and components to render. Run three tools and the same file gets parsed three times,
            possibly three different ways.
          </p>
          <p>
            Ferromark prepares a document once and answers all of these from the same tree. It
            compiles MDX to JSX, collects every link with its position in the source, and extracts
            headings with the IDs the page will actually use.
          </p>
        </>
      }
    >
      <MonoSpread layout="trailing">
        <MonoPhotograph
          {...index}
          placement="side"
          alt="A fern illustration appears in a tabbed field guide and on its matching index card."
        />
        <div>
          <h3>Keep the component in the article.</h3>
          <p>
            MDX lets a writer put an interactive chart between two paragraphs. Ferromark compiles
            the document to JSX. Your build supplies the components. The compiler adds no framework
            imports and leaves authored JavaScript unevaluated.
          </p>
          <p>
            Need plain Markdown again, for a feed or a language model? Project the document back to
            Markdown. The projection reports every element it had to leave out, so nothing
            disappears silently.
          </p>
        </div>
      </MonoSpread>
      <AnalysisCards />
      <MonoCredit>
        Both cards show real output of ferromark {samples.renderedWith.ferromark}.
      </MonoCredit>
    </MonoChapter>
  );
}

export function AtWork() {
  return (
    <MonoChapter
      id="work"
      label="In production"
      align="end"
      bridge="Ferromark already renders real documentation."
      title="You’re reading an example."
      lead={
        <>
          <p>
            Open any guide on this site and you’re reading a page that Ardo rendered with Ferromark.
            Ardo builds static documentation sites from Markdown and MDX, so every heading, table
            and code block here went through the engine you would install.
          </p>
          <p>
            Palamedes, an i18n toolchain for TypeScript apps, uses the same engine in its tooling.
          </p>
        </>
      }
    >
      <MonoSpread layout="balanced">
        <div>
          <h3>From the Ferramenta workshop</h3>
          <p>
            Ferromark builds on the MIT-licensed OX-Content core and carries forward work from
            Ferromark v1. We maintain it at {WORKSHOP.name} in {WORKSHOP.place}.
          </p>
          <MonoActions>
            <a href="https://github.com/sebastian-software/ferromark/blob/main/UPSTREAM.md">
              Source history ↗
            </a>
            <a href={WORKSHOP.consulting}>Integration and support ↗</a>
          </MonoActions>
        </div>
        <MonoPhotograph
          {...workshop}
          placement="side"
          alt="A printer inspects a Field Notes proof with a fern printed below the title."
        />
      </MonoSpread>
      <MonoApplications engine="ferromark" />
    </MonoChapter>
  );
}

export function Questions() {
  return (
    <MonoChapter
      id="questions"
      label="Questions"
      title="Before you switch renderers."
      lead="The questions a team asks before it replaces the Markdown engine it already runs."
    >
      <MonoQuestions
        items={[
          {
            question: "Will our existing Markdown files still render the same?",
            answer: (
              <p>
                If they follow CommonMark or GitHub Flavored Markdown, yes. Ferromark’s own
                extensions stay off until you enable them. A renderer that departs from the
                specification may have taught your authors habits that render differently here. The
                conformance table above shows how far each library departs.
              </p>
            ),
          },
          {
            question: "Where does it run?",
            answer: (
              <p>
                The Rust crate needs Rust {rustVersion} or newer. The npm package is a native addon
                for Node.js {nodeVersion} or newer on macOS, Windows and Linux, on x64 or arm64,
                with glibc or musl. There is no browser or WebAssembly build, and edge runtimes that
                cannot load native addons are not supported.
              </p>
            ),
          },
          {
            question: "What has to stay the same when the engine gets faster?",
            answer: (
              <p>
                We compare document structure, source positions and HTML before timing a change. A
                different result needs a separate explanation and tests. The reference corpus also
                checks behavior against cmark and cmark-gfm.
              </p>
            ),
          },
          {
            question: "What can a build reuse between documents?",
            answer: (
              <p>
                Reuse buffers between documents to reduce allocation work. The benchmark table
                separates fresh calls from reuse so you can compare the path that fits your
                application.
              </p>
            ),
          },
          {
            question: "How does the engine handle deeply nested input?",
            answer: (
              <p>
                By default the parser stops at 100 levels of block nesting and returns an error.
                Choose a limit that fits the documents your application accepts.
              </p>
            ),
          },
        ]}
      />
    </MonoChapter>
  );
}
