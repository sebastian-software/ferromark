import {
  MonoAside,
  MonoAsides,
  MonoChapter,
  MonoInterlude,
  MonoPhotograph,
  MonoSpread,
} from "ferramenta-family/monografie";
import { indent, motion } from "ferramenta-family/photography/ferromark";

import { FeatureOverviewGrid, SpecModules } from "./ecosystem-sections";
import { EngineDrawing } from "./engine-drawing";
import { libraryCount, measured, samples } from "./homepage-data";
import { SpeedChart } from "./homepage-evidence";
import { RenderedSheets } from "./rendered-sheets";

/* The homepage's opening chapters: complete capability overview at a glance,
   measured performance race, inside the engine, and modular spec foundation. */

export function Explainer() {
  return (
    <MonoChapter
      id="examples"
      label="Overview"
      title="Everything a Markdown pipeline needs, in one engine."
      lead={
        <p>
          Start with one call in Rust or Node.js. CommonMark and GFM work out of the box; richer
          publishing syntax, compiled transforms, syntax highlighting, Mermaid SVGs, and MDX snap in
          only when you turn them on.
        </p>
      }
    >
      <RenderedSheets
        markdown={samples.basic.markdown}
        html={samples.basic.html}
        file="release-notes.md"
        call="toHtml()"
        caption="Hover or click any source line to trace it straight to its rendered output."
      />
      <MonoSpread layout="trailing">
        <MonoPhotograph
          {...indent}
          placement="side"
          alt="Moss and Ferns sit one indent under Plants. Birds returns to the outer margin."
        />
        <div>
          <h3>Predictable structure on real documents.</h3>
          <p>
            Lists inside block quotes, indented code blocks, reference links, and tables with inline
            code resolve strictly by the CommonMark specification—so your team never fights parser
            quirks as documentation grows.
          </p>
          <a href="#correctness">Inspect the specification layers ↓</a>
        </div>
      </MonoSpread>
      <FeatureOverviewGrid />
    </MonoChapter>
  );
}

export function Speed() {
  return (
    <>
      <MonoChapter
        id="speed"
        label="Measured performance"
        tone="steel"
        title="Faster than every library we tested."
        lead={
          <p>
            Timed across {measured.documents} frozen documents against {libraryCount} Rust, C, Go,
            and JavaScript parsers on Apple Silicon and Linux x86-64. Switch between Native and
            Node.js below—the scale adjusts automatically with no truncated bars.
          </p>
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
      label="Under the hood"
      title="Why it is this fast—and why it stays fast."
      lead={
        <p>
          Contiguous arena memory, hardware SIMD byte scanning, linear-time guards, and seven
          measured optimization rounds where bit-identical output was verified before timing. Select
          any stage below to trace a document through the engine.
        </p>
      }
    >
      <EngineDrawing />
      <MonoAsides>
        <MonoAside label="Arena memory & SIMD scans">
          <p>
            One contiguous arena holds every AST node for a page and frees in a single step. AArch64
            NEON and x86-64 SSE2/SSSE3/AVX2 byte scans skip ordinary prose—with exact portable
            scalar fallbacks everywhere else.
          </p>
        </MonoAside>
        <MonoAside label="Seven measured rounds, zero guessing">
          <p>
            Every optimization had to prove bit-identical AST structure, UTF-8 byte spans, and HTML
            before timing. Losing ideas were reverted and archived instead of shipped on intuition.
          </p>
        </MonoAside>
        <MonoAside
          label="PGO-compiled Node.js addons"
          links={<a href="#code">See the code hooks ↓</a>}
        >
          <p>
            Release builds of the addons for macOS arm64, Linux, and Windows x64 use Profile-Guided
            Optimization. It measured 20–28% faster on unseen documents, and 13–14% faster on Alpine
            Linux for arm64. Windows arm64 builds do not benefit from it. Every target keeps the
            100-level nesting guard against hostile input.
          </p>
        </MonoAside>
      </MonoAsides>
    </MonoChapter>
  );
}

export function Correctness() {
  return (
    <MonoChapter
      id="correctness"
      label="Modular foundations"
      title="100% CommonMark & GFM, with opt-in layers."
      lead={
        <p>
          Every layer builds cleanly on the last: full CommonMark 0.31.2 and GFM extension parity
          first, then optional publishing syntax, compiled Rust transforms, and ecosystem hooks that
          cost nothing until enabled.
        </p>
      }
    >
      <SpecModules />
    </MonoChapter>
  );
}
