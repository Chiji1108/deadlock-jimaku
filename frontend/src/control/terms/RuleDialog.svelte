<script lang="ts">
  import { untrack } from "svelte";
  import { toast } from "svelte-sonner";
  import TrashIcon from "@lucide/svelte/icons/trash-2";
  import * as Dialog from "$lib/components/ui/dialog";
  import { Input } from "$lib/components/ui/input";
  import { Button } from "$lib/components/ui/button";
  import { copy } from "../copy";
  import { panel } from "../panel.svelte";
  import { phraseContains, limit, pattern, updateRule, type Edit } from "./review";

  let { draft, close }: { draft: Edit; close: () => void } = $props();
  const actions = ["keep", "exclude"] as const;
  const conditions = ["always", "before", "after", "phrase"] as const;
  const t = $derived(copy.review);
  const id = $props.id();
  const rule = $state(untrack(() => ({ ...draft.rule })));
  let saving = $state(false);
  let removing = $state(false);
  const tooMany = $derived(!draft.existing && panel.settings!.termRules.custom.length >= limit);
  const condition = $derived(rule.condition);
  const invalidPhrase = $derived(
    condition === "phrase" &&
      !!rule.value.trim() &&
      !phraseContains(rule.language, rule.value, rule.word),
  );
  const valid = $derived(
    !!rule.word.trim() &&
      (condition === "always" || !!rule.value.trim()) &&
      !invalidPhrase &&
      !tooMany,
  );
  async function commit(remove = false) {
    if (saving || (!remove && !valid)) return;
    saving = true;
    const next = {
      ...rule,
      word: rule.word.trim(),
      value: condition === "always" ? "" : rule.value.trim(),
    };
    const ok = await panel.update(({ termRules }) => {
      const custom = updateRule(termRules.custom, next, remove);
      return { termRules: { ...termRules, custom } };
    });
    saving = false;
    if (ok) {
      if (!remove) toast.success(t.saved);
      close();
    }
  }
</script>

<Dialog.Root
  open={true}
  onOpenChange={(value) => {
    if (!value && !saving) close();
  }}
>
  <Dialog.Content class="max-h-[90dvh] overflow-y-auto p-5 sm:max-w-lg">
    <Dialog.Header class="pr-5">
      <Dialog.Title>{draft.existing ? t.edit : t.add} · {panel.label(rule.language)}</Dialog.Title>
      <Dialog.Description>{t.applies}</Dialog.Description>
    </Dialog.Header>
    <form
      class="grid min-w-0 gap-4"
      onsubmit={(event) => {
        event.preventDefault();
        void commit();
      }}
    >
      <div class="field-label">
        <label for="{id}-word">{t.word}</label>
        <Input
          id="{id}-word"
          class="text-foreground"
          bind:value={rule.word}
          required
          maxlength={80}
        />
      </div>
      <fieldset class="flex min-w-0 flex-col gap-1.5">
        <legend class="mb-1.5 text-xs font-medium text-muted-foreground">{t.action}</legend>
        <div class="grid grid-cols-2 gap-2">
          {#each actions as action (action)}
            <label
              class="flex cursor-pointer items-center gap-2 rounded-lg border p-2.5 text-sm has-checked:border-foreground has-checked:bg-muted"
            >
              <input
                type="radio"
                name={id}
                bind:group={rule.action}
                value={action}
                class="accent-foreground"
              />{t.choices[action]}
            </label>
          {/each}
        </div>
      </fieldset>
      <label class="field-label"
        >{t.condition}
        <select
          class="h-9 w-full rounded-lg border bg-card px-2 text-sm text-foreground"
          bind:value={rule.condition}
        >
          {#each conditions as option (option)}
            <option value={option}>{t.when[option]}</option>
          {/each}
        </select>
      </label>
      {#if condition !== "always"}
        <div class="field-label">
          <label for="{id}-value">{t.value}</label>
          <Input
            id="{id}-value"
            class="text-foreground"
            required
            maxlength={160}
            bind:value={rule.value}
            aria-invalid={invalidPhrase}
          />
          {#if condition === "phrase"}
            <p class:text-destructive={invalidPhrase}>
              {invalidPhrase ? t.phraseInvalid : t.phraseHint}
            </p>
          {/if}
        </div>
      {/if}
      {#if valid}
        <div class="grid gap-1 rounded-xl bg-muted/60 px-3 py-2.5" aria-live="polite">
          <span class="text-xs text-muted-foreground"
            >{condition === "always" ? t.anyUse : t.pattern}</span
          >
          <div class="flex flex-wrap items-center gap-2 text-sm">
            <span class="font-semibold wrap-anywhere" lang={rule.language}>{pattern(rule)}</span>
            <span aria-hidden="true">→</span>
            <span>{t.choices[rule.action]}</span>
          </div>
        </div>
      {/if}
      {#if tooMany}<p role="alert">{t.limit}</p>{/if}
      <div class="mt-1 flex flex-wrap items-center justify-end gap-2">
        {#if draft.existing}
          <Button
            type="button"
            size="sm"
            class="mr-auto"
            variant={removing ? "destructive" : "ghost"}
            disabled={saving}
            onclick={() => {
              if (removing) void commit(true);
              else removing = true;
            }}><TrashIcon />{removing ? t.confirm : t.remove}</Button
          >
        {/if}
        <Button type="button" variant="outline" disabled={saving} onclick={close}
          >{copy.common.cancel}</Button
        >
        <Button type="submit" disabled={!valid || saving}>{copy.common.save}</Button>
      </div>
    </form>
  </Dialog.Content>
</Dialog.Root>
