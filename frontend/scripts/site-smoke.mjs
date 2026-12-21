// Exercise the prebuilt site offline. Hold scripts back to catch clicks lost before hydration.
import assert from "node:assert/strict";
import { join, resolve, sep } from "node:path";
import { launchBrowser } from "./smoke-browser.mjs";
import languages from "../../crates/core/src/languages.json" with { type: "json" };

const root = resolve(import.meta.dirname, "../../web/.cloudflare/output/v1/workers/default/assets");
const origin = "http://localhost:14567";
const browser = await launchBrowser();

async function checkPage(pathname, lang, width) {
  const home = pathname === "/" || pathname === "/en";
  const page = await browser.newPage({ viewport: { width, height: 740 }, reducedMotion: "reduce" });
  page.setDefaultTimeout(10000);
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const scripts = Promise.withResolvers();
  await page.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    if (url.origin !== origin) return route.abort();
    const path = url.pathname === "/" ? "/index.html" : url.pathname;
    const target = join(root, path.includes(".") ? path : path + ".html");
    if (!target.startsWith(root + sep)) return route.abort();
    if (target.endsWith(".js")) await scripts.promise;
    return route.fulfill({ path: target });
  });
  try {
    await page.goto(origin + pathname, { waitUntil: "commit" });
    await page.locator("header nav").waitFor();
    assert.equal(await page.locator("html").getAttribute("lang"), lang);
    const alt = lang === "en" ? "ja" : "en";
    const other = await page.locator(`header a[hreflang="${alt}"]`).getAttribute("href");
    const paired =
      lang === "en" ? pathname.slice(3) || "/" : "/en" + (pathname === "/" ? "" : pathname);
    assert.equal(other, paired);
    if (home) {
      const selects = page.locator("figcaption select");
      await selects.first().waitFor({ state: "attached" });
      const swap = page.getByRole("button", {
        name: lang === "en" ? "Swap languages" : "言語を入れ替える",
      });
      assert.ok(await swap.isDisabled(), "The swap action must wait for the demo to load");
      assert.ok(await selects.first().isDisabled());
      await selects.first().scrollIntoViewIfNeeded();
      scripts.resolve();
      await swap.click();
      assert.equal(await selects.first().inputValue(), alt);
      assert.equal(await selects.last().inputValue(), lang);
      await selects.last().selectOption("");
      await page.locator("figure:has(select) p.translation").waitFor({ state: "detached" });
      assert.ok(await swap.isDisabled());
      await selects.first().selectOption("en");
      assert.equal(await selects.first().locator("option").count(), languages.length);
      for (const { code } of languages.filter((l) => l.code !== "en")) {
        await selects.last().selectOption(code);
        await page.locator(`figure:has(select) p.translation[lang="${code}"]`).waitFor();
      }
      await page.getByRole("button", { name: lang === "en" ? "Next line" : "次の字幕" }).click();
      assert.equal(await page.locator("a[href*='/releases/latest/download/']").count(), 5);
    } else {
      scripts.resolve();
    }
    await page.waitForLoadState();
    const problems = await page.evaluate(async () => {
      await document.fonts.ready;
      const broken = Array.from(document.links)
        .map((link) => link.getAttribute("href"))
        .filter((href) => href?.startsWith("#") && !document.getElementById(href.slice(1)));
      return { broken, overflow: document.body.scrollWidth > innerWidth + 1 };
    });
    assert.deepEqual(problems, { broken: [], overflow: false }, pathname);
    assert.deepEqual(errors, [], pathname);
  } finally {
    scripts.resolve();
    await page.close();
  }
}

try {
  for (const lang of ["en", "ja"]) {
    for (const path of ["", "/models", "/terms", "/privacy"]) {
      await checkPage((lang === "en" ? "/en" : "") + path || "/", lang, 320);
    }
  }
  console.log("Both site languages, slow script loading, caption pairs and mobile layout passed.");
} finally {
  await browser.close();
}
