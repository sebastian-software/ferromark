import { useState } from "ardo/react";
import { ArdoLink as Link } from "ardo/runtime";
import {
  MonoCapabilityGrid,
  MonoCaption,
  MonoCoverage,
  monoGhostButton,
  MonoLayerStack,
  MonoModal,
  MonoTableView,
  MonoTableViewport,
} from "ferramenta-family/monografie";

import {
  agreementRows,
  conformanceDate,
  featured,
  libraryFigure,
  measured,
  measuredCpu,
  ownAgreement,
  suiteLabels,
} from "./homepage-data";

/* Ferromark-specific data wiring for shared Ferramenta Foundry overview grid,
   layered specification stack, benchmark table modal, and methodology modal. */

const tableIds = [...featured.native, ...featured.node];

export function BenchmarkTable() {
  const [linux, mac] = ["linux-x86-64", "macos-arm64"];
  return (
    <div className="fm-modal-stack">
      <p className="fm-race-note">
        For fresh calls, Ferromark led all twenty libraries in this campaign.{" "}
        <Link to="/guide/benchmarks">All twenty libraries, methods and raw data →</Link>
      </p>
      <MonoTableView>
        <MonoTableViewport aria-label="All featured benchmark figures">
          <table className="mono-table">
            <thead>
              <tr>
                <th scope="col">Library</th>
                <th scope="col">Runtime</th>
                <th scope="col" className="mono-num">
                  Linux fresh
                </th>
                <th scope="col" className="mono-num">
                  macOS fresh
                </th>
                <th scope="col" className="mono-num">
                  Linux reuse
                </th>
                <th scope="col" className="mono-num">
                  macOS reuse
                </th>
              </tr>
            </thead>
            <tbody>
              {tableIds.map((id) => {
                const onLinux = libraryFigure(linux, id);
                const onMac = libraryFigure(mac, id);
                return (
                  <tr key={id}>
                    <td>
                      {onLinux.label}
                      {onLinux.differs ? "*" : ""}
                    </td>
                    <td>{onLinux.runtime}</td>
                    <td className="mono-num">{`${onLinux.fresh.toFixed(2)}×`}</td>
                    <td className="mono-num">{`${onMac.fresh.toFixed(2)}×`}</td>
                    <td className="mono-num">{`${onLinux.reuse.toFixed(2)}×`}</td>
                    <td className="mono-num">{`${onMac.reuse.toFixed(2)}×`}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </MonoTableViewport>
      </MonoTableView>
    </div>
  );
}

export function RaceMethodology() {
  return (
    <div className="fm-method-copy">
      <p>
        Measured {measured.date} on Blacksmith VMs: macOS arm64 ({measuredCpu("macos-arm64")}, 6
        vCPU) and Linux x86-64 ({measuredCpu("linux-x86-64")}, 4 vCPU). Three independent rounds
        over the same {measured.documents} frozen documents.
      </p>
      <p>
        Every timed document counts toward the reported multiplier, including inputs where a
        library&rsquo;s HTML differs from Ferromark&rsquo;s (marked with *). Node.js numbers include
        the full JavaScript-to-Rust N-API boundary.
      </p>
      <p>
        Fresh calls allocate a new parser and output buffer per document; buffer reuse keeps an
        allocated workspace across documents. Opt-in syntax features stay disabled when measuring
        CommonMark and GFM parity.
      </p>
      <p>
        <Link to="/guide/benchmarks">
          Inspect all 20 libraries, profiles, and archived reports →
        </Link>
      </p>
    </div>
  );
}

const OVERVIEW_ITEMS = [
  {
    tag: "01 · Speed",
    title: "Fastest measured engine",
    summary:
      "Arena-allocated AST, SIMD byte scanning, and PGO-compiled addons lead all 20 compared libraries in Rust and Node.js.",
    meta: "#1 of 20 · Rust & Node.js",
    href: "#speed",
  },
  {
    tag: "02 · Standards",
    title: "100% CommonMark & GFM",
    summary:
      "All 652 CommonMark examples and 28 GFM extension tests pass out of the box—plus 1,304 CR/CRLF line-ending checks.",
    meta: "652 / 652 · 28 / 28",
    href: "#correctness",
  },
  {
    tag: "03 · Rich Syntax",
    title: "Ferromark Flavored (FFM)",
    summary:
      "16 opt-in publishing constructs—captions, merged table cells, alerts, footnotes, marks, inserts, and math—at zero cost when off.",
    meta: "16 opt-in constructs",
    href: "#ffm",
  },
  {
    tag: "04 · Transforms",
    title: "Compiled Rust passes",
    summary:
      "GitHub issue & @mention links, 1,913 emoji shortcodes, auto-abbreviations, and 15-language typography on the same AST.",
    meta: "Ordered native passes",
    href: "#typography",
  },
  {
    tag: "05 · Code & Diagrams",
    title: "Zero-JS highlighting & Mermaid",
    summary:
      "Attach Ferriki for Shiki-theme syntax highlighting and Ferrigura for static Mermaid SVGs—rendered once on the server.",
    meta: "Ferriki · Ferrigura",
    href: "#code",
  },
  {
    tag: "06 · Pipeline & Safety",
    title: "Single-parse MDX & safe defaults",
    summary:
      "Prepare once for HTML, JSX, link inventories, search sections, and llms.txt—with safe HTML escaping by default in Node.js.",
    meta: "1× parse · XSS-safe",
    href: "#trust",
  },
] as const;

export function FeatureOverviewGrid() {
  return <MonoCapabilityGrid items={OVERVIEW_ITEMS} label="Ferromark capabilities" />;
}

const lineEndingVariants = ownAgreement.commonmark.total * 2;
const cmarkCorpus = 106;

const SPEC_LAYERS = [
  {
    code: "L1",
    role: "Core Foundation",
    title: suiteLabels.commonmark,
    metric: `${ownAgreement.commonmark.passed} / ${ownAgreement.commonmark.total}`,
    status: "100% pass",
    chips: [
      "Strict block & inline resolution",
      `${lineEndingVariants.toLocaleString("en-US")} CR & CRLF checks`,
      `${cmarkCorpus} cmark oracle checks`,
      "100-level nesting guard",
    ],
    tone: "core",
  },
  {
    code: "L2",
    role: "Standard Extensions",
    title: "GitHub Flavored Markdown",
    metric: `${ownAgreement.gfm.passed} / ${ownAgreement.gfm.total}`,
    status: "100% pass",
    chips: [
      "Pipe tables & alignment",
      "Task lists",
      "Strikethrough & autolinks",
      "Raw HTML filtering",
    ],
    tone: "standard",
  },
  {
    code: "L3",
    role: "Opt-in Publishing & Transforms",
    title: "Ferromark Flavored (FFM) & Rust Passes",
    metric: "16 + 4",
    status: "Zero cost off",
    chips: [
      "Captions & merged cells",
      "Callouts, notes & math",
      "GitHub refs & 1,913 emoji",
      "15-language typography",
    ],
    tone: "optional",
  },
  {
    code: "L4",
    role: "Opt-in Ecosystem Hooks",
    title: "Code, Diagrams, MDX & Analysis",
    metric: "1× parse",
    status: "Zero client JS",
    chips: [
      "Ferriki syntax highlighting",
      "Ferrigura Mermaid SVGs",
      "Framework-agnostic JSX",
      "References, search & llms.txt",
    ],
    tone: "ecosystem",
  },
] as const;

export function AgreementTable() {
  return (
    <>
      <MonoCoverage
        caption="Specification examples passed"
        columns={[
          { key: "commonmark", label: suiteLabels.commonmark },
          { key: "gfm", label: "GFM extensions" },
        ]}
        rows={agreementRows.map((row) => ({
          id: row.id,
          label: row.label,
          detail: row.runtime,
          own: row.own,
          scores: { commonmark: row.commonmark, gfm: row.gfm },
        }))}
      />
      <MonoCaption>
        Measured {conformanceDate} with each library&rsquo;s specification settings.{" "}
        <Link to="/guide/correctness">Conformance methodology ↗</Link>
      </MonoCaption>
    </>
  );
}

export function SpecModules() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <MonoLayerStack
        label="Ferromark layered specification architecture"
        layers={SPEC_LAYERS}
        footerText="Not every Markdown parser passes both suites cleanly. Inspect how Ferromark compares against seven widely used libraries before migrating."
        footerActions={
          <>
            <button
              type="button"
              className={monoGhostButton}
              onClick={() => {
                setOpen(true);
              }}
            >
              Compare all 8 parsers
            </button>
            <Link to="/guide/correctness" className="fm-inline-link">
              Full conformance report →
            </Link>
          </>
        }
      />
      <MonoModal
        open={open}
        title="Specification agreement across parsers"
        subtitle="CommonMark 0.31.2 (652 examples) and GFM extensions (28 examples) measured with each library's specification profile."
        onClose={() => {
          setOpen(false);
        }}
      >
        <AgreementTable />
      </MonoModal>
    </>
  );
}
