// Make the icons of the installed app from icon.svg: node tools/app-icons.mjs
import { readFileSync } from "node:fs";
import { chromium } from "@playwright/test";

const folder = new URL("../apps/web/public/", import.meta.url);
const icon = readFileSync(new URL("icon.svg", folder), "utf8");
const corners = ' rx="7"';
const wave = "<path ";
if (!icon.includes(corners) || !icon.includes(wave)) throw new Error("icon.svg has changed, so this script must change too");

// Phones cut their own corners. Android may keep only a circle 80% as wide as the icon.
const square = icon.replace(corners, "");
const inCircle = square.replace(wave, '<path transform="translate(3.2 3.2) scale(0.8)" ');

const files = [
  ["icon-192.png", 192, icon],
  ["icon-512.png", 512, icon],
  ["icon-maskable-512.png", 512, inCircle],
  ["apple-touch-icon.png", 180, square],
];

const browser = await chromium.launch();
try {
  for (const [name, size, svg] of files) {
    const page = await browser.newPage({ viewport: { width: size, height: size } });
    await page.setContent(`<style>body { margin: 0 } svg { display: block; width: 100vw }</style>${svg}`);
    await page.screenshot({ path: new URL(name, folder).pathname, omitBackground: true });
    await page.close();
  }
} finally {
  await browser.close();
}
