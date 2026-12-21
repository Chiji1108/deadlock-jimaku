<script lang="ts">
  import { copy } from "../copy";

  // 「モード」のタブ。モードを選ぶのはここだけ（「マイク」は今のモードを出すだけ）。モードを選ぶと工程ごとの作り方がまとめて決まり、工程ごとにも変えられる（DESIGN.md 9.6）。
  // 押したらすぐ保存する
  import Help from "../parts/Help.svelte";
  import ChevronIcon from "@lucide/svelte/icons/chevron-down";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import LocalGpu from "../parts/LocalGpu.svelte";
  import ModePicker from "../parts/ModePicker.svelte";
  import CheckScopePicker from "../terms/CheckScopePicker.svelte";
  import { panel } from "../panel.svelte";
  import {
    STAGES,
    editableEngines,
    PROVIDER_NAMES,
    YEN_PER_USD,
    chromeFinals,
    llmTranslation,
    canCheckTerms,
    paidLive,
    providerOfOption,
    unavailable,
    usesChrome,
  } from "../../lib/engines";
  import { translationOnly } from "../../lib/subtitle-lines";
  import type { Engines } from "../../generated/Engines";

  // タブの中身は開いたままなので、このタブに来るたびに読む（サーバーは、アプリが動いている間にもモデルを替える）
  $effect(() => {
    if (panel.tab === "engines") void panel.refreshServerModels();
  });
  const s = $derived(panel.settings!);
  const t = $derived(editableEngines(s.engines, s.micLanguage));
  const active = $derived(panel.view!.running);
  const canCheck = $derived(s.deadlockMode && canCheckTerms(t, s.micLanguage, s.translateTo));
  // 実際の工程は上に示し、下の設定では「AI を使わない」間も保存した判定先を保持する。
  const selected = (item: keyof Engines) =>
    item === "terms" && canCheck && s.termRules.scope === "local" ? t.terms : active[item];
  /** 工程ごとの選択は、開いたときだけ出す。自分で組んだ組み合わせ（カスタム）を使っている間は、開いたまま */
  let opened = $state(false);
  const custom = $derived(!copy.engines.modeOf(s.engines));
  const stages = $derived(opened || custom);
  /** 今の選択肢の名前 */
  const chosen = (item: keyof Engines) => {
    if (item === "terms") {
      if (!s.deadlockMode) return copy.review.method.off;
      if (llmTranslation(active))
        return canCheckTerms(active, s.micLanguage, s.translateTo) && s.termRules.scope !== "local"
          ? copy.review.method.translation
          : copy.review.method.dictionary;
    }
    return copy.engines.ITEMS[item].options.find((o) => o.value === active[item])?.label ?? "";
  };
  const items = $derived(
    STAGES.filter((item) => s.micLanguage === "ja" || item !== "furigana").map(
      (item) => [item, copy.engines.ITEMS[item]] as const,
    ),
  );
  const choose = <K extends keyof Engines>(item: K, value: Engines[K]) =>
    panel.chooseMode({ ...t, [item]: value });

  /** その選択肢に要る鍵。会社を使わなければ undefined */
  function key<K extends keyof Engines>(item: K, value: Engines[K]) {
    const provider = providerOfOption(item, value);
    if (!provider) return undefined;
    return copy.modes.key(PROVIDER_NAMES[provider]);
  }

  /** 選べない理由、または今の決まり方の説明 */
  function note(item: keyof Engines): string | undefined {
    if (item === "live" && translationOnly(s) && paidLive(t)) return copy.modes.translationOnly;
    if (item === "live" && chromeFinals(t)) return copy.modes.chromeFinal;
    if (item === "live" && t.translation === "chromeTranslator") return copy.modes.chromeTranslate;
    if (item === "terms" && llmTranslation(t)) return copy.modes.together;
    if (item === "translation" && !usesChrome(t)) return copy.modes.chromeRequired;
    return undefined;
  }
</script>

