<script lang="ts">
  // 字幕に出す言葉のリスト。行の上下が、そのまま字幕の中の上下になる。話した言葉の行と翻訳の行を並べ、
  // 翻訳先を足す・消す、掴んで順番を変える、話した言葉を出さない（翻訳だけを出す）を、ここだけで決める
  import { move } from "@dnd-kit/helpers";
  import { DragDropProvider } from "@dnd-kit/svelte";
  import PlusIcon from "@lucide/svelte/icons/plus";
  import * as Field from "$lib/components/ui/field";
  import * as Select from "$lib/components/ui/select";
  import type { Settings } from "../../generated/Settings";
  import { llmTranslation } from "../../lib/engines";
  import { panel } from "../panel.svelte";
  import CaptionLanguageRow from "./CaptionLanguageRow.svelte";
  import Help from "./Help.svelte";

  /** 翻訳先の上限（サーバーと同じ） */
  const MAX_TRANSLATE_TO = 4;

  const s = $derived(panel.settings!);
  /** 翻訳の並びに、話した言葉を挟んだ並び */
  const rowsOf = ({ subtitleDisplay, translateTo, micLanguage }: Settings) => {
    const at = Math.min(subtitleDisplay.sourcePosition, translateTo.length);
    return [...translateTo.slice(0, at), micLanguage, ...translateTo.slice(at)];
  };
  /** 保存してある並び */
  const saved = $derived(rowsOf(s));
  /** 掴んでいる間の並び。離したら保存して、保存してある並びに戻る */
  let dragged = $state<string[]>();
  const rows = $derived(dragged ?? saved);
  const addable = $derived(panel.languages.filter((code) => !saved.includes(code)));
  const full = $derived(s.translateTo.length >= MAX_TRANSLATE_TO);
  let adding = $state("");

  /** 並びを保存する。翻訳の並びと、話した言葉の位置に分けて送る。
   * 次の並びは、送る番が来たときの並びから作る（続けて足したり外したりしても、前の変更を上書きしない） */
  const order = (next: (rows: string[]) => string[]) =>
    panel.update((settings) => {
      const rows = next(rowsOf(settings));
      return {
        translateTo: rows.filter((code) => code !== settings.micLanguage),
        subtitleDisplay: { sourcePosition: rows.indexOf(settings.micLanguage) },
      };
    });
</script>

<Field.Field>
  <Field.Label
    >字幕に出す言葉<Help
      >上から、この順で字幕に出します。行の左のつまみを掴むと並べ替えられます。翻訳は {MAX_TRANSLATE_TO}
      つまで足せます</Help
    ></Field.Label
  >
  <DragDropProvider
    onDragStart={() => (dragged = saved)}
    onDragOver={(event) => (dragged = move(rows, event))}
    onDragEnd={async (event) => {
      const next = dragged;
      // 保存が届くまで掴んでいたときの並びを見せておく（一瞬、元の並びに戻って見えないように）
      if (next && !event.canceled && next.join() !== saved.join()) await order(() => next);
      dragged = undefined;
    }}
  >
    <ol class="flex flex-col gap-2">
      {#each rows as code, index (code)}
        <CaptionLanguageRow
          {code}
          {index}
          onremove={() => void order((rows) => rows.filter((row) => row !== code))}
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
      if (code) void order((rows) => [...rows, code]);
    }}
  >
    <Select.Trigger class="w-full" aria-label="翻訳を足す">
      <span class="flex items-center gap-1.5"><PlusIcon class="size-4" />翻訳を足す</span>
    </Select.Trigger>
    <Select.Content>
      {#each addable as code (code)}
        <Select.Item value={code}>{panel.label(code)}</Select.Item>
      {/each}
    </Select.Content>
  </Select.Root>
  <Field.Description>
    {#if s.translateTo.length === 0}
      翻訳は出していません。
    {:else if full}
      翻訳は {MAX_TRANSLATE_TO} つまでです。
    {/if}{#if llmTranslation(s.engines)}翻訳が 1 つ増えるごとに、話し続けて 1 時間あたり約 $0.3
      かかります{/if}
  </Field.Description>
</Field.Field>
