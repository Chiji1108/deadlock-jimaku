/**
 * 折り返さない字幕の行（`p`）が箱に収まらず頭が切れているとき、切れている位置を `--cut` に入れる
 * （行の中身 `.line` の左端から測る。収まっていれば消す）。Captions.svelte が、そこから文字をぼかして消す。
 * 収まっているかは文字の幅で決まり、CSS だけでは分からないので、大きさが変わるたびに測る
 */
export function clipped(p: HTMLElement) {
  const line = p.firstElementChild as HTMLElement;
  const measure = () => {
    const box = p.getBoundingClientRect();
    const inner = line.getBoundingClientRect();
    // LP の見本は縮めて出すことがあるので、CSS の px に戻す
    const scale = box.width / p.offsetWidth || 1;
    const cut = (box.left - inner.left) / scale;
    // 文字の始まり（.line の余白の内側）が、行の中身の左端より外にあれば、切れている
    const over =
      cut +
      parseFloat(getComputedStyle(p).paddingLeft) -
      parseFloat(getComputedStyle(line).paddingLeft);
    if (over > 0.5) line.style.setProperty("--cut", `${cut}px`);
    else line.style.removeProperty("--cut");
  };
  const observer = new ResizeObserver(measure);
  observer.observe(p);
  // 縁取りや影を変えると、中身の幅は同じまま余白だけが変わるので、外側の大きさで見る
  observer.observe(line, { box: "border-box" });
  return () => {
    observer.disconnect();
    line.style.removeProperty("--cut");
  };
}
