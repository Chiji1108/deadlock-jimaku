import { helper } from "./helper-messages";
import { ui } from "../lib/locale.svelte";
// Chrome の音声認識と翻訳（Web Speech API と Translator API）。音声は Google に送られ、翻訳は端末の中で動く

import { namedAlike } from "../lib/mic-names";

export type Availability = "unavailable" | "downloadable" | "downloading" | "available";

interface Alternative {
  transcript: string;
}
interface Result {
  isFinal: boolean;
  0: Alternative;
}
interface ResultEvent {
  resultIndex: number;
  results: { length: number; [index: number]: Result };
}
interface Recognizer {
  lang: string;
  continuous: boolean;
  interimResults: boolean;
  onstart: () => void;
  onaudiostart: () => void;
  onresult: (event: ResultEvent) => void;
  addEventListener(type: "error", listener: (event: { error: string }) => void): void;
  onend: () => void;
  start(track?: MediaStreamTrack): void;
  stop(): void;
  abort(): void;
}
interface RecognizerClass {
  new (): Recognizer;
}
interface Pair {
  sourceLanguage: string;
  targetLanguage: string;
}
export interface Translator {
  translate(text: string): Promise<string>;
  destroy?(): void;
}
interface Monitor {
  addEventListener(type: "downloadprogress", on: (event: { loaded: number }) => void): void;
}
interface TranslatorClass {
  availability(pair: Pair): Promise<Availability>;
  create(options: Pair & { monitor?(monitor: Monitor): void }): Promise<Translator>;
}

/** 続けても直らないエラー。それ以外は認識を始め直す */
const FATAL = new Set(["not-allowed", "service-not-allowed", "language-not-supported"]);
/** ふだんの終わり方。問題として数えない */
const EXPECTED = new Set(["no-speech", "aborted"]);
/** すぐ終わり続けるときに、聞き直しを連打しない。短い発話のあとの声を落とさないよう短くする */
const MIN_RESTART_MS = 100;
/** エラーが続くときの聞き直しの間隔の元。翻訳のモデルの作り直しの待ちにも使う */
const RETRY_MS = 1000;
const CREATE_ATTEMPTS = 3;
/** エラーが続く間の始め直しの間隔の上限。直ればこの時間のうちに再開する */
const MAX_RETRY_MS = 15_000;
/** 続けて失敗したら知らせる */
const TROUBLE_FAILURES = 3;
/** 始めてから `onstart` が来るまでの時間。これを過ぎたら止まったとみなして作り直す */
const START_MS = 8000;
/** 動き始めてから、この時間なにも届かなければ止まったとみなして作り直す。
 * `continuous` の認識は黙っている間なにも届かないことがあるので長くする */
const STALL_MS = 90_000;
/** マイクのトラックに音が来ているのに結果が来ないまま、この回数作り直したら既定のマイクに戻す。
 * 受け付けても黙って動かない環境がある。黙っているだけなら数えない */
const SILENT_TRACK_LIMIT = 2;
/** トラックの音を見る間隔と、音が来ているとみなす振幅（-40 dBFS。部屋の雑音は数えない） */
const SOUND_CHECK_MS = 250;
const SOUND_LEVEL = 0.01;
/** 通信のエラーが出ずにこの時間続いたら、回線が戻ったとみなす（黙っていると結果が届かない） */
const STABLE_MS = 5000;
/** `start(track)` が使える Chrome の版 */
const TRACK_CHROME = 135;
/** 「既定」「通信」のデバイス ID。本物のマイクの別名で、接頭辞は Chrome の言語で変わるので ID で除く */
const MIC_ALIASES = new Set(["default", "communications"]);

const recognition = () => {
  const { SpeechRecognition, webkitSpeechRecognition } = window as unknown as {
    SpeechRecognition?: RecognizerClass;
    webkitSpeechRecognition?: RecognizerClass;
  };
  return SpeechRecognition ?? webkitSpeechRecognition;
};

const translatorApi = () => (window as unknown as { Translator?: TranslatorClass }).Translator;

