// 表の形（src/schema.ts）から migrations/ の SQL を作る。当てるのは cf（`cf d1 migrations apply <id>`）
import { defineConfig } from "drizzle-kit";

export default defineConfig({
  dialect: "sqlite",
  schema: "./src/schema.ts",
  out: "./migrations",
  casing: "snake_case",
});
