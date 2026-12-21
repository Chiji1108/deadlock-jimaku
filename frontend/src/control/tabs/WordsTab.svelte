<script lang="ts">
  import { tick } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { Button } from "$lib/components/ui/button";
  import type { TermLibrary } from "../../generated/TermLibrary";
  import { api } from "../../lib/api";
  import { glossary } from "../../lib/glossary.svelte";
  import LanguageSelect from "../parts/LanguageSelect.svelte";
  import Help from "../parts/Help.svelte";
  import { copy } from "../copy";
  import { panel } from "../panel.svelte";
  import { sections, sample, type Section, type Edit } from "../terms/review";
  import CustomTerms from "../terms/CustomTerms.svelte";
  import Dictionary from "../terms/Dictionary.svelte";
  import RuleDialog from "../terms/RuleDialog.svelte";
  import Rules from "../terms/Rules.svelte";
  import SentenceTest from "../terms/SentenceTest.svelte";
  import StreamMethod from "../terms/StreamMethod.svelte";

  const t = $derived(copy.review);
  const s = $derived(panel.settings!);
  let section = $state<Section>("test");
  let chosen = $state("");
  const language = $derived(chosen || s.micLanguage);
  let data = $state.raw<TermLibrary>();
  let failed = $state(false);
  let revision = $state(0);
  const retry = () => {
    revision += 1;
  };
  const library = $derived(data?.language === language ? data : undefined);
  const sentences = new SvelteMap<string, string>();
  const context = new SvelteMap<string, string>();
  const text = $derived(sentences.get(language) ?? (library ? sample(library) : ""));
  let draft = $state.raw<Edit>();
  const edit = (next: Edit) => {
    draft = next;
  };
  let top: HTMLDivElement;
  const change = (sentence: string) => {
    sentences.set(language, sentence);
  };
  async function test(sentence: string) {
    change(sentence);
    section = "test";
    await tick();
    top.scrollIntoView({ block: "start" });
  }

  // 判定テストの文はライブラリの読み込みに渡さない。画面の言語や設定の保存でも入力は保持する。
  const plan = $derived(
    JSON.stringify([
      s.deadlockMode,
      s.engines,
      s.termRules.scope,
      s.translateTo,
      s.subtitleDisplay.showSource,
      panel.view?.continuesWith,
    ]),
  );
  $effect(() => {
    if (panel.tab !== "words") return;
    void plan;
    void revision;
    void glossary.items;
    const controller = new AbortController();
    failed = false;
    void api
      .termLibrary(language, controller.signal)
      .then((result) => {
        if (!controller.signal.aborted) data = result;
      })
      .catch(() => {
        if (!controller.signal.aborted) {
          failed = true;
          data = undefined;
        }
      });
    return () => controller.abort();
  });
  $effect(() => {
    if (panel.tab === "words" && library?.method === "server") void panel.refreshServerModels();
  });
</script>

<div bind:this={top} class="@container flex min-w-0 scroll-mt-5 flex-col gap-4">
  <div class="flex flex-wrap items-center justify-between gap-3">
    <div
      class="grid w-full grid-cols-2 gap-1 rounded-xl border bg-muted/80 p-1 @sm:w-fit @sm:grid-cols-4"
      role="group"
      aria-label={copy.studio.pages.words}
    >
      {#each sections as key (key)}
        <button
          type="button"
          aria-pressed={section === key}
          class="min-h-8 rounded-lg px-2.5 text-[13px] font-medium text-muted-foreground transition-colors hover:text-foreground aria-pressed:bg-card aria-pressed:text-foreground aria-pressed:shadow-xs"
          onclick={() => (section = key)}>{t.pages[key]}</button
        >
      {/each}
    </div>
    <div class="flex min-w-0 flex-1 items-center justify-end gap-1 @md:flex-none">
      <div class="min-w-0 flex-1 @md:max-w-60">
        <LanguageSelect
          label={t.language}
          value={chosen}
          follow={t.follow(panel.label(s.micLanguage))}
          onchange={async (code) => {
            chosen = code;
            await tick();
          }}
        />
      </div>
      <Help>{t.separate} {t.privacy}</Help>
    </div>
  </div>
  {#if failed}
    <div class="studio-card" role="alert">
      <p class="text-sm">{t.unavailable}</p>
      <Button variant="outline" size="sm" class="self-start" onclick={retry}>{t.retry}</Button>
    </div>
  {:else if !library && section !== "custom"}
    <p role="status" class="text-sm text-muted-foreground">{t.loading}</p>
  {/if}
  {#if section === "custom"}
    {#key language}<CustomTerms spoken={language} dictionary={library?.glossary} />{/key}
  {:else if section === "rules"}
    <Rules {language} examples={library?.examples} {edit} {test} />
  {:else if library}
    {#if section === "dictionary"}<Dictionary {library} {test} {edit} />
    {:else}
      <div
        class="grid min-w-0 grid-cols-1 items-start gap-4 @2xl:grid-cols-[minmax(0,1fr)_minmax(15.5rem,30%)]"
      >
        <SentenceTest
          {library}
          {text}
          previous={context.get(language) ?? ""}
          setPrevious={(value) => context.set(language, value)}
          {change}
          {edit}
          reload={retry}
          showBuiltin={async (builtin) => {
            section = "rules";
            await tick();
            const item = document.getElementById(`built-in-${builtin}`);
            item?.focus({ preventScroll: true });
            item?.scrollIntoView({ block: "center" });
          }}
          custom={() => (section = "custom")}
        />
        <div class="flex min-w-0 flex-col gap-4"><StreamMethod {library} {test} /></div>
      </div>
    {/if}
  {/if}
</div>
{#if draft}
  <RuleDialog {draft} close={() => (draft = undefined)} />
{/if}
