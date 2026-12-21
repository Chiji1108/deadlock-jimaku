<script lang="ts">
  import type { CheckScope } from "../../generated/CheckScope";
  import { copy } from "../copy";
  import { panel } from "../panel.svelte";
  import Help from "../parts/Help.svelte";

  let { remote, combined = false }: { remote: boolean; combined?: boolean } = $props();
  const t = $derived(copy.review);
  const s = $derived(panel.settings!);
  const options = ["all", "auto", "local"] as const;
  const scope = (value: CheckScope) =>
    panel.update(({ termRules }) => ({ termRules: { ...termRules, scope: value } }));
</script>

<fieldset class="flex min-w-0 flex-col gap-1">
  <legend class="mb-1 flex w-full items-center gap-1 text-xs font-medium text-muted-foreground"
    >{t.scope}<Help>{t.scopeHelp}</Help></legend
  >
  <select
    class="h-9 w-full min-w-0 rounded-lg border bg-card px-2 text-sm"
    aria-label={t.scope}
    value={s.termRules.scope}
    onchange={(e) => {
      const selected = options.find((o) => o === e.currentTarget.value);
      if (selected) void scope(selected);
    }}
  >
    {#each options as option (option)}<option value={option}>{t.scopeOptions[option]}</option
      >{/each}
  </select>
  {#if combined}
    <p class="text-xs text-muted-foreground">{t.combined}</p>
  {:else if s.termRules.scope === "all" && remote}
    <p class="text-xs text-muted-foreground">{t.scopeCost}</p>
  {/if}
</fieldset>
