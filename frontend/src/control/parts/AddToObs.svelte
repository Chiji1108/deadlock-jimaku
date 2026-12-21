<script lang="ts">
  import CheckIcon from "@lucide/svelte/icons/check";
  import CopyIcon from "@lucide/svelte/icons/copy";
  import GripIcon from "@lucide/svelte/icons/grip-vertical";
  import { onDestroy } from "svelte";
  import { toast } from "svelte-sonner";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import * as Popover from "$lib/components/ui/popover";
  import { ui } from "../../lib/locale.svelte";
  import { copy } from "../copy";

  let {
    url,
    name,
    size,
    hint,
    compact = false,
  }: {
    url: string;
    name: string;
    size: [number, number];
    hint: string;
    compact?: boolean;
  } = $props();
  const t = $derived(copy.studio);
  let copied = $state(false);
  let help = $state(false);
  let reset: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(reset));

  function drag(e: DragEvent) {
    if (!e.dataTransfer) return;
    const u = new URL(url);
    u.searchParams.set("layer-name", `${ui.name} (${name})`);
    u.searchParams.set("layer-width", String(size[0]));
    u.searchParams.set("layer-height", String(size[1]));
    const dragUrl = u.toString().replaceAll("+", "%20");
    e.dataTransfer.clearData();
    e.dataTransfer.setData("text/uri-list", dragUrl);
    e.dataTransfer.setData("text/plain", dragUrl);
    e.dataTransfer.effectAllowed = "copy";
  }

  async function copyUrl() {
    try {
      await navigator.clipboard.writeText(url);
    } catch {
      help = true;
      toast.error(t.copyManually);
      return;
    }
    copied = true;
    clearTimeout(reset);
    reset = setTimeout(() => (copied = false), 1800);
  }
</script>

<div class={["flex flex-col gap-2", !compact && "rounded-xl border bg-card p-3 shadow-xs"]}>
  <div class="flex flex-wrap items-center gap-2">
    <div
      draggable="true"
      ondragstart={drag}
      role="note"
      class="flex min-h-10 min-w-fit flex-1 cursor-grab items-center justify-center gap-2 rounded-lg border border-dashed border-muted-foreground/70 bg-muted/40 px-3 py-2 text-[13px] font-semibold select-none hover:bg-muted active:cursor-grabbing"
    >
      <GripIcon class="size-4 shrink-0" />{t.drag}
    </div>
    <Button variant="outline" size="sm" class="h-10 grow text-xs" onclick={copyUrl}>
      {#if copied}<CheckIcon />{t.copied}{:else}<CopyIcon />{t.copy}{/if}
    </Button>
  </div>
  <div
    class="flex flex-wrap items-center justify-between gap-x-2 gap-y-1 text-xs leading-relaxed text-muted-foreground"
  >
    <p class="min-w-36 flex-1">{t.addObs}</p>
    <Popover.Root bind:open={help}>
      <Popover.Trigger class="py-1 underline underline-offset-2 hover:text-foreground"
        >{t.obsGuide}</Popover.Trigger
      >
      <Popover.Content
        align="end"
        class="max-h-(--bits-popover-content-available-height) w-80 max-w-[calc(100vw-1rem)] gap-3 overflow-y-auto text-sm text-muted-foreground"
      >
        <p>{t.drop(name)}</p>
        <p>{t.paste(...size)}</p>
        <Input
          aria-label="URL"
          value={url}
          readonly
          class="font-mono text-xs"
          onfocus={(e) => e.currentTarget.select()}
        />
        <p>{hint}</p>
        <p>{t.performance}</p>
      </Popover.Content>
    </Popover.Root>
  </div>
</div>
