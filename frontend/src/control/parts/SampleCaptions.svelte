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
  const display = $derived({
    ...s.subtitleDisplay,
    showSource: true,
    fontSize: 30,
    translationFontSize: 20,
  });
</script>

<figure class="flex flex-col gap-1.5">
  <div
    class="relative h-48 overflow-hidden rounded-lg border bg-[radial-gradient(ellipse_at_30%_20%,#3b4a5e,#11151c_70%)]"
  >
    {#if segments.length}
      <Captions {segments} {display} look={s.subtitleStyle} targets={s.translateTo} />
    {:else}
      <p class="absolute inset-0 flex items-center justify-center text-sm text-white/70">{empty}</p>
    {/if}
  </div>
  <figcaption class="text-xs text-muted-foreground">{@render children()}</figcaption>
</figure>
