import type { Region } from "../generated/Region";

/** リーダーボードの地域の名前（操作パネルとランクのオーバーレイで使う） */
export const REGIONS: Record<Region, { ja: string; en: string }> = {
  Asia: { ja: "アジア", en: "Asia" },
  Europe: { ja: "ヨーロッパ", en: "Europe" },
  NAmerica: { ja: "北米", en: "N. America" },
  SAmerica: { ja: "南米", en: "S. America" },
  Oceania: { ja: "オセアニア", en: "Oceania" },
};

// Chromium には数値の地域コードがない環境がある。OBS とほかのブラウザで表記をそろえる。
function names(
  Asia: string,
  Europe: string,
  NAmerica: string,
  SAmerica: string,
  Oceania: string,
): Record<Region, string> {
  return { Asia, Europe, NAmerica, SAmerica, Oceania };
}
const regions: Record<string, Record<Region, string>> = {
  ru: names("Азия", "Европа", "Северная Америка", "Южная Америка", "Океания"),
  "zh-Hans": names("亚洲", "欧洲", "北美洲", "南美洲", "大洋洲"),
  "zh-Hant": names("亞洲", "歐洲", "北美洲", "南美洲", "大洋洲"),
  ko: names("아시아", "유럽", "북아메리카", "남아메리카", "오세아니아"),
  th: names("เอเชีย", "ยุโรป", "อเมริกาเหนือ", "อเมริกาใต้", "โอเชียเนีย"),
  vi: names("Châu Á", "Châu Âu", "Bắc Mỹ", "Nam Mỹ", "Châu Đại Dương"),
  id: names("Asia", "Eropa", "Amerika Utara", "Amerika Selatan", "Oseania"),
  de: names("Asien", "Europa", "Nordamerika", "Südamerika", "Ozeanien"),
  fr: names("Asie", "Europe", "Amérique du Nord", "Amérique du Sud", "Océanie"),
  es: names("Asia", "Europa", "América del Norte", "Sudamérica", "Oceanía"),
  "es-419": names("Asia", "Europa", "América del Norte", "Sudamérica", "Oceanía"),
  "pt-PT": names("Ásia", "Europa", "América do Norte", "América do Sul", "Oceânia"),
  "pt-BR": names("Ásia", "Europa", "América do Norte", "América do Sul", "Oceania"),
  it: names("Asia", "Europa", "Nord America", "America del Sud", "Oceania"),
  nl: names("Azië", "Europa", "Noord-Amerika", "Zuid-Amerika", "Oceanië"),
  pl: names("Azja", "Europa", "Ameryka Północna", "Ameryka Południowa", "Oceania"),
  uk: names("Азія", "Європа", "Північна Америка", "Південна Америка", "Океанія"),
  cs: names("Asie", "Evropa", "Severní Amerika", "Jižní Amerika", "Oceánie"),
  tr: names("Asya", "Avrupa", "Kuzey Amerika", "Güney Amerika", "Okyanusya"),
  el: names("Ασία", "Ευρώπη", "Βόρεια Αμερική", "Νότια Αμερική", "Ωκεανία"),
  hu: names("Ázsia", "Európa", "Észak-Amerika", "Dél-Amerika", "Óceánia"),
  ro: names("Asia", "Europa", "America de Nord", "America de Sud", "Oceania"),
  bg: names("Азия", "Европа", "Северноамерикански континент", "Южна Америка", "Океания"),
  sv: names("Asien", "Europa", "Nordamerika", "Sydamerika", "Oceanien"),
  da: names("Asien", "Europa", "Nordamerika", "Sydamerika", "Oceanien"),
  no: names("Asia", "Europa", "Nord-Amerika", "Sør-Amerika", "Oseania"),
  fi: names("Aasia", "Eurooppa", "Pohjois-Amerikka", "Etelä-Amerikka", "Oseania"),
};

export function regionName(region: Region, language: string) {
  if (language === "ja" || language === "en") return REGIONS[region][language];
  return regions[language]?.[region] ?? REGIONS[region].en;
}
