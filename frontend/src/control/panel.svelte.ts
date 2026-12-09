// 操作パネルの状態。各タブはこれを読み、変更は api 経由でサーバーに送る（サーバーの返す設定で置き換える）
import { toast } from "svelte-sonner";
import { SvelteMap, SvelteSet } from "svelte/reactivity";
import type { ChromeMic } from "../generated/ChromeMic";
import type { Overlay } from "../generated/Overlay";
import type { LiveStatus } from "../generated/LiveStatus";
import type { BetaRefusal } from "../generated/BetaRefusal";
import type { Downloading } from "../generated/Downloading";
import type { Engines } from "../generated/Engines";
import type { Provider } from "../generated/Provider";
import type { ClientMsg } from "../generated/ClientMsg";
import type { ServerMsg } from "../generated/ServerMsg";
import type { SettingsPatch } from "../generated/SettingsPatch";
import type { Settings } from "../generated/Settings";
import type { SettingsView } from "../generated/SettingsView";
import type { Mic } from "../generated/Mic";
import type { MicError } from "../generated/MicError";
import type { TranscriptionError } from "../generated/TranscriptionError";
import type { StatsView } from "../generated/StatsView";
import type { UsageView } from "./usage";
import { api } from "../lib/api";
import { namedAlike } from "../lib/mic-names";
import {
  CHROME,
  PROVIDER_NAMES,
  chromeFinals,
  keyNames,
  providers,
  usesServer,
  type ServerModels,
} from "../lib/engines";
import { addFontFaces, fontWeights } from "../lib/overlay-fonts";
import type { MergePatch } from "../lib/text-style";
import type { FontEntry } from "../generated/FontEntry";
import type { FontStyle } from "../generated/FontStyle";
import { loadGlossary } from "../lib/glossary.svelte";
import { samplePurchase } from "../lib/purchase-sample";
import { connect, type Status } from "../lib/ws";

/** 統計の回ごとの一覧で、いつも届く回の数と、「もっと見る」で増やす数（core の `stats::RECENT`） */
const STATS_PAGE = 50;

/** 選べるフォントの一覧。取れるまでと、取れなかったときは名前の配列の代わりにその状態が入る */
export type FontList = FontEntry[] | "loading" | "failed";
/** フォントを選ぶ先。字幕は言語ごと、ランクは 1 つ */
export type FontTarget = { kind: "subtitle"; language: string } | { kind: "rank" };

/** OBS に貼る URL（axum。開発中に Vite から開いても同じ） */
export const overlayUrl = (name: "subtitles" | "rank" | "items" | "purchases") =>
  `${import.meta.env.CORE_ORIGIN}/overlay/${name}`;

/** 言語名は画面の言語（日本語）で出す。翻訳先は配信者が読める名前で選ぶ */
const languageNames = new Intl.DisplayNames("ja", { type: "language" });
/** Intl の名前が不自然なもの（「ポルトガル語 (イベリア半島)」）は地域を外す */
const NAME_CODE: Record<string, string> = { "pt-PT": "pt" };

/** 字幕を始めてからこの間、これより大きい入力が一度も来なければ「音が届いていない」 */
const SILENT_DB = -60;
const SILENT_MS = 5000;

/** 今の状態。`tone` で点の色を決める */
export type PanelStatus = { label: string; tone: keyof typeof STATUS_DOTS };

/** 状態の点の色 */
export const STATUS_DOTS = {
  idle: "bg-muted-foreground/50",
  live: "bg-emerald-500 animate-pulse",
  busy: "bg-sky-500 animate-pulse",
  warning: "bg-amber-500",
  error: "bg-destructive",
};

