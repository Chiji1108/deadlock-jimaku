import { beforeEach, expect, test, vi } from "vitest";
import { api } from "../lib/api";
import { panel, type FontTarget } from "./panel.svelte";
import { addFontFaces, fontWeights } from "../lib/overlay-fonts";
import type { FontEntry } from "../generated/FontEntry";
import type { SettingsView } from "../generated/SettingsView";
import { BEST, BETA, CHROME } from "../lib/engines";

vi.mock("../lib/overlay-fonts", () => ({ addFontFaces: vi.fn(), fontWeights: vi.fn() }));
vi.mock("../lib/ws", () => ({ connect: vi.fn(() => Object.assign(() => {}, { send: () => {} })) }));

const pc = (...families: string[]): FontEntry[] =>
  families.map((family) => ({ family, downloaded: false }));

beforeEach(() => {
  panel.fonts = "loading";
  vi.restoreAllMocks();
});

function pendingFonts() {
  let resolve!: (fonts: FontEntry[]) => void;
  const pending = new Promise<FontEntry[]>((r) => (resolve = r));
  const fonts = vi.spyOn(api, "fonts").mockReturnValue(pending);
  return { fonts, resolve };
}

test("読み直しの間は前の一覧を出したままで、届いたら入れ替える", async () => {
  panel.fonts = pc("Old");
  const { resolve } = pendingFonts();
  const loading = panel.loadFonts();
  expect(panel.fonts).toEqual(pc("Old"));
  resolve(pc("New", "Old"));
  await loading;
  expect(panel.fonts).toEqual(pc("New", "Old"));
});

test("開いたあとに増えたフォントだけ読み込む", async () => {
  const add = vi.mocked(addFontFaces);
  add.mockClear();
  vi.spyOn(api, "fonts").mockResolvedValue(pc("Old"));
  await panel.loadFonts();
  await panel.loadFonts();
  expect(add).not.toHaveBeenCalled();

  vi.spyOn(api, "fonts").mockResolvedValue(pc("Installed", "Old"));
  await panel.loadFonts();
  await panel.loadFonts();
  expect(add.mock.calls).toEqual([["Installed"]]);
});

const freshPanel = () => new (panel.constructor as new () => typeof panel)();

const offered = { family: "Jua", languages: ["ko"], sizeBytes: 100, downloaded: false };
const saved = { family: "Jua", languages: ["ko"], downloaded: true };

const KO: FontTarget = { kind: "subtitle", language: "ko" };

function withFonts(fonts: Record<string, string>) {
  const languages = Object.fromEntries(
    Object.entries(fonts).map(([lang, font]) => [lang, { font }]),
  );
  const view = { settings: { subtitleStyle: { languages } } } as unknown as SettingsView;
  const next = freshPanel();
  next.view = view;
  const update = vi.spyOn(next, "update").mockResolvedValue(true);
  return { next, update };
}

const never = () => new Promise<never>(() => {});

test("操作パネルを開いたときに一覧を読む（あとで入れたフォントを最初の一覧に入れない）", () => {
  const fresh = freshPanel();
  for (const name of ["settings", "languages", "devices"] as const)
    vi.spyOn(api, name).mockImplementation(never);
  const fonts = vi.spyOn(api, "fonts").mockImplementation(never);
  vi.stubGlobal("window", new EventTarget());
  const stop = fresh.start();
  expect(fonts).toHaveBeenCalledTimes(1);
  stop();
  vi.unstubAllGlobals();
});

test("操作パネルに戻ったら、マイクの一覧を読み直す（あとからつないだイヤホンを拾う）", () => {
  const fresh = freshPanel();
  for (const name of ["settings", "languages", "fonts"] as const)
    vi.spyOn(api, name).mockImplementation(never);
  const devices = vi.spyOn(api, "devices").mockImplementation(never);
  const window = new EventTarget();
  vi.stubGlobal("window", window);
  const stop = fresh.start();
  window.dispatchEvent(new Event("focus"));
  expect(devices).toHaveBeenCalledTimes(2);
  stop();
  window.dispatchEvent(new Event("focus"));
  expect(devices).toHaveBeenCalledTimes(2);
  vi.unstubAllGlobals();
});

