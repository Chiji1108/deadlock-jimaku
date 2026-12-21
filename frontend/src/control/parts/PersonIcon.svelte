<script lang="ts">
  import { copy } from "../copy";

  // 人のアイコン。丸いアイコンそのものがボタンで、押すとメニューが開き、どこから持ってくるかを選ぶ
  // （画像のファイル、Twitch・YouTube のチャンネル、自分なら Steam）。URL は、選んでから入力欄を出す
  import CameraIcon from "@lucide/svelte/icons/camera";
  import ImageIcon from "@lucide/svelte/icons/image";
  import LinkIcon from "@lucide/svelte/icons/link";
  import TrashIcon from "@lucide/svelte/icons/trash-2";
  import UserIcon from "@lucide/svelte/icons/user";
  import type { Component } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import * as Popover from "$lib/components/ui/popover";

  let {
    icon,
    busy = false,
    onfile,
    onurl,
    onsteam,
    onremove,
  }: {
    /** 今のアイコン（`/people/` のファイル名） */
    icon?: string;
    /** 取っている途中 */
    busy?: boolean;
    onfile: (file: File) => void;
    onurl: (url: string) => void;
    /** Steam のアイコンを使えるときだけ渡す */
    onsteam?: () => void;
    onremove: () => void;
  } = $props();

  let open = $state(false);
  /** メニューの中で、URL の入力欄を出している */
  let asking = $state(false);
  let url = $state("");
  let input = $state<HTMLInputElement>();

  /** メニューを閉じてから動かす */
  function choose(run: () => void) {
    open = false;
    run();
  }

  function pick(event: Event) {
    const target = event.currentTarget as HTMLInputElement;
    const file = target.files?.[0];
    target.value = "";
    if (file) onfile(file);
  }
</script>

{#snippet item(Icon: Component, label: string, run: () => void)}
  <Button variant="ghost" size="sm" class="justify-start" onclick={run}>
    <Icon />{label}
  </Button>
{/snippet}

<Popover.Root bind:open onOpenChange={(next) => next && ((asking = false), (url = ""))}>
  <Popover.Trigger>
    {#snippet child({ props })}
      <button
        {...props}
        type="button"
        class="group relative size-16 shrink-0 rounded-full outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-60"
        aria-label={copy.profiles.editIcon}
        title={copy.profiles.editIcon}
        disabled={busy}
      >
        <span
          class="flex size-full items-center justify-center overflow-hidden rounded-full bg-muted"
        >
          {#if icon}
            <img class="size-full object-cover" src="/people/{icon}" alt="" />
          {:else}
            <UserIcon class="size-7 text-muted-foreground" />
          {/if}
        </span>
        <span
          class="absolute -right-0.5 -bottom-0.5 flex size-6 items-center justify-center rounded-full border bg-background text-foreground shadow-xs group-hover:bg-muted"
        >
          <CameraIcon class="size-3.5" />
        </span>
      </button>
    {/snippet}
  </Popover.Trigger>
  <Popover.Content align="start" class="flex w-72 max-w-[calc(100vw-2rem)] flex-col gap-1 p-2">
    {#if asking}
      <form
        class="flex flex-col gap-2 p-1"
        onsubmit={(e) => {
          e.preventDefault();
          const value = url.trim();
          if (value) choose(() => onurl(value));
        }}
      >
        <label class="text-sm font-medium" for="person-icon-url">{copy.profiles.channelUrl}</label>
        <Input id="person-icon-url" placeholder="https://www.twitch.tv/…" bind:value={url} />
        <div class="flex justify-end gap-2">
          <Button type="button" variant="ghost" size="sm" onclick={() => (asking = false)}
            >{copy.profiles.back}</Button
          >
          <Button type="submit" size="sm" disabled={!url.trim()}>{copy.profiles.getIcon}</Button>
        </div>
      </form>
    {:else}
      {@render item(ImageIcon, copy.profiles.chooseImage, () => choose(() => input?.click()))}
      {@render item(LinkIcon, copy.profiles.channel, () => (asking = true))}
      {#if onsteam}
        {@render item(UserIcon, copy.profiles.steam, () => choose(onsteam))}
      {/if}
      {#if icon}
        {@render item(TrashIcon, copy.profiles.removeIcon, () => choose(onremove))}
      {/if}
    {/if}
  </Popover.Content>
</Popover.Root>
<input
  bind:this={input}
  type="file"
  accept="image/png,image/jpeg,image/webp,image/gif"
  class="hidden"
  onchange={pick}
/>
