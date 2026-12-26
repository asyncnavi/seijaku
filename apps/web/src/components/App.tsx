import type { Settings } from "../audio/settings.ts";
import { usePlayer } from "../hooks/usePlayer.ts";
import { InstallButton } from "./InstallButton.tsx";
import { SoundscapeList } from "./SoundscapeList.tsx";
import { Transport } from "./Transport.tsx";

const REPOSITORY = "https://github.com/asyncnavi/seijaku";

export function App({ initial }: { readonly initial: Settings }) {
  const player = usePlayer(initial);
  return (
    <div className="page flex min-h-dvh flex-col">
      <main className="mx-auto w-full max-w-6xl xl:max-w-7xl flex-1 px-5 pt-3 pb-2 sm:px-8 sm:pt-12 sm:pb-12">
        <div className="flex items-start justify-between gap-4">
          <h1 className="font-serif text-4xl tracking-tight sm:text-6xl">
            Seijaku{" "}
            <span lang="ja" className="font-mincho text-xl tracking-normal text-muted sm:text-3xl">
              静寂
            </span>
          </h1>
          <a href={REPOSITORY} target="_blank" rel="noreferrer" className="quiet flex shrink-0 items-center gap-2">
            <svg viewBox="0 0 16 16" className="size-4 fill-current" aria-hidden="true">
              <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z" />
            </svg>
            <span className="max-[23rem]:sr-only">Star on GitHub</span>
          </a>
        </div>
        <p className="mt-2 font-serif text-[clamp(0.9rem,4.6vw,1.125rem)] sm:mt-4 sm:text-2xl">Sound for the code you haven't written yet.</p>
        <p className="mt-1 mb-5 text-sm sm:mt-2 sm:mb-10 text-muted">Generated in real time. Built with Rust.</p>
        <SoundscapeList
          selected={player.settings.silent ? undefined : player.settings.presetId}
          onSelect={player.select}
          onSilence={player.silence}
        />
        <div className="mt-4 flex items-center justify-between gap-4 text-sm text-muted sm:mt-10">
          <p>Listen at a comfortable volume.</p>
          {!player.settings.silent && <InstallButton />}
        </div>
      </main>
      <Transport
        state={player.state}
        timer={player.timer}
        onPlan={player.setPlan}
        presetId={player.settings.presetId}
        variation={player.variation}
        onVary={player.vary}
        silent={player.settings.silent}
        volume={player.settings.volume}
        onToggle={player.toggle}
        onVolume={player.setVolume}
      />
    </div>
  );
}
