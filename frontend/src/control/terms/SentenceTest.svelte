<script lang="ts">
  import { tick } from "svelte";
  import LockIcon from "@lucide/svelte/icons/lock";
  import CheckIcon from "@lucide/svelte/icons/check";
  import MinusIcon from "@lucide/svelte/icons/minus";
  import { Button } from "$lib/components/ui/button";
  import { entityName } from "../../lib/glossary.svelte";
  import { api } from "../../lib/api";
  import type { TermLibrary } from "../../generated/TermLibrary";
  import type { ReviewedText } from "../../generated/ReviewedText";
  import type { BuiltinId } from "../../generated/BuiltinId";
  import type { TermReason } from "../../generated/TermReason";
  import { copy } from "../copy";
  import { panel } from "../panel.svelte";
  import EvidenceBreakdown from "./EvidenceBreakdown.svelte";
  import Help from "../parts/Help.svelte";
  import { numbered, newRule, ruleLabel, type EditRule, type Test, type Match } from "./review";
  let {
    library,
    text,
    change,
    edit,
    custom,
    reload,
    previous,
    setPrevious,
    showBuiltin,
  }: {
    library: TermLibrary;
    text: string;
    previous: string;
    setPrevious: (value: string) => void;
    change: Test;
    edit: EditRule;
    custom: () => void;
    reload: () => void;
    showBuiltin: (id: BuiltinId) => void;
  } = $props();
  const t = $derived(copy.review);
  const language = $derived(library.language);
  const id = $props.id();
  let status = $state<"failed" | "loading" | "ready">("loading");
  let parts = $state.raw<ReviewedText[]>([]);
  let picked = $state<number>();
  const numberedParts = $derived(numbered(parts));
  const matches = $derived(numberedParts.filter((p) => p.type === "match"));
  const yes = $derived(matches.filter((m) => m.include).length);
  const examples = $derived([
    ...library.examples.map((e) => ({
      name: e.word,
      sentence: language === "ja" ? `${e.exclude}。${e.keep}。` : e.exclude,
    })),
    { name: t.sample, sentence: library.sample },
  ]);
  const rules = $derived(panel.settings!.termRules);
  const getRule = (reason: TermReason) =>
    reason.type === "rule" ? rules.custom.find((r) => r.id === reason.id) : undefined;

  $effect(() => {
    if (panel.tab !== "words") return;
    const input = { language, text, previous };
    void library;
    void rules;
    picked = undefined;
    if (!text.trim()) {
      parts = [];
      status = "ready";
      return;
    }
    status = "loading";
    const controller = new AbortController();
    const timer = window.setTimeout(async () => {
      try {
        const result = await api.checkTerms(input, controller.signal);
        if (controller.signal.aborted) return;
        parts = result;
        status = "ready";
      } catch {
        if (!controller.signal.aborted) status = "failed";
      }
    }, 150);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  });
  function name(reference: string) {
    const e = library.glossary.entities[reference];
    return e ? entityName(e, language) : reference;
  }
  function why(reason: TermReason) {
    switch (reason.type) {
      case "builtin":
        return t.builtin[reason.id];
      case "rule": {
        const rule = getRule(reason);
        return rule ? `${t.ruleMatch} · ${ruleLabel(rule, t.when)}` : t.ruleMatch;
      }
      default:
        return t.why[reason.type];
    }
  }
  async function pick(number: number) {
    picked = number;
    await tick();
    const target = document.getElementById(`${id}-match-${number}`);
    target?.focus({ preventScroll: true });
    target?.scrollIntoView({ block: "nearest" });
  }
  function adjust(match: Match, index: number) {
    const rule = getRule(match.reason);
    const next = parts[index + 1];
    const prior = parts[index - 1];
    edit(
      rule
        ? { rule, existing: true }
        : newRule(
            language,
            match.text,
            match,
            next?.type === "text" ? next.text : "",
            prior?.type === "text" ? prior.text : "",
          ),
    );
  }
</script>

