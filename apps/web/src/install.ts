/** Chromium only, so TypeScript does not know it. */
interface InstallEvent extends Event {
  prompt(): Promise<unknown>;
}

export type Install =
  /** The browser can open its own install window. */
  | { readonly kind: "prompt"; readonly open: () => void }
  /** Safari has no such window, so the listener follows steps. */
  | { readonly kind: "steps"; readonly device: "phone" | "mac" }
  | undefined;

let current: Install;
const listeners = new Set<() => void>();
const set = (next: Install) => {
  current = next;
  for (const listener of listeners) listener();
};

export const isInstalled = () =>
  matchMedia("(display-mode: standalone)").matches || (navigator as Navigator & { standalone?: boolean }).standalone === true;

/** Which Safari steps apply, if any. */
export function stepsFor(agent: string, touchPoints: number): "phone" | "mac" | undefined {
  // An iPad says that it is a Mac, but no Mac has a touch screen.
  if (/iPhone|iPad/.test(agent) || (/Macintosh/.test(agent) && touchPoints > 1)) return "phone";
  // Add to Dock came with Safari 17.
  const safari = /Macintosh.* Version\/(\d+)[\d.]* Safari\//.exec(agent);
  return safari && Number(safari[1]) >= 17 ? "mac" : undefined;
}

/** Call before the app renders, because the browser offers the install only once. */
export function watchInstall(): void {
  if (isInstalled()) return;
  const device = stepsFor(navigator.userAgent, navigator.maxTouchPoints);
  if (device) set({ kind: "steps", device });
  window.addEventListener("beforeinstallprompt", (event) => {
    event.preventDefault();
    const open = () => {
      // Each offer works once. The browser sends another if the listener says no.
      set(undefined);
      void (event as InstallEvent).prompt();
    };
    set({ kind: "prompt", open });
  });
  window.addEventListener("appinstalled", () => set(undefined));
}

export const install = {
  subscribe(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
  },
  get: () => current,
};