class Panel {
  view = $state<SettingsView | undefined>();
  /** 対応している言語のコード */
  languages = $state<string[]>([]);
  /** Deadlock字幕のサーバーが仕事ごとに今使っているモデル。取れるまでと、つながらないときは undefined */
  serverModels = $state<ServerModels | undefined>();
  /** 取れるまでは undefined */
  devices = $state<Mic[] | undefined>();
  /** 選べるフォント */
  fonts = $state<FontList>("loading");
  /** ダウンロード中のファミリー。タブを移っても続くので、ここで持つ */
  downloadingFonts = new SvelteSet<string>();
  private fontsRead: Promise<void> | undefined;
  /** 見本の SVG。読み終えるまでは空で、カードは名前だけで押せる */
  fontSamples = $state.raw<Record<string, string>>({});
  private samplesRead: Promise<void> | undefined;
  server = $state<Status>("connecting");
  /** 字幕を始められなかった・止まった理由 */
  /** 開いているタブ（ほかのタブへの案内から切り替える） */
  tab = $state("home");
  /** タブを開いたときに見せる欄の id（なければ先頭から見せる） */
  anchor = $state<string>();
  transcriptionError = $state<TranscriptionError | undefined>();
  /** PC の中の文字起こしを準備している（初回はダウンロードを待つ） */
  preparing = $state(false);
  /** 準備の間に取っているファイルの進み具合 */
  downloading = $state<Downloading>();
  /** 直近の入力レベル（dBFS）。字幕を動かしている間だけ届く */
  level = $state<number | undefined>();
  /** OpenAI の使用量と概算の料金 */
  usage = $state<UsageView | undefined>();
  /** 字幕の統計（喋った量と、呼んだ名前の回数） */
  stats = $state<StatsView | undefined>();
  /** 統計の回ごとの一覧を、新しい順に何回分送ってもらうか（「もっと見る」で増える。core の RECENT から） */
  statsSessions = $state(STATS_PAGE);
  private send: (msg: ClientMsg) => void = () => {};
  /** 起動してから、字幕を動かして字幕が出た（テスト字幕は数えない） */
  subtitled = $state(false);
  /** ベータのコードをもらえば使える作り方。選んだ人の同意を待っている（DESIGN.md 17.2） */
  betaOffer = $state<Engines>();
  /** 送った設定の変更の数 */
  private updates = 0;
  /** 送っている設定の変更（終わったら次を送る。失敗しても `run` が受けるので、列は止まらない） */
  private saving: Promise<unknown> = Promise.resolve();
  /** 音が来たかを数え始めた時刻（レベルが届き始めた、張り直しで届き直した、始め直した、マイクを替えた） */
  private startedAt = 0;
  /** 数え始めてから、SILENT_DB を超える音が来た */
  private heard = false;

  /** 最後にレベルが届いた時刻 */
  private levelAt = 0;
  now = $state(Date.now());
  /** Chrome のページの状態。ページが開いていなければ undefined */
  chromeStatus = $state<LiveStatus>();
  /** Chrome のウィンドウが開いているマイク */
  chromeMic = $state<ChromeMic>();
  /** OBS の中でつながっているオーバーレイ（OBS に出ているもの） */
  obs = $state<Overlay[]>([]);
  /** 字幕が OBS に出ている */
  get obsSubtitles() {
    return this.obs.includes("subtitles");
  }
  /** 最後に設定を保存できた時刻。上の帯に、少しの間「保存しました」と出す */
  savedAt = $state(0);

  get settings() {
    return this.view?.settings;
  }

  /** その作り方に要る会社のうち、自分のキーがないもの */
  private keyless(engines: Engines): Provider[] {
    const view = this.view;
    return view ? providers(engines).filter((p) => view.keys[p].state !== "saved") : [];
  }

  /** 選んだ作り方に要る会社のうち、自分のキーがないもの */
  private get withoutKey(): Provider[] {
    return this.view ? this.keyless(this.view.settings.engines) : [];
  }

  /** 選んだ作り方に要るのに、自分のキーがない会社（ベータのコードは、会社のキーの代わりにならない） */
  get missingKeys(): Provider[] {
    return this.withoutKey;
  }

  /** 今の字幕を、Deadlock字幕のサーバーに頼んで作っている工程がある（開発者に請求される）。コードで断られて、
   * 自分のキーや Chrome の作り方で続けている間は、頼んでいない */
  get viaServer() {
    return !!this.view && usesServer(this.view.running);
  }

