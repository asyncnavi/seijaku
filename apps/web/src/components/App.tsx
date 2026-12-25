import type { Settings } from "../audio/settings.ts";
import { usePlayer } from "../hooks/usePlayer.ts";
import { SoundscapeList } from "./SoundscapeList.tsx";
import { Transport } from "./Transport.tsx";

export function App({ initial }: { readonly initial: Settings }) {
  const player = usePlayer(initial);
  return (
    <div className="flex min-h-dvh flex-col">
      <main className="mx-auto w-full max-w-6xl flex-1 px-5 py-10">
        <h1 className="text-3xl font-semibold tracking-tight">Flowctl</h1>
        <p className="mt-3 mb-10 max-w-prose text-muted">
          Sound to work beside, generated as you listen. It can cover nearby voices and make a session more pleasant. No study shows
          that it will make you code better.
        </p>
        <SoundscapeList selected={player.settings.presetId} onSelect={player.select} />
        <p className="mt-12 max-w-prose text-sm text-muted">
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
