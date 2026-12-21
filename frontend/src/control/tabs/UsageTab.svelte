<script lang="ts">
  import { ui } from "../../lib/locale.svelte";
  import { copy } from "../copy";

  import Help from "../parts/Help.svelte";
  import * as Card from "$lib/components/ui/card";
  import type { Use } from "../../generated/Use";
  import { PROVIDER_NAMES } from "../../lib/engines";
  import { panel } from "../panel.svelte";
  import { total, unpriced as hasUnpriced, usd } from "../usage";

  const rows: { use: Use; name: string; audio: boolean }[] = $derived([
    { use: "realtime", name: copy.keys.interim, audio: true },
    { use: "batch", name: copy.keys.final, audio: true },
    { use: "translate", name: copy.keys.terms, audio: false },
    { use: "furigana", name: copy.keys.furigana, audio: false },
    { use: "readings", name: copy.keys.dictionary, audio: false },
  ]);
  const columns = $derived([
    { key: "session", name: copy.keys.session },
    { key: "month", name: copy.keys.month },
  ] as const);

  const minutes = (s: number) =>
    s < 60 ? copy.keys.seconds(Math.round(s)) : copy.keys.minutes((s / 60).toFixed(1));
  const tokens = (n: number) =>
    ui.locale === "en"
      ? copy.keys.tokens(n.toLocaleString("en"))
      : n < 10_000
        ? copy.keys.tokens(String(n))
        : copy.keys.tenThousand((n / 10_000).toFixed(1));

  const unpriced = $derived(columns.some((c) => hasUnpriced(panel.usage?.[c.key])));
</script>

<Card.Root>
  <Card.Header>
    <Card.Title class="flex items-center gap-1.5"
      >{copy.keys.cost}<Help>{copy.keys.costHelp}</Help></Card.Title
    >
  </Card.Header>
  <Card.Content>
    <div
      class="grid grid-cols-[minmax(0,1fr)_auto_auto] gap-x-2 wrap-anywhere sm:gap-x-6 gap-y-2 text-sm"
    >
      <div></div>
      {#each columns as c (c.key)}
        <div class="text-right text-xs text-muted-foreground">{c.name}</div>
      {/each}
      {#each rows as r (r.use)}
        <div>{r.name}</div>
        {#each columns as c (c.key)}
          {@const a = panel.usage?.[c.key][r.use]}
          <div class="text-right tabular-nums">
            {usd(a?.usd ?? 0)}
            <div class="text-xs text-muted-foreground">
              {r.audio ? minutes(a?.seconds ?? 0) : tokens(a?.tokens ?? 0)}
            </div>
          </div>
        {/each}
      {/each}
      <div class="border-t pt-2 font-medium">{copy.keys.total}</div>
      {#each columns as c (c.key)}
        <div class="border-t pt-2 text-right font-medium tabular-nums">
          {usd(total(panel.usage?.[c.key]))}
        </div>
      {/each}
    </div>
    {#if panel.viaServer}
      <p class="mt-4 text-xs text-muted-foreground">
        {copy.keys.beta}
      </p>
    {/if}
    {#if unpriced}
      <p class="mt-4 text-xs text-muted-foreground">
        {copy.keys.unpriced}
      </p>
    {/if}
  </Card.Content>
</Card.Root>
