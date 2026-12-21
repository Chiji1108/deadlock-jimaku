import type { ChromeTask } from "../generated/ChromeTask";
import type { TermName } from "../generated/TermName";
import type { Token } from "../generated/Token";
import type { Translated } from "../generated/Translated";
import type { Translator } from "./speech";

/** 原文で用語になった回数を超えて、訳文の日常語まで強調しない。
 * 同じ名前が多ければ、Chrome が正式なつづりのまま残した所を優先する。 */
export function markNames(translation: string, terms: TermName[]) {
  const remaining = new Map<string, number>();
  for (const term of terms) remaining.set(term.ref, (remaining.get(term.ref) ?? 0) + 1);
  const distinct = new Map(terms.map((term) => [term.ref, term]));
  const matches = [...distinct.values()].flatMap((term) => {
    if (!term.en.trim()) return [];
    const escaped = term.en.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    // 日本語などでは英語名の前後に空白がなくてもよい。他の単語の一部（Rem と Remember）は避ける。
    const letter = String.raw`[\p{Script=Latin}\p{Script=Cyrillic}\p{Script=Greek}\p{M}\p{N}_]`;
    const word = new RegExp(`(?<!${letter})${escaped}(?!${letter})`, "giu");
    return [...translation.matchAll(word)].map(({ 0: spelling, index }) => ({
      start: index,
      end: index + spelling.length,
      ref: term.ref,
      exact: spelling === term.en,
    }));
  });
  // 先に重複を取り除く。同じ位置では、名前の長いものを優先する。
  let at = 0;
  const chosen = matches
    .toSorted((a, b) => a.start - b.start || b.end - a.end)
    .filter(({ start, end }) => {
      if (start < at) return false;
      at = end;
      return true;
    })
    .toSorted((a, b) => Number(b.exact) - Number(a.exact))
    .filter(({ ref }) => {
      const count = remaining.get(ref) ?? 0;
      if (!count) return false;
      remaining.set(ref, count - 1);
      return true;
    })
    .toSorted((a, b) => a.start - b.start);
  const tokens: Token[] = [];
  at = 0;
  for (const { start, end, ref } of chosen) {
    if (at < start) tokens.push({ t: "text", text: translation.slice(at, start) });
    tokens.push({ t: "entity", ref });
    at = end;
  }
  if (at < translation.length) tokens.push({ t: "text", text: translation.slice(at) });
  return tokens;
}

/** core に頼まれた文を訳す。途中の文は最新だけを訳し（訳している間に届いた文は、終わってから訳す）、
 * 確定の文はすべて訳す */
export class Translation {
  private latest?: ChromeTask;
  private translating = false;
  private disposed = false;

  constructor(
    private translators: Map<string, Translator>,
    private send: (translated: Translated) => void,
  ) {}

  has(language: string) {
    return this.translators.has(language);
  }

  dispose() {
    this.disposed = true;
    this.latest = undefined;
    for (const translator of this.translators.values()) translator.destroy?.();
    this.translators.clear();
  }

  onTask(task: ChromeTask) {
    if (this.disposed) return;
    if (task.final) {
      if (this.latest?.id === task.id) this.latest = undefined;
      void this.translate(task);
      return;
    }
    this.latest = task;
    void this.draft();
  }

  private async draft() {
    if (this.translating) return;
    this.translating = true;
    while (this.latest) {
      const task = this.latest;
      this.latest = undefined;
      await this.translate(task);
    }
    this.translating = false;
  }

  /** 訳せなかった言語は省く */
  private async translate({ id, text, terms, final }: ChromeTask) {
    const results = await Promise.all(
      [...this.translators].map(async ([lang, translator]) => {
        // ダウンロードしたモデルが無効になった場合、呼び出した時点で失敗することもある。
        let translated = "";
        try {
          translated = await translator.translate(text);
        } catch {
          // ほかの翻訳先はそのまま返す。
        }
        return [lang, markNames(translated, terms)] as const;
      }),
    );
    if (this.disposed) return;
    const translations = Object.fromEntries(results.filter(([, tokens]) => tokens.length > 0));
    this.send({ id, final, translations });
  }
}
