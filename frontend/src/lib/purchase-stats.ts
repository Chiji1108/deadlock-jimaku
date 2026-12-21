// 買ったアイテムに添える統計の見せ方（DESIGN.md 18.4）

/** 購入率、購入時刻、購入頻度のバッジ 2 種、購入時刻のバッジ 2 種。 */
const terms = (
  share: string,
  boughtAt: string,
  rare: string,
  staple: string,
  early: string,
  late: string,
) => ({ share, boughtAt, rare, staple, early, late });

const en = terms("Pick rate", "Avg. buy time", "Rare", "Staple", "Early", "Late");
const es = terms("Tasa de compra", "Tiempo medio", "Raro", "Habitual", "Pronto", "Tarde");
const pt = terms("Taxa de compra", "Tempo médio", "Raro", "Comum", "Cedo", "Tarde");

const labelsByCode = new Map(
  Object.entries({
    en,
    ja: terms("購入率", "平均の購入", "珍しい", "定番", "早い", "遅い"),
    ru: terms("Частота покупок", "Среднее время", "Редко", "Часто", "Рано", "Поздно"),
    "zh-Hans": terms("购买率", "平均购买时间", "罕见", "常用", "偏早", "偏晚"),
    "zh-Hant": terms("購買率", "平均購買時間", "罕見", "常用", "偏早", "偏晚"),
    ko: terms("구매율", "평균 구매 시간", "희귀", "인기", "빠름", "늦음"),
    th: terms("อัตราการซื้อ", "เวลาซื้อเฉลี่ย", "หายาก", "ยอดนิยม", "เร็ว", "ช้า"),
    vi: terms("Tỷ lệ mua", "Thời điểm mua TB", "Hiếm", "Phổ biến", "Sớm", "Muộn"),
    id: terms("Tingkat beli", "Rata-rata waktu beli", "Jarang", "Umum", "Awal", "Akhir"),
    de: terms("Kaufrate", "Ø Kaufzeit", "Selten", "Häufig", "Früh", "Spät"),
    fr: terms("Taux d’achat", "Temps moyen", "Rare", "Fréquent", "Tôt", "Tard"),
    es,
    "es-419": es,
    "pt-PT": pt,
    "pt-BR": pt,
    it: terms("Tasso d’acquisto", "Tempo medio", "Raro", "Comune", "Presto", "Tardi"),
    nl: terms("Kooppercentage", "Gem. kooptijd", "Zeldzaam", "Gangbaar", "Vroeg", "Laat"),
    pl: terms("Częstość zakupu", "Śr. czas zakupu", "Rzadko", "Często", "Wcześnie", "Późno"),
    uk: terms("Частота купівлі", "Середній час", "Рідко", "Часто", "Рано", "Пізно"),
    cs: terms("Míra nákupu", "Průměrný čas", "Vzácně", "Často", "Brzy", "Pozdě"),
    tr: terms("Alım oranı", "Ort. alım zamanı", "Nadir", "Yaygın", "Erken", "Geç"),
    el: terms("Αγορές", "Μέσος χρόνος", "Σπάνιο", "Συχνό", "Νωρίς", "Αργά"),
    hu: terms("Vételi arány", "Átlagos vételi idő", "Ritka", "Gyakori", "Korai", "Késői"),
    ro: terms("Rată de achiziție", "Timp mediu", "Rar", "Frecvent", "Devreme", "Târziu"),
    bg: terms("Честота", "Средно време", "Рядко", "Често", "Рано", "Късно"),
    sv: terms("Köpfrekvens", "Snittid för köp", "Sällsynt", "Vanligt", "Tidigt", "Sent"),
    da: terms("Købsrate", "Gns. købstid", "Sjælden", "Typisk", "Tidligt", "Sent"),
    no: terms("Kjøpsrate", "Snittid for kjøp", "Sjelden", "Vanlig", "Tidlig", "Sent"),
    fi: terms("Ostoaste", "Keskim. ostoaika", "Harva", "Yleinen", "Aikaisin", "Myöhään"),
  }),
);

export const LABEL_LANGUAGES = [...labelsByCode.keys()];
export const labels = (lang: string) => labelsByCode.get(lang) ?? en;

/** めったに買われないアイテムと、ほとんどの試合で買われるアイテムの線（そのヒーローの試合のうちの割合） */
const RARE = 0.02;
const STAPLE = 0.5;

export function badge(share: number): "rare" | "staple" | undefined {
  if (share < RARE) return "rare";
  if (share >= STAPLE) return "staple";
  return undefined;
}

/** 平均の時刻の何倍より前なら「早い」、何倍より後なら「遅い」か。差の秒数で決めると、序盤のアイテムは少し遅れただけで「遅い」になる */
const EARLY = 0.6;
const LATE = 1.5;

/** 買った時刻（試合の時計の秒）が、そのアイテムの平均と比べて早いか遅いか */
export function timing(seconds: number, average: number): "early" | "late" | undefined {
  if (seconds < average * EARLY) return "early";
  if (seconds > average * LATE) return "late";
  return undefined;
}

/** 10% より小さい割合は、小数 1 桁まで出す（0.4% と 4% を見分ける） */
export function percent(share: number, language = "en"): string {
  return new Intl.NumberFormat(labelsByCode.has(language) ? language : "en", {
    style: "percent",
    maximumFractionDigits: share < 0.1 ? 1 : 0,
  }).format(share);
}

/** 試合が始まってからの分と秒 */
export function clock(seconds: number): string {
  const total = Math.round(seconds);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
}
