import {
  MonoChapter,
  MonoDisclosure,
  MonoPhotograph,
  MonoProofs,
  MonoSpread,
  MonoTerms,
} from "ferramenta-family/monografie";
import { indent, motion } from "ferramenta-family/photography/ferromark";

import { EngineDrawing } from "./engine-drawing";
import { measured, ownAgreement, samples, suiteLabels } from "./homepage-data";
import { AgreementTable, SpeedChart } from "./homepage-evidence";
import { RenderedSheets } from "./rendered-sheets";

/* The homepage's first chapters: what a renderer is, speed, the engine and correctness. */

/* From the correctness guide's own runs: every example again with CR and CRLF
   line endings, and the original cmark / cmark-gfm comparison corpus. */
const lineEndingVariants = (ownAgreement.commonmark.total * 2).toLocaleString("en-US");
const cmarkCorpus = 106;

const proofs = [
  {
    label: `${suiteLabels.commonmark} examples`,
    value: `${ownAgreement.commonmark.passed} / ${ownAgreement.commonmark.total}`,
  },
  {
    label: "GFM extension examples",
    value: `${ownAgreement.gfm.passed} / ${ownAgreement.gfm.total}`,
  },
  {
    label: "Every example again with CR and CRLF line endings",
    value: `${lineEndingVariants} / ${lineEndingVariants}`,
  },
  { label: "Original cmark and cmark-gfm corpus", value: `${cmarkCorpus} / ${cmarkCorpus}` },
];

export function Explainer() {
  return (
    <MonoChapter
      id="examples"
      label="01 / Markdown to HTML"
      title="One source, two views."
      tone="sheet"
      lead="A pair of asterisks gives a word emphasis. The same marks inside a code span stay literal. Ferromark reads the surrounding text to decide which HTML belongs on the page."
    >
      <RenderedSheets
        markdown={samples.basic.markdown}
        html={samples.basic.html}
        file="release-notes.md"
        call="toHtml()"
        caption="Select a line of Markdown to see the block it produced."
      />
      <MonoSpread layout="trailing">
        <MonoPhotograph
          {...indent}
          placement="side"
          alt="Moss and Ferns sit one indent under Plants. Birds returns to the outer margin."
        />
        <div>
          <h3>Where does a list end?</h3>
          <p>
            Moss and Ferns belong to Plants. Move Birds back to the left margin and it starts a new
            top-level item.
          </p>
          <p>
            Indent a paragraph and it might belong to the last list item. Indent it further and it
            might be code. A renderer has to remember the blocks it has already opened before it can
            interpret the next line.
          </p>
          <a href="#correctness">Explore the specification tests ↓</a>
        </div>
      </MonoSpread>
    </MonoChapter>
  );
}

export function Speed() {
  return (
    <MonoChapter
      id="speed"
      label="02 / Performance"
      tone="graphite"
      title="A faster rebuild, page by page."
      lead={
        <>
          Each page in a documentation build pays the cost of parsing and rendering. Across{" "}
          {measured.documents} documents, Ferromark took less time than all twenty alternatives in
          our fresh-call measurements on both machines. Switch runtimes to include the cost of
          calling Rust from Node.js.
        </>
      }
    >
      <MonoPhotograph
        {...motion}
        alt="Printed sheets rush from the rotating type cylinder into the delivery tray."
      />
      <SpeedChart />
    </MonoChapter>
  );
}

export function Inside() {
  return (
    <MonoChapter
      id="inside"
      label="03 / Inside the engine"
      title="Give every page its own memory."
      lead="A long article produces thousands of small pieces. Ferromark allocates the document tree in an arena, so it can release those pieces together when the page is done."
    >
      <EngineDrawing />
      <MonoTerms
        items={[
          { term: "allocator", description: "Allocates nodes and manages buffers." },
          { term: "ast", description: "Keeps the document tree and source positions." },
          { term: "parser", description: "Finds blocks and inline structure." },
          { term: "renderer", description: "Writes HTML and calls your hooks." },
        ]}
      />
      <MonoSpread layout="balanced">
        <MonoDisclosure summary="How does the parser find the next marker?">
          <p>
            Most prose is ordinary text. Specialized byte scans skip ahead to characters that might
            start Markdown syntax. On supported processors, SIMD instructions let one operation
            inspect several bytes at once.
          </p>
        </MonoDisclosure>
        <MonoDisclosure summary="What can a build reuse?">
          <p>
            Reuse buffers between documents to reduce allocation work. The benchmark table separates
            fresh calls from reuse so you can compare the path that fits your application.
          </p>
        </MonoDisclosure>
      </MonoSpread>
    </MonoChapter>
  );
}

export function Correctness() {
  const { commonmark, gfm } = ownAgreement;
  return (
    <MonoChapter
      id="correctness"
      label="04 / Conformance"
      tone="sheet"
      title={`${commonmark.passed} out of ${commonmark.total} CommonMark examples.`}
      lead={
        <>
          Each example pairs Markdown with its expected HTML. Ferromark’s specification profile
          matches every one, plus all {gfm.total} tested GitHub Flavored Markdown extension
          examples. The suite also checks how line endings affect the result.
        </>
      }
    >
      <MonoProofs items={proofs} />
      <AgreementTable />
      <MonoDisclosure summary="What has to stay the same when the engine gets faster?">
        <p>
          We compare document structure, source positions and HTML before timing a change. A
          different result needs a separate explanation and tests. The reference corpus also checks
          behavior against cmark and cmark-gfm.
        </p>
      </MonoDisclosure>
    </MonoChapter>
  );
}