test("最初の一覧では、PC にないダウンロード済みのフォントだけ読み込む", async () => {
  const add = vi.mocked(addFontFaces);
  const fresh = freshPanel();
  add.mockClear();
  const onPc = { family: "Gaegu", languages: ["ko"], downloaded: false };
  vi.spyOn(api, "fonts").mockResolvedValue([saved, onPc, ...pc("Old")]);
  await fresh.loadFonts();
  expect(add.mock.calls).toEqual([["Jua"]]);
});

test("Google Fonts のフォントは、取得して初めて読み込み、その言語に適用する", async () => {
  const add = vi.mocked(addFontFaces);
  const { next, update } = withFonts({});
  add.mockClear();
  vi.spyOn(api, "fonts").mockResolvedValue([offered, ...pc("Old")]);
  await next.loadFonts();
  expect(add).not.toHaveBeenCalled();

  vi.spyOn(api, "downloadFont").mockResolvedValue();
  vi.spyOn(api, "fonts").mockResolvedValue([saved, ...pc("Old")]);
  await next.downloadFont("Jua", KO);
  expect(add.mock.calls).toEqual([["Jua"]]);
  expect(update).toHaveBeenCalledWith({
    subtitleStyle: { languages: { ko: { font: "Jua" } } },
  });
});

test("ダウンロードの間は進行中の印があり、終われば外れる", async () => {
  const { next } = withFonts({});
  let finish!: () => void;
  vi.spyOn(api, "downloadFont").mockReturnValue(new Promise((r) => (finish = r)));
  vi.spyOn(api, "fonts").mockResolvedValue([saved]);
  const download = next.downloadFont("Jua", KO);
  expect(next.downloadingFonts.has("Jua")).toBe(true);
  finish();
  await download;
  expect(next.downloadingFonts.has("Jua")).toBe(false);
});

test("ダウンロードを待つ間に選び直したフォントは上書きしない", async () => {
  const { next, update } = withFonts({});
  let finish!: () => void;
  vi.spyOn(api, "downloadFont").mockReturnValue(new Promise((r) => (finish = r)));
  vi.spyOn(api, "fonts").mockResolvedValue([saved]);
  const download = next.downloadFont("Jua", KO);
  next.settings!.subtitleStyle.languages.ko = {
    font: "Gaegu",
    weight: null,
    letterSpacing: null,
    size: null,
  };
  finish();
  await download;
  expect(update).not.toHaveBeenCalled();
});

test("ランクのフォントを取得したら、ランクにだけ適用する", async () => {
  const { next, update } = withFonts({});
  vi.spyOn(api, "downloadFont").mockResolvedValue();
  vi.spyOn(api, "fonts").mockResolvedValue([saved]);
  await next.downloadFont("Jua", { kind: "rank" });
  expect(update).toHaveBeenCalledWith({ rankStyle: { font: "Jua" } });
});

test("失敗したダウンロードは適用せず、印を外す", async () => {
  const { next, update } = withFonts({});
  vi.spyOn(api, "downloadFont").mockRejectedValue(new Error("boom"));
  await next.downloadFont("Jua", KO);
  expect(update).not.toHaveBeenCalled();
  expect(next.downloadingFonts.has("Jua")).toBe(false);
});

test("読み込みの途中で終わったダウンロードは、その読み込みのあとに読み直して反映する", async () => {
  const { next } = withFonts({});
  const { fonts, resolve } = pendingFonts();
  const running = next.loadFonts();
  vi.spyOn(api, "downloadFont").mockResolvedValue();
  const download = next.downloadFont("Jua", KO);
  await vi.waitFor(() => expect(api.downloadFont).toHaveBeenCalled());
  await Promise.resolve();

  fonts.mockResolvedValue([saved]);
  resolve([offered]);
  await running;
  await download;
  expect(fonts).toHaveBeenCalledTimes(2);
  expect(next.fonts).toEqual([saved]);
});

test("読み直しに失敗したら前の一覧を残す", async () => {
  panel.fonts = pc("Old");
  vi.spyOn(api, "fonts").mockRejectedValue(new Error("boom"));
  await panel.loadFonts();
  expect(panel.fonts).toEqual(pc("Old"));
});

test("一覧がないときの失敗は、次に読めれば直る", async () => {
  const fonts = vi.spyOn(api, "fonts").mockRejectedValueOnce(new Error("boom"));
  await panel.loadFonts();
  expect(panel.fonts).toBe("failed");
  fonts.mockResolvedValueOnce(pc("New"));
  await panel.loadFonts();
  expect(panel.fonts).toEqual(pc("New"));
});