  /** 自分の API キーで払う分がある（サーバーに頼む工程だけなら、本人には請求されない）。コードで断られて
   * 自分のキーで続けている間は、自分で払う */
  get pays() {
    const view = this.view;
    return !!view && providers(view.running).some((p) => view.keys[p].state === "saved");
  }

  /** 字幕を始められる鍵がそろっている。有料の工程がなければ鍵は要らない */
  get hasAccess() {
    return !!this.view && this.missingKeys.length === 0;
  }

  /** 選んだモードに要る鍵がない。キーの案内を出し、字幕を始めさせない */
  get needsKey() {
    return this.missingKeys.length > 0;
  }

  /** 字幕を始める操作をしていて、止まった理由もない */
  get running() {
    return !!this.settings?.transcriptionEnabled && !this.transcriptionError;
  }

  /**
   * 動いているのに、始めてから一度も音が来ていない（マイクの選び間違いやつなぎ忘れ）。確定の文を Chrome が作るなら、マイクはページが開く。
   * 一度でも音が来たあとの無音は、黙っているだけ（ノイズを消すマイクは、黙ると完全な無音になる）なので数えない
   */
  get silent() {
    return (
      this.running &&
      !!this.settings &&
      !chromeFinals(this.view!.running) &&
      this.level !== undefined &&
      !this.heard &&
      this.now - this.startedAt > SILENT_MS
    );
  }

  /** 確定の文を Chrome が作るなら（Chrome のモード）、字幕は Chrome のウィンドウが動いて出る */
  private get chromeState(): PanelStatus {
    const chrome = this.chromeStatus;
    if (chrome?.state === "failed") return { label: "止まっています", tone: "error" };
    if (chrome?.state === "missing") return { label: "Google Chrome が必要です", tone: "error" };
    if (!chrome) return { label: "Chrome のウィンドウが開いていません", tone: "warning" };
    if (chrome.state === "blocked") return { label: "再開を待っています", tone: "warning" };
    if (chrome.state === "listening") return { label: "字幕を出しています", tone: "live" };
    return { label: "準備しています…", tone: "busy" };
  }

  /** 今の状態のひとこと。上の帯と、ホームの状態の欄で同じものを出す */
  get status(): PanelStatus {
    // つながっていない間は、届いている状態が古い（アプリが終わっても、最後の「字幕を出しています」が残る）
    if (this.server !== "open") return { label: "アプリに接続しています…", tone: "busy" };
    if (!this.settings?.transcriptionEnabled) return { label: "停止中", tone: "idle" };
    if (this.transcriptionError) return { label: "止まっています", tone: "error" };
    if (this.preparing) {
      const gb = (bytes: number) => (bytes / 1e9).toFixed(1);
      const d = this.downloading;
      return {
        label: d?.total
          ? `ローカルのモデルをダウンロードしています（${gb(d.done)} / ${gb(d.total)} GB）…`
          : "ローカルのモデルを準備しています（初回はダウンロードします）…",
        tone: "busy",
      };
    }
    if (this.silent) return { label: "音が届いていません", tone: "warning" };
    if (chromeFinals(this.view!.running)) return this.chromeState;
    if (this.level === undefined) return { label: "準備しています…", tone: "busy" };
    return { label: "字幕を出しています", tone: "live" };
  }

  /** タブを開いて、その中の欄まで送る */
  show(tab: string, anchor: string) {
    this.anchor = anchor;
    if (this.tab === tab) document.getElementById(anchor)?.scrollIntoView({ block: "start" });
    this.tab = tab;
  }

  label = (code: string) => languageNames.of(NAME_CODE[code] ?? code) ?? code;

