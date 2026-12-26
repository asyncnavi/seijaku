/** Shorter sounds count as effects in Chrome, which then shows no controls. */
const SILENCE_SECONDS = 10;
const RATE = 8000;
/** Longer than the engine's fade-out, so that the phone does not cut it. */
const RELEASE_AFTER_MS = 1000;

interface Controls {
  readonly title: string;
  readonly playing: boolean;
  readonly onPlay: () => void;
  readonly onPause: () => void;
}

/** Safari only, so TypeScript does not know it. */
type WithAudioSession = Navigator & { audioSession?: { type: string } };

/** A silent WAV file: 8 bits, one channel. */
export function silence(): Blob {
  const samples = SILENCE_SECONDS * RATE;
  const header = new DataView(new ArrayBuffer(44));
  const text = (at: number, value: string) => [...value].forEach((c, i) => header.setUint8(at + i, c.charCodeAt(0)));
  text(0, "RIFF");
  header.setUint32(4, 36 + samples, true);
  text(8, "WAVEfmt ");
  header.setUint32(16, 16, true);
  header.setUint16(20, 1, true);
  header.setUint16(22, 1, true);
  header.setUint32(24, RATE, true);
  header.setUint32(28, RATE, true);
  header.setUint16(32, 1, true);
  header.setUint16(34, 8, true);
  text(36, "data");
  header.setUint32(40, samples, true);
  return new Blob([header, new Uint8Array(samples).fill(128)], { type: "audio/wav" });
}

/**
 * Tells the device that this page is a media player.
 *
 * Phones stop a page's Web Audio when the screen locks, and browsers show media
 * controls only for a media element. So a silent one plays beside the engine.
 */
export class NowPlaying {
  #element: HTMLAudioElement | undefined;
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** Call from a click or key press, before the engine starts. */
  hold(): void {
    clearTimeout(this.#timer);
    this.#type("playback");
    if (!this.#element) {
      this.#element = new Audio(URL.createObjectURL(silence()));
      this.#element.loop = true;
    }
    // Without it the soundscape still plays, but only while the page is open.
    this.#element.play().catch(() => {});
  }

  /** Let the device sleep, and let other apps play. */
  release(): void {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => {
      this.#element?.pause();
      this.#type("auto");
    }, RELEASE_AFTER_MS);
  }

  show({ title, playing, onPlay, onPause }: Controls): void {
    const session = navigator.mediaSession;
    if (!session) return;
    if (session.metadata?.title !== title) {
      const artwork = [{ src: "/icon-512.png", sizes: "512x512", type: "image/png" }];
      session.metadata = new MediaMetadata({ title, artist: "Seijaku", artwork });
    }
    session.playbackState = playing ? "playing" : "paused";
    session.setActionHandler("play", onPlay);
    session.setActionHandler("pause", onPause);
  }

  hide(): void {
    const session = navigator.mediaSession;
    if (!session) return;
    session.metadata = null;
    session.playbackState = "none";
    session.setActionHandler("play", null);
    session.setActionHandler("pause", null);
  }

  #type(type: string): void {
    const { audioSession } = navigator as WithAudioSession;
    if (audioSession) audioSession.type = type;
  }
}
