<script lang="ts">
  // 「字幕に出す言葉」の 1 行。つまみを掴んで並べ替える（dnd-kit は、行ごとに部品を分けることを求める）。
  // 大きさ、フォント、字間は言語に付くので、その言語の行の 2 行目に、ボタンの帯で並べる
  // （「文字の見た目」と同じ StyleTool。ボタンに今の値を出し、押すとそばに枠が開く）
  import { createSortable } from "@dnd-kit/svelte/sortable";
  import EyeIcon from "@lucide/svelte/icons/eye";
  import EyeOffIcon from "@lucide/svelte/icons/eye-off";
  import GripVerticalIcon from "@lucide/svelte/icons/grip-vertical";
  import SizeIcon from "@lucide/svelte/icons/a-large-small";
  import LetterSpacingIcon from "@lucide/svelte/icons/letter-spacing";
  import FontIcon from "@lucide/svelte/icons/type";
  import XIcon from "@lucide/svelte/icons/x";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import * as Field from "$lib/components/ui/field";
  import { Switch } from "$lib/components/ui/switch";
  import { paidLive, usesChrome } from "../../lib/engines";
  import { translationOnly } from "../../lib/subtitle-lines";
  import { STANDARD } from "../../lib/font-samples";
  import { isSet, SUBTITLE_TEXT } from "../../lib/text-style";
  import { panel } from "../panel.svelte";
  import FontPicker from "./FontPicker.svelte";
  import StyleNumber from "./StyleNumber.svelte";
  import StyleTool from "./StyleTool.svelte";

  let {
    code,
    index,
    onremove,
  }: {
    /** この行の言語 */
    code: string;
    index: number;
    /** 翻訳の行を消す */
    onremove: () => void;
  } = $props();

  /** 文字の大きさ（px）。もっと大きくしたいときは「数値で指定」 */
  const SIZES = [16, 20, 26, 32, 40];
  const SIZE_RANGE = { min: 12, max: 96, step: 1 };

  const sortable = createSortable({
    get id() {
      return code;
    },
    get index() {
      return index;
    },
  });

  const s = $derived(panel.settings!);
  const d = $derived(s.subtitleDisplay);
  const name = $derived(panel.label(code));
  const source = $derived(code === s.micLanguage);
  /** 話した言葉を出していない（翻訳だけを出す）。翻訳先がなければ、話した言葉を出す */
  const off = $derived(source && translationOnly(s));
  /** 言語ごとに決めていなければ、話した言葉か翻訳かで決まる大きさ */
  const standard = $derived(source ? d.fontSize : d.translationFontSize);
  const style = $derived(s.subtitleStyle.languages[code]);
  const size = $derived(style?.size ?? null);
  const toggle = $derived(off ? "話した言葉を出す" : "話した言葉を出さない（翻訳だけを出す）");
</script>

<li
  class="flex flex-col gap-4 rounded-lg border bg-card p-3 data-[dragging=true]:shadow-md"
  data-dragging={sortable.isDragging}
  {@attach sortable.attach}
