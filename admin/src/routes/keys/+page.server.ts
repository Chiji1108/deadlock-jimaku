import { addKey, listKeys, removeKey, setKey } from "deadlock-jimaku-server/admin";
import { attempt, db, vault } from "#lib/server/admin.ts";
import type { Actions, PageServerLoad } from "./$types";

export const load: PageServerLoad = () => listKeys(db(), vault());

export const actions: Actions = {
  add: async ({ request }) => {
    const form = await request.formData();
    const input = {
      provider: String(form.get("provider")),
      key: String(form.get("key")),
      memo: String(form.get("memo") ?? ""),
    };
    return attempt(() => addKey(db(), vault(), input));
  },
  enabled: async ({ request }) => {
    const form = await request.formData();
    return attempt(() => setKey(db(), String(form.get("id")), form.get("enabled") === "true"));
  },
  remove: async ({ request }) => {
    const form = await request.formData();
    return attempt(() => removeKey(db(), String(form.get("id"))));
  },
};
