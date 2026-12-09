// 更新の内容（リポジトリの CHANGELOG.md）。アプリがここから読んで、「更新しました」に出す
import text from "../../../CHANGELOG.md?raw";

export const GET = () =>
  new Response(text, { headers: { "content-type": "text/markdown; charset=utf-8" } });