test("読んでいる間に呼んでも 1 回しか読まず、終われば次を読める", async () => {
  const { fonts, resolve } = pendingFonts();
  const first = panel.loadFonts();
  const second = panel.loadFonts();
  expect(fonts).toHaveBeenCalledTimes(1);
  resolve(pc("A"));
  await Promise.all([first, second]);
  fonts.mockResolvedValue(pc("A", "B"));
  await panel.loadFonts();
  expect(fonts).toHaveBeenCalledTimes(2);
  expect(panel.fonts).toEqual(pc("A", "B"));
});

test("太さは 1 回だけ読み、読めなければ覚えずに読み直す", async () => {
  const read = vi.mocked(fontWeights);
  read.mockReset();
  const fresh = freshPanel();
  let fail!: (reason: Error) => void;
  read.mockReturnValueOnce(new Promise((_, reject) => (fail = reject)));
  const first = fresh.loadWeights("Jua");
  void fresh.loadWeights("Jua");
  expect(read).toHaveBeenCalledTimes(1);
  fail(new Error("offline"));
  await first;
  expect(fresh.weights.has("Jua")).toBe(false);

  read.mockResolvedValueOnce([400]);
  await fresh.loadWeights("Jua");
  await fresh.loadWeights("Jua");
  expect(fresh.weights.get("Jua")).toEqual([400]);
  expect(read).toHaveBeenCalledTimes(2);
});

test.each([
  ["chrome", "missing", "missing", []],
  ["gptTranscribe", "missing", "missing", ["openai"]],
  ["gptTranscribe", "saved", "missing", []],
  ["grokVoiceTranscribe", "missing", "missing", ["xai"]],
  ["grokVoiceTranscribe", "saved", "missing", ["xai"]],
  ["grokVoiceTranscribe", "missing", "saved", []],
] as const)(
  "キーの案内: 確定の文字起こし %s、OpenAI %s、xAI %s → %j",
  (transcription, openai, xai, missing) => {
    const fresh = freshPanel();
    fresh.view = {
      settings: { engines: { ...CHROME, transcription } },
      keys: { openai: { state: openai }, beta: { state: "saved" }, xai: { state: xai } },
    } as unknown as SettingsView;
    expect(fresh.missingKeys).toEqual(missing);
    expect(fresh.needsKey).toBe(missing.length > 0);
  },
);

test("Grok と Terra なら、xAI と OpenAI の鍵が要る", () => {
  const fresh = freshPanel();
  fresh.view = {
    settings: {
      engines: { ...CHROME, transcription: "grokVoiceTranscribe", translation: "gpt61Terra" },
    },
    keys: { openai: { state: "missing" }, beta: { state: "missing" }, xai: { state: "missing" } },
  } as unknown as SettingsView;
  expect(fresh.missingKeys).toEqual(["openai", "xai"]);
});

test("ベータのコードは、会社のキーの代わりにならない", () => {
  const fresh = freshPanel();
  // 用語は Jev、翻訳は Qwen を名指し（自分のキーで使う）
  const engines = { ...CHROME, terms: "jev", translation: "qwenMtFlash" };
  const view = (qwen: string) =>
    ({
      settings: { engines },
      running: engines,
      keys: { ...betaKeys("saved"), qwen: { state: qwen } },
    }) as unknown as SettingsView;
  fresh.view = view("missing");
  expect(fresh.missingKeys).toEqual(["qwen", "typesafe"]);
  expect(fresh.viaServer).toBe(false);
  fresh.view = view("saved");
  expect(fresh.missingKeys).toEqual(["typesafe"]);
});

test("サーバーに頼むモードは、会社のキーが要らない", () => {
  const fresh = freshPanel();
  for (const beta of ["missing", "saved"]) {
    fresh.view = {
      settings: { engines: BETA },
      running: BETA,
      keys: betaKeys(beta),
    } as unknown as SettingsView;
    expect(fresh.missingKeys).toEqual([]);
    expect(fresh.viaServer).toBe(true);
  }
});