const chromeBrand = () => {
  const { userAgentData } = navigator as unknown as {
    userAgentData?: { brands: { brand: string; version: string }[] };
  };
  return userAgentData?.brands.find((b) => b.brand === "Google Chrome");
};

/** Google Chrome か。Edge や WebView2 は音声の送り先が違い、認識も失敗することがある */
export function supported() {
  return !!recognition() && !!chromeBrand();
}

/** `ja` を認識に渡す形（`ja-JP`）にする */
const speechTag = (lang: string) => {
  const { language, region } = new Intl.Locale(lang).maximize();
  return `${language}-${region}`;
};

const pairs = (lang: string, targets: string[]) =>
  targets.map((targetLanguage) => ({ sourceLanguage: lang, targetLanguage }));

/** 使えるか。downloadable はダウンロードすれば使える（クリックの中で `prepare` する）。
 * `targets` は訳せる言語だけに絞る（訳せない言語があっても、ほかの言語で字幕は出せる） */
export async function availability(
  lang: string,
  targets: string[],
): Promise<{ state: Availability; targets: string[] }> {
  if (!recognition()) return { state: "unavailable", targets: [] };
  const api = translatorApi();
  if (!api || targets.length === 0) return { state: "available", targets: [] };
  const translation = await Promise.all(
    pairs(lang, targets).map(async (pair) => {
      // 1 つの言語で例外になっても、音声認識やほかの言語の翻訳を止めない。
      try {
        return await api.availability(pair);
      } catch {
        return "unavailable";
      }
    }),
  );
  const ready = translation.every((a) => a === "available" || a === "unavailable");
  return {
    state: ready ? "available" : "downloadable",
    targets: targets.filter((_, i) => translation[i] !== "unavailable"),
  };
}

/** 初回はモデルの準備中に失敗することがあるので、少し待って作り直す */
async function create(
  pair: Pair,
  onProgress: (loaded: number) => void,
  attempts = CREATE_ATTEMPTS,
): Promise<Translator> {
  const monitor = (m: Monitor) =>
    m.addEventListener("downloadprogress", ({ loaded }) => onProgress(loaded));
  try {
    return await translatorApi()!.create({ ...pair, monitor });
  } catch (e) {
    if (attempts <= 1) throw e;
    await new Promise((resolve) => setTimeout(resolve, RETRY_MS));
    return create(pair, onProgress, attempts - 1);
  }
}

/** 翻訳モデルを入れる。ダウンロードにはクリックが要る。`onProgress` は 0〜1 */
export async function prepare(
  lang: string,
  targets: string[],
  onProgress: (loaded: number) => void,
): Promise<Map<string, Translator>> {
  const created = new Map<string, Translator>();
  for (const pair of pairs(lang, targets)) {
    // 対応確認のあと、モデルを取得できなかった言語だけを省く。
    const translator = await create(pair, onProgress).catch(() => undefined);
    if (translator) created.set(pair.targetLanguage, translator);
  }
  return created;
}

/** マイクを使えない理由 */
export type MicProblem =
  | { type: "missing" }
  | { type: "unopenable"; error: string }
  | { type: "silent" }
  | { type: "ended" }
  | { type: "oldChrome"; version: number };

/** 使えないマイクと、その理由 */
export interface MicTrouble {
  name: string;
  problem: MicProblem;
}

const micReason = ({ name, problem }: MicTrouble) => {
  switch (problem.type) {
    case "missing":
      return helper[ui.locale].missing(name);
    case "unopenable":
      return helper[ui.locale].cannotOpen(name, problem.error);
    case "silent":
      return helper[ui.locale].noAudio(name);
    case "ended":
      return helper[ui.locale].lost(name);
    case "oldChrome":
      return helper[ui.locale].version(problem.version, name, TRACK_CHROME);
  }
};

/** 理由と、代わりに使っているマイクを知らせる文。`using` がなければ Chrome の既定（OS の既定のマイク） */
export function micNotice(trouble: MicTrouble, using?: string) {
  const reason = micReason(trouble);
  return using
    ? helper[ui.locale].using(reason, using)
    : helper[ui.locale].usingDefault(reason, trouble.name);
}

const realMics = (inputs: MediaDeviceInfo[]) =>
  inputs.filter((d) => d.deviceId && !MIC_ALIASES.has(d.deviceId));

