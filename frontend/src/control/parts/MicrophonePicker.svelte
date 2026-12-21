<script lang="ts">
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import RefreshCwIcon from "@lucide/svelte/icons/refresh-cw";
  import { Button } from "$lib/components/ui/button";
  import { panel } from "../panel.svelte";
  import { copy } from "../copy";
  let { refresh = false }: { refresh?: boolean } = $props();
  const t = $derived(copy.studio);
  const device = $derived(panel.settings!.micDevice ?? "");
  const id = $props.id();
</script>

<div class="field-label">
  <label for={id}>{t.device}</label>
  <div class="flex gap-2">
    <div class="relative min-w-0 flex-1">
      <select
        class="studio-select"
        {id}
        value={device}
        title={device || panel.mic?.name || t.defaultDevice}
        onfocus={() => void panel.refreshDevices()}
        onchange={(e) => panel.update({ micDevice: e.currentTarget.value })}
      >
        <option value="">{t.defaultDevice}</option>
        {#if device && !panel.mic}<option disabled value={device}>{device}</option>{/if}
        {#each panel.devices ?? [] as { name }}
          <option value={name}>{name}</option>
        {/each}
      </select>
      <ChevronDownIcon
        class="pointer-events-none absolute top-1/2 right-2.5 size-4 -translate-y-1/2 text-muted-foreground"
      />
    </div>
    {#if refresh || panel.devices?.length === 0 || (device && !panel.mic)}
      <Button
        variant="outline"
        size="icon"
        aria-label={t.refresh}
        onclick={panel.refreshDevices.bind(panel)}
      >
        <RefreshCwIcon />
      </Button>
    {/if}
  </div>
  {#if panel.devices?.length === 0 || (device && panel.devices && !panel.mic)}
    <span class="font-normal text-amber-800 dark:text-amber-300">{t.missingMic}</span>
  {/if}
</div>
