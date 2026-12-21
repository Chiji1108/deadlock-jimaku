import text from "../../../../CHANGELOG.en.md?raw";

export const GET = () =>
  new Response(text, { headers: { "content-type": "text/markdown; charset=utf-8" } });
