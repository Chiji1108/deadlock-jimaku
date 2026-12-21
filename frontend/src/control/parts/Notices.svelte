<script lang="ts">
  import CircleAlertIcon from "@lucide/svelte/icons/circle-alert";
  import KeyRoundIcon from "@lucide/svelte/icons/key-round";
  import * as Alert from "$lib/components/ui/alert";
  import { Button } from "$lib/components/ui/button";
  import { toast } from "svelte-sonner";
  import type { StorageNotice } from "../../generated/StorageNotice";
  import { subtitleSize } from "../../lib/overlay-size";
  import { fallbackText, transcriptionErrorText } from "../status";
  import { panel } from "../panel.svelte";
  import { copy } from "../copy";
  import UpdateNotice from "./UpdateNotice.svelte";
  import MicAlerts from "./MicAlerts.svelte";

  const s = $derived(panel.settings!);
  let dismissed = $state<StorageNotice[]>([]);
  // 直った後で同じ問題が起きた場合は、もう一度知らせる。
  $effect(() => {
    const active = panel.view?.storageNotices ?? [];
    if (dismissed.some((notice) => !active.includes(notice))) {
      dismissed = dismissed.filter((notice) => active.includes(notice));
    }
  });
  let placed: number | undefined;
  // 高さは字幕の見た目・翻訳先の両方で変わる。どのページから変更しても案内を出す。
  $effect(() => {
    const [width, height] = subtitleSize(s);
    if (placed !== undefined && placed !== height && panel.obsSubtitles) {
      const t = copy.studio;
      const options = {
        id: "subtitle-size",
        description: t.dimensions(width, height),
        duration: 15_000,
      };
      if (height > placed) toast.warning(t.heightUp, options);
      else toast.info(t.heightDown, options);
    }
    placed = height;
  });
</script>

<UpdateNotice />
{#if panel.view?.fallback}
  {@const ownKeys = panel.view.continuesWith === "ownKeys"}
  <Alert.Root>
    <CircleAlertIcon />
    <Alert.Title>{ownKeys ? copy.status.ownKeys : copy.status.chrome}</Alert.Title>
    <Alert.Description>{fallbackText(panel.view.fallback, ownKeys)}</Alert.Description>
  </Alert.Root>
{/if}
{#if panel.view?.unsaved}
  <Alert.Root variant="destructive">
    <CircleAlertIcon />
    <Alert.Title>{copy.status.unsaved}</Alert.Title>
    <Alert.Description>
      {copy.status.unsavedHelp(panel.view.unsaved)}
    </Alert.Description>
  </Alert.Root>
{/if}
{#each panel.view?.storageNotices ?? [] as notice (notice)}
  {#if !dismissed.includes(notice)}
    {@const message = copy.status.storage[notice]}
    <Alert.Root variant={notice === "stopPending" ? "destructive" : "default"}>
      <CircleAlertIcon />
      <Alert.Title>{message.title}</Alert.Title>
      <Alert.Description class="flex flex-wrap items-center gap-2">
        <span>{message.detail}</span>
        {#if notice === "stopPending"}
          <Button size="sm" variant="outline" onclick={() => panel.update({})}>
            {copy.status.retryStop}
          </Button>
        {:else}
          <Button size="sm" variant="outline" onclick={() => dismissed.push(notice)}>
            {copy.studio.close}
          </Button>
        {/if}
      </Alert.Description>
    </Alert.Root>
  {/if}
{/each}
{#if panel.incompatibleSpeech}
  <Alert.Root>
    <CircleAlertIcon />
    <Alert.Title>{copy.status.japaneseOnly}</Alert.Title>
    <Alert.Description>
      <Button size="sm" variant="outline" onclick={() => (panel.tab = "engines")}
        >{copy.status.changeEngine}</Button
      >
    </Alert.Description>
  </Alert.Root>
{:else if panel.needsKey && !s.transcriptionEnabled}
  <Alert.Root>
    <KeyRoundIcon />
    <Alert.Title>{copy.status.required(copy.engines.keyNames(panel.missingKeys))}</Alert.Title>
    <Alert.Description class="flex flex-wrap gap-2 pt-1">
      <Button size="sm" onclick={() => (panel.tab = "keys")}>{copy.engines.enterKeys}</Button>
      <Button size="sm" variant="outline" onclick={panel.startWithChrome}>
        {copy.status.useChrome}
      </Button>
    </Alert.Description>
  </Alert.Root>
{/if}
{#if s.transcriptionEnabled && panel.transcriptionError}
  <Alert.Root variant="destructive">
    <CircleAlertIcon />
    <Alert.Title>{copy.status.interrupted}</Alert.Title>
    <Alert.Description>
      {copy.status.restart(transcriptionErrorText(panel.transcriptionError))}
    </Alert.Description>
  </Alert.Root>
{/if}
<MicAlerts />
