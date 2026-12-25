import { renderToStaticMarkup } from "react-dom/server";
import { DEFAULTS } from "./audio/settings.ts";
import { App } from "./components/App.tsx";

/** The page as a first visitor sees it. Runs in the build only. */
export function firstScreen(): string {
  return renderToStaticMarkup(<App initial={{ ...DEFAULTS, seed: [0, 0] }} />);
}
