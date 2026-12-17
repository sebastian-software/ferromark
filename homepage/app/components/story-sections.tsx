import {
  MonoAside,
  MonoAsides,
  MonoChapter,
  MonoFigures,
  MonoInterlude,
  MonoPhotograph,
  MonoSpread,
} from "ferramenta-family/monografie";
import { indent, motion } from "ferramenta-family/photography/ferromark";

import { EngineDrawing } from "./engine-drawing";
import { libraryCount, measured, ownAgreement, samples, suiteLabels } from "./homepage-data";
import { AgreementTable, SpeedChart } from "./homepage-evidence";
import { RenderedSheets } from "./rendered-sheets";

/* The homepage's first chapters: what a renderer is, speed, the engine and correctness. */

/* From the correctness guide's own runs: every example again with CR and CRLF
   line endings, and the original cmark / cmark-gfm comparison corpus. */
const lineEndingVariants = ownAgreement.commonmark.total * 2;
const cmarkCorpus = 106;
const count = (value: number) => value.toLocaleString("en-US");

const figures = [
  {
    value: count(ownAgreement.commonmark.passed),
    label: `${suiteLabels.commonmark} examples`,
    description: `Out of ${count(ownAgreement.commonmark.total)} in the specification.`,
  },
  {
    value: count(ownAgreement.gfm.passed),
    label: "GFM extension examples",
    description: `Out of ${count(ownAgreement.gfm.total)} tested in the GFM specification.`,
  },
  {
    value: count(lineEndingVariants),
    label: "Line-ending variants",
    description: "Every CommonMark example again, once with CR and once with CRLF.",
  },
  {
    value: count(cmarkCorpus),
    label: "Reference corpus documents",
    description: "The original cmark and cmark-gfm comparison set.",
  },
];

export function Explainer() {
  return (
    <MonoChapter
      id="examples"
      label="Markdown to HTML"
      title="One source, two views."
      lead={
        <>
          <p>
            Markdown looks simple because the hard part is hidden. A pair of asterisks gives a word
            emphasis, but the same marks inside a code span stay literal. A line indented by four
            spaces might be code, or it might continue the list above it.
          </p>
          <p>
            Ferromark makes these decisions the way the CommonMark specification describes them, so
            the page your readers see is the page the author meant. Select a line of Markdown in the
            example to see the block it produced.
          </p>
        </>
      }
    >
      <RenderedSheets
        markdown={samples.basic.markdown}
        html={samples.basic.html}
        file="release-notes.md"
        call="toHtml()"
        caption="Real output of Ferromark’s toHtml()."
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
    <>
      <MonoChapter
        id="speed"
        label="Performance"
        tone="graphite"
        align="end"
        bridge="Every one of those decisions costs time, and a documentation site makes them for every page it builds."
        title="A faster rebuild, page by page."
        lead={
          <>
            <p>
              Every preview refresh and every documentation build waits for the renderer. With a few
              pages nobody notices. With hundreds of pages, or a preview that renders again on every
              keystroke, the renderer’s share of the wait starts to show.
            </p>
            <p>
              We gave each renderer the same {measured.documents} files, one at a time, starting
              fresh for each page. Ferromark finished first against all {libraryCount} libraries, on
              Linux and on macOS. Choose Node.js to include the time JavaScript spends calling Rust.
              The notes beside the chart say exactly what was measured.
            </p>
          </>
        }
      >
        <SpeedChart />
      </MonoChapter>
      <MonoInterlude
        {...motion}
        alt="Printed sheets rush from the rotating type cylinder into the delivery tray."
      />
    </>
  );
}

export function Inside() {
  return (
    <MonoChapter
      id="inside"
      label="Inside the engine"
      bridge="What happens inside one of those calls?"
      title="Give every page its own memory."
      lead={
        <>
          <p>
            A long article produces thousands of small pieces: paragraphs, links, list items, every
            stretch of emphasis. Allocating and releasing each piece on its own adds up, page after
            page.
          </p>
          <p>
            Ferromark allocates the whole document tree in an arena, one region of memory per
            document, and releases it in a single step when the page is done. The drawing follows a
            document through all six stages, from source bytes to HTML.
          </p>
        </>
      }
    >
      <EngineDrawing />
      <MonoAsides>
        <MonoAside label="Skip the ordinary text">
          <p>
            Most prose is ordinary text. Specialized byte scans skip ahead to characters that might
            start Markdown syntax. On supported processors, SIMD instructions let one operation
            inspect several bytes at once.
          </p>
        </MonoAside>
        <MonoAside
          label="Keep the source positions"
          links={<a href="#mdx">See them in document analysis ↓</a>}
        >
          <p>
            The document tree keeps the source position of its nodes. A link checker or an editor
            can point at the exact bytes in the file instead of a guess.
          </p>
        </MonoAside>
        <MonoAside label="Hand off what you own" links={<a href="#code">See the code hooks ↓</a>}>
          <p>
            The renderer writes HTML and calls your hooks along the way. A fenced block can go to a
            syntax highlighter, a diagram renderer or your own code.
          </p>
        </MonoAside>
      </MonoAsides>
    </MonoChapter>
  );
}

export function Correctness() {
  const { commonmark, gfm } = ownAgreement;
  return (
    <MonoChapter
      id="correctness"
      label="Conformance"
      align="end"
      bridge="Speed only counts if the page comes out right."
      title={`${commonmark.passed} out of ${commonmark.total} CommonMark examples.`}
      lead={
        <>
          <p>
            Each example in the CommonMark specification pairs a piece of Markdown with the HTML it
            must produce. Ferromark’s specification profile matches every one, plus all {gfm.total}{" "}
            tested GitHub Flavored Markdown extension examples, and runs them all again with Windows
            and classic Mac line endings.
          </p>
          <p>
            This matters most when you switch. If your current renderer departs from the
            specification, your authors may rely on its quirks without knowing it. The table shows
            how closely each library follows the specification, so you can see where a switch could
            change a page.
          </p>
        </>
      }
    >
      <MonoFigures label="Ferromark’s specification results" items={figures} />
      <AgreementTable />
    </MonoChapter>
  );
}
