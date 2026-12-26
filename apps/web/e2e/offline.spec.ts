import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { PRESETS } from "@seijaku/presets";
import { type BrowserContext, expect, type Page, test } from "@playwright/test";

const DIST = fileURLToPath(new URL("../dist", import.meta.url));
const TYPES: Record<string, string> = { html: "text/html", js: "text/javascript", css: "text/css", wasm: "application/wasm", svg: "image/svg+xml", png: "image/png" };

/** A site that a test can change or switch off. */
class Site {
  /** Text to serve in place of a file. */
  readonly changed = new Map<string, string>();
  /** Sends files in small pieces, as a real network does. */
  slow = false;
  #server: Server | undefined;
  #port = 0;

  async start(): Promise<void> {
    this.#server = createServer(async (request, response) => {
      const path = new URL(request.url ?? "/", "http://site").pathname;
      const file = path === "/" ? "/index.html" : path;
      try {
        const body = this.changed.get(file) ?? readFileSync(DIST + file);
        response.writeHead(200, {
          "content-type": TYPES[file.split(".").pop() ?? ""] ?? "text/plain",
          "cache-control": "public, max-age=0, must-revalidate",
          etag: `"${file}"`,
        });
        for (let at = 0; this.slow && at < body.length; at += 16_384) {
          response.write(body.slice(at, at + 16_384));
          await new Promise((resolve) => setTimeout(resolve, 8));
        }
        response.end(this.slow ? undefined : body);
      } catch {
        response.writeHead(404).end();
      }
    });
    await new Promise<void>((resolve) => this.#server?.listen(this.#port, "localhost", resolve));
    this.#port = (this.#server.address() as AddressInfo).port;
  }

  async stop(): Promise<void> {
    this.#server?.closeAllConnections();
    await new Promise((resolve) => this.#server?.close(resolve));
  }

  get url(): string {
    return `http://localhost:${this.#port}/`;
  }

  text(file: string): string {
    return readFileSync(DIST + file, "utf8");
  }
}

test.use({ serviceWorkers: "allow" });

let site: Site;
test.beforeEach(async () => {
  site = new Site();
  await site.start();
});
test.afterEach(() => site.stop());

async function visit(context: BrowserContext): Promise<Page> {
  const page = await context.newPage();
  await page.goto(site.url);
  await page.evaluate(async () => void (await navigator.serviceWorker.ready));
  return page;
}

test("after one visit the site opens and plays without a network", async ({ context }) => {
  await (await visit(context)).close();
  await site.stop();
  const page = await context.newPage();
  await page.goto(`${site.url}?from=a-link`);
  await page.getByRole("button", { name: "Play" }).click();
  for (const { name } of PRESETS) {
    await page.getByRole("radio", { name: new RegExp(`^${name}`) }).check();
    await expect(page.getByRole("status")).toHaveText(`Playing ${name}`);
  }
});

test("Play works while the files are still being saved for offline use", async ({ browser }) => {
  site.slow = true;
  for (let visits = 0; visits < 6; visits++) {
    const context = await browser.newContext({ serviceWorkers: "allow" });
    const page = await context.newPage();
    await page.goto(site.url);
    await page.getByRole("button", { name: "Play" }).click();
    await expect(page.getByRole("status")).toHaveText("Playing Midnight Kernel");
    await context.close();
  }
});

test("the first Play works when the network is lost after the page has opened", async ({ context }) => {
  const page = await visit(context);
  await expect.poll(() => page.evaluate(() => navigator.serviceWorker.controller !== null)).toBe(true);
  await site.stop();
  await page.getByRole("button", { name: "Play" }).click();
  await expect(page.getByRole("status")).toHaveText("Playing Midnight Kernel");
});

test("a new version shows at once, and then offline", async ({ context }) => {
  const { createHash } = await import("node:crypto");
  const hash = (text: string) => `sha256-${createHash("sha256").update(text).digest("base64")}`;
  const page = await visit(context);
  const before = site.text("/index.html");
  const after = before.replace(/<title>.*<\/title>/, "<title>Newer</title>");
  site.changed.set("/index.html", after);
  site.changed.set("/sw.js", site.text("/sw.js").replace(hash(before), hash(after)).replace(/VERSION = "\w+"/, 'VERSION = "newer"'));
  await page.reload();
  await expect(page).toHaveTitle("Newer");
  await expect.poll(() => page.evaluate(async () => (await caches.keys()).length)).toBe(2);
  await expect.poll(() => page.evaluate(async () => (await navigator.serviceWorker.getRegistration())?.waiting != null)).toBe(true);
  await page.close();
  const next = await context.newPage();
  await next.goto(site.url);
  await expect.poll(() => next.evaluate(() => caches.keys())).toEqual(["seijaku-newer"]);
  await site.stop();
  await next.reload();
  await expect(next).toHaveTitle("Newer");
});

test("a wrong page from the network is never saved", async ({ context }) => {
  const page = await visit(context);
  site.changed.set("/index.html", "<title>Parked domain</title>");
  site.changed.set("/sw.js", site.text("/sw.js").replace(/VERSION = "\w+"/, 'VERSION = "newer"'));
  const failed = await page.evaluate(async () => {
    const registration = await navigator.serviceWorker.ready;
    await registration.update();
    const worker = registration.installing;
    if (!worker) return "no update";
    return new Promise<string>((resolve) => {
      worker.onstatechange = () => resolve(worker.state);
    });
  });
  expect(failed).toBe("redundant");
  await site.stop();
  await page.reload();
  await expect(page).toHaveTitle(/^Seijaku/);
});
