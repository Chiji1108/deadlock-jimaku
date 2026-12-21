<script lang="ts">
  import { copy } from "../copy";

  import { chromeProblem } from "../status";
  import RotateCcwIcon from "@lucide/svelte/icons/rotate-ccw";
  import RefreshCwIcon from "@lucide/svelte/icons/refresh-cw";
  import ExternalLinkIcon from "@lucide/svelte/icons/external-link";
  // 字幕に使う Chrome のウィンドウの今の状態と、開き直す・リセットする操作。途中の字幕を Chrome が作るときだけ出す
  import * as Alert from "$lib/components/ui/alert";
  import { Button } from "$lib/components/ui/button";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import { panel } from "../panel.svelte";
  import { anyPaid, chromeFinals } from "../../lib/engines";

  const s = $derived(panel.settings!);
  const t = $derived(panel.view!.running);
  /** Chrome のウィンドウが字幕を止めている理由。止まっているか、回線の回復を待っている */
  const problem = $derived(chromeProblem(panel.chromeStatus));
  /** 鍵の要る工程があるか、確定をアプリが作る字幕が止まったら Chrome を閉じる（字幕にならない音声を Google に
   * 送らない）。PC の中の文字起こしを準備している間も閉じる。core の `chrome_needed` と同じ決まり */
  const closed = $derived(
    ((anyPaid(t) || !chromeFinals(t)) && !!panel.transcriptionError) || panel.preparing,
  );
  const note = $derived.by(() => {
    if (closed) return copy.audio.closed;
    if (!panel.chromeStatus) return copy.audio.opening;
    if (panel.chromeStatus.detail) return panel.chromeStatus.detail;
    if (panel.chromeStatus.state === "listening") return copy.audio.listening;
    return copy.audio.preparing;
  });
  let confirmingReset = $state(false);
</script>

{#snippet resetButton()}
  <Button variant="outline" size="sm" onclick={() => (confirmingReset = true)}>
    <RotateCcwIcon />{copy.audio.resetChrome}
  </Button>
{/snippet}

{#if s.transcriptionEnabled && problem}
  <Alert.Root variant="destructive">
    <Alert.Title>{problem}</Alert.Title>
    <Alert.Description class="flex flex-col items-start gap-2">
      {#if !chromeFinals(t)}
        {copy.audio.partialProblem}
      {/if}
      {#if panel.chromeStatus?.state === "missing"}
        <Button
          variant="outline"
          size="sm"
          href="https://www.google.com/chrome/"
          target="_blank"
          rel="noreferrer"
        >
          <ExternalLinkIcon />{copy.audio.install}
        </Button>
      {:else}
        <Button variant="outline" size="sm" onclick={panel.openChrome}>
          <RefreshCwIcon />{copy.audio.reopen}
        </Button>
        {@render resetButton()}
      {/if}
    </Alert.Description>
  </Alert.Root>
{:else}
  <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
    <p class="min-w-40 flex-1 text-xs text-muted-foreground">
      {#if s.transcriptionEnabled}
        Chrome: {note}
      {:else}
        {copy.audio.keepOpen}
      {/if}
    </p>
    {#if s.transcriptionEnabled && !closed}
      <Button variant="outline" size="sm" onclick={panel.openChrome}
        ><RefreshCwIcon />{copy.audio.reopen}</Button
      >
    {/if}
    {@render resetButton()}
  </div>
{/if}

<ConfirmDialog
  bind:open={confirmingReset}
  title={copy.audio.resetTitle}
  action={copy.audio.reset}
  destructive
  onconfirm={panel.resetChrome}
>
  <p>
    {copy.audio.resetData}
  </p>
  <p>
    {copy.audio.resetEffect}
  </p>
  {#if s.transcriptionEnabled}<p>{copy.audio.restart}</p>{/if}
</ConfirmDialog>
