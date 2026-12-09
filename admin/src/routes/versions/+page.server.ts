import { setSettings } from "deadlock-jimaku-server/admin";
import { attempt, db } from "#lib/server/admin.ts";
import type { Actions } from "./$types";

export const actions: Actions = {
  oldest: async ({ request }) => {
    const form = await request.formData();
    return attempt(() => setSettings(db(), { minVersion: String(form.get("minVersion")).trim() }));
  },
};
