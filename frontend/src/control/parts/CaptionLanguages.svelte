<script lang="ts">
  import { copy } from "../copy";

  // 字幕に出す言葉のリスト。行の上下が、そのまま字幕の中の上下になる。話した言葉の行と翻訳の行を並べ、
  // 翻訳先を足す・消す、掴んで順番を変える、話した言葉を出さない（翻訳だけを出す）を、ここだけで決める
  import { move } from "@dnd-kit/helpers";
  import { DragDropProvider } from "@dnd-kit/svelte";
  import PlusIcon from "@lucide/svelte/icons/plus";
  import * as Field from "$lib/components/ui/field";
  import * as Select from "$lib/components/ui/select";
  import {
    captionRows,
    addTranslation,
    removeTranslation,
    changeRows,
    MAX_TRANSLATE_TO,
  } from "../../lib/caption-languages";
  import { llmTranslation } from "../../lib/engines";
  import { panel } from "../panel.svelte";
  import CaptionLanguageRow from "./CaptionLanguageRow.svelte";
  import Help from "./Help.svelte";

  const s = $derived(panel.settings!);
  const saved = $derived(captionRows(s));
  /** 掴んでいる間の並び。離したら保存して、保存してある並びに戻る */
  let dragged = $state<string[]>();
  const rows = $derived(dragged ?? saved);
  const addable = $derived(panel.languages.filter((code) => !saved.includes(code)));
  const full = $derived(s.translateTo.length >= MAX_TRANSLATE_TO);
  let adding = $state("");
</script>

<Field.Field>
  <Field.Label
    >{copy.captions.languages}<Help>{copy.captions.dragHint(MAX_TRANSLATE_TO)}</Help></Field.Label
  >
  <DragDropProvider
    onDragStart={() => (dragged = saved)}
    onDragOver={(event) => (dragged = move(rows, event))}
    onDragEnd={async (event) => {
      const next = dragged;
      // 保存が届くまで掴んでいたときの並びを見せておく（一瞬、元の並びに戻って見えないように）
      if (next && !event.canceled && next.join() !== saved.join())
        await panel.update(changeRows(() => next));
      dragged = undefined;
    }}
  >
    <ol class="flex flex-col gap-2">
      {#each rows as code, index (code)}
        <CaptionLanguageRow
          {code}
          {index}
          onremove={() => void panel.update(removeTranslation(code))}
        />
      {/each}
    </ol>
  </DragDropProvider>
  <!-- 選んだらすぐ足して、欄は空に戻す -->
  <Select.Root
    type="single"
    bind:value={adding}
    disabled={full}
    onValueChange={(code) => {
      adding = "";
      if (code) void panel.update(addTranslation(code));
    }}
  >
    <Select.Trigger class="w-full" aria-label={copy.captions.add}>
      <span class="flex items-center gap-1.5"><PlusIcon class="size-4" />{copy.captions.add}</span>
    </Select.Trigger>
    <Select.Content>
      {#each addable as code (code)}
        <Select.Item value={code}>{panel.label(code)}</Select.Item>
      {/each}
    </Select.Content>
  </Select.Root>
  <Field.Description>
    {#if s.translateTo.length === 0}
      {copy.captions.noTargets}
    {:else if full}
      {copy.captions.limit(MAX_TRANSLATE_TO)}
    {/if}{#if llmTranslation(s.engines)}{copy.captions.cost}{/if}
  </Field.Description>
</Field.Field>
