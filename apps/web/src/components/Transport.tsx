import type { State } from "@flowctl/audio-controller";
import { PRESETS } from "@flowctl/presets";

interface Props {
  readonly state: State;
  readonly presetId: string | undefined;
  readonly volume: number;
  readonly onToggle: () => void;
  readonly onVolume: (volume: number) => void;
  readonly onNewVariation: () => void;
}

const LABELS = { stopped: "Play", loading: "Stop", playing: "Stop", failed: "Try again" } as const;

export function Transport({ state, presetId, volume, onToggle, onVolume, onNewVariation }: Props) {
  const name = PRESETS.find((p) => p.id === presetId)?.name;
  const message = {
    stopped: name ?? "Silence",
    loading: `Starting ${name ?? ""}`,
    playing: `Playing ${name ?? ""}`,
    failed: state.error ?? "Something went wrong",
  }[state.status];
  return (
    <footer className="sticky bottom-0 border-t border-line bg-page">
      <div className="mx-auto flex max-w-6xl flex-wrap items-center gap-x-6 gap-y-3 px-5 py-4">
        <button type="button" onClick={onToggle} disabled={presetId === undefined} className="primary">
          {LABELS[state.status]}
        </button>
        <p role="status" className={`min-w-40 flex-1 ${state.status === "failed" ? "text-alert" : ""}`}>
          {message}
        </p>
        <button type="button" onClick={onNewVariation} disabled={presetId === undefined} className="quiet">
          New variation
        </button>
        <label className="flex items-center gap-3 text-sm">
          Volume
          <input
            type="range"
            min={0}
            max={100}
            value={Math.round(volume * 100)}
            aria-valuetext={`${Math.round(volume * 100)} percent`}
            onChange={(e) => onVolume(e.currentTarget.valueAsNumber / 100)}
            className="h-10 w-32"
          />
        </label>
      </div>
    </footer>
  );
}
