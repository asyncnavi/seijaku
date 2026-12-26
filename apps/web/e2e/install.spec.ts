import { expect, test } from "@playwright/test";

test("the browser accepts the site as an app", async ({ playwright, browserName, baseURL }, info) => {
  test.skip(browserName !== "chromium", "only Chromium reports what stops an install");
  // A normal test window is private, and a private window cannot install apps.
  const context = await playwright.chromium.launchPersistentContext(info.outputPath("profile"));
  const page = await context.newPage();
  await page.goto(baseURL ?? "");
  const browser = await context.newCDPSession(page);
  const manifest = await browser.send("Page.getAppManifest");
  expect(manifest.url).toContain("manifest.webmanifest");
  expect(manifest.errors).toEqual([]);
  expect((await browser.send("Page.getInstallabilityErrors")).installabilityErrors).toEqual([]);
  await context.close();
});

test("every app icon has the size that the site declares", async ({ page }) => {
  await page.goto("/");
  const icons = await page.evaluate(async () => {
    const link = (rel: string) => document.querySelector<HTMLLinkElement>(`link[rel="${rel}"]`)?.href ?? "";
    const manifest = await (await fetch(link("manifest"))).json();
    const declared: { src: string; sizes: string }[] = [...manifest.icons, { src: link("apple-touch-icon"), sizes: "180x180" }];
    return Promise.all(
      declared.map(async ({ src, sizes }) => {
        const image = new Image();
        image.src = src;
        await image.decode();
        return { src, sizes, actual: `${image.naturalWidth}x${image.naturalHeight}` };
      }),
    );
  });
  expect(icons).toHaveLength(4);
  for (const { src, sizes, actual } of icons) expect(actual, src).toBe(sizes);
});

test("the player stays clear of a phone's home bar and notch", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "only Chromium can pretend to have a notch");
  const browser = await page.context().newCDPSession(page);
  for (const [width, height, insets] of [
    [390, 844, { top: 47, bottom: 34, left: 0, right: 0 }],
    [844, 390, { top: 0, bottom: 21, left: 47, right: 47 }],
    [667, 320, { top: 0, bottom: 21, left: 47, right: 47 }],
  ] as const) {
    await page.setViewportSize({ width, height });
    await browser.send("Emulation.setSafeAreaInsetsOverride", { insets });
    await page.goto("/");
    const inside = async (selector: string) => {
      const box = await page.locator(selector).boundingBox();
      if (!box) throw new Error(`${selector} is not visible`);
      expect(box.x).toBeGreaterThanOrEqual(insets.left);
      expect(box.y).toBeGreaterThanOrEqual(insets.top);
      expect(box.x + box.width).toBeLessThanOrEqual(width - insets.right);
      expect(box.y + box.height).toBeLessThanOrEqual(height - insets.bottom);
    };
    await inside(".player");
    await page.getByRole("button", { name: /timer/i }).click();
    await inside(".menu");
    await page.screenshot({ path: test.info().outputPath(`${width}.png`) });
  }
});

test("the install button opens the browser's own window once", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "only Chromium has an install window");
  await page.goto("/");
  await expect(page.getByRole("button", { name: "Install app" })).toBeHidden();
  await page.evaluate(() => {
    const offer = Object.assign(new Event("beforeinstallprompt", { cancelable: true }), { prompt: async () => Object.assign(window, { asked: true }) });
    window.dispatchEvent(offer);
  });
  await page.getByRole("button", { name: "Install app" }).click();
  expect(await page.evaluate(() => (window as unknown as { asked?: boolean }).asked)).toBe(true);
  await expect(page.getByRole("button", { name: "Install app" })).toBeHidden();
});

test("Safari shows the install steps, and they fit on a phone", async ({ browser, browserName }) => {
  test.skip(browserName !== "webkit", "the steps are for Safari");
  for (const [width, step] of [[1280, "Add to Dock"], [390, "Add to Home Screen"]] as const) {
    const phone = width === 390;
    const page = await browser.newPage({
      viewport: { width, height: 664 },
      hasTouch: phone,
      ...(phone && { userAgent: "Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 Version/18.5 Mobile/15E148 Safari/604.1" }),
    });
    await page.goto("/");
    if (phone) expect(await page.evaluate(() => document.documentElement.scrollHeight - innerHeight)).toBeLessThanOrEqual(0);
    await page.getByRole("button", { name: "Install app" }).click();
    await expect(page.getByRole("dialog", { name: "Install app" })).toContainText(step);
    await page.screenshot({ path: test.info().outputPath(`${width}.png`) });
    await page.close();
  }
});