>
  <div class="flex items-center gap-1">
    <button
      type="button"
      class="-ml-1 flex size-8 shrink-0 cursor-grab touch-none items-center justify-center rounded-md text-muted-foreground outline-none hover:bg-accent focus-visible:ring-3 focus-visible:ring-ring/50 active:cursor-grabbing"
      aria-label="{name}を並べ替える"
      title="掴んで並べ替える"
      {@attach sortable.attachHandle}><GripVerticalIcon class="size-4" /></button
    >
    <span class="flex min-w-0 flex-1 items-center gap-2 text-sm font-medium">
      <!-- 狭い幅では、言葉の名前を残して、バッジのほうを縮める -->
      <span class="shrink-0" class:text-muted-foreground={off}>{name}</span>
      {#if source}
        <Badge variant="secondary" class="min-w-0 shrink justify-start overflow-hidden"
          ><span class="truncate">話した言葉</span></Badge
        >
      {/if}
    </span>
    {#if code === "ja" && !off}
      <!-- ふりがなは文字の見た目ではなく、行に何を出すかなので、目のボタンと同じ 1 行目に置く。
           オンオフなので、枠が開く帯のボタンと見分けが付くよう、スイッチにする -->
      <label
        class="mr-1 flex shrink-0 items-center gap-2 text-sm"
        title="漢字に読みを付けます（日本語を学んでいる視聴者向け）"
      >
        ふりがな
        <Switch
          size="sm"
          checked={d.furigana}
          onCheckedChange={(furigana) => panel.update({ subtitleDisplay: { furigana } })}
        />
      </label>
    {/if}
    {#if source}
      <!-- 翻訳先がなければ、話した言葉を隠せない（出すものがなくなる） -->
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={toggle}
        title={toggle}
        disabled={s.translateTo.length === 0}
        onclick={() => panel.update({ subtitleDisplay: { showSource: off } })}
        >{#if off}<EyeOffIcon />{:else}<EyeIcon />{/if}</Button
      >
    {:else}
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label="{name}の翻訳をやめる"
        title="この翻訳をやめる"
        onclick={onremove}><XIcon /></Button
      >
    {/if}
  </div>
  {#if !off}
    <!-- 文字の帯。つまみの幅だけ下げて、名前と頭を揃える（狭い幅では下げずに、1 行に収める） -->
    <div class="flex flex-wrap items-center gap-2 sm:pl-8">
      <StyleTool
        label="{size ?? standard}px"
        name="{name}の大きさ"
        hint="文字の大きさ"
        icon={SizeIcon}
        changed={isSet(size)}
      >
        <StyleNumber
          label="大きさ（px）"
          value={size}
          {standard}
          presets={SIZES}
          range={SIZE_RANGE}
          onchange={(px) =>
            panel.update({ subtitleStyle: { languages: { [code]: { size: px } } } })}
        />
        {#if code === "ja" && d.furigana && (size ?? standard) < 16}
          <Field.Description>小さくすると、ふりがなが読みにくくなります</Field.Description>
        {/if}
      </StyleTool>
      <StyleTool
        label={style?.font || STANDARD}
        name="{name}のフォント"
        hint="フォントと太さ"
        icon={FontIcon}
        changed={isSet(style?.font, style?.weight)}
      >
        <FontPicker
          target={{ kind: "subtitle", language: code }}
          language={code}
          label="フォント"
          subject={name}
          standardWeight={SUBTITLE_TEXT.weight}
        />
      </StyleTool>
      <StyleTool
        label="字間"
        name="{name}の字間"
        icon={LetterSpacingIcon}
        changed={isSet(style?.letterSpacing)}
      >
        <StyleNumber
          label="字間"
          value={style?.letterSpacing ?? null}
          standard={SUBTITLE_TEXT.letterSpacing}
          presets={[0, 0.02, 0.05, 0.1]}
          percent
          range={{ min: -10, max: 50, step: 1 }}
          onchange={(letterSpacing) =>
            panel.setFontStyle({ kind: "subtitle", language: code }, { letterSpacing })}
        />
      </StyleTool>
    </div>
  {:else}
    <p class="text-sm text-muted-foreground">
      話した言葉は出しません（翻訳だけを出します）。{#if paidLive(s.engines) || s.engines.furigana === "llm"}途中の字幕とふりがなの料金がかかりません。{/if}{#if usesChrome(s.engines)}訳は、話している途中から出ます。{:else}今のモードでは、訳は話し終えてから出ます（話している途中の訳は、途中の字幕が
        Chrome のときだけ出ます）。{/if}切り替えると、字幕は始め直します
      {#if !usesChrome(s.engines)}
        <Button
          variant="link"
          size="sm"
          class="h-auto p-0 text-xs"
          onclick={() => (panel.tab = "engines")}
        >
          モードを変える
        </Button>
      {/if}
    </p>
  {/if}
</li>