/** `running` は、今の字幕を作っている工程（断られている間は、設定と違う） */
const engineView = (engines: unknown, savedProviders: string[], running: unknown = engines) => {
  const state = (name: string) => ({ state: savedProviders.includes(name) ? "saved" : "missing" });
  const names = ["openai", "beta", "xai", "qwen", "openrouter", "typesafe"];
  const keys = Object.fromEntries(names.map((name) => [name, state(name)]));
  return { settings: { engines }, running, keys } as unknown as SettingsView;
};

test("起動してからの料金は、自分のキーで払う分があるときだけ出す", () => {
  const fresh = freshPanel();
  // 無料のモードと、サーバーに頼むだけのモードは出さない。自分のキーを入れていても、使わない
  fresh.view = engineView(CHROME, ["beta"]);
  expect(fresh.pays).toBe(false);
  fresh.view = engineView(BETA, ["beta"]);
  expect(fresh.pays).toBe(false);
  fresh.view = engineView(BETA, ["beta", "qwen", "openrouter"]);
  expect(fresh.pays).toBe(false);
  expect(fresh.viaServer).toBe(true);
  // コードで断られて、自分のキーで続けている間は、自分で払う。Chrome の作り方で続けている間は、払わない
  const own = {
    ...BETA,
    transcription: "qwenAudio",
    terms: "pplxDecider",
    translation: "hyMt2",
    furigana: "decider",
  };
  fresh.view = engineView(BETA, ["beta", "qwen", "openrouter"], own);
  expect(fresh.pays).toBe(true);
  expect(fresh.viaServer).toBe(false);
  fresh.view = engineView(BETA, ["beta"], CHROME);
  expect(fresh.pays).toBe(false);
  expect(fresh.viaServer).toBe(false);
  // 会社を名指しした工程（Jev）は、自分のキー
  fresh.view = engineView({ ...BETA, terms: "jev" }, ["beta", "typesafe"]);
  expect(fresh.pays).toBe(true);
  fresh.view = engineView(BEST, ["beta", "openai"]);
  expect(fresh.pays).toBe(true);
});

test("設定が届く前はキーの案内を出さない", () => {
  expect(freshPanel().needsKey).toBe(false);
});

const betaKeys = (beta: string) => ({
  openai: { state: "missing" },
  beta: { state: beta },
  xai: { state: "missing" },
  qwen: { state: "missing" },
  openrouter: { state: "missing" },
  typesafe: { state: "missing" },
});

test("ベータのコードが要るモードは、同意してからコードをもらって変える", async () => {
  const fresh = freshPanel();
  fresh.view = { settings: { engines: CHROME }, keys: betaKeys("missing") } as never;
  const update = vi.spyOn(fresh, "update").mockResolvedValue(true);
  const join = vi.spyOn(api, "joinBeta").mockResolvedValue({ Ok: { state: "active" } });
  await fresh.chooseMode(BETA);
  expect(fresh.betaOffer).toEqual(BETA);
  expect(join).not.toHaveBeenCalled();
  expect(update).not.toHaveBeenCalled();
  expect(await fresh.acceptBeta()).toBe(true);
  expect(join).toHaveBeenCalledTimes(1);
  expect(update).toHaveBeenCalledWith({ engines: BETA });
  expect(fresh.betaOffer).toBeUndefined();
});

test("ベータのコードをもらえなければ、モードを変えない", async () => {
  const fresh = freshPanel();
  fresh.view = { settings: { engines: CHROME }, keys: betaKeys("missing") } as never;
  const update = vi.spyOn(fresh, "update").mockResolvedValue(true);
  vi.spyOn(api, "joinBeta").mockResolvedValue({ Err: { error: "closed" } });
  await fresh.chooseMode(BETA);
  expect(await fresh.acceptBeta()).toBe(false);
  expect(update).not.toHaveBeenCalled();
  expect(fresh.betaOffer).toEqual(BETA);
});

test("登録後の保存失敗と再試行は、ダイアログ内で完結する", async () => {
  const fresh = freshPanel();
  fresh.view = { settings: { engines: CHROME }, keys: betaKeys("missing") } as never;
  const update = vi.spyOn(fresh, "update").mockResolvedValueOnce(false).mockResolvedValueOnce(true);
  const join = vi
    .spyOn(api, "joinBeta")
    .mockRejectedValueOnce(new Error("offline"))
    .mockResolvedValue({ Ok: { state: "active" } });
  await fresh.chooseMode(BETA);
  expect(await fresh.acceptBeta()).toBe(false);
  expect(fresh.betaProblem).toBe("offline");
  expect(update).not.toHaveBeenCalled();
  fresh.dismissBeta();
  expect(fresh.betaProblem).toBeUndefined();
  await fresh.chooseMode(BETA);
  expect(await fresh.acceptBeta()).toBe(false);
  expect(fresh.betaProblem).toBeTruthy();
  expect(fresh.betaOffer).toEqual(BETA);
  expect(await fresh.acceptBeta()).toBe(true);
  expect(fresh.betaOffer).toBeUndefined();
  expect(fresh.betaProblem).toBeUndefined();
  expect(join).toHaveBeenCalledTimes(3);
  expect(update).toHaveBeenCalledTimes(2);
});

