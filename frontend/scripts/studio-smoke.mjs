// Started by server::tests::studio_browser with a temporary data directory.
// Keep the test offline. Never connect to a user's running instance.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { launchBrowser } from "./smoke-browser.mjs";
import languages from "../../crates/core/src/languages.json" with { type: "json" };

const app = process.argv[2];
assert.match(app, /^http:\/\/127\.0\.0\.1:\d+$/);
const site = "https://jimaku.deadlock.jp";

async function rpc(name, data = null) {
  const res = await fetch(`${app}/api/rpc/${name}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(data),
  });
  assert.equal(res.status, 200, name);
  return res.json();
}

const { settings: old } = await rpc("settings");
assert.equal(old.notesSeen, "0.14.3");
assert.equal(old.words[0].id, "w03");
assert.equal(old.micLanguage, "en");
assert.deepEqual(old.translateTo, ["ja"]);
assert.equal(old.transcriptionEnabled, false);
await rpc("updateSettings", { uiLanguage: "en" });

// Keep the overlay offline while checking the styles that OBS actually receives.
async function checkIconContours(context) {
  const page = await context.newPage();
  const glossary = await rpc("glossary");
  const icon =
    'data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><circle cx="8" cy="8" r="6"/></svg>';
  const refs = ["hero", "ability", "item", "person"].map((kind) => {
    const ref = kind + ":123";
    glossary.entities[ref] = { kind, className: kind, names: { en: kind }, icon };
    return { t: "entity", ref };
  });
  await page.route("**/api/rpc/glossary", (route) => route.fulfill({ json: glossary }));
  await page.routeWebSocket(/\/ws$/, (socket) => {
    const send = (message) => socket.send(JSON.stringify(message));
    socket.onMessage(() => {
      send({ type: "glossary.updated" });
      send({
        type: "display",
        subtitles: { ...old.subtitleDisplay, showSource: true, fontSize: 16 },
        subtitleStyle: old.subtitleStyle,
        translateTo: [],
      });
      send({
        type: "snapshot",
        segments: [
          {
            id: "demo-icons",
            stage: "enriched",
            lang: "en",
            startedAt: Date.now(),
            text: "hero ability item person",
            enriched: { source: refs, translations: {} },
          },
        ],
      });
    });
  });
  await page.goto(`${app}/overlay/subtitles`);
  await page.locator(".ability img").waitFor();
  const [hero, ability, item, person] = await page
    .locator("p.source .entity img")
    .evaluateAll((icons) =>
      icons.map((img) => {
        const style = getComputedStyle(img);
        return {
          radius: style.borderTopLeftRadius,
          background: style.backgroundColor,
          shadows: style.filter.split("drop-shadow(").length - 1,
        };
      }),
    );
  for (const style of [hero, ability]) {
    assert.equal(style.radius, "0px");
    assert.equal(style.background, "rgba(0, 0, 0, 0)");
    assert.ok(style.shadows > 1);
  }
  assert.notEqual(item.radius, "0px");
  assert.equal(item.shadows, 1);
  assert.equal(person.radius, "50%");
  assert.equal(person.shadows, 1);
  await page.close();
}

// A tooltip changes size as its localized text loads. Simulate this without
// fetching item data, and ensure short cards return to the original scale.
async function checkItemSizing(context) {
  const page = await context.newPage();
  await page.setViewportSize({ width: 420, height: 480 });
  let display;
  await page.routeWebSocket(/\/ws$/, (socket) => {
    display = (anchor) =>
      socket.send(
        JSON.stringify({
          type: "display",
          itemCards: { language: "english", anchor, holdSeconds: 6 },
        }),
      );
    socket.onMessage(() => display("bottom-right"));
  });
  await page.goto(`${app}/overlay/items.html?preview`);
  const tooltip = page.locator("dl-item-tooltip");
  await tooltip.waitFor({ state: "attached" });
  await page.evaluate(async () => {
    await Promise.all(document.getAnimations().map((a) => a.finished));
  });
  for (const [height, anchor, size = 1] of [
    [240, "bottom-right"],
    [840, "bottom-right"],
    [840, "bottom-right", 0.5],
    [840, "top-left"],
    [240, "top-left", 2],
    [240, "top-left"],
  ]) {
    await page.setViewportSize({ width: 420 * size, height: 480 * size });
    display(anchor);
    await tooltip.evaluate((el, h) => {
      el.style.width = "450px";
      el.style.height = h + "px";
    }, height);
    await page.waitForFunction(
      ({ height: contentHeight, anchor: position }) => {
        const r = document.querySelector("dl-item-tooltip").getBoundingClientRect();
        const top = position === "top-left";
        const scale = Math.min(innerWidth / 450, innerHeight / contentHeight);
        return (
          Math.abs(r.width - 450 * scale) < 1 &&
          Math.abs(r.height - contentHeight * scale) < 1 &&
          (top
            ? Math.abs(r.left) < 1 && Math.abs(r.top) < 1
            : Math.abs(r.right - innerWidth) < 1 && Math.abs(r.bottom - innerHeight) < 1)
        );
      },
      { height, anchor },
    );
  }
  await page.close();
}

// A long translated region, a narrow browser source and no real player account.
async function checkRank(context, rankStyle) {
  const page = await context.newPage();
  await page.setViewportSize({ width: 182, height: 135 });
  await page.routeWebSocket(/\/ws$/, (socket) => {
    const send = (message) => socket.send(JSON.stringify(message));
    socket.onMessage(() => {
      send({
        type: "display",
        rankStyle,
        rankLanguage: "ru",
        rankContent: "gauge",
        rankLayout: "column",
        rankAlign: "center",
        rankAnchor: "bottom-right",
      });
      send({
        type: "rank.update",
        rank: {
          badge: 116,
          tier: 11,
          subrank: 6,
          names: { ru: "Вечность" },
          leaderboard: { region: "NAmerica", rank: 1234 },
        },
      });
    });
  });
  await page.goto(`${app}/overlay/rank`);
  await page.getByText(/Северная Америка/).waitFor();
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all(document.getAnimations().map((animation) => animation.finished));
  });
  await page.waitForFunction(() =>
    [...document.querySelectorAll(".rank .name, .rank .points, .rank .badge")].every((element) => {
      const box = element.getBoundingClientRect();
      return (
        box.left >= -0.5 &&
        box.top >= -0.5 &&
        box.bottom <= innerHeight + 0.5 &&
        box.right <= innerWidth + 0.5
      );
    }),
  );
  await page.close();
}

async function checkGlossary(page, overlay) {
  const nav = page.getByRole("navigation");
  const main = page.getByRole("main");
  const button = (name) => main.getByRole("button", { name, exact: true });
  const sentence = main.getByLabel("Test sentence", { exact: true });
  const dictionary = main.getByLabel("Glossary language", { exact: true });
  const original = (await rpc("settings")).settings;
  const overlayBefore = await overlay.locator("li.caption").count();
  await nav.getByText("Glossary").click();
  await button("Seven 1 · Game term").waitFor();
  await button("seven 2 · Plain text").focus();
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => document.activeElement?.id.endsWith("-match-2"));
  await button("Add rule").last().click();
  const dialog = page.getByRole("dialog");
  assert.equal(await dialog.getByLabel("Text to match", { exact: true }).inputValue(), "seconds");
  await dialog.getByText("seven seconds", { exact: true }).waitFor();
  await dialog.getByRole("button", { name: "Save", exact: true }).click();
  await button("seven 2 · Game term").waitFor();
  const { termRules } = (await rpc("settings")).settings;
  assert.equal(termRules.custom[0].condition, "after");
  assert.equal(termRules.custom[0].action, "keep");
  await button("Rules").click();
  await button("Edit rule").click();
  await dialog.getByText("Delete rule").click();
  await dialog.getByText("Confirm deletion").click();
  await button("Edit rule").waitFor({ state: "detached" });
  await button("Test").click();
  await button("seven 2 · Plain text").waitFor();
  await sentence.fill("Alley, can you hear me?");
  await main.getByText("You added this term.").waitFor();

  // A streamer can prepare spellings for all audiences without changing the current language pair.
  await button("Your terms").click();
  const term = main.getByLabel("New term", { exact: true });
  await term.fill("x".repeat(41));
  await button("Add").click();
  await page.getByText("Enter a term with 2 to 40 characters.").first().waitFor();
  assert.equal(await term.inputValue(), "x".repeat(41));
  await term.fill("Test callout");
  await button("Add").click();
  const another = main.getByLabel("Add another language");
  const editor = main.locator('[id$="-editor"]');
  await another.waitFor();
  for (const { code } of languages.filter((l) => l.code !== "en")) {
    if (code !== "ja") await another.selectOption(code);
    const field = editor.locator(`input[lang="${code}"]`);
    if (code !== "ja")
      assert.equal(await field.evaluate((el) => el === document.activeElement), true);
    await field.fill(`Callout ${code}`);
    const response = page.waitForResponse((r) => r.url().endsWith("/api/rpc/updateSettings"));
    await field.blur();
    assert.equal((await response).status(), 200);
  }
  await another.waitFor({ state: "detached" });
  const added = (await rpc("settings")).settings.words.find((w) => w.names.en === "Test callout");
  assert.equal(Object.keys(added.names).length, languages.length);
  await button("Delete term").click();
  await editor.waitFor({ state: "detached" });
  assert.deepEqual((await rpc("settings")).settings.words, original.words);
  await button("Test").click();
  await dictionary.selectOption("ja");
  await button("ポケット 1 · Plain text").waitFor({ timeout: 25_000 });
  await button("ポケット 2 · Game term").waitFor();
  await button("Dictionary").click();
  await main.getByLabel("Search names and aliases").fill("Pocket");
  await button("Try").click();
  await button("ポケット 1 · Game term").waitFor();

  // An attached particle is outside the name and can be part of a rule for one occurrence.
  await dictionary.selectOption("ko");
  await sentence.waitFor();
  await sentence.fill("포켓이 왔다. 포켓은?");
  await button("포켓 2 · Game term").waitFor();
  await button("Add rule").first().click();
  await dialog.getByText("포켓이", { exact: true }).waitFor();
  await dialog.getByLabel("Condition").selectOption("phrase");
  const phrase = dialog.getByLabel("Text to match", { exact: true });
  await phrase.fill("포켓몬");
  const save = dialog.getByRole("button", { name: "Save", exact: true });
  assert.equal(await save.isDisabled(), true);
  await phrase.fill("포켓이 왔다");
  await save.click();
  await button("포켓 1 · Plain text").waitFor();
  await button("포켓 2 · Game term").waitFor();
  await button("Edit rule").click();
  await dialog.getByText("Delete rule").click();
  await dialog.getByText("Confirm deletion").click();
  await button("포켓 1 · Game term").waitFor();
  await dictionary.selectOption("");
  await sentence.waitFor();
  assert.equal(await sentence.inputValue(), "Alley, can you hear me?");
  const after = (await rpc("settings")).settings;
  assert.deepEqual(after.translateTo, original.translateTo);
  assert.equal(after.micLanguage, original.micLanguage);
  assert.deepEqual(after.termRules, original.termRules);
  assert.equal(await overlay.locator("li.caption").count(), overlayBefore);
  await nav.getByText("Studio", { exact: true }).click();
}

// Recovery must not create a beta account without a second, explicit confirmation.
async function checkLockedStorage(context) {
  const page = await context.newPage();
  const view = await rpc("settings");
  const locked = structuredClone(view);
  for (const key in locked.keys) locked.keys[key] = { state: "unreadable", reason: "Locked" };
  let blocked = true;
  let signups = 0;
  await page.route("**/api/rpc/settings", (route) =>
    route.fulfill({ json: blocked ? locked : view }),
  );
  await page.route("**/api/rpc/joinBeta", (route) => {
    signups++;
    return route.fulfill({ json: { Err: { error: "storage" } } });
  });
  await page.goto(app);
  const nav = page.getByRole("navigation");
  const keyPage = nav.getByText("API keys & costs");
  // A bold fallback font used to wrap the active label on Linux and move the menu.
  const label = await keyPage.boundingBox();
  assert.equal(label.height, (await nav.getByText("Studio", { exact: true }).boundingBox()).height);
  await keyPage.click();
  await page.getByText("Credential manager unavailable", { exact: true }).waitFor();
  assert.deepEqual(await keyPage.boundingBox(), label);
  assert.equal(await page.locator("main input[type=password]").count(), 0);
  await nav.getByText("Caption mode", { exact: true }).click();
  await page
    .getByRole("group")
    .getByRole("button", { name: /^Recommended/ })
    .click();
  const dialog = page.getByRole("dialog");
  await dialog.getByText(/GNOME Keyring/).waitFor();
  assert.equal(await dialog.getByRole("button", { name: "Enable" }).count(), 0);
  blocked = false;
  await dialog.getByRole("button", { name: "Check again" }).click();
  await dialog.getByRole("button", { name: "Enable" }).waitFor();
  await dialog.getByText(/You don’t need an API key/).waitFor();
  assert.equal(signups, 0);
  await page.keyboard.press("Escape");
  await nav.getByText("API keys & costs").click();
  await page.getByText("Your current mode doesn’t use API keys.").waitFor();

  // A migrated beta profile with both OS entries missing needs explicit consent.
  view.keys.beta = { state: "missing" };
  view.settings.engines = {
    live: "chrome",
    transcription: "server",
    terms: "server",
    translation: "server",
    furigana: "server",
  };
  await page.reload();
  await nav.getByText("Caption mode", { exact: true }).click();
  await page
    .getByRole("group")
    .getByRole("button", { name: /^Recommended/ })
    .click();
  await dialog
    .getByRole("alert")
    .filter({ hasText: /may create a new anonymous account/ })
    .waitFor();
  await dialog.getByRole("button", { name: "Enable", exact: true }).click();
  await dialog
    .getByRole("alert")
    .filter({ hasText: /allow Jimaku to read and save beta access/ })
    .waitFor();
  const retryAccess = dialog.getByRole("button", { name: "Try again", exact: true });
  await retryAccess.waitFor();
  // A failed save needs an immediately reachable retry on a narrow OBS dock.
  await page.setViewportSize({ width: 320, height: 690 });
  await page.evaluate(() => document.fonts.ready.then(() => true));
  assert.ok(
    await retryAccess.evaluate((button) => {
      const root = button.closest('[role="dialog"]');
      const bounds = root.getBoundingClientRect();
      const retry = button.getBoundingClientRect();
      return (
        root.scrollWidth <= root.clientWidth + 1 &&
        retry.top >= bounds.top &&
        retry.bottom <= bounds.bottom
      );
    }),
  );
  const details = dialog.getByText("Beta limits and data sharing", { exact: true });
  await details.click();
  await dialog.getByRole("link", { name: "privacy policy" }).waitFor();
  await details.click();
  await page.setViewportSize({ width: 960, height: 720 });
  assert.equal(signups, 1);
  assert.ok(await dialog.isVisible());
  await page.keyboard.press("Escape");

  // Recovery from the local transaction log keeps changes newer than the backup.
  // Distinguish the two outcomes without making a request to enable the beta.
  view.storageNotices = ["recovered"];
  for (const [locale, title, close] of [
    ["en", "Recovered your settings and stats", "Dismiss"],
    ["ja", "設定と統計を復旧しました", "閉じる"],
  ]) {
    view.locale = locale;
    view.settings.uiLanguage = locale;
    await page.reload();
    const message = page.getByText(title, { exact: true });
    await message.waitFor();
    const notice = page.getByRole("alert").filter({ has: message });
    await notice.getByRole("button", { name: close }).click();
    await message.waitFor({ state: "detached" });
  }
  let retries = 0;
  await page.route("**/api/rpc/updateSettings", (route) => {
    assert.deepEqual(route.request().postDataJSON(), {});
    retries++;
    view.storageNotices = [];
    return route.fulfill({ json: view });
  });
  for (const [locale, retry] of [
    ["en", "Retry save"],
    ["ja", "停止状態を保存"],
  ]) {
    view.storageNotices = ["stopPending"];
    view.locale = locale;
    view.settings.uiLanguage = locale;
    await page.reload();
    const button = page.getByRole("button", { name: retry, exact: true });
    await button.waitFor();
    await button.click();
    await button.waitFor({ state: "detached" });
    assert.equal(view.settings.transcriptionEnabled, false);
  }
  assert.equal(retries, 2);
  assert.equal(signups, 1);
  await page.close();
}

// Isolate the control panel from the microphone and emulate delayed answers and a tray stop.
async function checkCaptionOrder(context) {
  const page = await context.newPage();
  const view = await rpc("settings");
  view.settings.transcriptionEnabled = true;
  view.settings.onboardingClosed = true;
  await page.route("**/api/rpc/settings", (route) => route.fulfill({ json: view }));
  let panel;
  await page.routeWebSocket(/\/ws$/, (socket) => {
    socket.onMessage((raw) => {
      const message = JSON.parse(raw);
      if (message.type === "subscribe" && message.topics.includes("stats")) panel = socket;
    });
  });
  await page.goto(app);
  await page.getByRole("navigation").getByText("Glossary").click();
  await page.getByLabel("Test sentence", { exact: true }).waitFor();
  const send = (msg) => panel.send(JSON.stringify(msg));
  const caption = (
    id,
    startedAt,
    text,
    lang = "en",
    termAudit = { type: "local" },
    source = [{ t: "text", text }],
  ) =>
    send({
      type: "segment.upsert",
      segment: {
        id,
        startedAt,
        stage: "enriched",
        lang,
        text,
        enriched: { source, translations: {}, termAudit },
      },
    });
  caption("new", 20, "Latest line.");
  const latest = page.getByText("Latest line.", { exact: true });
  await latest.waitFor();
  caption("older", 10, "Late translation.");
  caption("demo-123", 30, "Only a demo.");
  caption("another", 40, "前の配信", "ja");
  await page.getByRole("button", { name: "Test this sentence", exact: true }).click();
  assert.equal(
    await page.getByLabel("Test sentence", { exact: true }).inputValue(),
    "Latest line.",
  );
  // Check the reported occurrence even after an emoji and when one answer is missing.
  const line = "🎙 Seven is down for seven seconds. Pocket?";
  const checks = ["Seven", "seven", "Pocket"].map((word, i) => ({
    start: line.indexOf(word),
    end: line.indexOf(word) + word.length,
    result: ["game", "plain", "unanswered"][i],
  }));
  caption("api", 50, line, "en", { type: "decisions", checks }, [
    { t: "text", text: "🎙 " },
    { t: "entity", ref: "hero:2", spoken: "Seven" },
    { t: "text", text: " is down for seven seconds. " },
    { t: "entity", ref: "hero:50", spoken: "Pocket" },
    { t: "text", text: "?" },
  ]);
  for (const [occurrence, result] of [
    ["1 · Seven", "AI chose game term"],
    ["2 · seven", "AI chose plain text"],
    ["3 · Pocket", "No answer · used dictionary"],
  ]) {
    const item = page.getByRole("listitem").filter({ hasText: occurrence });
    await item.getByText(result, { exact: true }).waitFor();
  }
  assert.equal(
    await page.getByLabel("Test sentence", { exact: true }).inputValue(),
    "Latest line.",
  );
  caption("busy", 60, "Local fallback.", "en", { type: "fallback" });
  await page.getByText("No AI result. Used the local dictionary.", { exact: true }).waitFor();
  assert.equal(await page.getByText("AI chose plain text", { exact: true }).count(), 0);
  view.settings.transcriptionEnabled = false;
  send({ type: "settings.changed" });
  await page.getByText("Latest final caption").waitFor({ state: "detached" });
  view.settings.transcriptionEnabled = true;
  send({ type: "settings.changed" });
  await page.getByRole("button", { name: "Stop captions", exact: true }).waitFor();
  assert.equal(await page.getByText("Latest final caption").count(), 0);
  await page.close();
}

// Replace microphone and model APIs before loading the helper. The real local sockets,
// recognition event handling, glossary, translation round trip and OBS page stay in the test.
async function checkCaptionSession(context, page, overlay) {
  const helper = await context.newPage();
  await helper.addInitScript(() => {
    const fixture = { opened: 0, closed: 0 };
    window.fixture = fixture;
    const track = {
      label: "Sample mic",
      stop() {
        fixture.closed++;
      },
    };
    Object.defineProperty(navigator, "mediaDevices", {
      value: {
        async getUserMedia() {
          fixture.opened++;
          return { getAudioTracks: () => [track], getTracks: () => [track] };
        },
      },
    });
    Object.defineProperty(navigator, "userAgentData", {
      value: { brands: [{ brand: "Google Chrome", version: "150" }] },
    });
    class TestSpeech extends EventTarget {
      start() {
        fixture.language = this.lang;
        fixture.say = () =>
          this.onresult({
            resultIndex: 0,
            results: [{ isFinal: true, 0: { transcript: "Go to Alley." } }],
          });
        this.onstart();
      }
      stop() {}
      abort() {}
    }
    for (const api of ["SpeechRecognition", "webkitSpeechRecognition"]) {
      Object.defineProperty(window, api, { value: TestSpeech });
    }
    Object.defineProperty(window, "Translator", {
      value: {
        async availability({ targetLanguage }) {
          if (targetLanguage !== "ja") throw new Error("Not installed");
          return "available";
        },
        async create() {
          return {
            async translate() {
              return "Alleyに向かって。";
            },
          };
        },
      },
    });
  });
  await helper.goto(`${app}/chrome`);
  await helper.getByText("Waiting for captions to start").waitFor();
  await page
    .getByRole("combobox", { name: "Add translation", exact: true })
    .first()
    .selectOption("ru");
  await page.getByRole("button", { name: "Remove Russian translation" }).waitFor();
  await page.getByRole("button", { name: "Start captions", exact: true }).click();
  await helper.getByText(/couldn’t prepare translations into Russian/).waitFor();
  assert.equal(await helper.evaluate(() => window.fixture.language), "en-US");
  await page.getByRole("heading", { name: "Try saying a few words" }).waitFor();
  await helper.evaluate(() => window.fixture.say());
  await overlay.locator("li.caption.enriched .source").getByText("Alley").waitFor();
  await overlay.locator("li.caption.enriched .translation").getByText("路地").waitFor();
  await page.getByRole("heading", { name: "Your captions are ready" }).waitFor();
  await page
    .locator("aside")
    .filter({ hasText: "Your captions are ready" })
    .getByRole("button", { name: "Dismiss", exact: true })
    .click();
  await page.getByRole("heading", { name: "Your captions are ready" }).waitFor({ state: "hidden" });
  const completed = (await rpc("settings")).settings;
  assert.equal(completed.obsSeen, true);
  assert.equal(completed.onboardingClosed, true);
  await page.getByRole("navigation").getByText("Glossary").click();
  await page.getByText("Latest final caption").waitFor();
  await page.getByRole("button", { name: "Test this sentence", exact: true }).click();
  assert.equal(
    await page.getByLabel("Test sentence", { exact: true }).inputValue(),
    "Go to Alley.",
  );
  await page.getByRole("navigation").getByText("Studio", { exact: true }).click();
  await page.getByLabel("Interface language", { exact: true }).selectOption("ja");
  await helper.getByText(/ロシア語.*準備できませんでした/).waitFor();
  assert.equal(await helper.evaluate(() => window.fixture.opened), 1);
  await page.getByRole("button", { name: "字幕を停止", exact: true }).click();
  await helper.waitForFunction(() => window.fixture.closed === 1);
  await helper.close();
  await page.getByLabel("画面の言語", { exact: true }).selectOption("en");
  const remove = page.getByRole("button", { name: "Remove Russian translation" });
  await remove.click();
  await remove.waitFor({ state: "detached" });
}

const browser = await launchBrowser();
try {
  const context = await browser.newContext({ viewport: { width: 960, height: 720 } });
  context.setDefaultTimeout(5500);
  const errors = [];
  const requested = [];
  context.on("page", (page) => page.on("pageerror", (error) => errors.push(error.message)));
  await context.route("**/*", async (route) => {
    const { origin, pathname } = new URL(route.request().url());
    if (origin === site) {
      requested.push(pathname);
      if (pathname === "/en/changelog.md" || pathname === "/changelog.md") {
        const file = pathname.startsWith("/en/") ? "CHANGELOG.en.md" : "CHANGELOG.md";
        return route.fulfill({
          body: await readFile(`../${file}`),
          contentType: "text/markdown",
          headers: { "Access-Control-Allow-Origin": "*" },
        });
      }
      if (/^\/announce\/[\w.-]+\.png$/.test(pathname)) {
        return route.fulfill({ path: `../web/public${pathname}` });
      }
    }
    if (origin !== app) return route.abort();
    if (pathname === "/api/rpc/devices") {
      return route.fulfill({ json: [{ name: "Sample mic", bluetooth: false, default: true }] });
    }
    if (pathname === "/api/rpc/serverModels") return route.fulfill({ json: {} });
    return route.continue();
  });

  const page = await context.newPage();
  await page.goto(app);
  const dialog = page.getByRole("dialog");
  await dialog.getByText(/Switch between English and Japanese/).waitFor();
  assert.ok(requested.includes("/en/changelog.md"));
  await dialog
    .getByRole("img")
    .first()
    .evaluate((el) => el.decode());
  await page.keyboard.press("Escape");
  await dialog.waitFor({ state: "hidden" });
  assert.notEqual((await rpc("settings")).settings.notesSeen, old.notesSeen);

  // 移行した DB の復旧を両方の言語で知らせる。案内を閉じても、辞書とマイク設定は残る。
  const restored = page.getByText("Restored a local backup", { exact: true });
  await restored.waitFor();
  await page.getByLabel("Interface language", { exact: true }).selectOption("ja");
  await page.getByText("この端末のバックアップから復元しました", { exact: true }).waitFor();
  await page.getByLabel("画面の言語", { exact: true }).selectOption("en");
  const notice = page.getByRole("alert").filter({ has: restored });
  await notice.getByRole("button", { name: "Dismiss" }).click();
  await restored.waitFor({ state: "detached" });
  const recovered = (await rpc("settings")).settings;
  assert.deepEqual(recovered.words, old.words);
  assert.equal(recovered.micLanguage, old.micLanguage);
  assert.equal(recovered.transcriptionEnabled, false);

  // キーボードからナビゲーションを飛ばして今の画面に移動できる。
  await page.getByRole("button", { name: "Skip to content" }).focus();
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => document.activeElement?.tagName === "MAIN");

  // Replay the first OBS connection. A preview iframe or a demo alone cannot finish setup.
  await rpc("updateSettings", { obsSeen: false, onboardingClosed: false });
  await page.getByRole("heading", { name: "Add captions to OBS" }).waitFor();
  assert.equal((await rpc("settings")).settings.obsSeen, false);
  const overlay = await context.newPage();
  await overlay.addInitScript(() => Object.defineProperty(window, "obsstudio", { value: {} }));
  await overlay.goto(`${app}/overlay/subtitles`);
  await page.getByRole("heading", { name: "Check your setup" }).waitFor();
  const preview = page.frameLocator("main iframe").first();
  const source = (code) => preview.locator(`li.caption p.source[lang="${code}"]`);
  const speak = page.getByRole("combobox", { name: "Speaking in", exact: true }).first();
  await source("en").waitFor();

  const drag = await page.getByText("Drag to OBS", { exact: true }).evaluate((node) => {
    const dataTransfer = new DataTransfer();
    node.dispatchEvent(new DragEvent("dragstart", { dataTransfer }));
    return dataTransfer.getData("text/uri-list");
  });
  const url = new URL(drag);
  assert.equal(url.pathname, "/overlay/subtitles");
  assert.equal(url.searchParams.get("layer-name"), "Deadlock Jimaku (Captions)");
  assert.equal(url.searchParams.get("layer-width"), "1000");
  assert.equal(url.searchParams.has("preview"), false);

  // The app and a narrow OBS dock should stay in sync in either direction.
  const dock = await context.newPage();
  await dock.setViewportSize({ width: 380, height: 720 });
  await dock.goto(app);
  const dockMic = dock.getByRole("combobox", { name: "Speaking in", exact: true }).first();
  await dockMic.waitFor();
  let refreshes = 0;
  page.on("request", (request) => {
    if (request.url().endsWith("/api/rpc/settings")) refreshes++;
  });
  await speak.selectOption("ja");
  await page.getByRole("button", { name: "Remove English translation" }).waitFor();
  await dock.getByRole("button", { name: "Remove English translation" }).waitFor();
  assert.equal(await dockMic.inputValue(), "ja");
  assert.equal(refreshes, 0);
  await dockMic.selectOption("en");
  await page.getByRole("button", { name: "Remove Japanese translation" }).waitFor();
  assert.equal(await speak.inputValue(), "en");
  assert.equal(refreshes, 1);
  await dock.close();
  const add = page.getByRole("combobox", { name: "Add translation", exact: true }).first();
  for (const [code, name] of [
    ["ru", "Russian"],
    ["es", "European Spanish"],
    ["de", "German"],
  ]) {
    await add.selectOption(code);
    await page.getByRole("button", { name: `Remove ${name} translation` }).waitFor();
  }
  assert.equal(await add.count(), 0);
  await preview.locator('p.translation[lang="de"]').waitFor();
  assert.equal(await preview.locator("li.caption p").count(), 5);
  await page.getByRole("button", { name: "Enlarge preview" }).click();
  const full = dialog.locator("iframe");
  await full.contentFrame().locator('p.translation[lang="de"]').waitFor();
  assert.equal(await full.contentFrame().locator("li.caption p").count(), 5);
  await dialog.getByRole("button", { name: "Actual size" }).click();
  await dialog.getByRole("button", { name: "Fit to window" }).waitFor();
  await page.waitForFunction(() => {
    const frame = document.querySelector('[role="dialog"] iframe');
    return frame && Math.abs(frame.getBoundingClientRect().width - 1000) < 1;
  });
  assert.equal(await overlay.locator("li.caption").count(), 0);
  await page.keyboard.press("Escape");
  await dialog.waitFor({ state: "hidden" });
  for (const name of ["Russian", "European Spanish", "German", "Japanese"]) {
    const button = page.getByRole("button", { name: `Remove ${name} translation` });
    await button.click();
    await button.waitFor({ state: "detached" });
  }
  const initialDocument = await preview.locator("body").elementHandle();
  for (const { code } of languages) {
    await speak.selectOption(code);
    await source(code).waitFor();
    assert.ok((await source(code).textContent()).trim().length > 0);
  }
  assert.equal(await initialDocument.evaluate((body) => body === document.body), true);
  assert.equal(await overlay.locator("li.caption").count(), 0);
  await speak.selectOption("en");
  await source("en").waitFor();
  await add.selectOption("ja");
  await preview.locator('p.translation[lang="ja"]').waitFor();
  await checkGlossary(page, overlay);
  await page.getByRole("button", { name: "Test in OBS" }).click();
  await overlay.locator('li.caption.enriched p.translation[lang="ja"]').waitFor();

  await checkLockedStorage(context);
  await checkCaptionOrder(context);
  assert.equal((await rpc("settings")).settings.onboardingClosed, false);
  await checkCaptionSession(context, page, overlay);
  await page.getByRole("navigation").getByText("Profiles").click();
  await page.getByPlaceholder("Your name").fill("Unsaved sample");
  await page.getByLabel("Interface language", { exact: true }).selectOption("ja");
  await page.getByRole("navigation").getByText("スタジオ").click();
  const brand = page.locator("aside").getByText("Deadlock字幕", { exact: true }).first();
  await brand.waitFor();
  assert.ok(
    await brand.evaluate((element) => {
      const rect = element.getBoundingClientRect();
      const parent = element.closest("aside").getBoundingClientRect();
      return (
        rect.height <= parseFloat(getComputedStyle(element).lineHeight) + 1 &&
        rect.right <= parent.right
      );
    }),
  );
  await page.getByRole("navigation").getByText("プロフィール").click();
  assert.equal(await page.getByPlaceholder("自分の名前").inputValue(), "Unsaved sample");
  await page.getByLabel("画面の言語", { exact: true }).selectOption("en");
  await page.getByLabel("Interface language", { exact: true }).waitFor();

  await page.setViewportSize({ width: 320, height: 640 });
  const nav = page.locator("header select").first();
  await nav.selectOption("words");
  await page.getByRole("button", { name: "How Deadlock mode works" }).click();
  const help = page.getByRole("dialog");
  await help.getByText("Speech recognition").filter({ visible: true }).waitFor();
  assert.ok(
    await help.evaluate((el) => el.scrollWidth <= el.clientWidth && el.clientHeight < innerHeight),
  );
  await page.keyboard.press("Escape");
  await help.waitFor({ state: "hidden" });
  await nav.selectOption("home");
  await speak.waitFor();
  assert.equal(await page.evaluate(() => document.body.scrollWidth), 320);
  await checkIconContours(context);
  await checkItemSizing(context);
  await checkRank(context, old.rankStyle);
  assert.deepEqual(errors, []);
  console.log(
    `Upgrade, database recovery, first OBS setup, language controls, ${languages.length} previews, glossary, OBS source, draft, narrow layout, icon contours, item and rank sizing passed.`,
  );
} finally {
  await browser.close();
}
