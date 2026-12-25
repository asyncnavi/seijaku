import type { Settings } from "../audio/settings.ts";
import { usePlayer } from "../hooks/usePlayer.ts";
import { SoundscapeList } from "./SoundscapeList.tsx";
import { Transport } from "./Transport.tsx";

export function App({ initial }: { readonly initial: Settings }) {
  const player = usePlayer(initial);
  return (
    <div className="page flex min-h-dvh flex-col">
      <main className="mx-auto w-full max-w-6xl flex-1 px-5 pt-10 pb-12 sm:px-8 sm:pt-12">
        <h1 className="font-serif text-5xl tracking-tight sm:text-6xl">Flowctl</h1>
        <p className="mt-4 mb-6 max-w-prose text-muted">
          Sound to work beside, generated as you listen. It can cover nearby voices and make a session more pleasant. No study shows
          that it will make you code better.
        </p>
        <SoundscapeList selected={player.settings.presetId} onSelect={player.select} />
        <p className="mt-10 max-w-prose text-sm text-muted">
          Keep the volume low enough to hear someone speak to you. Louder is not more effective, and long loud sessions can harm hearing.
        </p>
      </main>
      <Transport
        state={player.state}
        presetId={player.settings.presetId}
        volume={player.settings.volume}
        onToggle={player.toggle}
        onVolume={player.setVolume}
        onNewVariation={player.newVariation}
      />
    </div>
  );
}
