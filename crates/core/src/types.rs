//! フロントと共有する型。`cargo test -p overlays-core` で TS に書き出す（DESIGN.md 7, 9, 10 章）。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// BCP 47 の言語コード（DESIGN.md 6 章）。対応表は Phase 1 で入れる。
pub type LangCode = String;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Stage {
    Partial,
    Final,
    Enriched,
    Discarded,
}

/// 取っているファイルの進み具合（バイト）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Downloading {
    #[ts(type = "number")]
    pub done: u64,
    #[ts(type = "number")]
    pub total: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "t", rename_all = "lowercase")]
#[ts(export)]
pub enum Token {
    Text {
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        ruby: Option<String>,
    },
    Entity {
        /// `"{kind}:{id}"`（例: `hero:13`）
        #[serde(rename = "ref")]
        reference: String,
        /// 実際に発話された表現（略称など）。原文ではこれをそのまま出す（翻訳では公式名を出す）
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        spoken: Option<String>,
        /// 発話された表現のふりがな（漢字を含むときだけ）
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        ruby: Option<Vec<RubySegment>>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Enriched {
    pub source: Vec<Token>,
    pub translations: Translations,
    /// 判定結果の内訳。字幕には使わず、操作パネルで配信時と試算の違いを説明する。
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "termAudit")]
    #[ts(optional, rename = "termAudit")]
    pub term_audit: Option<TermAudit>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum TermAudit {
    Local,
    Decisions { checks: Vec<TermCheck> },
    Translation,
    Fallback,
}

/// 確定した原文の UTF-16 上の範囲。文そのもの、問い合わせ、API の生の応答は複製しない。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TermCheck {
    pub start: u32,
    pub end: u32,
    pub result: CheckResult,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CheckResult {
    Game,
    Plain,
    Unanswered,
}

/// 言語ごとの訳文
pub type Translations = BTreeMap<LangCode, Vec<Token>>;

/// 1 発話 = 1 Segment。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Segment {
    pub id: String,
    /// epoch ms。表示順のキー。途中の字幕を出さないときなどは、見せ始めた時刻に書き換わる
    #[ts(type = "number")]
    pub started_at: u64,
    /// 話し始めた時刻（epoch ms）。書き換えない。統計に残すだけで、表示には使わないので送らない
    #[serde(skip)]
    #[ts(skip)]
    pub spoken_at: u64,
    pub stage: Stage,
    pub lang: LangCode,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub enriched: Option<Enriched>,
    /// `text` にふりがなと用語を付けたもの。文と同時に載せる。`enriched` のあとは、途中から付いていた印に残す
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tokens: Option<Vec<Token>>,
    /// 書きかけの訳文。`enriched` が届いたら消す
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub draft: Option<Translations>,
    /// 表示時間の起点（epoch ms）。enriched になった時刻、または enrich が失敗した時刻
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub settled_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Topic {
    Subtitle,
    /// 操作パネルの iframe だけが購読する字幕見本
    Preview,
    /// 辞書が作り直されたことの通知。オーバーレイは `/api/rpc/glossary` を取り直す
    Glossary,
    Rank,
    /// 字幕の処理の状態（操作パネル用）
    Status,
    /// オーバーレイの見せ方
    Display,
    /// マイクの入力レベル（操作パネル用。字幕を動かしている間だけ流れる）
    Level,
    /// OpenAI の使用量と概算の料金（操作パネル用）
    Usage,
    /// 字幕の統計（操作パネル用）
    Stats,
    /// 買ったアイテム。出来事なので、つないだときには何も届かない
    Purchase,
    /// ゲームの画面の読み取りの状態（操作パネル用）
    Screen,
}

/// OBS に置くオーバーレイの種類
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Overlay {
    Subtitles,
    Items,
    Rank,
    Purchases,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "lowercase")]