  start() {
    const tick = setInterval(() => (this.now = Date.now()), 500);
    void this.run(async () => {
      [this.view, this.languages] = await Promise.all([api.settings(), api.languages()]);
    });
    void this.refreshDevices();
    // あとからつないだイヤホンも、操作パネルに戻ったときに拾う（OS の既定のマイクが替わる）
    const refreshDevices = () => void this.refreshDevices();
    window.addEventListener("focus", refreshDevices);
    // WebView が名前で描ける PC のフォントは、起動したときにあったもの。その一覧をここで覚える
    void this.loadFonts();
    const disconnect = connect(
      ["status", "level", "usage", "stats", "subtitle", "glossary"],
      (msg) => this.onMessage(msg),
      (s) => {
        this.server = s;
        if (s !== "open") return;
        // アプリを更新して開き直したときなど、つなぎ直したら最新の状態（版など）にする
        void this.refreshSettings();
        // 「もっと見る」で増やした数は、つなぎ直すと core が忘れるので送り直す
        if (this.statsSessions > STATS_PAGE)
          this.send({ type: "stats", sessions: this.statsSessions });
      },
    );
    this.send = disconnect.send;
    return () => {
      clearInterval(tick);
      window.removeEventListener("focus", refreshDevices);
      disconnect();
    };
  }

  private onMessage(msg: ServerMsg) {
    // 辞書が変わった（人を足した、など）。プロフィールの見本と、ヒーローの一覧に使う
    if (msg.type === "glossary.updated") void loadGlossary();
    else if (msg.type === "transcription.status") {
      this.transcriptionError = msg.error ?? undefined;
      this.preparing = msg.preparing;
      this.downloading = msg.downloading ?? undefined;
    } else if (msg.type === "chrome.status") {
      this.chromeStatus = msg.status ?? undefined;
    } else if (msg.type === "chrome.mic") {
      this.chromeMic = msg.mic ?? undefined;
    } else if (msg.type === "obs.status") {
      this.obs = msg.overlays;
    } else if (msg.type === "usage") {
      this.usage = msg.usage;
    } else if (msg.type === "stats") {
      this.stats = msg.stats;
    } else if (msg.type === "settings.changed") {
      void this.refreshSettings();
    } else if (msg.type === "segment.upsert") {
      if (this.running) this.subtitled = true;
    } else if (msg.type === "audio.level") {
      // 届き始めた（張り直しで途切れた後も）時点から数える
      const now = Date.now();
      if (now - this.levelAt > 1000) {
        this.startedAt = now;
        this.heard = false;
      }
      if (msg.db > SILENT_DB) this.heard = true;
      this.levelAt = now;
      this.level = msg.db;
    }
  }

  /** アプリのマイク（選んでいなければ、OS の既定のマイク） */
  get mic() {
    const chosen = this.settings?.micDevice;
    return this.devices?.find((d) => (chosen ? d.name === chosen : d.default));
  }

  /** Chrome のウィンドウが開いているマイク。Chrome のラベルから見つからなければ、分からないままにする */
  get chromeHears() {
    const label = this.chromeMic?.label;
    return label ? namedAlike(this.devices ?? [], (d) => [label, d.name])[0] : undefined;
  }

  /** Chrome が、アプリのマイクを使えずに別のマイクで聞いているなら、使えなかったアプリのマイク。
   * 戻った先の Chrome の既定が同じマイクなら、ずれていない */
  get chromeMissed() {
    const wanted = this.chromeMic?.insteadOf;
    return wanted && this.chromeHears?.name !== wanted ? wanted : undefined;
  }

  /** 字幕に使うマイクのどれかが Bluetooth。Chrome は、アプリのマイクと違うマイクを開いていることがある */
  get bluetoothMic() {
    return !!(this.mic?.bluetooth || this.chromeHears?.bluetooth);
  }

  async refreshDevices() {
    this.devices = await api.devices().catch(() => []);
  }

  async refreshServerModels() {
    this.serverModels = await api.serverModels().catch(() => undefined);
  }

  /** 取っている間に設定を変えたら、古い応答で上書きしない */
  refreshSettings = async () => {
    const id = this.updates;
    const view = await api.settings().catch(() => undefined);
    if (view && id === this.updates) this.view = view;
  };

