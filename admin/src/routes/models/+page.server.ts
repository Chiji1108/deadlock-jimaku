import { listTasks, setTask, spending } from "deadlock-jimaku-server/admin";
import { attempt, db, vault } from "#lib/server/admin.ts";
import type { Actions, PageServerLoad } from "./$types";

/** 今のモデルの費用を出す日数（今日を含む） */
const COST_DAYS = 30;

export const load: PageServerLoad = async () => {
  const [tasks, spend] = await Promise.all([listTasks(db(), vault()), spending(db(), COST_DAYS)]);
  return { tasks, spend, days: COST_DAYS };
};

export const actions: Actions = {
  model: async ({ request }) => {
    const form = await request.formData();
    return attempt(() =>
      setTask(db(), vault(), String(form.get("task")), { model: String(form.get("model")) }),
    );
  },
  enabled: async ({ request }) => {
    const form = await request.formData();
    return attempt(() =>
      setTask(db(), vault(), String(form.get("task")), { enabled: form.get("enabled") === "true" }),
    );
  },
};