#[ts(export)]
pub enum ClientMsg {
    Subscribe {
        topics: Vec<Topic>,
        /// OBS の中で開いたオーバーレイなら、その種類。つながっている間、操作パネルに印を出す。
        /// 買ったアイテムなら、つながっている間だけゲームの画面を読む
        #[serde(default)]
        obs: Option<Overlay>,
    },
    /// 統計の回ごとの一覧を、新しい順に何回分送るか（操作パネルの「もっと見る」）。つなぎ直したら送り直す
    Stats { sessions: u32 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type")]
#[ts(export)]
pub enum ServerMsg {
    /// 接続直後に送る
    #[serde(rename = "snapshot")]
    Snapshot { segments: Vec<Segment> },
    #[serde(rename = "segment.upsert")]
    SegmentUpsert { segment: Segment },
    #[serde(rename = "caption.sample")]
    CaptionSample { segment: Segment },
    #[serde(rename = "glossary.updated", rename_all = "camelCase")]
    GlossaryUpdated { client_version: u32 },
    /// None はランクを表示しない（アカウントが外された）
    #[serde(rename = "rank.update")]
    RankUpdate { rank: Option<RankState> },
    /// 字幕を始められなかった・止まった理由。None なら問題なし
    #[serde(rename = "transcription.status")]
    TranscriptionStatus {
        error: Option<TranscriptionError>,
        /// PC の中の文字起こしか LLM を準備している（初回はダウンロードを待つ）
        preparing: bool,
        /// 準備の間に取っている大きいファイルの進み具合（分かるときだけ）
        downloading: Option<Downloading>,
    },
    #[serde(rename = "display", rename_all = "camelCase")]
    Display {
        subtitles: crate::settings::SubtitleDisplay,
        subtitle_style: Box<crate::settings::SubtitleStyle>,
        /// 翻訳の行の並び（`Settings::translate_to` の順）
        translate_to: Vec<LangCode>,
        rank_language: LangCode,
        rank_content: crate::settings::RankContent,
        rank_layout: crate::settings::RankLayout,
        rank_align: crate::settings::Align,
        rank_anchor: crate::settings::Anchor,
        rank_style: Box<crate::settings::RankStyle>,
        item_cards: ItemCardsView,
        purchase_cards: PurchaseCardsView,
    },
    /// 直近のピーク（dBFS）。1 秒に 10 回ほど
    #[serde(rename = "audio.level")]
    AudioLevel { db: f32 },
    #[serde(rename = "usage")]
    Usage { usage: crate::usage::UsageView },
    #[serde(rename = "stats")]
    Stats { stats: crate::stats::StatsView },
    /// 字幕の処理が文を受け取れるか。None は動いていない
    #[serde(rename = "live.status")]
    LiveStatus { status: Option<LiveStatus> },
    /// Chrome のページの状態。None はタブが開いていない
    #[serde(rename = "chrome.status")]
    ChromeStatus { status: Option<LiveStatus> },
    /// Chrome のページが開いているマイク。None は開いていない
    #[serde(rename = "chrome.mic")]
    ChromeMic { mic: Option<ChromeMic> },
    /// OBS の中でつながっているオーバーレイ（OBS に出ているもの）
    #[serde(rename = "obs.status")]
    ObsStatus { overlays: Vec<Overlay> },
    /// 別の操作パネル（OBS ドックなど）でも設定を取り直す。自分で保存した変更は無視できる。
    #[serde(rename = "settings.saved")]
    SettingsSaved { revision: u32 },
    /// トレイや字幕、アプリの更新状態などが変わった。操作パネルと Chrome の両方が取り直す
    #[serde(rename = "settings.changed")]
    SettingsChanged,
    /// ゲームの画面から、アイテムを買ったと読めた
    #[serde(rename = "purchase")]
    Purchase { purchase: Purchase },
    #[serde(rename = "screen.status")]
    ScreenStatus { status: ScreenStatus },
}

/// ゲームの画面の読み取りの状態（DESIGN.md 18.5）
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "camelCase")]
#[ts(export)]
pub enum ScreenStatus {
    /// 読んでいない（買ったアイテムのオーバーレイが、OBS につながっていない）
    #[default]
    Off,
    /// 見本の画像を取っている
    Preparing,
    /// Deadlock のウィンドウがない
    NoWindow,
    /// OBS につながらない（OBS が開いていないか、WebSocket サーバーが有効でない）
    NoObs,
    /// OBS のパスワードが違うか、入れていない
    ObsPassword,
    /// 選んだ OBS のソースがない（まだ選んでいないときも）
    NoInput,
    /// 読んでいる
    Reading {
        /// 取り込んでいる画面の大きさ
        width: u32,
        height: u32,
        /// 上部バーの枠の順のヒーロー（`class_name`）。読めない枠は None
        heroes: Vec<Option<String>>,
        /// 読めたアイテム（`class_name`）。枠の順
        items: Vec<String>,
        /// ショップを開いている
        shop: bool,
        /// 死んで、ほかの人を観戦している（その間は、買ったと数えない）
        spectating: bool,
        /// 自分のヒーロー（`class_name`）。アビリティの絵から決める。まだ決まっていなければ None
        own: Option<String>,
        /// 試合の時計（試合が始まってからの秒）。読めていなければ None
        clock: Option<u32>,
    },
    /// 見本を取れない、または取り込めない
    Failed { detail: String },
}

