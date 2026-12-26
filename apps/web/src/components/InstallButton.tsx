import { useSyncExternalStore } from "react";
import { install } from "../install.ts";

const MENU = "install-menu";
const STEPS = {
  phone: ["Tap Share in the browser.", "Choose Add to Home Screen.", "Open Seijaku once while you are online. After that it also works offline."],
  mac: ["Open the File menu in Safari.", "Choose Add to Dock.", "Open Seijaku once while you are online. After that it also works offline."],
} as const;

/** Hidden where the browser cannot install the app, and inside the app itself. */
export function InstallButton() {
  const offer = useSyncExternalStore(install.subscribe, install.get, () => undefined);
  if (!offer) return null;
  if (offer.kind === "prompt") {
    return (
      <button type="button" onClick={offer.open} className="link">
        Install app
      </button>
    );
  }
  return (
    <>
      <button type="button" popoverTarget={MENU} className="link">
        Install app
      </button>
      <div id={MENU} popover="auto" className="menu" role="dialog" aria-label="Install app">
        <p className="menu-title">Install app</p>
        <ol className="list-decimal space-y-1 pl-5 text-sm">
          {STEPS[offer.device].map((step) => (
            <li key={step}>{step}</li>
          ))}
        </ol>
      </div>
    </>
  );
}
