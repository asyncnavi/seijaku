import { CATEGORIES, PRESETS } from "@flowctl/presets";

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
      <input type="radio" name="soundscape" checked={checked} onChange={onSelect} className="mt-1.5 shrink-0" />
      <span>
        <span className="block font-medium">{name}</span>
        <span className="block text-sm text-muted">{description}</span>
      </span>
    </label>
  );
}

export function SoundscapeList({ selected, onSelect }: Props) {
  return (
    <fieldset>
      <legend className="sr-only">Soundscape</legend>
      <div className="mb-10 max-w-md">
        <Option
          name="Silence"
          description="Often the best choice, above all in a quiet room or on a hard problem"
          checked={selected === undefined}
          onSelect={() => onSelect(undefined)}
        />
      </div>
      <div className="grid gap-x-8 gap-y-10 sm:grid-cols-2 lg:grid-cols-4">
        {CATEGORIES.map((category) => (
          <section key={category} aria-labelledby={`c-${category}`}>
            <h2 id={`c-${category}`} className="mb-2 border-b border-line pb-2 text-sm font-semibold">
              {category}
            </h2>
            {PRESETS.filter((p) => p.category === category).map((p) => (
              <Option key={p.id} name={p.name} description={p.description} checked={selected === p.id} onSelect={() => onSelect(p.id)} />
            ))}
          </section>
        ))}
      </div>
    </fieldset>
  );
}