/// 一度に買ったアイテム（DESIGN.md 18 章）
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Purchase {
    /// 買ったヒーロー（`class_name`）。読めなければ None
    pub hero: Option<String>,
    /// 買ったときの試合の時計（試合が始まってからの秒）。読めなければ None。平均より早いか遅いかを出すのに使う
    pub clock_seconds: Option<f32>,
    /// 買ったアイテム。買った順
    pub items: Vec<PurchasedItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PurchasedItem {
    /// アイテムの `class_name`
    pub item: String,
    /// そのヒーローでの集計。ヒーローが読めないときと、取れなかったときは None
    pub rate: Option<crate::screen::rates::Rate>,
}

/// 字幕の処理や Chrome のページの状態（DESIGN.md 9.6）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum LiveState {
    /// Chrome のページは聞き始めるのを待っている。翻訳のモデルをダウンロードしていることもある
    Preparing,
    /// 聞いている
    Listening,
    /// 回線やマイクが戻るのを待っている。`detail` に理由が入る
    Blocked,
    /// Google Chrome を起動できない。インストールを案内する
    Missing,
    /// 起動した Chrome のウィンドウが閉じられた
    Closed,
    /// Chrome を起動したが接続できない
    Unreachable,
    /// Chrome のページが落ちた。再読み込みできれば解消する
    Crashed,
    /// 起動できない、または途中で止まった
    Failed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LiveStatus {
    pub state: LiveState,
    /// 利用者に見せる説明
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
}

/// Chrome のページから core への 1 通（WS `/api/chrome/ws`）
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "lowercase")]
#[ts(export)]
pub enum ChromeMsg {
    Text(Heard),
    Status {
        status: LiveStatus,
    },
    /// 開いているマイクが変わった。None は閉じた
    Mic {
        mic: Option<ChromeMic>,
    },
    Translated(Translated),
    Decided(Decided),
}

/// Chrome のページが開いているマイク。操作パネルが、Bluetooth か、アプリのマイクと違うかを見る
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ChromeMic {
    /// Chrome でのラベル（OS の名前に、接続の種類や機器の ID が付くことがある）
    pub label: String,
    /// アプリのマイクを使えずに Chrome の既定のマイクへ戻ったなら、使えなかったアプリのマイク。
    /// ウィンドウで選んだマイクは、アプリのマイクと同じものとして扱う（ここには入れない）
    pub instead_of: Option<String>,
}

/// Chrome が認識した文。確定で文が空なら、開いている発話を捨てる
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Heard {
    pub text: String,
    #[serde(rename = "final")]
    pub is_final: bool,
    /// 認識したときの区切りの番号（`ChromeCommand::Cut`）。区切られたあとに届いた、前の発話の文を見分ける
    pub cut: u32,
}

/// core から Chrome のページへの 1 通
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "lowercase")]
#[ts(export)]
pub enum ChromeCommand {
    Translate(ChromeTask),
    /// 用語の候補を、Chrome の中の Gemini Nano に確かめてもらう（DESIGN.md 9.7）
    Decide(ChromeQuestions),
    /// ハイブリッドの発話が開いた。ページがつなげていた文を捨てる
    Open,
    /// ハイブリッドの発話が閉じた。認識を区切り、すぐ聞き直す。`count` はこの区切りの番号で、
    /// つないだときにも今の番号を知らせる
    Cut {
        count: u32,
    },
}

/// 文を訳してもらう（Translator は Chrome の中にある）
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChromeTask {
    pub id: String,
    pub text: String,
    pub terms: Vec<TermName>,
    #[serde(rename = "final")]
    pub is_final: bool,
}