<section class="studio-card">
  <div class="flex flex-wrap items-center justify-between gap-2">
    <h2><label for="{id}-test">{t.title}</label></h2>
    <span class="flex items-center gap-1.5 text-xs text-muted-foreground"
      ><LockIcon class="size-3.5" />{t.private}<Help>{t.privacy}</Help></span
    >
  </div>
  <div class="flex flex-col gap-2">
    <textarea
      id="{id}-test"
      rows="2"
      lang={language}
      maxlength={1000}
      aria-label={t.sentence}
      placeholder={t.placeholder}
      value={text}
      class="min-h-20 w-full resize-y rounded-xl border border-input bg-background/50 px-3.5 py-3 text-base leading-relaxed shadow-xs focus-visible:border-foreground/50 focus-visible:ring-2 focus-visible:ring-ring/30 focus-visible:outline-none"
      oninput={(e) => change(e.currentTarget.value)}></textarea>
    <div class="flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground">
      <span class="mr-0.5">{t.examples}</span>
      {#each examples as example, i (i)}
        <button
          type="button"
          class="rounded-lg bg-muted px-2 py-1 font-medium text-foreground hover:bg-muted-foreground/20 focus-visible:ring-2"
          onclick={() => change(example.sentence)}>{example.name}</button
        >
      {/each}
      {#if text}<button
          type="button"
          class="ml-auto py-1 underline underline-offset-2 hover:text-foreground"
          onclick={() => change("")}>{t.clear}</button
        >{/if}
    </div>
  </div>
  {#if language === "en"}
    <details class="-mt-1 text-xs text-muted-foreground">
      <summary class="cursor-pointer font-medium hover:text-foreground"
        >{t.previous}{previous.trim()
          ? " · " + previous.trim().split("\n").slice(-2).length
          : ""}</summary
      >
      <p class="mt-1.5">{t.priorHelp}</p>
      <textarea
        lang={language}
        rows="2"
        maxlength={1000}
        aria-label={t.previous}
        value={previous}
        oninput={(e) => setPrevious(e.currentTarget.value)}
        class="mt-2 w-full resize-y rounded-lg border bg-background/50 p-2.5 text-sm text-foreground focus-visible:ring-2 focus-visible:ring-ring/30"
      ></textarea>
    </details>
  {/if}
  <div class="border-t pt-3" aria-busy={status === "loading"}>
    <div class="flex flex-wrap items-center justify-between gap-1.5">
      <h3 class="text-sm font-semibold">{t.result}</h3>
      <span class="text-xs text-muted-foreground" role="status"
        >{status === "loading"
          ? t.waiting
          : status === "ready" && matches.length
            ? t.found(yes, matches.length - yes)
            : ""}</span
      >
    </div>
    {#if status === "failed"}
      <p role="alert" class="mt-3 text-sm">{t.failure}</p>
      <Button size="sm" variant="outline" onclick={reload}>{t.retry}</Button>
    {:else if status === "ready" && matches.length}
      <p
        lang={language}
        class="my-3 rounded-xl bg-muted/60 p-3.5 text-base leading-loose whitespace-pre-wrap wrap-anywhere"
      >
        {#each numberedParts as part, i (i)}{#if part.type === "text"}{part.text}{:else}<button
              type="button"
              class={[
                "inline rounded-sm px-1 font-semibold wrap-anywhere transition-colors focus-visible:ring-2",
                part.include
                  ? "bg-emerald-100 text-emerald-900 dark:bg-emerald-400/20 dark:text-emerald-200"
                  : "text-muted-foreground underline decoration-dashed underline-offset-4",
                picked === part.number && "ring-2 ring-foreground/40",
              ]}
              aria-label="{part.text} {part.number} · {part.include
                ? t.status.keep
                : t.status.exclude}"
              aria-controls="{id}-match-{part.number}"
              onclick={() => pick(part.number)}
              >{part.text}<sup aria-hidden="true" class="text-[10px]">{" "}{part.number}</sup
              ></button
            >{/if}{/each}
      </p>
      {#if parts.map((p) => p.text).join("") !== text}<p class="mb-3 text-xs text-muted-foreground">
          {t.normalized}
        </p>{/if}
      <ol class="divide-y">
        {#each matches as m (m.number)}
          {@const entity = library.glossary.entities[m.reference]}
          <li
            id="{id}-match-{m.number}"
            tabindex="-1"
            class={[
              "flex min-w-0 scroll-my-4 flex-wrap items-center gap-2 py-3 outline-none focus-visible:ring-2",
              picked === m.number && "rounded-lg bg-muted/50 px-2",
            ]}
          >
            <span
              class={[
                "inline-flex size-6 shrink-0 items-center justify-center self-start rounded-full text-xs font-semibold",
                m.include
                  ? "bg-emerald-100 text-emerald-900 dark:bg-emerald-400/20 dark:text-emerald-200"
                  : "bg-muted text-muted-foreground",
              ]}>{m.number}</span
            >
            <div class="min-w-32 flex-1 text-sm wrap-anywhere">
              <div class="flex flex-wrap items-center gap-x-2 gap-y-0.5">
                <span class="font-semibold" lang={language}>{m.text}</span>
                <span
                  class={[
                    "inline-flex items-center gap-0.5 text-xs font-medium",
                    m.include ? "text-emerald-800 dark:text-emerald-300" : "text-muted-foreground",
                  ]}
                >
                  {#if m.include}<CheckIcon class="size-3.5" />{t.status.keep}{:else}<MinusIcon
                      class="size-3.5"
                    />{t.status.exclude}{/if}
                </span>
                {#if m.check}<span class="text-xs font-medium text-sky-800 dark:text-sky-300"
                    >{t.withAI}</span
                  >{/if}
              </div>
              <p class="mt-0.5 text-[13px] leading-relaxed text-muted-foreground">
                {#if entity && name(m.reference) !== m.text && m.include}{name(m.reference)} ·
                {/if}{m.include && m.reason.type === "approximate" ? t.similarGame : why(m.reason)}
              </p>
              {#if m.reason.type === "builtin"}
                {@const builtin = m.reason.id}
                <button
                  type="button"
                  class="mt-0.5 text-xs text-muted-foreground underline underline-offset-2 hover:text-foreground"
                  onclick={() => showBuiltin(builtin)}
                  >{t.automatic} · {library.examples.find((e) => e.id === builtin)?.word}</button
                >
              {/if}
              {#if m.alternatives.length}<p class="text-xs text-muted-foreground">
                  {t.alternatives} · {m.alternatives.map(name).join(copy.glossary.comma)}
                </p>{/if}
              {#if m.evidence}<EvidenceBreakdown evidence={m.evidence} />{/if}
            </div>
            <Button
              variant="outline"
              size="sm"
              class="ml-auto text-xs"
              onclick={() => adjust(m, m.index)}>{getRule(m.reason) ? t.edit : t.add}</Button
            >
          </li>
        {/each}
      </ol>
      <p class="mt-1 text-xs leading-relaxed text-muted-foreground">{t.explanation}</p>
    {:else if status === "ready"}
      <p class="mt-3 text-sm text-muted-foreground">{text.trim() ? t.noMatches : t.placeholder}</p>
      {#if text.trim()}<Button size="sm" class="mt-3" variant="outline" onclick={custom}
          >{t.pages.custom}</Button
        >{/if}
    {/if}
  </div>
</section>
