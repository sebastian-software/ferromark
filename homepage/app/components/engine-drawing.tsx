import { useEffect, useRef, useState } from "ardo/react";

import { samples } from "./homepage-data";

const lines = (text: string) => text.split("\n").filter((line) => line.trim() !== "");
const clip = (line: string, length: number) =>
  line.length > length ? `${line.slice(0, length - 1)}…` : line;
const sourceLines = lines(samples.basic.markdown).slice(0, 4);
const outputLines = lines(samples.basic.html).slice(0, 4);

const scanHits = new Set(["0/0", "1/5", "2/2"]);
const treeNodes = [
  [68, 14],
  [34, 46],
  [102, 46],
  [18, 80],
  [52, 80],
  [102, 80],
] as const;
const treeEdges = [
  [0, 1],
  [0, 2],
  [1, 3],
  [1, 4],
  [2, 5],
] as const;

const reducedMotion = () =>
  typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

function SourceDrawing() {
  return sourceLines.map((line, index) => (
    <text key={line} className="fm-ink-code" x={10} y={22 + index * 20} fontSize={9.5}>
      {clip(line, 22)}
    </text>
  ));
}

function ParserDrawing() {
  return [0, 1, 2].flatMap((row) =>
    Array.from({ length: 9 }, (_, column) => (
      <rect
        key={`${row}/${column}`}
        className={scanHits.has(`${row}/${column}`) ? "fm-ink-hit" : "fm-ink-cell"}
        x={10 + column * 13.4}
        y={12 + row * 27}
        width={10}
        height={20}
      />
    )),
  );
}

function ArenaDrawing() {
  return Array.from({ length: 36 }, (_, index) => (
    <rect
      key={index}
      className={index < 19 ? "fm-ink-filled" : "fm-ink-slot"}
      x={8 + (index % 9) * 13.6}
      y={8 + Math.floor(index / 9) * 21}
      width={11.5}
      height={17}
    />
  ));
}

function TreeDrawing() {
  return (
    <>
      {treeEdges.map(([from, to]) => (
        <line
          key={`${from}-${to}`}
          className="fm-ink-edge"
          x1={treeNodes[from][0]}
          y1={treeNodes[from][1]}
          x2={treeNodes[to][0]}
          y2={treeNodes[to][1]}
        />
      ))}
      {treeNodes.map(([x, y], index) => (
        <circle
          key={`${x}/${y}`}
          className={index === 0 ? "fm-ink-root" : "fm-ink-node"}
          cx={x}
          cy={y}
          r={index === 0 ? 8 : 6}
        />
      ))}
    </>
  );
}

function RendererDrawing() {
  return ["code", "highlight", "diagram"].map((hook, index) => (
    <g key={hook}>
      <rect className="fm-ink-cell" x={10} y={10 + index * 28} width={58} height={18} />
      <text className="fm-ink-code" x={15} y={23 + index * 28} fontSize={9}>
        {hook}
      </text>
      <line className="fm-ink-wire" x1={76} y1={19 + index * 28} x2={126} y2={19 + index * 28} />
    </g>
  ));
}

function HtmlDrawing() {
  return outputLines.map((line, index) => (
    <text key={line} className="fm-ink-code" x={8} y={22 + index * 20} fontSize={8.6}>
      {clip(line, 25)}
    </text>
  ));
}

const stages = [
  [
    "Source bytes",
    "Zero-copy UTF-8 slices; original spans stay intact",
    "Ferromark reads your Markdown straight from UTF-8 bytes without copying every line up front. A segmented pre-pass scans only root segments that actually contain reference-definition candidates.",
    SourceDrawing,
  ],
  [
    "SIMD scan",
    "NEON, SSE2, SSSE3 & AVX2 skip ordinary prose",
    "Most Markdown is plain text. Vectorized byte scanners jump across ordinary characters and pause only on syntax triggers, with exact portable scalar fallbacks on every target.",
    ParserDrawing,
  ],
  [
    "Arena",
    "One contiguous block of memory per page",
    "Every paragraph, link, list item, and emphasis node lives inside one contiguous arena slab—freed in a single step when the document finishes, or reset and reused across a full site build.",
    ArenaDrawing,
  ],
  [
    "AST + spans",
    "Exact byte offsets for transforms and analysis",
    "Nodes keep exact UTF-8 source positions. Native transforms (typography, GitHub refs, emoji) and document analysis (link checking, search sections, Markdown projection) all run on this same tree.",
    TreeDrawing,
  ],
  [
    "Code hooks",
    "Ferriki highlighting and Ferrigura static SVGs",
    "Fenced blocks pass through an explicit two-stage hook contract: whole-block replacement first (such as static SVG Mermaid diagrams), then line-by-line syntax highlighting.",
    RendererDrawing,
  ],
  [
    "HTML / JSX",
    "Reusable output buffers, PGO on primary targets",
    "Output writes into reusable buffers and returns owned HTML or framework-agnostic JSX. Release builds of the Node.js addons for macOS arm64, Linux, and Windows x64 use Profile-Guided Optimization, which measured 20–28% faster on unseen documents and 13–14% faster on Alpine Linux for arm64. Windows arm64 builds do not benefit from it.",
    HtmlDrawing,
  ],
] as const;

const nextStage = (current: number) => (current + 1) % stages.length;

function useStageInView(rootRef: { current: HTMLDivElement | null }) {
  const [visible, setVisible] = useState(false);
  useEffect(() => {
    const element = rootRef.current;
    if (element === null || typeof IntersectionObserver !== "function") return;
    const observer = new IntersectionObserver(
      (entries) => {
        setVisible(entries.some((entry) => entry.isIntersecting));
      },
      { threshold: 0.3 },
    );
    observer.observe(element);
    return () => {
      observer.disconnect();
    };
  }, [rootRef]);
  return visible;
}

function StageItem({
  index,
  active,
  onSelect,
}: {
  index: number;
  active: boolean;
  onSelect: (index: number) => void;
}) {
  const [name, detail, , Drawing] = stages[index];
  return (
    <li className={active ? "fm-stage-on" : undefined}>
      <button
        type="button"
        className="fm-stage-btn"
        aria-pressed={active}
        onClick={() => {
          onSelect(index);
        }}
        onMouseEnter={() => {
          onSelect(index);
        }}
      >
        <svg viewBox="0 0 148 96" aria-hidden="true">
          <Drawing />
        </svg>
        <strong>
          {index + 1}. {name}
        </strong>
        <span>{detail}</span>
      </button>
    </li>
  );
}

export function EngineDrawing() {
  const rootRef = useRef<HTMLDivElement>(null);
  const [active, setActive] = useState(1);
  const [manual, setManual] = useState(false);
  const visible = useStageInView(rootRef);

  useEffect(() => {
    if (manual || !visible || reducedMotion()) return;
    const timer = setInterval(() => {
      setActive(nextStage);
    }, 2800);
    return () => {
      clearInterval(timer);
    };
  }, [manual, visible]);

  const select = (index: number) => {
    setManual(true);
    setActive(index);
  };
  const [activeName, , activeNote] = stages[active];

  return (
    <div className="fm-engine" ref={rootRef}>
      <ol className="fm-drawing" aria-label="The six stages inside Ferromark">
        {stages.map(([name], index) => (
          <StageItem key={name} index={index} active={index === active} onSelect={select} />
        ))}
      </ol>
      <p className="fm-stage-detail" aria-live="polite">
        <strong>
          Stage {active + 1} · {activeName}:
        </strong>{" "}
        {activeNote}
      </p>
    </div>
  );
}
