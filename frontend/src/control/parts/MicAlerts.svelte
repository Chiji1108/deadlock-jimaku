<script lang="ts">
  import { copy } from "../copy";

  // マイクの警告。どのタブでも、いちばん上（Control.svelte の警告の並び）に出す。
  // 直す場所は「マイク」なので、ほかのタブではそこへ送るボタンを付ける
  import TriangleAlertIcon from "@lucide/svelte/icons/triangle-alert";
  import * as Alert from "$lib/components/ui/alert";
  import { Button } from "$lib/components/ui/button";
  import { panel } from "../panel.svelte";
</script>

{#snippet choose()}
  {#if panel.tab !== "audio"}
    <Button variant="outline" size="sm" onclick={() => (panel.tab = "audio")}
      >{copy.audio.choose}</Button
    >
  {/if}
{/snippet}

<!-- Bluetooth のイヤホンは、マイクを開くと通話用の接続に替わり、聞こえる音が悪くなる。
  配信者がわざわざ選ぶマイクではないので、既定のマイクがそうなっている間違いとして強く出す -->
{#if panel.bluetoothMic}
  <Alert.Root variant="destructive">
    <TriangleAlertIcon />
    <Alert.Title>{copy.audio.bluetooth}</Alert.Title>
    <Alert.Description class="flex flex-col items-start gap-2">
      {copy.audio.bluetoothHelp}
      {@render choose()}
    </Alert.Description>
  </Alert.Root>
{/if}

<!-- Chrome が、アプリのマイクを使えずに Chrome の既定のマイクへ戻った。違うマイクの声で字幕になる。
  Chrome のウィンドウで選んだマイクは、アプリのマイクと同じものとして扱う（ここには来ない） -->
{#if panel.chromeMissed}
  <Alert.Root variant="destructive">
    <TriangleAlertIcon />
    <Alert.Title>{copy.audio.different}</Alert.Title>
    <Alert.Description>
      {copy.audio.differentHelp(panel.chromeMissed, panel.chromeMic?.label, panel.chromeMissed)}
    </Alert.Description>
  </Alert.Root>
{/if}

<!-- 字幕を始めてから、マイクの音が一度も届いていない -->
{#if panel.silent}
  <Alert.Root variant="destructive">
    <TriangleAlertIcon />
    <Alert.Title>{copy.audio.silent}</Alert.Title>
    <Alert.Description class="flex flex-col items-start gap-2">
      {copy.audio.silentHelp}
      {@render choose()}
    </Alert.Description>
  </Alert.Root>
{/if}
