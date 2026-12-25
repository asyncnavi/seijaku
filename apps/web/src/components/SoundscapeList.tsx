import { CATEGORIES, PRESETS } from "@flowctl/presets";
import { Illustration } from "../illustrations/Illustration.tsx";

interface Props {
  readonly selected: string | undefined;
  readonly onSelect: (presetId: string | undefined) => void;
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

export function SoundscapeList({ selected, onSelect }: Props) {
  return (
    <fieldset className="min-w-0">
      <legend className="sr-only">Soundscape</legend>
      <div className="-mx-3 mb-8 max-w-lg">
        <Option
          name="Silence"
          description="Often the best choice, above all in a quiet room or on a hard problem"
          checked={selected === undefined}
          onSelect={() => onSelect(undefined)}
        />
      </div>
      <div className="grid gap-x-6 gap-y-9 sm:grid-cols-2 lg:grid-cols-4">
        {CATEGORIES.map((category, i) => (
          <section key={category} aria-labelledby={`category-${i}`}>
            <Illustration category={category} className="h-32 rounded-2xl sm:h-44" />
            <h2 id={`category-${i}`} className="mt-4 mb-2 font-serif text-2xl">
              {category}
            </h2>
            <div className="-mx-3">
              {PRESETS.filter((p) => p.category === category).map((p) => (
                <Option key={p.id} name={p.name} description={p.description} checked={selected === p.id} onSelect={() => onSelect(p.id)} />
              ))}
            </div>
          </section>
        ))}
      </div>
    </fieldset>
  );
}
