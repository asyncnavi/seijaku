import { newSeed } from "@seijaku/audio-controller";
import { PRESETS } from "@seijaku/presets";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { DEFAULTS, loadSettings } from "./audio/settings.ts";
import { App } from "./components/App.tsx";
import "./styles/app.css";

const initial = await loadSettings(
  { ...DEFAULTS, seed: newSeed() },
  PRESETS.map((p) => p.id),
);
const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root element");
createRoot(root).render(
  <StrictMode>
    <App initial={initial} />
  </StrictMode>,
);

// Only a secure page has service workers. Without one the site needs a network.
if (import.meta.env.PROD && "serviceWorker" in navigator) {
  navigator.serviceWorker.register("/sw.js").catch((error: unknown) => console.warn("Offline use is off:", error));
}
