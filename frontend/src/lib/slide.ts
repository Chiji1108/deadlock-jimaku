import type { AnimationConfig } from "svelte/animate";
import { cubicOut } from "svelte/easing";

/**
 * 並びが変わった行を縦方向に滑らせる。
 * svelte/animate の flip は大きさの変化も scale で補間するため、partial → final で
 * 行の幅が変わると文字が潰れて見える。字幕では位置だけを補間する。
 * 動かす量は、字幕を出す端の側の辺で測る（行の高さが変わっても、その端に近い辺は跳ねない）。
 */
export function slide(
  _node: Element,
  { from, to }: { from: DOMRect; to: DOMRect },
  { duration = 200, edge = "bottom" }: { duration?: number; edge?: "bottom" | "top" } = {},
): AnimationConfig {
  const dy = edge === "top" ? from.top - to.top : from.bottom - to.bottom;
  return {
    duration,
    easing: cubicOut,
    css: (_t, u) => `transform: translateY(${u * dy}px)`,
  };
}
