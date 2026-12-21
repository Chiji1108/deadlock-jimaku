import particles from "../../../../crates/core/src/terms/korean-particles.json";
import type { Glossary } from "../../generated/Glossary";
import type { EntityKind } from "../../generated/EntityKind";
import type { ReviewedText } from "../../generated/ReviewedText";
import type { RuleCondition } from "../../generated/RuleCondition";
import type { TermRule } from "../../generated/TermRule";
import type { TermLibrary } from "../../generated/TermLibrary";
import { entityName } from "../../lib/glossary.svelte";

export type Match = Extract<ReviewedText, { type: "match" }>;
export type Edit = { rule: TermRule; existing: boolean };
export type EditRule = (draft: Edit) => void;
export type Test = (sentence: string) => void;
export const sections = ["test", "rules", "dictionary", "custom"] as const;
export type Section = (typeof sections)[number];
export const limit = 100;

export function sample(library: TermLibrary) {
  if (library.language === "ja" && library.examples[0])
    return `${library.examples[0].exclude}。${library.examples[0].keep}。`;
  return library.examples[0]?.exclude ?? library.sample;
}

export function newRule(language: string, word = "", match?: Match, next = "", prior = ""): Edit {
  // 同じ名前の別の出現まで変えないよう、直後の短い文脈か、文末なら直前の単語を提案する。
  const after =
    next.trim().match(/^[\p{L}\p{N}\p{M}'’_-]{1,32}(?=\s|[^\p{L}\p{N}\p{M}]|$)/u)?.[0] ?? "";
  const before =
    prior.trim().match(/(?:^|[^\p{L}\p{N}\p{M}])([\p{L}\p{N}\p{M}'’_-]{1,32})$/u)?.[1] ?? "";
  return {
    existing: false,
    rule: {
      id: crypto.randomUUID(),
      language,
      word,
      condition: after ? "after" : before ? "before" : "always",
      value: after || before,
      action: match && !match.include ? "keep" : "exclude",
      enabled: true,
    },
  };
}

// 編集だけで既存の優先順位が変わらないようにする。新しいルールは先頭。
export function updateRule(rules: TermRule[], rule: TermRule, remove = false) {
  if (remove) return rules.filter((existing) => existing.id !== rule.id);
  if (!rules.some((existing) => existing.id === rule.id)) return [rule, ...rules];
  return rules.map((existing) => (existing.id === rule.id ? rule : existing));
}

export function pattern(rule: TermRule) {
  const word = rule.word.trim();
  const value = rule.value.trim();
  const space = ["ja", "zh-Hans", "zh-Hant", "th"].includes(rule.language) ? "" : " ";
  switch (rule.condition) {
    case "before":
      return [value, word].join(space);
    case "after":
      return [word, value].join(rule.language === "ko" && koreanParticle(value) ? "" : space);
    case "phrase":
      return value;
    case "always":
      return word;
  }
}

export function ruleLabel(rule: TermRule, when: Record<RuleCondition, string>) {
  return [when[rule.condition], rule.condition === "always" ? "" : `“${rule.value}”`]
    .filter(Boolean)
    .join(" ");
}

const fold = (s: string) => s.normalize("NFKC").toLowerCase().replace(/\s+/g, " ").trim();

function koreanParticle(after: string) {
  return particles.includes(after.match(/^[\p{L}\p{N}_]+/u)?.[0] ?? "");
}

export function phraseContains(language: string, phrase: string, word: string) {
  const value = fold(phrase);
  const target = fold(word);
  if (!target) return false;
  if (["ja", "zh-Hans", "zh-Hant", "th"].includes(language)) return value.includes(target);
  let at = value.indexOf(target);
  while (at >= 0) {
    const right = value.slice(at + target.length);
    if (
      !/[\p{L}\p{N}_]$/u.test(value.slice(0, at)) &&
      (!/^[\p{L}\p{N}_]/u.test(right) || (language === "ko" && koreanParticle(right)))
    )
      return true;
    at = value.indexOf(target, at + target.length);
  }
  return false;
}

export function searchDictionary(
  dictionary: Glossary,
  language: string,
  kind: EntityKind | "",
  query: string,
) {
  const q = fold(query);
  const byName = new Intl.Collator(language);
  return Object.entries(dictionary.entities)
    .filter(([, e]) => !kind || kind === e.kind)
    .flatMap(([id, entity]) => {
      const name = entityName(entity, language);
      const names = [
        ...new Set(
          [name, entity.names.en, ...entity.aliases, ...Object.values(entity.names)].filter(
            (value): value is string => !!value,
          ),
        ),
      ];
      const match = names.find((n) => fold(n).includes(q));
      if (q && !match) return [];
      const detail = [
        ...new Set([entity.names.en, match, ...entity.aliases].filter((n) => n && n !== name)),
      ].join(" · ");
      const score = q && names.some((n) => fold(n) === q) ? 0 : fold(name).startsWith(q) ? 1 : 2;
      return [{ id, entity, name, detail, score }];
    })
    .toSorted((a, b) => a.score - b.score || byName.compare(a.name, b.name));
}

export function numbered(parts: ReviewedText[]) {
  let count = 0;
  return parts.map((part, index) =>
    part.type === "text" ? part : { ...part, number: ++count, index },
  );
}