/// 確定の文の用語の候補を確かめる問い（Gemini Nano は Chrome の中にある）
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChromeQuestions {
    /// 発話
    pub id: String,
    /// 文と、その前の発話
    pub state: String,
    pub questions: Vec<ChromeQuestion>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChromeQuestion {
    pub name: String,
    pub instructions: String,
    pub choices: Vec<ChromeChoice>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChromeChoice {
    pub value: String,
    pub description: String,
}

/// `ChromeQuestions` の答え。問いの名前 → 選んだ選択肢。Gemini Nano を使えなければ空
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Decided {
    pub id: String,
    pub choices: std::collections::BTreeMap<String, String>,
}

/// `ChromeTask` の答え。訳せる言語がなければ `translations` は空
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Translated {
    pub id: String,
    #[serde(rename = "final")]
    pub is_final: bool,
    pub translations: Translations,
}

/// 翻訳に渡す文。用語を英語の名前に置き換えてある（「ヘイズ」が Hayes にならない）
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Translatable {
    pub text: String,
    pub terms: Vec<TermName>,
}

/// 文の中で見つけた用語。訳文に残った英語の名前を用語に戻す
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TermName {
    #[serde(rename = "ref")]
    pub reference: String,
    pub en: String,
}

/// 字幕を始められなかった・止まった理由。文は操作パネルが作る（サーバーは中身だけを返す）
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(
    tag = "code",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum TranscriptionError {
    /// 選んだ工程に要る鍵がない（その会社の API キーも、中継するコードもない）
    MissingKey { provider: crate::secrets::Provider },
    /// ベータのコードの今日（UTC）の上限に達した（コードごとか、ベータ全体。DESIGN.md 17.2）
    BetaLimit,
    /// ベータのコードが使えない（止められた、なくなった）
    BetaRefused,
    /// 同じ利用者として復帰できない
    BetaRecovery,
    /// 端末の資格情報を読み書きできない
    BetaStorage,
    /// 復帰を短時間に繰り返した
    BetaBusy,
    /// この版のアプリでは、もうベータの中継を使えない（更新が要る）
    BetaOutdated,
    /// API キーを断られた
    InvalidKey { provider: crate::secrets::Provider },
    /// マイクの入力が途切れた
    InputEnded,
    /// マイクを開けない
    Microphone {
        #[serde(flatten)]
        error: crate::audio::MicError,
    },
    /// そのほかのエラー（通信や API のエラー。`detail` は英語の技術的な説明）
    Failed { detail: String },
    /// 想定外のエラー（panic）
    Crashed { detail: String },
}

impl std::fmt::Display for TranscriptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for TranscriptionError {}

impl TranscriptionError {
    pub(crate) fn can_continue_with_own_keys(&self) -> bool {
        matches!(
            self,
            Self::BetaLimit | Self::BetaRefused | Self::BetaOutdated
        )
    }

    pub fn from_error(e: &anyhow::Error) -> Self {
        if let Some(error) = e.downcast_ref::<Self>() {
            return error.clone();
        }
        match e.downcast_ref::<crate::audio::MicError>() {
            Some(error) => Self::Microphone {
                error: error.clone(),
            },
            None => Self::Failed {
                detail: format!("{e:#}"),
            },
        }
    }
}

impl ServerMsg {
    pub fn topic(&self) -> Topic {
        match self {
            Self::Snapshot { .. } | Self::SegmentUpsert { .. } => Topic::Subtitle,
            Self::CaptionSample { .. } => Topic::Preview,
            Self::GlossaryUpdated { .. } => Topic::Glossary,
            Self::RankUpdate { .. } => Topic::Rank,
            Self::TranscriptionStatus { .. }
            | Self::SettingsSaved { .. }
            | Self::SettingsChanged
            | Self::LiveStatus { .. }
            | Self::ChromeStatus { .. }
            | Self::ChromeMic { .. }
            | Self::ObsStatus { .. } => Topic::Status,
            Self::Display { .. } => Topic::Display,
            Self::AudioLevel { .. } => Topic::Level,
            Self::Usage { .. } => Topic::Usage,
            Self::Stats { .. } => Topic::Stats,
            Self::Purchase { .. } => Topic::Purchase,
            Self::ScreenStatus { .. } => Topic::Screen,
        }
    }
}

/// 用語辞書（DESIGN.md 8.3）。`/api/rpc/glossary` で配信する。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Glossary {
    pub client_version: u32,
    /// 名前を取得した言語
    pub languages: Vec<LangCode>,
    /// キーは `"{kind}:{id}"`
    pub entities: BTreeMap<String, Entity>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum EntityKind {
    Hero,
    Item,
    Ability,
    /// 人（配信者と、よく一緒に遊ぶ人。`people.rs` が設定から足す）
    Person,
    /// 基本用語（パリィ、ウォーカーなど。`assets/glossary.rs` の `TERMS`）。文字起こしに教え、翻訳では正式名にする。
    /// アイコンがなく、普通の言葉も多いので、字幕では色を付けない
    Term,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum ItemSlot {
    Weapon,
    Vitality,
    Spirit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Entity {
    pub kind: EntityKind,
    pub class_name: String,
    pub names: BTreeMap<LangCode, String>,
    /// `names.ja` のふりがな（漢字を含む名前だけ）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ruby: Option<Vec<RubySegment>>,
    /// `/assets/icons/...`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub slot: Option<ItemSlot>,
    /// スキルの持ち主（`"hero:{id}"`）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hero: Option<String>,
    /// 持ち主の何番目のスキルか（1〜4。4 がウルト）。「ヘイズのウルト」をこのスキルにする
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ability_slot: Option<u8>,
    /// 呼ばれ方（人だけ。あだ名など）。名前と同じように、字幕の中で探す
    #[serde(default)]
    pub aliases: Vec<String>,
}

impl Entity {
    /// 日本語の読み辞書は日本語の名前だけを使う。それ以外は未翻訳の名前を英語で補う。
    pub fn spoken_name(&self, language: &str) -> Option<&String> {
        let localized = self.names.get(language);
        if language == "ja" {
            localized
        } else {
            localized.or_else(|| self.names.get("en"))
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RubySegment {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ruby: Option<String>,
}

/// 配信者の現在のランク（DESIGN.md 12 章）
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RankState {
    /// `tier * 10 + subrank`
    pub badge: u32,
    pub tier: u32,
    pub subrank: u32,
    /// 累積のランクポイント（最後のランクマッチ終了時点）。分からなければ None
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub points: Option<u32>,
    /// ティアの名前（言語ごと）
    pub names: BTreeMap<LangCode, String>,
    /// `/assets/rank/{badge}-{元の画像の URL のハッシュ}.webp`。アイコンをまだ取れていなければ None
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image: Option<String>,
    /// 今のサブランクの中での進み具合（ゲージ）。エターナスと未ランクは None
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub progress: Option<RankProgress>,
    /// エターナスのリーダーボードでの順位（地域を選んでいて、載っているときだけ）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub leaderboard: Option<LeaderboardRank>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderboardRank {
    pub region: crate::settings::Region,
    pub rank: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RankProgress {
    pub value: u32,
    pub max: u32,
}

/// アイテム説明のオーバーレイの見せ方
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ItemCardsView {
    pub hold_seconds: f32,
    /// 説明の言語（deadlock-api の言語名。例: `japanese`）
    pub language: String,
    pub anchor: crate::settings::Anchor,
}

/// 買ったアイテムのオーバーレイの見せ方
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PurchaseCardsView {
    pub hold_seconds: f32,
    /// 表示の言語（アイテムとヒーローの名前、統計のラベル）
    pub language: LangCode,
    pub anchor: crate::settings::Anchor,
    pub show_rate: bool,
}

/// いつもどおり使えるときは表示しない、ローカルの保存・引き継ぎのお知らせ。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum StorageNotice {
    Recovered,
    Restored,
    Reset,
    SettingsReset,
    StatisticsPending,
    StopPending,
    BackupUnavailable,
}

/// 操作パネルに返す設定。API キーはどこから読んだかだけ（キーそのものは返さない）
#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
pub struct SettingsView {
    /// アプリの版（操作パネルに出す）
    pub version: &'static str,
    pub revision: u32,
    pub settings: crate::settings::Settings,
    /// 自動のときも OS の言語を解決して返す
    pub locale: crate::locale::Locale,
    /// 今の字幕を作っている工程。ふだんは設定と同じ。ベータのコードで断られている間は Chrome のモード
    pub running: crate::settings::Engines,
    /// ベータのコードで断られた理由（断られたあとも、字幕は止めずに続けている）
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<TranscriptionError>,
    /// 断られたあとの続け方（自分のキーか、Chrome の作り方）
    #[ts(optional)]
    #[serde(rename = "continuesWith", skip_serializing_if = "Option::is_none")]
    pub continues_with: Option<crate::store::Fallback>,
    pub keys: crate::secrets::KeyStatus,
    /// この PC の Deadlock のウィンドウを読めるか（Windows だけ。ほかの OS では、OBS のソースから読む。DESIGN.md 18.8）
    #[serde(rename = "readsWindow")]
    pub reads_window: bool,
    /// 新しい版があれば、その版（デスクトップアプリが調べて知らせる。DESIGN.md 13.5）
    #[ts(optional)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update: Option<String>,
    /// 設定ファイルを読めない理由（OS のエラー）。そのときは変更をこの起動の間だけ当て、保存しない
    #[ts(optional)]
    pub unsaved: Option<String>,
    #[ts(optional)]
    #[serde(rename = "storageNotices", skip_serializing_if = "Option::is_none")]
    pub storage_notices: Option<Vec<StorageNotice>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microphone_error_is_flat_for_the_panel() {
        let e = TranscriptionError::Microphone {
            error: crate::audio::MicError::NotFound { name: "USB".into() },
        };
        assert_eq!(
            serde_json::to_value(&e).unwrap(),
            serde_json::json!({ "code": "microphone", "problem": "notFound", "name": "USB" })
        );
    }
}
