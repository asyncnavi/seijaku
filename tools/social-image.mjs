// Make the link preview image from the built page: pnpm build, then run this.
import { spawn } from "node:child_process";
import { setTimeout as sleep } from "node:timers/promises";
import { chromium } from "@playwright/test";

const url = "http://localhost:4174";
const server = spawn("pnpm", ["--filter", "web", "exec", "vite", "preview", "--port", "4174", "--strictPort"], { stdio: "ignore", detached: true });
const browser = await chromium.launch();
try {
  for (let i = 0; i < 50 && !(await fetch(url).catch(() => undefined)); i++) await sleep(100);
  const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, colorScheme: "dark" });
  await page.goto(url);
  await page.addStyleTag({
    content: `
      main { max-width: none !important; padding: 92px 72px 0 !important; }
      main a, main + *, main > :last-child, legend, section h2 + div { display: none !important; }
      h1 { font-size: 104px !important; line-height: 1 !important; }
      h1 span { font-size: 52px !important; }
      h1 ~ *, main > p { font-size: 34px !important; margin-top: 22px !important; }
      main > p + p { font-size: 23px !important; margin: 12px 0 52px !important; }
      fieldset > div { grid-template-columns: repeat(5, 1fr) !important; }
      section h2 { font-size: 25px !important; }
    `,
  });
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: "apps/web/public/social.jpg", type: "jpeg", quality: 86 });
} finally {
  await browser.close();
  process.kill(-server.pid);
}
