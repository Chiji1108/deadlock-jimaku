<script lang="ts">
  import { copy } from "../copy";

  // モード（おすすめの組み合わせ）を選ぶ。下の工程と同じ、選択済みのものが分かるボタンの一覧。
  // 選ぶ人が限られるモードは、「その他のモード」を開くと出る。
  // 自分で組んだ組み合わせ（カスタム）は、選ぶものではなく今の状態なので、一覧には入れず、下に 1 行で出す。
  // 1 つ覚えているので、モードを試したあとに戻れる（DESIGN.md 9.6）
  import ChevronIcon from "@lucide/svelte/icons/chevron-down";
  import { Button } from "$lib/components/ui/button";
  import { panel } from "../panel.svelte";
  import ModeBadges from "./ModeBadges.svelte";
  import { type Mode, providers } from "../../lib/engines";

  const s = $derived(panel.settings!);
  const t = $derived(s.engines);
  const mode = $derived(copy.engines.modeOf(t));
  const active = $derived(panel.view!.running);
  const paid = $derived(copy.engines.paidItems(active));
  /** 「その他のモード」を開いている。その中のモードを使っている間は、開いたまま */
  let opened = $state(false);
  const more = $derived(opened || !!mode?.more);
  const row =
    "flex flex-col gap-1 p-3 text-left transition-colors first:rounded-t-lg last:rounded-b-lg hover:bg-muted aria-pressed:bg-muted";
</script>

{#snippet dot(checked: boolean)}
  <span
    class="size-3 shrink-0 rounded-full border border-muted-foreground"
    class:bg-foreground={checked}
    class:border-foreground={checked}
  ></span>
{/snippet}

{#snippet option(m: Mode)}
  <button
    type="button"
    aria-pressed={mode?.name === m.name}
    class={row}
    onclick={() => panel.chooseMode(m.engines)}
  >
    <span class="flex flex-wrap items-center gap-2 text-sm">
      {@render dot(mode?.name === m.name)}
      <span class="font-medium">{m.label}</span>
      <ModeBadges mode={m} />
    </span>
    <!-- どのモードも同じ並びで、工程ごとの正確さを 3 段階で出す（見比べられるように。数字は title と、工程ごとの選択肢に出る） -->
    {#if s.micLanguage === "ja"}<span class="flex flex-wrap gap-x-4 pl-5 text-xs tabular-nums">
        {#each copy.engines.modeStats(m.engines, panel.serverModels) as stat (stat.label)}
          <span title="{stat.label}: {stat.value}">
            <span class="text-muted-foreground">{stat.label}</span>
            {stat.grade}
          </span>
        {/each}
      </span>{/if}
    <span class="pl-5 text-xs leading-relaxed text-muted-foreground">{m.hint}</span>
  </button>
{/snippet}

<div class="flex flex-col divide-y rounded-lg border" role="group" aria-label={copy.modes.mode}>
  {#each copy.engines.MODES.filter((m) => !m.more && (m.name !== "chromePlus" || s.micLanguage === "ja" || mode?.name === "chromePlus")) as m (m.name)}
    {@render option(m)}
  {/each}
  <button
    type="button"
    class="flex items-center gap-2 p-3 text-left text-xs text-muted-foreground transition-colors last:rounded-b-lg hover:bg-muted"
    aria-expanded={more}
    disabled={!!mode?.more}
    onclick={() => (opened = !opened)}
  >
    <ChevronIcon class={["size-3.5 transition-transform", more && "rotate-180"]} />
    {copy.modes.others}
  </button>
  {#if more}
    {#each copy.engines.MODES.filter((m) => m.more) as m (m.name)}
      {@render option(m)}
    {/each}
  {/if}
</div>
{#if !mode}
  <p class="mt-3 rounded-lg bg-muted p-3 text-xs text-muted-foreground">
    <span class="font-medium text-foreground">{copy.modes.custom}</span>
    {copy.modes.customHint}{#if paid.length}{copy.modes.needs}
      {paid.join(copy.modes.comma)}{copy.modes.keyList(
        copy.engines.keyNames(providers(active)),
      )}{:else}{copy.modes.noKeys}{/if}
  </p>
{:else if s.customEngines}
  <div class="mt-2">
    <Button
      variant="link"
      size="sm"
      class="h-auto p-0 text-xs text-muted-foreground"
      onclick={() => panel.chooseMode(s.customEngines!)}
    >
      {copy.modes.restore}
    </Button>
  </div>
{/if}
