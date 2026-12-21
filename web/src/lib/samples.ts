import languages from "../../../crates/core/src/languages.json";
import lines from "../../../crates/core/src/demo-lines.json";
import type { Segment } from "../../../frontend/src/generated/Segment";
import type { Token } from "../../../frontend/src/generated/Token";

export { languages };

// Only the hand-authored samples are read here. The site never receives audio.
const samples: Record<string, string[]> = lines;

function tokens(code: string, index: number): Token[] {
  const text = samples[code]?.[index];
  if (!text) throw new Error(`Missing caption sample in ${code} at ${index}`);
  const parts: Token[] = [];
  let start = 0;
  for (const match of text.matchAll(/\{([^|}]+)\|([^}]+)\}|\[([^|\]]+)\|([^\]]+)\]/gu)) {
    if (match.index > start) parts.push({ t: "text", text: text.slice(start, match.index) });
    if (match[1]) parts.push({ t: "entity", ref: match[1], spoken: match[2] });
    else if (match[3]) parts.push({ t: "text", text: match[3], ruby: match[4] });
    start = match.index + match[0].length;
  }
  if (start < text.length) parts.push({ t: "text", text: text.slice(start) });
  return parts;
}

export function sample(lang: string, translation: string, index: number): Segment {
  const source = tokens(lang, index);
  return {
    id: `${lang}-${translation}-${index}`,
    stage: "enriched",
    startedAt: 0,
    lang,
    text: source.map((t) => t.t === "text" ? t.text : t.spoken).join(""),
    enriched: {
      source,
      translations: translation ? { [translation]: tokens(translation, index) } : {},
    },
  };
}
