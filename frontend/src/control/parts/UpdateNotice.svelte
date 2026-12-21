<script lang="ts">
  import { copy } from "../copy";

  // 新しい版があることを、操作パネルに出し続ける（DESIGN.md 13.5）。起動したときのダイアログを「あとで」で閉じた人や、
  // 常駐させたまま起動し直さない人が、古い版のままにならないようにする。配信の途中でも見えるが、勝手には更新しない
  import DownloadIcon from "@lucide/svelte/icons/download";
  import { toast } from "svelte-sonner";
  import * as Alert from "$lib/components/ui/alert";
  import { Button } from "$lib/components/ui/button";
  import { api } from "../../lib/api";
  import { panel } from "../panel.svelte";

  /** 頼んでいる間。入れ替えるのはデスクトップアプリで、終わると再起動する（できなかったときは、アプリがダイアログで
   * 知らせる。もう一度押せるように、ボタンは戻す） */
  let asking = $state(false);

  async function update() {
    asking = true;
    try {
      await api.updateApp();
      toast.success(copy.about.updating);
    } catch (e) {
      toast.error(e instanceof Error ? e.message : String(e));
    } finally {
      asking = false;
    }
  }
</script>

{#if panel.view?.update}
  <Alert.Root>
    <DownloadIcon />
    <Alert.Title>{copy.about.updateAvailable(panel.view.update)}</Alert.Title>
    <Alert.Description class="flex flex-col gap-2">
      <span>
        {copy.about.updateHelp(panel.view.version)}{panel.running ? copy.about.interrupted : ""}
      </span>
      <span>
        <Button size="sm" disabled={asking} onclick={update}
          ><DownloadIcon />{copy.about.update}</Button
        >
      </span>
    </Alert.Description>
  </Alert.Root>
{/if}