/** アプリのマイクの名前に当たるデバイスを返す。同じ名前が複数なら見分けられない（アプリも先頭のものを開く） */
export const findMics = (inputs: MediaDeviceInfo[], name: string) =>
  namedAlike(realMics(inputs), (d) => [d.label, name]);

const openAudio = (audio: MediaStreamConstraints["audio"]) =>
  navigator.mediaDevices.getUserMedia({ audio });
const stopStream = (stream: MediaStream) => stream.getTracks().forEach((track) => track.stop());
const audioInputs = async () =>
  (await navigator.mediaDevices.enumerateDevices()).filter((d) => d.kind === "audioinput");

/** マイクの確認がまだ出ていない。出すと、利用者が答えるまで `getUserMedia` は返らない */
export async function micUnanswered() {
  const { state } = await navigator.permissions.query({ name: "microphone" as PermissionName });
  return state === "prompt";
}

/** マイクの一覧。許可のあとにしかラベルを読めないので、まだならここで許可を聞く。
 * 開いたマイクはここで閉じる */
async function readableInputs() {
  const inputs = await audioInputs();
  if (inputs.some((d) => d.label)) return inputs;
  const asking = await openAudio(true);
  try {
    return await audioInputs();
  } finally {
    stopStream(asking);
  }
}

/** ストリームの音を見張る。`heard` は前に聞いてから音が来たか。
 * ページの音声が動いていなければ分からないので、来たとみなす */
function watchSound(stream: MediaStream) {
  const context = new AudioContext();
  const analyser = context.createAnalyser();
  context.createMediaStreamSource(stream).connect(analyser);
  const samples = new Float32Array(analyser.fftSize);
  let sound = false;
  const timer = setInterval(() => {
    analyser.getFloatTimeDomainData(samples);
    sound ||= samples.some((sample) => Math.abs(sample) > SOUND_LEVEL);
  }, SOUND_CHECK_MS);
  return {
    heard() {
      const heard = sound || context.state !== "running";
      sound = false;
      return heard;
    },
    close() {
      clearInterval(timer);
      void context.close();
    },
  };
}

/** Chrome のウィンドウで選べるマイク */
export interface MicChoice {
  deviceId: string;
  label: string;
}

/** ウィンドウで Chrome の既定のマイクを選んだ印。ほかのマイクの `deviceId` は空にならない */
export const DEFAULT_MIC: MicChoice = { deviceId: "", label: "" };

const CHOSEN_MIC = "chosenMic";

/** ウィンドウで選んだマイク。アプリのマイクを変えたら使わない。読めなければ選択なしとして続ける */
export function chosenMic(name?: string | null): MicChoice | undefined {
  try {
    const saved = JSON.parse(localStorage.getItem(CHOSEN_MIC) ?? "null") as
      | (MicChoice & { name: string })
      | null;
    if (saved?.name !== name) return undefined;
    const { deviceId, label } = saved ?? {};
    return typeof deviceId === "string" && typeof label === "string"
      ? { deviceId, label }
      : undefined;
  } catch {
    return undefined;
  }
}

/** 選んだマイクをこの Chrome の中にだけ覚える。`name` はアプリのマイク */
export function rememberMic(mic: MicChoice, name?: string | null) {
  localStorage.setItem(CHOSEN_MIC, JSON.stringify({ ...mic, name }));
}

export interface Microphone {
  /** 認識に渡すマイク。なければ Chrome の既定のマイクを使う */
  track?: MediaStreamTrack;
  heardSound?(): boolean;
  /** `track` のマイク */
  opened?: MicChoice;
  /** 使いたかったマイクを使えない理由 */
  trouble?: MicTrouble;
  /** 選べるマイク */
  choices: MicChoice[];
  /** 覚えていた選択。`DEFAULT_MIC` のこともある */
  chosen?: MicChoice;
  /** 選んだマイクを閉じて、既定のマイクを開く */
  useDefault(): Promise<void>;
  /** 今開いているマイクの、Chrome でのラベル */
  label(): string | undefined;
  release(): void;
}

