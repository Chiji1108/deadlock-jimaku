<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import MaximizeIcon from "@lucide/svelte/icons/maximize-2";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { copy } from "../copy";
  import OverlayFrame from "./OverlayFrame.svelte";

  let {
    src,
    title,
    size = [1920, 1080],
    children,
  }: {
    src: string;
    title: string;
    size?: [number, number];
    /** 大きさの横（右）に並べるもの */
    children?: Snippet;
  } = $props();

  const t = $derived(copy.studio);
  const dimensions = $derived(`${size[0]} × ${size[1]} px`);
  let actual = $state(false);
  let fitWidth = $state(0);
  let viewport: HTMLDivElement;

  async function toggleSize() {
    actual = !actual;
    if (!actual) return;
    await tick();
    // 中央の字幕を拡大した直後にも見えるようにする。はみ出た部分はスクロールで読める。
    viewport.scrollLeft = (viewport.scrollWidth - viewport.clientWidth) / 2;
  }
</script>

<Dialog.Root
  onOpenChange={(open) => {
    if (open) actual = false;
  }}
>
  <figure style:max-width="{size[0]}px" class="mx-auto flex w-full flex-col gap-3">
    <OverlayFrame {src} {title} {size}>
      <Dialog.Trigger
        class="group absolute inset-0 cursor-zoom-in rounded-lg focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-white"
        aria-label={t.expand}
        title={t.expand}
      >
        <span
          class="absolute top-1.5 right-1.5 grid size-7 place-items-center rounded-md bg-black/50 text-white opacity-75 group-hover:opacity-100 group-focus-visible:opacity-100"
        >
          <MaximizeIcon class="size-3.5" />
        </span>
      </Dialog.Trigger>
    </OverlayFrame>
    <figcaption class="flex flex-wrap items-center justify-between gap-2">
      <span class="text-xs whitespace-nowrap text-muted-foreground tabular-nums">
        {dimensions}
      </span>
      {@render children?.()}
    </figcaption>
  </figure>
  <Dialog.Content
    class="max-h-[95dvh] grid-cols-[minmax(0,1fr)] gap-3 overflow-auto p-4"
    style="max-width: min(calc(100vw - 1.5rem), {Math.max(720, size[0]) + 32}px);"
  >
    <div class="flex flex-wrap items-center justify-between gap-2 pr-10">
      <div>
        <Dialog.Title>{title}</Dialog.Title>
        <Dialog.Description class="text-xs tabular-nums">{dimensions}</Dialog.Description>
      </div>
      {#if actual || (fitWidth > 0 && fitWidth !== size[0])}
        <Button variant="outline" size="sm" onclick={toggleSize}>
          {actual ? t.fit : t.fullSize}
        </Button>
      {/if}
    </div>
    <div bind:this={viewport} class="max-h-[calc(95dvh-8rem)] overflow-auto rounded-lg">
      <div
        bind:clientWidth={fitWidth}
        class="mx-auto"
        style:width={actual ? `${size[0]}px` : `min(100%, (95dvh - 8rem) * ${size[0] / size[1]})`}
      >
        <OverlayFrame {src} {title} {size} />
      </div>
    </div>
  </Dialog.Content>
</Dialog.Root>
