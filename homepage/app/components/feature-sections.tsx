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
      lead="A quotation needs a source. A price table needs a caption and sometimes a cell that spans two columns. Ferromark Flavored Markdown keeps those details beside the words they describe."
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
      lead="The author types the same straight quotes. A German edition opens low, an English one opens high, and French adds narrow spaces inside the guillemets. Choose a language to see the actual output."
    >
      <TypographyLoupe />
      <MonoDisclosure summary="When does the text change?">
        <p>
          In Rust, add the optional typography pass after parsing. In Node.js, set the typography
          option. You choose one language for the document. Ferromark can refine apostrophes,
          ellipses and quotation marks while leaving code and link destinations intact.
        </p>
        <p>
          Without the pass, the original punctuation stays in place. The source file stays untouched
          either way.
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
      lead="A documentation author might need an HTML tag. A public comment field needs a different policy. Compare what happens to the same tag and link under each setting."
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
      lead="A fenced block tells the renderer what it contains. Send Rust to Ferriki for syntax highlighting and Mermaid to Ferrigura for a static SVG. Both integrations are optional, and the same hooks accept your own renderer."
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
      lead="A documentation build needs more than a page. It needs links to check, sections to index and components to render. Those views can share one parsed document."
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
            For a search index, extract headings with their final IDs. For a link checker, collect
            URLs and their source positions. A Markdown export can report the material it left out.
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
      lead="Open any guide on this site and you’ll see a page that Ardo rendered with Ferromark. Palamedes uses the engine in its translation tooling."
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
      lead="Three questions that come up when a team weighs a new Markdown engine against the one it already runs."
    >
      <MonoQuestions
        items={[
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
