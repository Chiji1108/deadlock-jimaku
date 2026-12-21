<script lang="ts">
  import { Switch } from "$lib/components/ui/switch";
  import { Button } from "$lib/components/ui/button";
  import { canCheckTerms, llmTranslation } from "../../lib/engines";
  import { entityName } from "../../lib/glossary.svelte";
  import type { TermLibrary } from "../../generated/TermLibrary";
  import CheckScopePicker from "./CheckScopePicker.svelte";
  import { copy } from "../copy";
  import { panel } from "../panel.svelte";
  import DeadlockModeDialog from "../parts/DeadlockModeDialog.svelte";
  import type { Test } from "./review";
  let { library, test }: { library: TermLibrary; test: Test } = $props();
  const t = $derived(copy.review);
  const s = $derived(panel.settings!);
  const active = $derived(panel.view!.continuesWith ? panel.view!.running : s.engines);
  const mode = $derived(copy.engines.modeOf(active)?.label ?? copy.modes.custom);
  const configurable = $derived(
    s.deadlockMode && canCheckTerms(active, library.language, s.translateTo),
  );
  const actual = $derived(
    panel.running && panel.latestCaption?.lang === library.language
      ? panel.latestCaption
      : undefined,
  );
  function display(id: string) {
    const e = library.glossary.entities[id];
    return e ? entityName(e, library.language) : id;
  }
</script>

<section class="studio-card">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <h2>{t.mode}</h2>
    <button
      type="button"
      title={t.modeHint}
      class="text-xs font-medium underline decoration-muted-foreground/50 underline-offset-4"
      onclick={() => (panel.tab = "engines")}>{mode}</button
    >
  </div>
  {#if library.language !== s.micLanguage}<p class="text-xs text-muted-foreground">
      {t.separate}
    </p>{/if}
  <dl class="grid grid-cols-[auto_minmax(0,1fr)] items-baseline gap-x-3 gap-y-1.5 text-sm">
    <dt class="text-muted-foreground">{t.interim}</dt>
    <dd>{library.interim ? t.method.dictionary : t.method.off}</dd>
    <dt class="text-muted-foreground">{t.final}</dt>
    <dd>
      {t.method[library.method]}
      {#if library.method === "server" && panel.serverModels?.decide}
        <span class="block text-xs text-muted-foreground">{panel.serverModels.decide.label}</span>
      {/if}
    </dd>
  </dl>
  {#if configurable}
    <CheckScopePicker remote={active.terms === "server"} combined={llmTranslation(active)} />
  {/if}
  <div class="flex items-center justify-between gap-2 border-t pt-3">
    <div class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-sm font-medium">
      {copy.glossary.deadlock}<DeadlockModeDialog />
    </div>
    <Switch
      checked={s.deadlockMode}
      aria-label={copy.glossary.deadlock}
      onCheckedChange={(deadlockMode) => panel.update({ deadlockMode })}
    />
  </div>
  {#if !s.deadlockMode}<p class="text-xs leading-relaxed text-muted-foreground">{t.off}</p>{/if}
</section>
{#if actual && actual.enriched}
  {@const audit = actual.enriched.termAudit}
  <section class="studio-card">
    <h2>{t.actual}</h2>
    <p class="text-sm whitespace-pre-wrap wrap-anywhere" lang={actual.lang}>
      {#each actual.enriched.source as token, i (i)}{#if token.t === "text"}{token.text}{:else}<strong
            class="text-emerald-800 dark:text-emerald-300"
            >{token.spoken ?? display(token.ref)}</strong
          >{/if}{/each}
    </p>
    {#if audit?.type === "decisions"}
      <ol class="divide-y text-xs">
        {#each audit.checks as item, i (i)}
          <li class="flex flex-wrap items-baseline justify-between gap-1 py-1.5">
            <span lang={actual.lang} class="font-semibold wrap-anywhere"
              >{i + 1} · {actual.text.slice(item.start, item.end)}</span
            >
            <span class="text-muted-foreground">{t.judgment[item.result]}</span>
          </li>
        {/each}
      </ol>
    {:else}
      <p class="text-xs text-muted-foreground">
        {audit?.type === "local"
          ? t.method.dictionary
          : audit?.type === "translation"
            ? t.method.translation
            : audit?.type === "fallback"
              ? t.fallback
              : t.actualHint}
      </p>
    {/if}
    <Button
      variant="outline"
      size="sm"
      disabled={actual.text.length > 1000}
      onclick={() => test(actual.text)}>{t.tryActual}</Button
    >
  </section>
{/if}
