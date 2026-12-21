// crates/core/src/rpc.rs が作る（`cargo test`）。手で書き換えない
import type { BetaRefusal } from "./BetaRefusal";
import type { CodeStatus } from "./CodeStatus";
import type { Fetched } from "./Fetched";
import type { FontEntry } from "./FontEntry";
import type { Glossary } from "./Glossary";
import type { Gpus } from "./Gpus";
import type { IconSource } from "./IconSource";
import type { KeyInput } from "./KeyInput";
import type { Mic } from "./Mic";
import type { Purchase } from "./Purchase";
import type { RankSampleInput } from "./RankSampleInput";
import type { RankState } from "./RankState";
import type { ReviewedText } from "./ReviewedText";
import type { ScreenStatus } from "./ScreenStatus";
import type { ServerModel } from "./ServerModel";
import type { SettingsPatch } from "./SettingsPatch";
import type { SettingsView } from "./SettingsView";
import type { StandardWord } from "./StandardWord";
import type { TermLibrary } from "./TermLibrary";
import type { TermTest } from "./TermTest";

/** 画面が呼べる関数。名前ごとの、入力と出力の型 */
export type Api = {
  settings: { input: null; output: SettingsView };
  updateSettings: { input: SettingsPatch; output: SettingsView };
  setKey: { input: KeyInput; output: SettingsView };
  setObsPassword: { input: string; output: SettingsView };
  obsInputs: { input: null; output: { Ok : Array<string> } | { Err : ScreenStatus } };
  joinBeta: { input: null; output: { Ok : CodeStatus } | { Err : BetaRefusal } };
  serverModels: { input: null; output: { [key in string]: ServerModel } };
  updateApp: { input: null; output: null };
  devices: { input: null; output: Array<Mic> };
  gpus: { input: null; output: Gpus | null };
  languages: { input: null; output: Array<string> };
  fonts: { input: null; output: Array<FontEntry> };
  downloadFont: { input: string; output: null };
  glossary: { input: null; output: Glossary | null };
  standardWords: { input: null; output: Array<StandardWord> };
  termLibrary: { input: string; output: TermLibrary };
  checkTerms: { input: TermTest; output: Array<ReviewedText> };
  fetchPersonIcon: { input: IconSource; output: Fetched };
  exportPeople: { input: null; output: string };
  rankSample: { input: RankSampleInput; output: RankState };
  forgetStats: { input: null; output: null };
  forgetSession: { input: string; output: null };
  openChrome: { input: null; output: null };
  resetChrome: { input: null; output: null };
  demo: { input: null; output: null };
  showPurchase: { input: Purchase; output: null };
};

/** `Api` の名前の一覧 */
export const CALLS = [
  "settings",
  "updateSettings",
  "setKey",
  "setObsPassword",
  "obsInputs",
  "joinBeta",
  "serverModels",
  "updateApp",
  "devices",
  "gpus",
  "languages",
  "fonts",
  "downloadFont",
  "glossary",
  "standardWords",
  "termLibrary",
  "checkTerms",
  "fetchPersonIcon",
  "exportPeople",
  "rankSample",
  "forgetStats",
  "forgetSession",
  "openChrome",
  "resetChrome",
  "demo",
  "showPurchase",
] as const satisfies readonly (keyof Api)[];
