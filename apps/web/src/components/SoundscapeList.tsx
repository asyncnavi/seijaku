import { CATEGORIES, PRESETS, SILENCE } from "@flowctl/presets";
import { type ReactNode, useId, useState } from "react";
import { Illustration, type Mode } from "../illustrations/Illustration.tsx";

interface Props {
  /** Undefined means silence. */
  readonly selected: string | undefined;
  readonly onSelect: (presetId: string) => void;
  readonly onSilence: () => void;
}

interface OptionProps {
  readonly name: string;
  readonly description: string;
  readonly checked: boolean;
  readonly onSelect: () => void;
}

function Option({ name, description, checked, onSelect }: OptionProps) {
  return (
    <label className="option">
      <input type="radio" name="soundscape" checked={checked} onChange={onSelect} className="mt-1.5 shrink-0 self-start" />
      <span>
        <span className="block font-medium">{name}</span>
        <span className="block text-sm text-muted">{description}</span>
      </span>
    </label>
  );
}

const MODES: readonly Mode[] = [...CATEGORIES, SILENCE.category];

/** On a phone, one mode shows at a time, so that nothing needs a long scroll. */
function ModePicker({ open, onOpen }: { readonly open: Mode; readonly onOpen: (mode: Mode) => void }) {
  return (
    <div role="group" aria-label="Modes" className="mb-4 grid grid-cols-5 gap-2 sm:hidden">
      {MODES.map((mode) => (
        <button key={mode} type="button" aria-pressed={mode === open} onClick={() => onOpen(mode)} className="mode">
          <Illustration mode={mode} className="aspect-square rounded-xl" />
          {mode}
        </button>
      ))}
    </div>
  );
}

function ModeSection({ mode, open, children }: { readonly mode: Mode; readonly open: boolean; readonly children: ReactNode }) {
  const id = useId();
  return (
    <section aria-labelledby={id} className={open ? "" : "max-sm:hidden"}>
      <Illustration mode={mode} className="aspect-[11/8] rounded-2xl max-sm:hidden" />
      <h2 id={id} className="mt-4 mb-2 font-serif text-2xl max-sm:sr-only">
        {mode}
      </h2>
      <div className="-mx-3">{children}</div>
    </section>
  );
}

export function SoundscapeList({ selected, onSelect, onSilence }: Props) {
  const [open, setOpen] = useState<Mode>(() => PRESETS.find((p) => p.id === selected)?.category ?? SILENCE.category);
  return (
    <fieldset className="min-w-0">
      <legend className="sr-only">Soundscape</legend>
      <ModePicker open={open} onOpen={setOpen} />
      <div className="grid gap-x-6 gap-y-9 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-5">
        {CATEGORIES.map((category) => (
          <ModeSection key={category} mode={category} open={category === open}>
            {PRESETS.filter((p) => p.category === category).map((p) => (
              <Option key={p.id} name={p.name} description={p.description} checked={selected === p.id} onSelect={() => onSelect(p.id)} />
            ))}
          </ModeSection>
        ))}
        <ModeSection mode={SILENCE.category} open={open === SILENCE.category}>
          <Option name={SILENCE.name} description={SILENCE.description} checked={selected === undefined} onSelect={onSilence} />
        </ModeSection>
      </div>
    </fieldset>
  );
}
