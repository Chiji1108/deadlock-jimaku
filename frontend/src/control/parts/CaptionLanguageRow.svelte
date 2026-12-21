<script lang="ts">
  import { copy } from "../copy";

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
  const toggle = $derived(off ? copy.captions.showOriginal : copy.captions.hideOriginal);
</script>

<li
  class="flex flex-col @container/row gap-3 rounded-lg border bg-card p-3 data-[dragging=true]:shadow-md"
  data-dragging={sortable.isDragging}
  {@attach sortable.attach}
>
  <div class="flex items-center gap-1">
    <button
      type="button"
      class="-ml-1 flex size-8 shrink-0 cursor-grab touch-none items-center justify-center rounded-md text-muted-foreground outline-none hover:bg-accent focus-visible:ring-3 focus-visible:ring-ring/50 active:cursor-grabbing"
      aria-label={copy.captions.reorder(name)}
      title={copy.captions.drag}
      {@attach sortable.attachHandle}><GripVerticalIcon class="size-4" /></button
    >
    <span class="flex min-w-0 flex-1 flex-wrap items-center gap-x-2 gap-y-1 text-sm font-medium">
      <span class="wrap-anywhere" class:text-muted-foreground={off}>{name}</span>
      <!-- 狭い幅では、バッジを出さない（名前とふりがなのスイッチが 1 行に収まらなくなる） -->
      {#if source}<Badge variant="secondary" class="hidden @xs/row:inline-flex"
          >{copy.captions.original}</Badge
        >{/if}
    </span>
    {#if code === "ja" && !off}
      <!-- ふりがなは文字の見た目ではなく、行に何を出すかなので、目のボタンと同じ 1 行目に置く。
           オンオフなので、枠が開く帯のボタンと見分けが付くよう、スイッチにする -->
      <label class="mr-1 flex shrink-0 items-center gap-2 text-sm" title={copy.captions.rubyHelp}>
        {copy.captions.ruby}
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
        aria-label={copy.captions.remove(name)}
        title={copy.captions.removeTranslation}
        onclick={onremove}><XIcon /></Button
      >
    {/if}
  </div>
  {#if !off}
    <!-- 文字の帯。つまみの幅だけ下げて、名前と頭を揃える（狭い幅では下げずに、1 行に収める） -->
    <div class="flex flex-wrap items-center gap-2 @xs/row:pl-8">
      <StyleTool
        label="{size ?? standard}px"
        name={copy.captions.sizeFor(name)}
        hint={copy.captions.textSize}
        icon={SizeIcon}
        changed={isSet(size)}
      >
        <StyleNumber
          label={copy.captions.sizePx}
          value={size}
          {standard}
          presets={SIZES}
          range={SIZE_RANGE}
          onchange={(px) =>
            panel.update({ subtitleStyle: { languages: { [code]: { size: px } } } })}
        />
        {#if code === "ja" && d.furigana && (size ?? standard) < 16}
          <Field.Description>{copy.captions.rubySize}</Field.Description>
        {/if}
      </StyleTool>
      <StyleTool
        label={style?.font || copy.fonts.standard}
        name={copy.captions.fontFor(name)}
        hint={copy.captions.fontWeight}
        icon={FontIcon}
        changed={isSet(style?.font, style?.weight)}
      >
        <FontPicker
          target={{ kind: "subtitle", language: code }}
          language={code}
          label={copy.captions.font}
          subject={name}
          standardWeight={SUBTITLE_TEXT.weight}
        />
      </StyleTool>
      <StyleTool
        label={copy.captions.spacing}
        name={copy.captions.spacingFor(name)}
        icon={LetterSpacingIcon}
        changed={isSet(style?.letterSpacing)}
      >
        <StyleNumber
          label={copy.captions.spacing}
          value={style?.letterSpacing ?? null}
          standard={SUBTITLE_TEXT.letterSpacing}
          presets={[-0.05, 0, 0.05, 0.1]}
          percent
          range={{ min: -10, max: 50, step: 1 }}
          onchange={(letterSpacing) =>
            panel.setFontStyle({ kind: "subtitle", language: code }, { letterSpacing })}
        />
      </StyleTool>
    </div>
  {:else}
    <p class="text-sm text-muted-foreground">
      {copy.captions.onlyTranslations}{#if paidLive(s.engines) || s.engines.furigana === "llm"}{copy
          .captions.noExtra}{/if}{#if usesChrome(s.engines)}{copy.captions.partial}{:else}{copy
          .captions.final}{/if}{copy.captions.restart}
      {#if !usesChrome(s.engines)}
        <Button
          variant="link"
          size="sm"
          class="h-auto p-0 text-xs"
          onclick={() => (panel.tab = "engines")}
        >
          {copy.captions.changeMode}
        </Button>
      {/if}
    </p>
  {/if}
</li>
