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
