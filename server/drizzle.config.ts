// 表の形（src/schema.ts）から migrations/ の SQL を作る。0.15 の適用は DESIGN.md 17.5 の順で行う
import { defineConfig } from "drizzle-kit";

export default defineConfig({
  dialect: "sqlite",
  schema: "./src/schema.ts",
  out: "./migrations",
  casing: "snake_case",
});
