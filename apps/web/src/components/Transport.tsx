import type { State } from "@flowctl/audio-controller";
import { PRESETS } from "@flowctl/presets";
import { Illustration } from "../illustrations/Illustration.tsx";

interface Props {
  readonly state: State;
  readonly presetId: string | undefined;
  readonly volume: number;
  readonly onToggle: () => void;
  readonly onVolume: (volume: number) => void;
  readonly onNewVariation: () => void;
}

const LABELS = { stopped: "Play", loading: "Pause", playing: "Pause", failed: "Try again" } as const;

export function Transport({ state, presetId, volume, onToggle, onVolume, onNewVariation }: Props) {
  const preset = PRESETS.find((p) => p.id === presetId);
  const name = preset?.name;
  const message = {
    stopped: name ?? "Silence",
    loading: `Starting ${name ?? ""}`,
    playing: `Playing ${name ?? ""}`,
    failed: state.error ?? "Something went wrong",
  }[state.status];
  return (
    <footer className="sticky bottom-0 mx-auto w-full max-w-6xl px-2 pb-2 sm:px-5 sm:pb-4">
      <div className="player grid grid-cols-[1fr_auto] items-center gap-x-4 gap-y-1 px-3 py-2 sm:flex sm:gap-x-6 sm:py-3">
        <div className="flex min-w-0 flex-1 items-center gap-3">
          {preset && <Illustration category={preset.category} className="size-10 shrink-0 rounded-full sm:size-12" />}
          <p role="status" className={state.status === "failed" ? "text-sm text-alert" : "font-serif leading-tight sm:text-lg"}>
            {message}
          </p>
        </div>
        <button type="button" onClick={onToggle} disabled={presetId === undefined} className="primary">
          {LABELS[state.status]}
        </button>
        <label className="flex min-w-0 items-center gap-3 text-sm">
          Volume
          <input
            type="range"
            min={0}
            max={100}
            value={Math.round(volume * 100)}
            aria-valuetext={`${Math.round(volume * 100)} percent`}
            onChange={(e) => onVolume(e.currentTarget.valueAsNumber / 100)}
            className="h-11 w-full min-w-0 sm:w-32"
          />
        </label>
        <button type="button" onClick={onNewVariation} disabled={presetId === undefined} className="quiet">
          New variation
        </button>
      </div>
    </footer>
  );
}