/** マイクを開いたままにする。キャプチャ中のページは Chrome に凍結されない。
 * `name` があれば、`chosen`（ウィンドウで選んだマイク）、その名前のマイクの順に開き、`track` で返す。
 * どれも使えなければ `track` はなく、既定のマイクを開く。使いたかったマイクが使えなければ `trouble` で返す。
 * `log` は調べるための記録 */
export async function openMicrophone(
  name?: string | null,
  log: (line: string) => void = () => {},
  chosen?: MicChoice,
): Promise<Microphone> {
  let closeStream: (() => void) | undefined;
  let released = false;
  let opened: string | undefined;
  const label = () => opened;
  const close = () => {
    closeStream?.();
    closeStream = undefined;
  };
  const useDefault = async () => {
    close();
    const stream = await openAudio(true);
    opened = stream.getAudioTracks()[0]?.label;
    if (released) stopStream(stream);
    else closeStream = () => stopStream(stream);
  };
  const release = () => {
    released = true;
    close();
  };
  const fallBack = async (
    trouble?: MicTrouble,
    choices: MicChoice[] = [],
    remembered?: MicChoice,
  ) => {
    await useDefault();
    return { trouble, choices, chosen: remembered, useDefault, label, release };
  };

  if (!name) return fallBack();
  const version = Number(chromeBrand()?.version);
  if (version < TRACK_CHROME) {
    log(helper[ui.locale].noTrack(version));
    return fallBack({ name, problem: { type: "oldChrome", version } });
  }
  const inputs = await readableInputs();
  log(
    helper[ui.locale].chromeMics(
      inputs.map((d) => d.label || helper[ui.locale].unnamed).join(" / "),
    ),
  );
  const choices = realMics(inputs).map((device) => ({
    deviceId: device.deviceId,
    label: device.label,
  }));
  if (chosen?.deviceId === DEFAULT_MIC.deviceId) return fallBack(undefined, choices, chosen);
  const remembered =
    choices.find((d) => d.deviceId === chosen?.deviceId) ??
    choices.find((d) => d.label === chosen?.label);
  const mics = findMics(inputs, name).filter((d) => d.deviceId !== remembered?.deviceId);
  const candidates: MicChoice[] = remembered ? [remembered, ...mics] : mics;
  if (!remembered && mics.length > 1) log(helper[ui.locale].duplicate(name, mics.length));
  let trouble: MicTrouble | undefined =
    chosen && !remembered ? { name: chosen.label, problem: { type: "missing" } } : undefined;
  for (const device of candidates) {
    let stream: MediaStream;
    try {
      stream = await openAudio({ deviceId: { exact: device.deviceId } });
    } catch (e) {
      const error = (e as Error).name;
      log(helper[ui.locale].mediaError(device.label, error));
      trouble = { name: device.label, problem: { type: "unopenable", error } };
      continue;
    }
    opened = stream.getAudioTracks()[0]?.label;
    log(helper[ui.locale].opened(opened ?? helper[ui.locale].unnamed));
    const sound = watchSound(stream);
    closeStream = () => {
      sound.close();
      stopStream(stream);
    };
    return {
      track: stream.getAudioTracks()[0],
      heardSound: sound.heard,
      opened: device,
      trouble,
      choices,
      chosen: remembered,
      useDefault,
      label,
      release,
    };
  }
  if (!candidates.length) log(helper[ui.locale].noMatch(name));
  return fallBack(trouble ?? { name, problem: { type: "missing" } }, choices, remembered);
}

interface Listener {
  /** 文字が増えなくなってから区切るまでの時間。省くと区切らない（`cut` で区切る）。区切っても認識は止めない */
  silenceMs?: number;
  /** 途中か確定の文。確定で文が空なら、途中の文を捨てる */
  onText(text: string, final: boolean): void;
  onFatal(error: string): void;
  /** エラーが続いている（聞き直しは続ける）。`undefined` なら直った */
  onTrouble(error?: string): void;
  /** 認識に渡すマイク。省くと Chrome の既定のマイクを使う */
  track?: MediaStreamTrack;
  /** 前に聞いてから `track` に音が来たか */
  heardSound?(): boolean;
  /** `track` が使えないので、既定のマイクに戻した */
  onDefaultMic?(problem: MicProblem): void;
  /** `track` を渡した結果の記録。同じ行は 1 度だけ */
  onMicLog?(line: string): void;
}

