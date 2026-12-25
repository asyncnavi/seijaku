import { CATEGORIES, PRESETS, SILENCE } from "@flowctl/presets";
import { type ReactNode, useId } from "react";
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

function ModeSection({ mode, children }: { readonly mode: Mode; readonly children: ReactNode }) {
  const id = useId();
  return (
    <section aria-labelledby={id}>
      <Illustration mode={mode} className="h-32 rounded-2xl sm:h-auto sm:aspect-[11/8]" />
      <h2 id={id} className="mt-4 mb-2 font-serif text-2xl">
        {mode}
      </h2>
      <div className="-mx-3">{children}</div>
    </section>
  );
}

export function SoundscapeList({ selected, onSelect, onSilence }: Props) {
  return (
    <fieldset className="min-w-0">
      <legend className="sr-only">Soundscape</legend>
      <div className="grid gap-x-6 gap-y-9 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-5">
        {CATEGORIES.map((category) => (
          <ModeSection key={category} mode={category}>
            {PRESETS.filter((p) => p.category === category).map((p) => (
              <Option key={p.id} name={p.name} description={p.description} checked={selected === p.id} onSelect={() => onSelect(p.id)} />
            ))}
          </ModeSection>
        ))}
        <ModeSection mode={SILENCE.category}>
          <Option name={SILENCE.name} description={SILENCE.description} checked={selected === undefined} onSelect={onSilence} />
        </ModeSection>
      </div>
    </fieldset>
  );
}
