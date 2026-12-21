import type { anchor } from "./anchor-messages";

import type { Anchor } from "../generated/Anchor";

/** 3×3 の位置（左上から右下へ、操作パネルのボタンの並び順） */
export const anchors = (t: typeof anchor.ja): { value: Anchor; label: string }[] => [
  { value: "top-left", label: t.topLeft },
  { value: "top", label: t.top },
  { value: "top-right", label: t.topRight },
  { value: "left", label: t.left },
  { value: "center", label: t.center },
  { value: "right", label: t.right },
  { value: "bottom-left", label: t.bottomLeft },
  { value: "bottom", label: t.bottom },
  { value: "bottom-right", label: t.bottomRight },
];

/** CSS の place-items（縦・横） */
export function placeItems(anchor: Anchor): string {
  const block = anchor.startsWith("top") ? "start" : anchor.startsWith("bottom") ? "end" : "center";
  const inline = anchor.endsWith("left") ? "start" : anchor.endsWith("right") ? "end" : "center";
  return `${block} ${inline}`;
}
