<script lang="ts">
  import { onMount } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import type { Segment } from "../../generated/Segment";
  import type { Topic } from "../../generated/Topic";
  import type { SubtitleDisplay } from "../../generated/SubtitleDisplay";
  import type { SubtitleStyle } from "../../generated/SubtitleStyle";
  import Captions from "../../lib/Captions.svelte";
  import { api } from "../../lib/api";
  import { loadGlossary } from "../../lib/glossary.svelte";
  import { applyFontImports, fontImports } from "../../lib/overlay-fonts";
  import { type Caption, keepCaptionRows, isReady, visibleLines } from "../../lib/subtitle-lines";
  import { connect, inObs } from "../../lib/ws";

  const segments = new SvelteMap<string, Caption>();
  let now = $state(Date.now());
  /** 見せ方は操作パネルで変え、サーバーから届く（接続直後にも届く） */
  let display = $state<SubtitleDisplay | undefined>();
  let look = $state<SubtitleStyle | undefined>();
  let targets = $state<string[] | undefined>();

  /** OBS のソースと見本は別のトピック。見本が履歴に混ざることはない。 */
  let sample = $state<Segment[]>([]);

  /** 表示時間は settledAt から数える。partial / final の間は消さない */
  const expiresAt = (s: Segment) =>
    s.settledAt === undefined || !display
      ? Infinity
      : s.settledAt + (display.holdSeconds + [...s.text].length * display.perCharSeconds) * 1000;

  const isLive = (s: Segment) => s.stage !== "discarded" && expiresAt(s) > now;

  const visible = $derived(
    display
      ? visibleLines(
          [...segments.values()]
            .filter((s) => isLive(s) && isReady(s, display!))
            .toSorted((a, b) => a.startedAt - b.startedAt),
          now,
          display,
        )
      : [],
  );

  onMount(() => {
    // OBS の中で開かれたか（はじめかたのチェックに使う）
    const obs = inObs();
    const topics: Topic[] = ["subtitle", "glossary", "display"];
    if (!obs && new URLSearchParams(location.search).has("preview")) topics.push("preview");
    if (obs) void api.updateSettings({ obsSeen: true }).catch(() => {});
    const tick = setInterval(() => {
      now = Date.now();
      for (const [id, s] of segments) if (!isLive(s)) segments.delete(id);
    }, 250);
    const disconnect = connect(
      topics,
      (msg) => {
        switch (msg.type) {
          case "snapshot":
            segments.clear();
            for (const s of msg.segments) segments.set(s.id, s);
            break;
          case "segment.upsert":
            segments.set(msg.segment.id, {
              ...msg.segment,
              fixedRows: segments.get(msg.segment.id)?.fixedRows,
            });
            break;
          // 辞書ができたとき（と接続直後）に届く
          case "glossary.updated":
            void loadGlossary();
            break;
          case "caption.sample":
            sample = [msg.segment];
            break;
          case "display":
            applyFontImports(
              fontImports(Object.values(msg.subtitleStyle.languages).map(({ font }) => font)),
            );
            if (targets && display) {
              keepCaptionRows(
                segments,
                { targets, position: display.sourcePosition },
                msg.translateTo,
              );
            }
            display = msg.subtitles;
            look = msg.subtitleStyle;
            targets = msg.translateTo;
            break;
        }
      },
      undefined,
      obs ? "subtitles" : undefined,
    );
    return () => {
      clearInterval(tick);
      disconnect();
    };
  });
</script>

<div class="box">
  <Captions
    segments={visible.length > 0 || !display ? visible : sample}
    {display}
    {look}
    {targets}
  />
</div>

<style>
  :global(html, body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
  }
  .box {
    position: fixed;
    inset: 0;
  }
</style>
