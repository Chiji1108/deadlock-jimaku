<script lang="ts">
  import PlusIcon from "@lucide/svelte/icons/plus";
  import PencilIcon from "@lucide/svelte/icons/pencil";
  import { Button } from "$lib/components/ui/button";
  import ArrowUpToLineIcon from "@lucide/svelte/icons/arrow-up-to-line";
  import { Switch } from "$lib/components/ui/switch";
  import { copy } from "../copy";
  import { panel } from "../panel.svelte";
  import type { BuiltinExample } from "../../generated/BuiltinExample";
  import type { BuiltinId } from "../../generated/BuiltinId";
  import { newRule, ruleLabel, limit, type EditRule, type Test } from "./review";
  let {
    language,
    examples,
    edit,
    test,
  }: { language: string; examples?: BuiltinExample[]; edit: EditRule; test: Test } = $props();
  const t = $derived(copy.review);
  const rules = $derived(panel.settings!.termRules);
  const custom = $derived(rules.custom.filter((r) => r.language === language));
  const enable = (id: string, enabled: boolean) =>
    panel.update(({ termRules }) => ({
      termRules: {
        ...termRules,
        custom: termRules.custom.map((r) => (r.id === id ? { ...r, enabled } : r)),
      },
    }));
  const promote = (id: string) =>
    panel.update(({ termRules }) => {
      const first = termRules.custom.find((r) => r.id === id);
      const reordered = first
        ? [first, ...termRules.custom.filter((r) => r.id !== id)]
        : termRules.custom;
      return { termRules: { ...termRules, custom: reordered } };
    });
  const builtin = (id: BuiltinId, on: boolean) =>
    panel.update(({ termRules }) => ({
      termRules: {
        ...termRules,
        disabled: on
          ? termRules.disabled.filter((v) => v !== id)
          : [...new Set([...termRules.disabled, id])],
      },
    }));
</script>

<section class="studio-card">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <h2>{t.ruleMatch} · {panel.label(language)}</h2>
    <Button
      size="sm"
      disabled={rules.custom.length >= limit}
      onclick={() => edit(newRule(language))}><PlusIcon />{t.add}</Button
    >
  </div>
  <p class="text-sm text-muted-foreground">{t.priority}</p>
  {#if rules.custom.length >= limit}<p class="text-sm">{t.limit}</p>{/if}
  <ul class="divide-y">
    {#each custom as rule, index (rule.id)}
      <li class="flex flex-wrap items-center gap-3 py-3 first:pt-0 last:pb-0">
        <Switch
          checked={rule.enabled}
          aria-label={rule.word}
          onCheckedChange={(v) => enable(rule.id, v)}
        />
        <div class="min-w-28 flex-1 text-sm wrap-anywhere">
          <p class="font-semibold" class:text-muted-foreground={!rule.enabled}>
            {rule.word} <span class="font-normal">· {t.choices[rule.action]}</span>
          </p>
          <p class="text-xs text-muted-foreground">{ruleLabel(rule, t.when)}</p>
        </div>
        {#if index > 0}
          <Button
            variant="ghost"
            size="sm"
            aria-label={t.promote + " · " + rule.word}
            title={t.promote}
            onclick={() => promote(rule.id)}><ArrowUpToLineIcon /></Button
          >
        {/if}
        <Button variant="outline" size="sm" onclick={() => edit({ rule, existing: true })}
          ><PencilIcon />{t.edit}</Button
        >
      </li>
    {:else}
      <li class="rounded-lg border border-dashed p-4 text-center text-sm text-muted-foreground">
        {t.newRule}
      </li>
    {/each}
  </ul>
</section>
{#if examples}
  <section class="studio-card">
    <h2>{t.automatic}</h2>
    <ul class="grid min-w-0 grid-cols-1 gap-3 @2xl:grid-cols-2">
      {#each examples as example (example.id)}
        <li
          id="built-in-{example.id}"
          tabindex="-1"
          class="flex min-w-0 flex-col gap-2 rounded-xl border p-3 text-sm focus:ring-2 focus:ring-ring focus:outline-none"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="font-semibold">{example.word}</span>
            <Switch
              checked={!rules.disabled.includes(example.id)}
              aria-label={example.word}
              onCheckedChange={(v) => builtin(example.id, v)}
            />
          </div>
          <p class="grow leading-relaxed text-muted-foreground">{t.builtin[example.id]}</p>
          {#each [example.exclude, example.keep] as line (line)}
            <button
              type="button"
              class="flex items-center justify-between gap-2 rounded-md bg-muted/60 px-2.5 py-2 text-left text-xs transition-colors hover:bg-muted"
              onclick={() => test(line)}
            >
              <span lang={language}>{line}</span><span class="shrink-0 font-semibold">{t.try}</span>
            </button>
          {/each}
        </li>
      {:else}
        <li class="col-span-full text-sm text-muted-foreground">{t.noBuiltins}</li>
      {/each}
    </ul>
  </section>
{/if}
