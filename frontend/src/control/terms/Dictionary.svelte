<script lang="ts">
  import SearchIcon from "@lucide/svelte/icons/search";
  import BookOpenIcon from "@lucide/svelte/icons/book-open";
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import type { TermLibrary } from "../../generated/TermLibrary";
  import type { EntityKind } from "../../generated/EntityKind";
  import { glossary } from "../../lib/glossary.svelte";
  import { panel } from "../panel.svelte";
  import { copy } from "../copy";
  import { searchDictionary, newRule, type EditRule, type Test } from "./review";
  let { library, edit, test }: { library: TermLibrary; edit: EditRule; test: Test } = $props();
  const t = $derived(copy.review);
  const kinds = ["hero", "ability", "item", "term", "person"] as const;
  const page = 30;
  const language = $derived(library.language);
  let query = $state("");
  let category = $state<EntityKind | "">("");
  let shown = $state(page);
  const results = $derived(searchDictionary(library.glossary, language, category, query));
</script>

<section class="studio-card">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <h2>{t.pages.dictionary} · {panel.label(language)}</h2>
    <span class="text-xs text-muted-foreground">Deadlock · {library.glossary.clientVersion}</span>
  </div>
  {#if glossary.gameNamesInEnglish(language, library.glossary)}
    <p class="text-sm text-muted-foreground">{t.englishNames}</p>
  {/if}
  <div class="flex flex-wrap items-center gap-2">
    <div class="relative min-w-36 flex-1">
      <SearchIcon
        class="pointer-events-none absolute top-2.5 left-3 size-4 text-muted-foreground"
      />
      <Input
        type="search"
        class="pl-9"
        bind:value={query}
        oninput={() => (shown = page)}
        placeholder={t.search}
        aria-label={t.search}
      />
    </div>
    <select
      class="h-9 min-w-0 rounded-lg border bg-card px-2 text-sm"
      aria-label={t.all}
      bind:value={category}
      onchange={() => (shown = page)}
    >
      <option value="">{t.all}</option>
      {#each kinds as kind (kind)}<option value={kind}>{t.kinds[kind]}</option>{/each}
    </select>
  </div>
  <div class="flex items-center justify-between gap-2 text-xs text-muted-foreground">
    <span role="status">{t.count(results.length)}</span>
    <button
      type="button"
      class="underline underline-offset-4 hover:text-foreground"
      onclick={() => (panel.tab = "people")}>{t.profiles}</button
    >
  </div>
  <ul class="divide-y">
    {#each results.slice(0, shown) as entry (entry.id)}
      <li class="flex min-w-0 flex-wrap items-center gap-2 py-2.5 first:pt-0 last:pb-0">
        {#if entry.entity.icon}
          <img
            data-game-icon={entry.entity.kind}
            src={entry.entity.icon}
            loading="lazy"
            alt=""
            class="size-9 rounded-lg bg-muted object-contain"
          />
        {:else}
          <span class="grid size-9 place-items-center rounded-lg bg-muted text-muted-foreground"
            ><BookOpenIcon class="size-4" /></span
          >
        {/if}
        <div class="min-w-32 flex-1 text-sm wrap-anywhere">
          <p class="font-semibold" lang={language}>{entry.name}</p>
          <p class="text-xs text-muted-foreground">
            {t.kinds[entry.entity.kind]}{#if entry.detail}
              · {entry.detail}{/if}
          </p>
        </div>
        <div class="ml-auto flex items-center gap-1">
          <Button size="sm" variant="ghost" onclick={() => edit(newRule(language, entry.name))}
            >{t.add}</Button
          >
          <Button size="sm" variant="outline" onclick={() => test(entry.name)}>{t.try}</Button>
        </div>
      </li>
    {:else}
      <li class="py-4 text-center text-sm text-muted-foreground">{t.noNames}</li>
    {/each}
  </ul>
  {#if results.length > shown}<Button variant="outline" onclick={() => (shown += page)}
      >{t.showMore}</Button
    >{/if}
</section>
