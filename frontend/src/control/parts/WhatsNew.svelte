<script lang="ts">
  // 更新したあとの最初の起動で、何が変わったかを出す（CHANGELOG.md）。閉じたら、今の版まで見たことにする。
  // 大きい版には告知の画像があるので、文の上に出す。画像はアプリに入れず、サイトから読む（アプリを重くしない。
  // 出したあとでも差し替えられる）。画像のない版や、つながらないときは、文だけになる
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import { RELEASES, releaseOf, unseen } from "../../lib/changelog";
  import { SITE } from "../../lib/site";
  import { panel } from "../panel.svelte";
  import ReleaseNotes from "./ReleaseNotes.svelte";

  const version = $derived(panel.view?.version);
  const releases = $derived(version ? unseen(RELEASES, panel.settings?.notesSeen, version) : []);

  const picture = $derived(version && `${SITE}/announce/${releaseOf(version)}.png`);
  /** 読めた画像（読めるまでは場所を取らない） */
  let loaded = $state<string>();
  const pictured = $derived(loaded !== undefined && loaded === picture);

  async function close() {
    if (version) await panel.update({ notesSeen: releaseOf(version) });
  }
</script>

<Dialog.Root open={releases.length > 0} onOpenChange={(open) => open || void close()}>
  <Dialog.Content
    class={["max-h-[85vh] overflow-y-auto", pictured ? "sm:max-w-2xl" : "sm:max-w-md"]}
  >
    <Dialog.Header>
      <Dialog.Title>更新しました</Dialog.Title>
      <Dialog.Description>v{version} で変わったこと</Dialog.Description>
    </Dialog.Header>
    {#if picture}
      <a href={picture} target="_blank" rel="noreferrer" class={pictured ? "block" : "hidden"}>
        <img
          src={picture}
          alt="v{version} のお知らせ"
          class="w-full rounded-lg border"
          onload={() => (loaded = picture)}
        />
      </a>
    {/if}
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