  /**
   * 設定を変える。1 つずつ順に送り、前の変更の答えが届いてから次を送る。
   * 一覧（人、用語、字幕に出す言葉）のように、今の値から次の値を作る変更は、関数で渡す。関数は自分の番が
   * 来てから呼ぶので、続けて変えても、前の変更が届く前の古い一覧から作って上書きすることがない
   */
  update = (change: SettingsPatch | ((settings: Settings) => SettingsPatch)) => {
    const saved = this.saving.then(() => this.save(change));
    this.saving = saved;
    return saved;
  };

  private save = (change: SettingsPatch | ((settings: Settings) => SettingsPatch)) =>
    this.run(async () => {
      const patch = typeof change === "function" ? change(this.settings!) : change;
      // 取り直している途中の古い設定（refreshSettings）で、この変更を上書きさせない
      this.updates += 1;
      this.view = await api.updateSettings(patch);
      // 始め直したときと、マイクを替えたときは、音が来たかを数え直す（前のマイクの音で、新しいマイクの無音を隠さない）
      if ("micDevice" in patch || patch.transcriptionEnabled !== undefined) {
        this.startedAt = Date.now();
        this.heard = false;
      }
      // 字幕を始める・止めるのは設定の変更ではないので、知らせない
      if (patch.transcriptionEnabled === undefined) this.savedAt = Date.now();
    });

  openChrome = () => this.run(api.openChrome);

  resetChrome = () =>
    this.run(async () => {
      await api.resetChrome();
      toast.success("Chrome をリセットしました");
    });

  showMoreSessions() {
    this.statsSessions += STATS_PAGE;
    this.send({ type: "stats", sessions: this.statsSessions });
  }

  forgetSession = (id: number) =>
    this.run(async () => {
      await api.forgetSession(id);
      toast.success("回を削除しました");
    });

  forgetStats = () =>
    this.run(async () => {
      await api.forgetStats();
      toast.success("統計をすべて削除しました");
    });

  /** 鍵がないときの入口。押した人にだけ、Chrome のモードに切り替えて始める */
  startWithChrome = () => {
    this.level = undefined;
    return this.update({ engines: CHROME, transcriptionEnabled: true });
  };

  setTranscription(enabled: boolean) {
    this.level = undefined;
    return this.update({ transcriptionEnabled: enabled });
  }

  /** 保存できたら true。失敗しても、画面は今の状態にする */
  setKey = async (provider: Provider, key: string) => {
    const saved = await this.run(async () => {
      this.view = await api.setKey(provider, key);
      toast.success(key ? "保存しました" : "削除しました");
    });
    if (!saved) this.view = await api.settings().catch(() => this.view);
    return saved;
  };

  private knownFonts: Set<string> | undefined;

  /** 同時には 1 回だけ読む。読んでいる間に呼んだら、その読み込みの終わりを待つ */
  loadFonts = () =>
    (this.fontsRead ??= this.readFonts().finally(() => (this.fontsRead = undefined)));

  /** 読み直しの間も、失敗しても、すでにある一覧は出したままにする */
  private async readFonts() {
    const fonts = await api.fonts().catch(() => undefined);
    if (fonts) {
      this.addFaces(fonts);
      this.fonts = fonts;
    } else if (typeof this.fonts === "string") this.fonts = "failed";
  }

  /**
   * 最初の一覧（`start` で読む）の PC のフォントは WebView が名前で描ける。そのあと増えたフォントと、
   * PC になくダウンロードで置いたフォントは読み込む。未取得のフォントはファイルがないので読まない
   */
  private addFaces(fonts: FontEntry[]) {
    const first = !this.knownFonts;
    const known = (this.knownFonts ??= new Set());
    for (const { family, sizeBytes, downloaded } of fonts) {
      if (sizeBytes !== undefined || known.has(family)) continue;
      known.add(family);
      if (!first || downloaded) addFontFaces(family);
    }
  }

  /** 読めなければ次に開いたときに読み直す */
  loadFontSamples = () =>
    (this.samplesRead ??= import("./font-sample-svgs").then(
      ({ SAMPLES }) => void (this.fontSamples = SAMPLES),
      () => void (this.samplesRead = undefined),
    ));

