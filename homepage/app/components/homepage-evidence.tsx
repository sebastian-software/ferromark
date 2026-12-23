import { useState } from "ardo/react";
import { ArdoLink as Link } from "ardo/runtime";
import {
  monoGhostButton,
  MonoModal,
  MonoRaceChart,
  type MonoRaceRow,
  MonoSegmented,
} from "ferramenta-family/monografie";

import { BenchmarkTable, RaceMethodology } from "./ecosystem-sections";
import {
  featured,
  libraryFigure,
  measured,
  platformLabel,
  platforms,
  type Runtime,
} from "./homepage-data";

type CallMode = "fresh" | "reuse";
type RaceModal = "method" | "none" | "table";

const RUNTIMES: Runtime[] = ["Native", "Node.js"];
const DEFAULT_PLATFORM =
  platforms.find((entry) => entry.id === "macos-arm64")?.id ?? platforms[0].id;
const MODES: Array<{ value: CallMode; label: string }> = [
  { value: "fresh", label: "Fresh call" },
  { value: "reuse", label: "Buffer reuse" },
];

function buildRows(platform: string, runtime: Runtime, mode: CallMode): MonoRaceRow[] {
  const ids = runtime === "Native" ? featured.chartNative : featured.chartNode;
  const peers = ids
    .map((id) => {
      const entry = libraryFigure(platform, id);
      return {
        id,
        label: `${entry.label}${entry.differs ? "*" : ""}`,
        sub: entry.backend,
        value: mode === "fresh" ? entry.fresh : entry.reuse,
      };
    })
    .sort((left, right) => left.value - right.value);
  return [
    {
      id: "ferromark",
      label: "Ferromark",
      sub: runtime === "Native" ? "Rust" : "Node.js N-API",
      value: 1,
      own: true,
    },
    ...peers,
  ];
}

function RaceControls({
  runtime,
  platform,
  mode,
  onRuntime,
  onPlatform,
  onMode,
}: {
  runtime: Runtime;
  platform: string;
  mode: CallMode;
  onRuntime: (value: Runtime) => void;
  onPlatform: (value: string) => void;
  onMode: (value: CallMode) => void;
}) {
  const orderedPlatforms = [...platforms].sort((left, right) =>
    left.id === "macos-arm64" ? -1 : right.id === "macos-arm64" ? 1 : 0,
  );
  return (
    <>
      <MonoSegmented
        label="Runtime"
        value={runtime}
        onChange={(value) => {
          onRuntime(value === "Node.js" ? "Node.js" : "Native");
        }}
        options={RUNTIMES.map((entry) => ({ value: entry, label: entry }))}
      />
      <MonoSegmented
        label="Machine"
        value={platform}
        onChange={onPlatform}
        options={orderedPlatforms.map((entry) => ({ value: entry.id, label: entry.label }))}
      />
      <MonoSegmented
        label="Allocation"
        value={mode}
        onChange={(value) => {
          onMode(value === "reuse" ? "reuse" : "fresh");
        }}
        options={MODES}
      />
    </>
  );
}

function RaceModals({ modal, onClose }: { modal: RaceModal; onClose: () => void }) {
  return (
    <>
      <MonoModal
        open={modal === "table"}
        title="Featured benchmark figures"
        subtitle={`Ferromark = 1.00× across all ${measured.documents} timed documents (measured ${measured.date}).`}
        onClose={onClose}
      >
        <BenchmarkTable />
      </MonoModal>
      <MonoModal
        open={modal === "method"}
        title="How this was measured"
        subtitle={`Blacksmith benchmark campaign · ${measured.date}`}
        onClose={onClose}
      >
        <RaceMethodology />
      </MonoModal>
    </>
  );
}

function RaceModalButtons({ onOpen }: { onOpen: (modal: RaceModal) => void }) {
  return (
    <>
      <button
        type="button"
        className={monoGhostButton}
        onClick={() => {
          onOpen("table");
        }}
      >
        View data table
      </button>
      <button
        type="button"
        className={monoGhostButton}
        onClick={() => {
          onOpen("method");
        }}
      >
        How this was measured
      </button>
    </>
  );
}

/** Interactive scroll-triggered race chart powered by shared MonoRaceChart. */
export function SpeedChart() {
  const [runtime, setRuntime] = useState<Runtime>("Native");
  const [platform, setPlatform] = useState(DEFAULT_PLATFORM);
  const [mode, setMode] = useState<CallMode>("fresh");
  const [modal, setModal] = useState<RaceModal>("none");
  const machine = platformLabel(platform);

  return (
    <>
      <MonoRaceChart
        title={`Time for the same ${measured.documents} documents`}
        description={`Ferromark = 1.00× baseline on ${machine}. Shorter bar wins; * marks libraries whose output differs on at least one document.`}
        ariaLabel={`Time for the same work, ${machine}, ${runtime}`}
        rows={buildRows(platform, runtime, mode)}
        controls={
          <RaceControls
            runtime={runtime}
            platform={platform}
            mode={mode}
            onRuntime={setRuntime}
            onPlatform={setPlatform}
            onMode={setMode}
          />
        }
        actions={<RaceModalButtons onOpen={setModal} />}
        reportLink={
          <Link to="/guide/benchmarks" className="fm-inline-link">
            All 20 libraries &amp; raw reports →
          </Link>
        }
      />
      <RaceModals
        modal={modal}
        onClose={() => {
          setModal("none");
        }}
      />
    </>
  );
}
