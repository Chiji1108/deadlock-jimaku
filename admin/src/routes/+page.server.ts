import { setSettings, spending } from "deadlock-jimaku-server/admin";
import { day } from "deadlock-jimaku-server/db";
import { attempt, db } from "#lib/server/admin.ts";
import type { Actions, PageServerLoad } from "./$types";

/** 費用を見る期間（今日を含む日数）。`all` は記録のある日すべて */
const PERIODS = ["30", "90", "all"] as const;
const DAY_MS = 86_400_000;

export const load: PageServerLoad = async ({ url }) => {
  const period = PERIODS.find((p) => p === url.searchParams.get("days")) ?? "30";
  const days = period === "all" ? undefined : Number(period);
  const now = Date.now();
  const spend = await spending(db(), days, now);
  const today = day(now);
  // グラフの初めの日。全部のときは、記録のいちばん古い日
  const from = days ? day(now - (days - 1) * DAY_MS) : (spend[0]?.day ?? today);
  return { period, spend, from, today };
};

export const actions: Actions = {
  limits: async ({ request }) => {
    const form = await request.formData();
    const change = {
      dailyUsd: Number(form.get("dailyUsd")),
      codeDailyUsd: Number(form.get("codeDailyUsd")),
    };
    return attempt(() => setSettings(db(), change));
  },
  closed: async ({ request }) => {
    const form = await request.formData();
    return attempt(() => setSettings(db(), { closed: form.get("closed") === "true" }));
  },
};