  /** フォントの持つ太さ。読み終えるまでは undefined */
  weights = new SvelteMap<string, number[]>();

  private readingWeights = new Set<string>();

  /** 読めなければ覚えず、次に開いたときに読み直す */
  loadWeights = async (family: string) => {
    if (this.weights.has(family) || this.readingWeights.has(family)) return;
    this.readingWeights.add(family);
    const weights = await fontWeights(family).catch(() => undefined);
    this.readingWeights.delete(family);
    if (weights) this.weights.set(family, weights);
  };

  fontStyle = (target: FontTarget): FontStyle | undefined =>
    target.kind === "rank"
      ? this.settings?.rankStyle
      : this.settings?.subtitleStyle.languages[target.language];

  chosenFont = (target: FontTarget) => this.fontStyle(target)?.font ?? undefined;

  setFontStyle = (target: FontTarget, patch: MergePatch<FontStyle>) =>
    this.update(
      target.kind === "rank"
        ? { rankStyle: patch }
        : { subtitleStyle: { languages: { [target.language]: patch } } },
    );

  /** 空文字列なら標準に戻す */
  setFont = (target: FontTarget, family: string) =>
    this.setFontStyle(target, { font: family || null });

  /**
   * 裏で進め、取得できたら一覧を読み直して選ぶ先に適用する。走行中の読み込みは取得前の一覧を
   * 返すので、終わるのを待ってから読む。待つ間に別のフォントを選んでいたら、その選択を残す
   */
  downloadFont = async (family: string, target: FontTarget) => {
    const chosen = this.chosenFont(target);
    const progress = toast.loading(`${family} をダウンロードしています`, {
      duration: Number.POSITIVE_INFINITY,
    });
    this.downloadingFonts.add(family);
    const done = await this.run(async () => {
      await api.downloadFont(family);
      await this.fontsRead;
      await this.loadFonts();
    });
    this.downloadingFonts.delete(family);
    toast.dismiss(progress);
    if (!done) return;
    toast.success(`${family} をダウンロードしました`);
    if (this.chosenFont(target) === chosen) await this.setFont(target, family);
  };

  /** モードを選ぶ。ベータのコードが要るなら、変える前に同意を聞く（DESIGN.md 17.2） */
  chooseMode = async (engines: Engines) => {
    const needsCode = this.view?.keys.beta.state !== "saved" && usesServer(engines);
    if (needsCode) this.betaOffer = engines;
    else await this.update({ engines });
  };

  /** 同意したので、ベータのコードをもらって、待たせていた作り方にする。できたら true */
  acceptBeta = async () => {
    const engines = this.betaOffer;
    if (!engines) return true;
    const joined = await this.run(async () => {
      const joined = await api.joinBeta();
      if ("error" in joined) throw new Error(betaRefusalText(joined));
    });
    if (!joined) return false;
    this.betaOffer = undefined;
    return this.update({ engines });
  };

  /** 保存できたら true */
  setObsPassword = (password: string) =>
    this.run(async () => {
      this.view = await api.setObsPassword(password);
      toast.success(password ? "保存しました" : "削除しました");
    });

  demo = () =>
    this.run(async () => {
      const res = await api.demo();
      if (!res.ok) throw new Error(await res.text());
    });

  /** OBS の買ったアイテムの表示に、見本を 1 回出す（位置や大きさを、ゲームで買わずに確かめる） */
  demoPurchase = () =>
    this.run(async () => {
      const sample = samplePurchase();
      if (!sample)
        throw new Error("ゲームのデータを読み込んでいます。少し待ってから、もう一度押してください");
      const res = await api.showPurchase(sample);
      if (!res.ok) throw new Error(await res.text());
    });

  /** 失敗したらサーバーの説明を出す。成功したら true */
  private async run(action: () => Promise<void>) {
    try {
      await action();
      return true;
    } catch (e) {
      toast.error(e instanceof Error ? e.message : String(e));
      return false;
    }
  }
}

