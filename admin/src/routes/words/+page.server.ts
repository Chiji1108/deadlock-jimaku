import { listWords } from "deadlock-jimaku-server/admin";
import { db } from "#lib/server/admin.ts";
import type { PageServerLoad } from "./$types";

export const load: PageServerLoad = () => listWords(db());
