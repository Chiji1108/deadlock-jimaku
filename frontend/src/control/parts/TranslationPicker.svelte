<script lang="ts">
  import PlusIcon from "@lucide/svelte/icons/plus";
  import XIcon from "@lucide/svelte/icons/x";
  import { panel } from "../panel.svelte";
  import { copy } from "../copy";
  import { translationOnly } from "../../lib/subtitle-lines";
  import { addTranslation, removeTranslation, MAX_TRANSLATE_TO } from "../../lib/caption-languages";

  const t = $derived(copy.studio);
  const s = $derived(panel.settings!);
  const full = $derived(s.translateTo.length >= MAX_TRANSLATE_TO);
  const addable = $derived(
    panel.languages.filter((code) => code !== s.micLanguage && !s.translateTo.includes(code)),
  );
</script>

<fieldset class="min-w-0">
  <legend class="mb-1.5 text-xs font-medium text-muted-foreground">{t.translate}</legend>
  <div
    class="flex min-h-9 flex-wrap items-center gap-1.5 rounded-lg border border-input bg-card p-1 text-sm shadow-xs focus-within:border-ring"
  >
    {#each s.translateTo as language (language)}
      <button
        class="inline-flex min-h-6 max-w-full items-center gap-1 rounded-md bg-muted px-2 py-1 text-xs font-medium hover:bg-destructive/10 hover:text-destructive focus-visible:ring-2"
        aria-label={t.remove(panel.label(language))}
        title={t.remove(panel.label(language))}
        onclick={() => panel.update(removeTranslation(language))}
      >
        {panel.label(language)}<XIcon class="size-3.5 shrink-0" />
      </button>
    {/each}
    {#if !full}
      <label
        class="relative ml-auto flex min-h-[26px] min-w-7 flex-1 cursor-pointer items-center justify-end rounded-md px-1.5 text-muted-foreground hover:text-foreground focus-within:ring-2"
        title={t.addLanguage}
      >
        {#if !s.translateTo.length}<span class="mr-auto">{t.addLanguage}</span>{/if}
        <PlusIcon class="size-4 shrink-0" />
        <select
          class="absolute inset-0 w-full cursor-pointer opacity-0"
          aria-label={t.addLanguage}
          onchange={(e) => {
            const code = e.currentTarget.value;
            e.currentTarget.value = "";
            if (code) void panel.update(addTranslation(code));
          }}
        >
          <option disabled selected value="">{t.addLanguage}</option>
          {#each addable as code (code)}
            <option value={code}>{panel.label(code)}</option>
          {/each}
        </select>
      </label>
    {/if}
  </div>
  {#if full}<p class="mt-1 text-xs text-muted-foreground">{t.limit}</p>{/if}
  {#if translationOnly(s)}
    <p class="mt-1 flex flex-wrap justify-between gap-1 text-xs text-muted-foreground">
      {t.translationOnly}
      <button
        class="underline"
        onclick={() => panel.update({ subtitleDisplay: { showSource: true } })}>{t.sourceOn}</button
      >
    </p>
  {/if}
</fieldset>
