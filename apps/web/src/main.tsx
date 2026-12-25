import { newSeed } from "@flowctl/audio-controller";
import { PRESETS } from "@flowctl/presets";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { loadSettings } from "./audio/settings.ts";
import { App } from "./components/App.tsx";
import "./styles/app.css";

const defaults = { presetId: "midnight-kernel", silent: false, volume: 0.6, seed: newSeed() };
const initial = await loadSettings(
  defaults,
  PRESETS.map((p) => p.id),
);
const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root element");
createRoot(root).render(
  <StrictMode>
    <App initial={initial} />
  </StrictMode>,
);
