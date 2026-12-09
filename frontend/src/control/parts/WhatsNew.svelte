<script lang="ts">
  // 更新したあとの最初の起動で、何が変わったかを出す（サイトから読む CHANGELOG.md）。閉じたら、今の版まで見たことにする。
  // 読めなかったら出さず、見たことにもしない（次につながった起動で出る）
  import { onMount } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { load, pictured, releaseOf, unseen, type Release } from "../../lib/changelog";
  import { panel } from "../panel.svelte";
  import ReleaseNotes from "./ReleaseNotes.svelte";

  let all = $state<Release[]>([]);
  onMount(
    () =>
      void load().then(
        (r) => (all = r),
        () => {},
      ),
  );

  const version = $derived(panel.view?.version);
  const releases = $derived(version ? unseen(all, panel.settings?.notesSeen, version) : []);

  async function close() {
    if (version) await panel.update({ notesSeen: releaseOf(version) });
  }
</script>

<Dialog.Root open={releases.length > 0} onOpenChange={(open) => open || void close()}>
  <Dialog.Content
    class={["max-h-[85vh] overflow-y-auto", pictured(releases) ? "sm:max-w-2xl" : "sm:max-w-md"]}
  >
    <Dialog.Header>
      <Dialog.Title>更新しました</Dialog.Title>
      <Dialog.Description>v{version} で変わったこと</Dialog.Description>
    </Dialog.Header>
    <ReleaseNotes {releases} />
    <a
      class="text-sm underline"
      href={`https://github.com/Chiji1108/deadlock-jimaku/releases/tag/v${version}`}
      target="_blank"
      rel="noreferrer">詳しくはこちら</a
    >
    <Dialog.Footer>
      <Dialog.Close>
        {#snippet child({ props })}
          <Button {...props}>閉じる</Button>
        {/snippet}
      </Dialog.Close>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
