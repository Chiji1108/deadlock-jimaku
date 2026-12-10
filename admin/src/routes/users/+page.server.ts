import { listUsers, setUser } from "deadlock-jimaku-server/admin";
import { attempt, db } from "#lib/server/admin.ts";
import type { Actions, PageServerLoad } from "./$types";

export const load: PageServerLoad = async () => ({ users: await listUsers(db()) });

export const actions: Actions = {
  revoked: async ({ request }) => {
    const form = await request.formData();
    return attempt(() => setUser(db(), String(form.get("id")), form.get("revoked") === "true"));
  },
};
