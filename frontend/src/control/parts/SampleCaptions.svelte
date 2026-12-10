<script lang="ts">
  // 入れた名前が字幕でどう見えるかの見本。字幕の見た目は「字幕」のタブの設定のまま、欄に収まる大きさにする。
  // 翻訳先は全部出す（どの言語でどの名前になるかを確かめられる）
  import type { Snippet } from "svelte";
  import type { Segment } from "../../generated/Segment";
  import Captions from "../../lib/Captions.svelte";
  import { panel } from "../panel.svelte";

  let {
    segments,
    empty,
    children,
  }: {
    segments: Segment[];
    /** 見本がないときに出す言葉 */
    empty: string;
    /** 見本の下の説明 */
    children: Snippet;
  } = $props();

  const s = $derived(panel.settings!);
  const [SOURCE, TRANSLATION] = [30, 20];
  const display = $derived({
    ...s.subtitleDisplay,
    showSource: true,
    fontSize: SOURCE,
    translationFontSize: TRANSLATION,
  });
  // 枠の高さは、行の数に合わせる（翻訳先が多いと、上の字幕が枠からはみ出して隠れる）。
  // 1 行の高さは文字の 1.6 倍と見ておく（行間と、字幕どうしのすき間。翻訳先 4 つ・字幕 2 つで実測して収まる）
  const height = $derived(
    Math.max(192, segments.length * (SOURCE + TRANSLATION * s.translateTo.length) * 1.6 + 32),
  );
</script>

<figure class="flex flex-col gap-1.5">
  <div
    style:height="{height}px"
    class="relative overflow-hidden rounded-lg border bg-[radial-gradient(ellipse_at_30%_20%,#3b4a5e,#11151c_70%)]"
  >
    {#if segments.length}
      <Captions {segments} {display} look={s.subtitleStyle} targets={s.translateTo} />
    {:else}
      <p class="absolute inset-0 flex items-center justify-center text-sm text-white/70">{empty}</p>
    {/if}
  </div>
  <figcaption class="text-xs text-muted-foreground">{@render children()}</figcaption>
</figure>
