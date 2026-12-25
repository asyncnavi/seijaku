import type { Settings } from "../audio/settings.ts";
import { usePlayer } from "../hooks/usePlayer.ts";
import { SoundscapeList } from "./SoundscapeList.tsx";
import { Transport } from "./Transport.tsx";

export function App({ initial }: { readonly initial: Settings }) {
  const player = usePlayer(initial);
  return (
    <div className="page flex min-h-dvh flex-col">
      <main className="mx-auto w-full max-w-6xl xl:max-w-7xl flex-1 px-5 pt-10 pb-12 sm:px-8 sm:pt-12">
        <h1 className="font-serif text-5xl tracking-tight sm:text-6xl">Flowctl</h1>
        <p className="mt-4 font-serif text-xl sm:text-2xl">Sound for the code you haven't written yet.</p>
        <p className="mt-2 mb-10 text-sm text-muted">Generated in real time. Built with Rust.</p>
        <SoundscapeList
          selected={player.settings.silent ? undefined : player.settings.presetId}
          onSelect={player.select}
          onSilence={player.silence}
        />
        <p className="mt-10 text-sm text-muted">Listen at a comfortable volume.</p>
      </main>
      <Transport
        state={player.state}
        presetId={player.settings.presetId}
        silent={player.settings.silent}
        volume={player.settings.volume}
        onToggle={player.toggle}
        onVolume={player.setVolume}
        onNewVariation={player.newVariation}
      />
    </div>
  );
}
