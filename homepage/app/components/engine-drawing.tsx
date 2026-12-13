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
  ["Source bytes", "The Markdown text as written", SourceDrawing],
  ["Parser", "Specialized byte scans, SIMD where offered", ParserDrawing],
  ["Arena", "One block of memory for every node", ArenaDrawing],
  ["Tree", "Nodes keep byte offsets into the source", TreeDrawing],
  ["Renderer", "HTML output with hooks for code and diagrams", RendererDrawing],
  ["HTML", "An owned string, or appended to yours", HtmlDrawing],
] as const;

export function EngineDrawing() {
  return (
    <ol className="fm-drawing" aria-label="The stages inside Ferromark">
      {stages.map(([name, detail, Drawing], index) => (
        <li key={name}>
          <svg viewBox="0 0 148 96" aria-hidden="true">
            <Drawing />
          </svg>
          <strong>
            {index + 1}. {name}
          </strong>
          {detail}
        </li>
      ))}
    </ol>
  );
}
