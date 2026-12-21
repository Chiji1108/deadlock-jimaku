<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    src,
    title,
    size,
    children,
  }: {
    src: string;
    title: string;
    size: [number, number];
    children?: Snippet;
  } = $props();
  let width = $state(0);
</script>

<!-- OBS と同じ寸法で組んだものを縮める。iframe の color-scheme は透明背景を保つために固定。 -->
<div
  style:aspect-ratio="{size[0]} / {size[1]}"
  class="relative w-full overflow-hidden rounded-lg bg-[#172b32] bg-[url(/skyline.svg)] bg-cover bg-center ring-1 ring-border"
  bind:clientWidth={width}
>
  <iframe
    tabindex="-1"
    {src}
    {title}
    class="pointer-events-none absolute top-0 left-0 origin-top-left border-0"
    width={size[0]}
    height={size[1]}
    style:transform="scale({width / size[0]})"
    style:color-scheme="light"
  ></iframe>
  {@render children?.()}
</div>