test("翻訳だけをサーバーに頼むときも、同意してからコードをもらう（会社のキーでは代わりにならない）", async () => {
  const fresh = freshPanel();
  const server = { ...CHROME, translation: "server" } as const;
  // 自分のキーが全部あっても、サーバーの仕事にはコードが要る
  const keys = Object.fromEntries(
    Object.keys(betaKeys("missing")).map((k) => [k, { state: "saved" }]),
  );
  fresh.view = {
    settings: { engines: CHROME },
    keys: { ...keys, beta: { state: "missing" } },
  } as never;
  const update = vi.spyOn(fresh, "update").mockResolvedValue(true);
  await fresh.chooseMode(server);
  expect(fresh.betaOffer).toEqual(server);
  expect(update).not.toHaveBeenCalled();
});

test("ベータのコードがあるか、要らないモードは、聞かずに変える", async () => {
  const fresh = freshPanel();
  const update = vi.spyOn(fresh, "update").mockResolvedValue(true);
  fresh.view = { settings: { engines: CHROME }, keys: betaKeys("saved") } as never;
  await fresh.chooseMode(BETA);
  fresh.view = { settings: { engines: BETA }, keys: betaKeys("missing") } as never;
  await fresh.chooseMode(CHROME);
  expect(update.mock.calls).toEqual([[{ engines: BETA }], [{ engines: CHROME }]]);
  expect(fresh.betaOffer).toBeUndefined();
});

test("字幕に使うマイクは、選んだもの。選んでいなければ OS の既定のマイク", () => {
  const next = freshPanel();
  next.devices = [
    { name: "AirPods", bluetooth: true, default: true },
    { name: "Yeti", bluetooth: false, default: false },
  ];
  const choose = (micDevice: string | null) =>
    (next.view = { settings: { micDevice } } as unknown as SettingsView);
  choose(null);
  expect(next.mic?.bluetooth).toBe(true);
  choose("Yeti");
  expect(next.mic?.bluetooth).toBe(false);
  choose("もうないマイク");
  expect(next.mic).toBeUndefined();
});

test("Chrome が開いたマイクは、Chrome のラベルから見つける。Bluetooth なら、アプリのマイクが違っても拾う", () => {
  const next = freshPanel();
  next.view = { settings: { micDevice: "Yeti" } } as unknown as SettingsView;
  next.devices = [
    { name: "AirPods", bluetooth: true, default: true },
    { name: "Yeti", bluetooth: false, default: false },
  ];
  expect(next.bluetoothMic).toBe(false);

  next.chromeMic = { label: "AirPods (Bluetooth)", insteadOf: "Yeti" };
  expect(next.chromeHears?.name).toBe("AirPods");
  expect(next.bluetoothMic).toBe(true);
  expect(next.chromeMissed).toBe("Yeti");

  // 戻った先の Chrome の既定が、同じマイクだった
  next.chromeMic = { label: "Yeti (b58e:9e84)", insteadOf: "Yeti" };
  expect(next.chromeMissed).toBeUndefined();

  next.chromeMic = { label: "Yeti (b58e:9e84)", insteadOf: null };
  expect(next.bluetoothMic).toBe(false);

  next.chromeMic = { label: "知らないマイク", insteadOf: null };
  expect(next.chromeHears).toBeUndefined();
  expect(next.bluetoothMic).toBe(false);
  expect(next.chromeMissed).toBeUndefined();
});

