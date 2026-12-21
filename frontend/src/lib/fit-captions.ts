/**
 * 新しい発話から、訳文も含めて丸ごと収まるぶんを残す。最新の発話だけでも高さを超えるときは
 * その発話を縮める。要素を取り除かず、訳文が増えたときも元の高さで測り直せるようにする。
 */
export function fitCaptions(heights: number[], available: number, gap: number) {
  const last = heights.length - 1;
  let first = last;
  const latest = heights[last] ?? 0;
  if (last < 0 || available <= 0) return { first: 0, scale: 1 };
  if (latest > available) return { first, scale: available / latest };
  let rest = available - latest;
  while (first > 0) {
    const older = (heights[first - 1] ?? 0) + gap;
    if (older > rest) break;
    rest -= older;
    first--;
  }
  return { first, scale: 1 };
}

const reflowWidth = (scale: number) => `${100 / scale}%`;

/** 1 発話だけでもあふれたときだけ、ソースの全幅で折り返し直す。一律縮小より大きな字を残せる。 */
function reflow(line: HTMLElement, available: number, minimum: number) {
  let low = minimum;
  let high = 1;
  line.style.maxWidth = "none";
  // 幅を広げすぎると小さくなる。約 1% きざみまでで止める。
  for (let i = 0; i < 6; i++) {
    const scale = (low + high) / 2;
    line.style.width = reflowWidth(scale);
    if (Math.ceil(line.offsetHeight * scale) <= available) low = scale;
    else high = scale;
  }
  line.style.width = reflowWidth(low);
  line.style.scale = String(low);
}

/** アニメーション中も変形前の高さで測る。古い発話を隠しても行の位置は変えない。 */
export function fitToSource(list: HTMLOListElement) {
  const box = list.parentElement;
  if (!box) return;
  function fit() {
    if (!box?.clientHeight) return;
    const lines = [...list.children].filter(
      (line): line is HTMLElement =>
        line instanceof HTMLElement && line.style.position !== "absolute",
    );
    const style = getComputedStyle(list);
    const padding = parseFloat(style.paddingTop) + parseFloat(style.paddingBottom);
    const available = Math.max(1, box.clientHeight - padding - 8);
    for (const line of lines) {
      if (line.style.scale) {
        line.style.scale = "";
        line.style.maxWidth = "";
        line.style.width = "";
      }
    }
    const { first, scale } = fitCaptions(
      lines.map((line) => line.offsetHeight),
      available,
      parseFloat(style.rowGap) || 0,
    );
    lines.forEach((line, index) => {
      line.toggleAttribute("data-overflow", index < first);
      if (index === lines.length - 1 && scale < 1) reflow(line, available, scale);
    });
  }
  let frame = 0;
  const sizes = new ResizeObserver(() => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(fit);
  });
  function watch() {
    sizes.disconnect();
    if (!box) return;
    sizes.observe(box);
    sizes.observe(list);
    for (const line of list.children) sizes.observe(line);
    fit();
  }
  const children = new MutationObserver(watch);
  children.observe(list, { childList: true });
  watch();
  return () => {
    cancelAnimationFrame(frame);
    sizes.disconnect();
    children.disconnect();
  };
}
