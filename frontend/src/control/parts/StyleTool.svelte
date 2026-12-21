<script lang="ts">
  import { copy } from "../copy";

  // 文字の見た目の帯に並べるボタン。押すと、そばに枠が開いて、その項目を変えられる
  // （ダイアログにしないので、右のプレビューを見ながら変えられる）。標準から変えてあれば、印を付ける
  import type { Component, Snippet } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Popover from "$lib/components/ui/popover";

  let {
    label,
    name = label,
    icon: Icon,
    changed = false,
    hint,
    children,
  }: {
    /** ボタンに出す言葉（今の値を出すこともある） */
    label: string;
    /** 読み上げの名前（ボタンの言葉だけでは何か分からないとき） */
    name?: string;
    icon: Component;
    /** 標準から変えてある */
    changed?: boolean;
    /** マウスを乗せたときの説明 */
    hint?: string;
    children: Snippet;
  } = $props();
  const accessible = $derived(name === label ? name : `${name} · ${label}`);
</script>

<Popover.Root>
  <Popover.Trigger>
    {#snippet child({ props })}
      <Button
        variant="outline"
        size="sm"
        class="max-w-48"
        aria-label={changed ? copy.style.modified(accessible) : accessible}
        title={hint}
        {...props}
      >
        <Icon /><span class="truncate">{label}</span>
        {#if changed}<span class="size-1.5 shrink-0 rounded-full bg-primary"></span>{/if}
      </Button>
    {/snippet}
  </Popover.Trigger>
  <Popover.Content align="start" class="flex w-96 max-w-[calc(100vw-2rem)] flex-col gap-4">
    {@render children()}
  </Popover.Content>
</Popover.Root>