export const panel = new Panel();

/** ベータのコードの 1 日の上限は UTC の日で区切る */
export const LIMIT_RESET = "日本時間の朝 9 時（UTC の 0 時）にまた使えます";

/** 字幕が止まった理由を文にする（サーバーは種類と中身だけを返す） */
export function transcriptionErrorText(e: TranscriptionError): string {
  switch (e.code) {
    case "missingKey":
      return `${keyNames([e.provider])}が設定されていません`;
    case "betaLimit":
      return `ベータ期間中の無料の提供の、今日の上限に達しました。${LIMIT_RESET}。ほかのモードなら、今すぐ使えます`;
    case "betaRefused":
      return "ベータのコードが使えなくなっています（無料の提供が止まっているか、終わっています）。ほかのモードを選ぶか、自分の API キーを入れてください";
    case "betaOutdated":
      return "この版のアプリでは、ベータ期間中の無料の提供を使えなくなりました。アプリを更新してください";
    case "invalidKey":
      return `${PROVIDER_NAMES[e.provider]} の API キーが使えません。キーを確かめてください`;
    case "inputEnded":
      return "マイクの入力が途切れました";
    case "microphone":
      return micErrorText(e);
    case "failed":
      return `エラーで止まりました: ${e.detail}`;
    case "crashed":
      return `内部エラーで止まりました: ${e.detail}`;
    default:
      return unknown(e);
  }
}

function micErrorText(e: MicError): string {
  switch (e.problem) {
    case "listFailed":
      return `マイクの一覧を取れません（${e.detail}）`;
    case "noDevices":
      return "マイクが見つかりません。マイクをつないでください";
    case "notFound":
      return `マイク「${e.name}」が見つかりません`;
    case "noDefault":
      return "既定のマイクがありません";
    default:
      return unknown(e);
  }
}

/** 種類を足したら、ここで型エラーになる（版の違うサーバーから届いたときは中身を出す） */
const unknown = (e: never) => `止まりました（${JSON.stringify(e)}）`;

/** 有効なコードか。今日の上限は日が変われば戻るので、今は使えなくても有効 */
/** ベータのコードをもらえなかった理由を文にする */
export function betaRefusalText(e: BetaRefusal): string {
  switch (e.error) {
    case "closed":
      return "ベータの無料の提供は終わりました。ほかのモードを選んでください";
    case "tooMany":
      return "今日はもう、ベータのコードを何度も受け取っています。明日また試してください";
    case "full":
      return "今日のベータの受け付けは終わりました。明日また試してください";
    case "unreachable":
      return `ベータのサーバーにつながりません（${e.detail}）`;
    default:
      return unknown(e);
  }
}

/** ベータのコードで断られて、Chrome の作り方で続けていることを知らせる文 */
export function fallbackText(e: TranscriptionError, ownKeys: boolean): string {
  // 古い版は、始め直しても戻らない（更新が要る）
  if (e.code === "betaOutdated") {
    const how = ownKeys ? "自分の API キーで" : "Chrome の作り方で";
    return `この版のアプリでは、ベータ期間中の無料の提供を使えなくなりました。字幕は止めずに、${how}続けています。アプリを更新すると、選んだモードに戻ります`;
  }
  const reason =
    e.code === "betaLimit"
      ? `今日の無料の分を使い切りました。${LIMIT_RESET}`
      : "ベータ期間中の無料の提供が止まっています";
  const how = ownKeys
    ? "字幕は止めずに、自分の API キーで続けています（ここからの料金は、自分に請求されます）"
    : "字幕は止めずに、Chrome の作り方で続けています";
  return `${reason}。${how}。字幕を始め直すと、選んだモードの無料の分に戻ります`;
}

/** 「11/10（月）12:00」 */
export function dateTime(ms: number): string {
  return new Intl.DateTimeFormat("ja", {
    month: "numeric",
    day: "numeric",
    weekday: "short",
    hour: "2-digit",
    minute: "2-digit",
  }).format(ms);
}
