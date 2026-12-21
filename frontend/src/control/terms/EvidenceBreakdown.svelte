<script lang="ts">
  import type { Evidence } from "../../generated/Evidence";
  import { copy } from "../copy";
  let { evidence }: { evidence: Evidence } = $props();
  const t = $derived(copy.review);
  const signed = (points: number) => (points > 0 ? `+${points}` : String(points));
</script>

<details class="mt-1 text-xs text-muted-foreground">
  <summary class="cursor-pointer py-0.5 hover:text-foreground">{t.evidence}</summary>
  <div class="mt-1.5 grid gap-2 rounded-lg border bg-background/60 p-2.5">
    <dl class="grid gap-1">
      {#each evidence.signals as [signal, points] (signal)}
        <div class="flex justify-between gap-2">
          <dt>{t.signal[signal]}</dt>
          <dd class="tabular-nums">{signed(points)}</dd>
        </div>
      {/each}
      <div class="mt-0.5 flex justify-between gap-2 border-t pt-1.5 font-semibold text-foreground">
        <dt>{t.band[evidence.band]}</dt>
        <dd class="tabular-nums">{signed(evidence.total)}</dd>
      </div>
    </dl>
    <p class="leading-relaxed">{t.points}</p>
  </div>
</details>
