<script lang="ts">
  // 「モード」のタブ。モードを選ぶのはここだけ（「マイクと翻訳」は今のモードを出すだけ）。モードを選ぶと工程ごとの作り方がまとめて決まり、工程ごとにも変えられる（DESIGN.md 9.6）。
  // 押したらすぐ保存する
  import Help from "../parts/Help.svelte";
  import ChevronIcon from "@lucide/svelte/icons/chevron-down";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import LocalGpu from "../parts/LocalGpu.svelte";
  import ModePicker from "../parts/ModePicker.svelte";
  import { panel } from "../panel.svelte";
  import {
    ITEMS,
    PROVIDER_NAMES,
    YEN_PER_USD,
    chromeFinals,
    llmTranslation,
    modeOf,
    paidLive,
    providerOfOption,
    shown,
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
  const t = $derived(s.engines);
  /** 工程ごとの選択は、開いたときだけ出す。自分で組んだ組み合わせ（カスタム）を使っている間は、開いたまま */
  let opened = $state(false);
  const custom = $derived(!modeOf(t));
  const stages = $derived(opened || custom);
  /** 今の選択肢の名前 */
  const chosen = (item: keyof Engines) =>
    ITEMS[item].options.find((o) => o.value === t[item])?.label ?? "";
  const items = Object.entries(ITEMS) as [keyof Engines, (typeof ITEMS)[keyof Engines]][];
  const choose = <K extends keyof Engines>(item: K, value: Engines[K]) =>
    panel.chooseMode({ ...t, [item]: value });

  /** その選択肢に要る鍵。会社を使わなければ undefined */
  function key<K extends keyof Engines>(item: K, value: Engines[K]) {
    const provider = providerOfOption(item, value);
    if (!provider) return undefined;
    return `${PROVIDER_NAMES[provider]} のキー`;
  }

  /** 選べない理由、または今の決まり方の説明 */
  function note(item: keyof Engines): string | undefined {
    if (item === "live" && translationOnly(s) && paidLive(t))
      return "翻訳だけを出しているので、途中の字幕は出ません";
    if (item === "live" && chromeFinals(t))
      return "確定の文字起こしが Chrome なら、途中の字幕も Chrome です";
    if (item === "live" && t.translation === "chromeTranslator")
      return "Chrome の翻訳を使っている間は、途中の字幕も Chrome です";
    if (item === "terms" && llmTranslation(t))
      return "翻訳が GPT なので、用語は GPT が翻訳と同時に判定します";
    if (item === "translation" && !usesChrome(t))
      return "Chrome の翻訳は、途中の字幕が Chrome のときだけ選べます";
    return undefined;
  }
</script>

<div class="flex flex-col gap-6">
  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >字幕をどこで作るか<Help>
          <p>正確さ、速さ、料金、音声の送り先が変わります。切り替えると、字幕は始め直します</p>
          <p>
            料金は、話し続けた 1 時間の目安です（1 ドル {YEN_PER_USD} 円）。正確さと速さは、 Deadlock字幕で測った値です
          </p>
        </Help></Card.Title
      >
    </Card.Header>
    <Card.Content><ModePicker /></Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >工程ごとに選ぶ<Help
          >モードは、下の工程の組み合わせです。工程ごとに変えると「カスタム」になります</Help
        ></Card.Title
      >
    </Card.Header>
    <Card.Content class="flex flex-col gap-3">
      <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-sm">
        {#each items as [item, spec] (item)}
          <dt class="text-muted-foreground">{spec.label}</dt>
          <dd>{chosen(item)}</dd>
        {/each}
      </dl>
      {#if !custom}
        <Button
          variant="outline"
          size="sm"
          class="self-start"
          aria-expanded={stages}
          onclick={() => (opened = !opened)}
        >
          <ChevronIcon class={["transition-transform", stages && "rotate-180"]} />
          {stages ? "選択肢を閉じる" : "選択肢を開く"}
        </Button>
      {/if}
    </Card.Content>
  </Card.Root>

  {#each stages ? items : [] as [item, spec] (item)}
    <Card.Root>
      <Card.Header>
        <Card.Title>{spec.label}</Card.Title>
        <Card.Description
          >{spec.hint}{#if note(item)}。{note(item)}{/if}。{spec.scale}</Card.Description
        >
      </Card.Header>
      <Card.Content>
        <div
          class="flex flex-col divide-y rounded-lg border"
          role="radiogroup"
          aria-label={spec.label}
        >
          {#each spec.options as option (option.value)}
            {@const o = shown(item, option, panel.serverModels)}
            {@const needs = key(item, o.value)}
            <button
              type="button"
              role="radio"
              aria-checked={t[item] === o.value}
              disabled={unavailable(t, item, o.value)}
              class="flex flex-col gap-1 p-3 text-left transition-colors first:rounded-t-lg last:rounded-b-lg hover:bg-muted disabled:opacity-50 disabled:hover:bg-transparent aria-checked:bg-muted"
              onclick={() => choose(item, o.value)}
            >
              <span class="flex flex-wrap items-center gap-2 text-sm">
                <span
                  class="size-3 shrink-0 rounded-full border border-muted-foreground"
                  class:bg-foreground={t[item] === o.value}
                  class:border-foreground={t[item] === o.value}
                ></span>
                <span class="font-medium">{o.label}</span>
                {#if needs}<Badge variant="outline">{needs}</Badge>{/if}
              </span>
              <!-- どの選択肢も、正確さ・速さ・料金の順に並べる（測っていないものは出さない） -->
              <span class="flex flex-wrap gap-x-3 pl-5 text-xs tabular-nums">
                {#if o.accuracy}<span>正確さ {o.accuracy}</span>{/if}
                {#if o.speed}<span>速さ {o.speed}</span>{/if}
                <span>{o.price}</span>
              </span>
              {#if o.note || o.model}
                <span class="pl-5 text-xs text-muted-foreground"
                  >{o.note}{#if o.model}{o.note ? "。" : ""}今のモデルは {o.model}{/if}</span
                >
              {/if}
            </button>
          {/each}
        </div>
      </Card.Content>
    </Card.Root>
  {/each}
  <LocalGpu />
</div>
