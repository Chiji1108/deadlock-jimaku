import type { Entity } from "../generated/Entity";
import type { Glossary } from "../generated/Glossary";
import { api } from "./api";

let current = $state<Glossary | undefined>();
let latestRequest = 0;

export const glossary = {
  /** 一度でも読めたか */
  get ready() {
    return current !== undefined;
  },
  entity(ref: string): Entity | undefined {
    return current?.entities[ref];
  },
  /** 公式のゲーム名が全て英語と同じ言語。人名や追加の用語は判定から除く。 */
  gameNamesInEnglish(code: string, dictionary = current) {
    if (code === "en" || !dictionary?.languages.includes(code)) return false;
    const game = Object.values(dictionary.entities).filter(
      (entity) => entity.kind === "hero" || entity.kind === "ability" || entity.kind === "item",
    );
    return (
      game.length > 0 &&
      game.every((entity) => !entity.names[code] || entity.names[code] === entity.names.en)
    );
  },
  /** `class_name` から引く（ゲームの画面から読んだものは、参照ではなく `class_name` で届く） */
  named(kind: Entity["kind"], className: string): Entity | undefined {
    return Object.values(current?.entities ?? {}).find(
      (entity) => entity.kind === kind && entity.className === className,
    );
  },
  /**
   * その書き方を、話す言語での名前としてもう持っているもの（`except` の参照は除く）。
   * 同じ書き方が 2 つあると、字幕でどちらを指すかが決まらない
   */
  taken(name: string, lang: string, except?: string, dictionary = current): Entity | undefined {
    const wanted = name.trim().toLowerCase();
    return Object.entries(dictionary?.entities ?? {}).find(
      ([reference, entity]) => reference !== except && entity.names[lang]?.toLowerCase() === wanted,
    )?.[1];
  },
  /** アイテム（辞書の順） */
  get items(): Entity[] {
    return Object.values(current?.entities ?? {}).filter((entity) => entity.kind === "item");
  },
  /** ヒーローの参照と中身（辞書の順） */
  get heroes(): [string, Entity][] {
    return Object.entries(current?.entities ?? {}).filter(([, entity]) => entity.kind === "hero");
  },
};

/** サーバーのない LP の見本は、用意した辞書を渡す */
export function setGlossary(next: Glossary) {
  current = next;
}

/**
 * サーバーが glossary.updated を送ってきたら呼ぶ（接続直後にも届く）。
 * 呼び出しが重なったら最後のものだけを反映し、失敗したら今の辞書のまま次の通知を待つ。
 */
export async function loadGlossary() {
  const request = ++latestRequest;
  try {
    // 起動直後で、core がまだ辞書を作っていれば null
    const next = await api.glossary();
    if (next && request === latestRequest) current = next;
  } catch (e) {
    console.warn("failed to load glossary", e);
  }
}

/** その言語の公式名。辞書にない言語なら英語名にする */
export function entityName(entity: Entity, lang: string): string {
  return entity.names[lang] ?? entity.names.en ?? entity.className;
}