/** 空白を除いた文字。Chrome は言葉の間の空白を付け替えるので、文字だけ比べる */
const letters = (text: string) => text.replace(/\s/g, "");

/** 先頭から、空白を除いて `count` 文字を除いた残り */
function after(text: string, count: number) {
  let at = 0;
  for (let left = count; left > 0 && at < text.length; at++) if (/\S/.test(text[at]!)) left--;
  return text.slice(at);
}

/** 止めるまで聞き続ける。`cut` は今の文を区切る。
 *
 * 区切っても認識は止めない。止めると、次の文を話し始めていたときにその頭を落とす
 * （Chrome の文字は声より遅れて届くので、文字が止まったと分かるころには次の文が始まっている）。
 * 区切った分は文字で覚え、Chrome が同じ文を伸ばしたり確定したりしたら、そこから先だけを渡す。
 * 区切ったあとに Chrome が前の部分を書き換えても、渡した文は直さない。書き換えられると
 * どこまで渡したかが分からなくなるので、Chrome の確定の代わりに、見せていた途中の文を確定にする */
export function listen(lang: string, listener: Listener) {
  const { silenceMs, onText, onFatal, onTrouble, heardSound, onDefaultMic, onMicLog } = listener;
  let { track } = listener;
  const Recognition = recognition()!;
  let stopped = false;
  let current: Recognizer;
  let startedAt = 0;
  let restart: ReturnType<typeof setTimeout>;
  let silence: ReturnType<typeof setTimeout>;
  let stable: ReturnType<typeof setTimeout>;
  /** 続けてエラーで終わった回数 */
  let failures = 0;
  /** 今の認識のエラー */
  let failed: string | undefined;
  /** 確定していない文 */
  let pending = "";
  /** Chrome がまだ確定していない文のうち、区切って渡し終えた文字 */
  let settled = "";
  let stall: ReturnType<typeof setTimeout>;
  /** `track` で結果が届いた */
  let trackWorks = false;
  /** 今の認識で結果が届いた */
  let heardResult = false;
  /** `track` に音が来ているのに、結果が来ないまま終わった回数 */
  let silentTracks = 0;

  const recovered = () => {
    clearTimeout(stable);
    if (failures >= TROUBLE_FAILURES) onTrouble();
    failures = 0;
  };

  const noted = new Set<string>();
  const note = (line: string) => {
    if (noted.has(line)) return;
    noted.add(line);
    onMicLog?.(line);
  };

  const useDefaultMic = (problem: MicProblem) => {
    note(helper[ui.locale].defaultAgain(JSON.stringify(problem)));
    track = undefined;
    onDefaultMic?.(problem);
  };

  /** 今の認識を終えるときに呼ぶ。音が来ているのに聞き取れないトラックは諦める */
  const checkTrack = () => {
    const heard = heardSound?.() ?? true;
    if (!track || trackWorks || heardResult || failed || !heard) return;
    silentTracks++;
    note(helper[ui.locale].noResult(silentTracks));
    if (silentTracks >= SILENT_TRACK_LIMIT) useDefaultMic({ type: "silent" });
  };

  /** 今の途中の文までを区切る */
  const settle = () => {
    clearTimeout(silence);
    settled += letters(pending);
    pending = "";
  };

  /** 止まった認識を捨てて始め直す。遅れて届く知らせは `current` との比較で無視される */
  const replace = (stuck: Recognizer) => {
    if (stuck !== current || stopped) return;
    try {
      stuck.abort();
    } catch {
      // 動いていなければ止めるものがない
    }
    clearTimeout(silence);
    if (pending) onText(pending, true);
    pending = "";
    checkTrack();
    start();
  };

  const start = () => {
    failed = undefined;
    heardResult = false;
    // 抜かれたマイクのトラックは戻らない
    if (track?.readyState === "ended") useDefaultMic({ type: "ended" });
    if (failures) stable = setTimeout(recovered, STABLE_MS);
    // 再開のたびに作り直す。古いインスタンスの遅れた知らせは使わない
    const recognizer = new Recognition();
    current = recognizer;
    recognizer.lang = speechTag(lang);
    recognizer.continuous = true;
    recognizer.interimResults = true;
    // 動いている間だけ見る。終わったあとの聞き直しの待ちは数えない
    const watch = (ms: number) => {
      clearTimeout(stall);
      stall = setTimeout(() => replace(recognizer), ms);
    };
    const alive = () => watch(STALL_MS);
    recognizer.onstart = () => {
      if (recognizer !== current) return;
      alive();
      if (track) note(helper[ui.locale].trackStarted);
    };
    recognizer.onaudiostart = recognizer.onstart;
    recognizer.onresult = ({ resultIndex, results }) => {
      if (recognizer !== current) return;
      alive();
      heardResult = true;
      trackWorks ||= !!track;
      if (track) note(helper[ui.locale].trackResult);
      recovered();
      if (stopped) return;
      clearTimeout(silence);
      // 確定は新しいものだけ使う。途中の文は `resultIndex` より前の変わらない分も含めて全体を作る
      let confirmed = "";
      let interim = "";
      for (let i = 0; i < results.length; i++) {
        const result = results[i]!;
        if (!result.isFinal) interim += result[0].transcript;
        else if (i >= resultIndex) confirmed += result[0].transcript;
      }
      // 区切って渡した分が、今の文の頭にそのまま残っているか
      const intact = letters(confirmed + interim).startsWith(settled);
      if (confirmed) {
        const rest = intact ? after(confirmed, settled.length) : pending;
        // 区切って渡し終えた文を、Chrome があとから確定しただけなら渡すものがない
        if (rest.trim() || pending) onText(rest, true);
        pending = "";
        // 書き換えられていたら、今見えている途中の文までを渡し終えたとみなす
        settled = intact ? settled.slice(letters(confirmed).length) : letters(interim);
      }
      const rest = after(interim, settled.length);
      if (rest.trim()) {
        pending = rest;
        onText(rest, false);
        if (silenceMs !== undefined) {
          silence = setTimeout(() => {
            const text = pending;
            settle();
            onText(text, true);
          }, silenceMs);
        }
      } else if (pending) {
        // Chrome が途中の文を取り下げた
        pending = "";
        onText("", true);
      }
    };
    recognizer.addEventListener("error", ({ error }) => {
      if (recognizer !== current || stopped) return;
      alive();
      if (track) note(helper[ui.locale].trackError(error));
      if (FATAL.has(error)) {
        stopped = true;
        onFatal(error);
      } else if (!EXPECTED.has(error)) {
        failed = error;
        clearTimeout(stable);
      }
    });
    recognizer.onend = () => {
      if (recognizer !== current) return;
      clearTimeout(stall);
      clearTimeout(silence);
      // 認識が区切れたら、確定しなかった文をそのまま確定する。止めたなら捨てる
      if (pending) onText(stopped ? "" : pending, true);
      pending = "";
      if (stopped) return;
      if (failed) {
        if (++failures === TROUBLE_FAILURES) onTrouble(failed);
      } else recovered();
      checkTrack();
      // 隠れているとタイマーが絞られるので、すぐ聞き直せるときは待たない
      const backoff = failures ? Math.min(RETRY_MS * 2 ** failures, MAX_RETRY_MS) : MIN_RESTART_MS;
      const wait = backoff - (Date.now() - startedAt);
      if (wait > 0) restart = setTimeout(start, wait);
      else start();
    };
    startedAt = Date.now();
    settled = "";
    watch(START_MS);
    try {
      if (track) recognizer.start(track);
      else recognizer.start();
    } catch (e) {
      if (!track) throw e;
      // トラックを受け付けない（終わったトラックなど）
      useDefaultMic({ type: "unopenable", error: (e as Error).name });
      recognizer.start();
    }
  };
  start();
  return {
    cut: settle,
    stop() {
      stopped = true;
      clearTimeout(restart);
      clearTimeout(silence);
      clearTimeout(stable);
      clearTimeout(stall);
      current.stop();
    },
  };
}
