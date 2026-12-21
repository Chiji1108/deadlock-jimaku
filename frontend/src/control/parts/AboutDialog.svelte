<script lang="ts">
  import { ui } from "../../lib/locale.svelte";

  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
  import fonts from "../../../../notices/fonts.txt?raw";
  import unidic from "../../../../notices/unidic.txt?raw";
  import { site } from "../../lib/site";
  import { copy } from "../copy";
  import { panel } from "../panel.svelte";
  import { load } from "../../lib/changelog";
  import CreditCopy from "./CreditCopy.svelte";
  import ReleaseNotes from "./ReleaseNotes.svelte";

  // アプリの情報。左下の版から開く（毎日見るものではないので、サイドバーの項目にしない）
  const LINKS = $derived([
    { href: `${site(ui.locale)}#faq`, label: copy.about.faq },
    { href: "https://discord.gg/QdVFzMBBD2", label: copy.about.discord },
    { href: `${site(ui.locale)}/terms`, label: copy.about.terms },
    { href: `${site(ui.locale)}/privacy`, label: copy.about.privacy },
    {
      href: "https://github.com/Chiji1108/deadlock-jimaku/blob/main/LICENSE.md",
      label: copy.about.license,
    },
  ]);
  // ふりがなと辞書の一致に使い、アプリに組み込んでいる辞書。利用規約（web）と同じ文を出す
  const NOTICES = $derived([
    { name: copy.about.dictionary, text: unidic },
    // アプリには含まず、選んだ人だけがダウンロードする
    { name: copy.about.fonts, text: fonts },
  ]);
  // 全文は 300KB あるので、開いたときに読み込む（毎日開くページのバンドルに入れない）
  let thirdParty = $state<Promise<string>>();
  /** 「更新の内容」を開いたか（開いたときにサイトから読む） */
  let notesOpen = $state(false);
</script>

<Dialog.Root>
  <Dialog.Trigger>
    {#snippet child({ props })}
      <Button variant="link" size="sm" class="h-auto p-0 text-xs text-muted-foreground" {...props}>
        {copy.studio.about} · v{panel.view?.version}
      </Button>
    {/snippet}
  </Dialog.Trigger>
  <Dialog.Content class="max-h-[85vh] overflow-y-auto sm:max-w-sm">
    <Dialog.Header>
      <Dialog.Title>{copy.about.app}</Dialog.Title>
      <Dialog.Description>{copy.about.version(panel.view?.version)}</Dialog.Description>
    </Dialog.Header>
    <ul class="flex flex-col gap-2 text-sm">
      {#each LINKS as link (link.href)}
        <li>
          <a class="underline" href={link.href} target="_blank" rel="noreferrer">{link.label}</a>
        </li>
      {/each}
    </ul>
    <div class="flex flex-col gap-1 text-sm">
      <p class="text-muted-foreground">{copy.about.credit}</p>
      <CreditCopy />
    </div>
    <div class="flex flex-col gap-1 text-xs">
      <details bind:open={notesOpen}>
        <summary class="cursor-pointer">{copy.about.releases}</summary>
        <div class="mt-2 max-h-64 overflow-y-auto">
          {#if notesOpen}
            {#await load(ui.locale)}
              <p>{copy.about.loading}</p>
            {:then releases}
              <ReleaseNotes {releases} />
            {:catch}
              <p>{copy.about.offline}</p>
            {/await}
          {/if}
        </div>
      </details>
      {#each NOTICES as notice (notice.name)}
        <details>
          <summary class="cursor-pointer">{copy.about.componentLicense(notice.name)}</summary>
          <pre
            class="mt-1 max-h-48 overflow-y-auto font-sans whitespace-pre-wrap">{notice.text}</pre>
        </details>
      {/each}
      <details
        ontoggle={() =>
          (thirdParty ??= import("../../../../notices/third-party.txt?raw").then(
            (module) => module.default,
          ))}
      >
        <summary class="cursor-pointer">{copy.about.thirdParty}</summary>
        {#await thirdParty then text}
          <pre
            class="mt-1 max-h-64 overflow-y-auto font-sans wrap-anywhere whitespace-pre-wrap">{text}</pre>
        {:catch}
          <p class="mt-1 text-muted-foreground">{copy.about.loadFailed}</p>
        {/await}
      </details>
    </div>
    <p class="text-xs text-muted-foreground">
      {copy.about.attribution}
    </p>
  </Dialog.Content>
</Dialog.Root>