test("「音が届いていません」は、始めてから一度も音が来ていないときだけ。音が来たあとの無音は数えない", async () => {
  vi.useFakeTimers();
  try {
    const next = freshPanel();
    next.view = {
      settings: { transcriptionEnabled: true },
      running: BEST,
    } as unknown as SettingsView;
    // 0.5 秒おきにレベルが届く
    const hear = (db: number, seconds: number) => {
      for (let i = 0; i < seconds * 2; i++) {
        vi.advanceTimersByTime(500);
        next["onMessage"]({ type: "audio.level", db });
        next.now = Date.now();
      }
    };
    hear(-90, 4);
    expect(next.silent).toBe(false);
    hear(-90, 2);
    expect(next.silent).toBe(true);

    hear(-30, 1);
    expect(next.silent).toBe(false);
    // ノイズを消すマイクで黙っている
    hear(-90, 30);
    expect(next.silent).toBe(false);

    // 張り直しで途切れたあとは、届き直してから数え直す
    vi.advanceTimersByTime(3000);
    hear(-90, 6);
    expect(next.silent).toBe(true);

    // マイクを替えたら、間が空かなくても数え直す
    hear(-30, 1);
    const view = next.view;
    vi.spyOn(api, "updateSettings").mockResolvedValue(view!);
    await next.update({ micDevice: "音の来ないマイク" });
    hear(-90, 6);
    expect(next.silent).toBe(true);
  } finally {
    vi.useRealTimers();
  }
});

test("続けて一覧を変えても、前の変更が届いてから次を作るので、上書きしない", async () => {
  const next = freshPanel();
  next.view = { settings: { wordsOff: [] } } as unknown as SettingsView;
  // サーバーの代わり: 届いた変更を、少し遅れて返す
  const sent = vi.spyOn(api, "updateSettings").mockImplementation(async (patch) => {
    await new Promise((r) => setTimeout(r, 5));
    return { settings: { ...next.settings, ...patch } } as unknown as SettingsView;
  });
  const off = (reference: string) =>
    next.update(({ wordsOff }) => ({ wordsOff: [...wordsOff, reference] }));
  await Promise.all([off("a"), off("b")]);
  expect(sent.mock.calls.map(([patch]) => patch.wordsOff)).toEqual([["a"], ["a", "b"]]);
  expect(next.settings?.wordsOff).toEqual(["a", "b"]);
});

test("保存に失敗しても、次の変更は送る", async () => {
  const next = freshPanel();
  next.view = { settings: { wordsOff: [] } } as unknown as SettingsView;
  vi.spyOn(api, "updateSettings")
    .mockRejectedValueOnce(new Error("届かない"))
    .mockImplementation(async (patch) => ({ settings: patch }) as unknown as SettingsView);
  const [first, second] = await Promise.all([
    next.update({ wordsOff: ["a"] }),
    next.update({ wordsOff: ["b"] }),
  ]);
  expect([first, second]).toEqual([false, true]);
  expect(next.settings?.wordsOff).toEqual(["b"]);
});

test("以前の利用情報を復元できなければ無料ベータを勝手に有効にしない", async () => {
  const fresh = freshPanel();
  fresh.view = { settings: { engines: CHROME }, keys: betaKeys("missing") } as never;
  const update = vi.spyOn(fresh, "update").mockResolvedValue(true);
  const join = vi.spyOn(api, "joinBeta");
  for (const state of ["revoked", "unknown", "limit", "outdated", "none"] as const) {
    join.mockResolvedValueOnce({ Ok: { state } });
    await fresh.chooseMode(BETA);
    expect(await fresh.acceptBeta()).toBe(false);
    expect(fresh.betaOffer).toEqual(BETA);
  }
  for (const error of ["recovery", "busy", "revoked"] as const) {
    join.mockResolvedValueOnce({ Err: { error } });
    expect(await fresh.acceptBeta()).toBe(false);
  }
  expect(update).not.toHaveBeenCalled();
});

test("資格情報がロック中の確認操作は新規の利用に同意した扱いにしない", async () => {
  const fresh = freshPanel();
  fresh.view = { settings: { engines: CHROME }, keys: betaKeys("unreadable") } as never;
  const refresh = vi.spyOn(fresh, "refreshSettings").mockResolvedValue(undefined);
  const join = vi.spyOn(api, "joinBeta");
  await fresh.chooseMode(BETA);
  expect(await fresh.acceptBeta()).toBe(false);
  expect(refresh).toHaveBeenCalledTimes(1);
  expect(join).not.toHaveBeenCalled();
  expect(fresh.betaOffer).toEqual(BETA);
});