<div class="flex flex-col gap-6">
  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.modes.title}<Help>
          <p>{copy.modes.modeHint}</p>
          <p>
            {copy.modes.measure(YEN_PER_USD)}
          </p>
        </Help></Card.Title
      >
    </Card.Header>
    <Card.Content><ModePicker /></Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.modes.advanced}<Help>{copy.modes.advancedHint}</Help></Card.Title
      >
    </Card.Header>
    <Card.Content class="flex flex-col gap-3">
      <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
        {#each items as [item, spec] (item)}
          <dt class="text-muted-foreground">{spec.label}</dt>
          <dd>{chosen(item)}</dd>
        {/each}
      </dl>
      {#if s.deadlockMode}
        <button
          type="button"
          class="self-start text-left text-xs leading-relaxed text-muted-foreground underline underline-offset-4"
          onclick={() => (panel.tab = "words")}>{copy.modes.dictionaryHint}</button
        >
      {/if}
      {#if !custom}
        <Button
          variant="outline"
          size="sm"
          class="self-start"
          aria-expanded={stages}
          onclick={() => (opened = !opened)}
        >
          <ChevronIcon class={["transition-transform", stages && "rotate-180"]} />
          {stages ? copy.modes.collapse : copy.modes.expand}
        </Button>
      {/if}
    </Card.Content>
  </Card.Root>

  {#each stages ? items : [] as [item, spec] (item)}
    <Card.Root>
      <Card.Header>
        <Card.Title>{spec.label}</Card.Title>
        <Card.Description
          >{spec.hint}{#if note(item)}{copy.modes.note(
              note(item),
            )}{/if}{#if s.micLanguage === "ja"}{copy.modes.note(spec.scale)}{/if}</Card.Description
        >
      </Card.Header>
      <Card.Content>
        {#if item === "terms" && canCheck}
          <div class="mb-4 max-w-md">
            <CheckScopePicker remote={t.terms === "server"} combined={llmTranslation(t)} />
            {#if s.termRules.scope === "local" && !llmTranslation(t)}
              <p class="mt-1 text-xs leading-relaxed text-muted-foreground">
                {copy.review.inactive}
              </p>
            {/if}
          </div>
        {/if}
        {#if item !== "terms" || !llmTranslation(t)}
          <div
            class="flex flex-col divide-y rounded-lg border"
            role="group"
            aria-label={spec.label}
          >
            {#each spec.options.filter((o) => item !== "terms" || s.micLanguage === "ja" || o.value === "dictionary" || o.value === "server") as option (option.value)}
              {@const o = copy.engines.shown(item, option, panel.serverModels)}
              {@const needs = key(item, o.value)}
              <button
                type="button"
                aria-pressed={selected(item) === o.value}
                disabled={unavailable(t, item, o.value, s.micLanguage)}
                class="flex flex-col gap-1 p-3 text-left transition-colors first:rounded-t-lg last:rounded-b-lg hover:bg-muted disabled:opacity-50 disabled:hover:bg-transparent aria-pressed:bg-muted"
                onclick={() => choose(item, o.value)}
              >
                <span class="flex flex-wrap items-center gap-2 text-sm">
                  <span
                    class="size-3 shrink-0 rounded-full border border-muted-foreground"
                    class:bg-foreground={selected(item) === o.value}
                    class:border-foreground={selected(item) === o.value}
                  ></span>
                  <span class="font-medium">{o.label}</span>
                  {#if needs}<Badge variant="outline">{needs}</Badge>{/if}
                </span>
                <!-- どの選択肢も、正確さ・速さ・料金の順に並べる（測っていないものは出さない） -->
                <span class="flex flex-wrap gap-x-3 pl-5 text-xs tabular-nums">
                  {#if s.micLanguage === "ja" && o.accuracy}<span
                      >{copy.modes.accuracy(o.accuracy)}</span
                    >{/if}
                  {#if s.micLanguage === "ja" && o.speed}<span>{copy.modes.speed(o.speed)}</span
                    >{/if}
                  <span>{o.price}</span>
                </span>
                {#if o.note || o.model}
                  <span class="pl-5 text-xs text-muted-foreground"
                    >{o.note}{#if o.model}{o.note ? copy.modes.period : ""}{copy.modes.model(
                        o.model,
                      )}{/if}</span
                  >
                {/if}
              </button>
            {/each}
          </div>
        {:else if !canCheck}
          <p class="text-sm text-muted-foreground">{chosen(item)}</p>
        {/if}
      </Card.Content>
    </Card.Root>
  {/each}
  <LocalGpu />
</div>
