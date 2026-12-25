import type { Settings } from "../audio/settings.ts";
import { usePlayer } from "../hooks/usePlayer.ts";
import { SoundscapeList } from "./SoundscapeList.tsx";
import { Transport } from "./Transport.tsx";

export function App({ initial }: { readonly initial: Settings }) {
  const player = usePlayer(initial);
  return (
    <div className="page flex min-h-dvh flex-col">
      <main className="mx-auto w-full max-w-6xl xl:max-w-7xl flex-1 px-5 pt-4 pb-3 sm:px-8 sm:pt-12 sm:pb-12">
        <h1 className="font-serif text-4xl tracking-tight sm:text-6xl">Flowctl</h1>
        <p className="mt-2 font-serif text-[clamp(0.9rem,4.6vw,1.125rem)] sm:mt-4 sm:text-2xl">Sound for the code you haven't written yet.</p>
        <p className="mt-1 mb-5 text-sm sm:mt-2 sm:mb-10 text-muted">Generated in real time. Built with Rust.</p>
        <SoundscapeList
          selected={player.settings.silent ? undefined : player.settings.presetId}
          onSelect={player.select}
          onSilence={player.silence}
        />
        <p className="mt-4 text-sm sm:mt-10 text-muted">Listen at a comfortable volume.</p>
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
