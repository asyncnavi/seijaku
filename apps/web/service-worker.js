// Lets the site open and play without a network. The build adds two constants
// above this line: VERSION, and FILES, which maps each path to its SHA-256.
//
// A new version waits until every open page has closed, so a page never loses
// the files it was built with.
const PREFIX = "seijaku-";
const CACHE = PREFIX + VERSION;
/** A connection slower than this gets the saved page. */
const PATIENCE_MS = 4000;

self.addEventListener("install", (event) => {
  event.waitUntil(save());
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      const old = (await caches.keys()).filter((name) => name.startsWith(PREFIX) && name !== CACHE);
      await Promise.all(old.map((name) => caches.delete(name)));
      await self.clients.claim();
    })(),
  );
});

self.addEventListener("fetch", (event) => {
  const { method, mode, url } = event.request;
  const { origin, pathname } = new URL(url);
  if (method !== "GET" || origin !== location.origin) return;
  if (mode === "navigate" && pathname === "/") event.respondWith(newestPage(event.request));
  else if (pathname !== "/" && Object.hasOwn(FILES, pathname)) event.respondWith(savedFile(event.request, pathname));
});

/**
 * Save every file or none. The browser rejects a file whose hash differs.
 *
 * `no-store` keeps these downloads apart from the page's own. Safari cut the
 * engine short when both loaded it through the shared cache at the same time.
 */
async function save() {
  const files = await Promise.all(
    Object.entries(FILES).map(async ([path, integrity]) => {
      const response = await fetch(path, { cache: "no-store", integrity });
      if (!response.ok) throw new Error(`${path}: ${response.status}`);
      return [path, response];
    }),
  );
  const cache = await caches.open(CACHE);
  await Promise.all(files.map(([path, response]) => cache.put(path, response)));
}

async function saved(path) {
  return (await caches.open(CACHE)).match(path, { ignoreVary: true });
}

async function newestPage(request) {
  try {
    const response = await fetch(request, { signal: AbortSignal.timeout(PATIENCE_MS) });
    if (response.status < 500) return response;
    return (await saved("/")) ?? response;
  } catch (error) {
    const page = await saved("/");
    if (page) return page;
    throw error;
  }
}

/** The names of these files change with their content, so a saved one is right. */
async function savedFile(request, path) {
  return (await saved(path)) ?? fetch(request);
}
