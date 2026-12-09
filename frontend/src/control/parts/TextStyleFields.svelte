<script lang="ts">
  import RotateCcwIcon from "@lucide/svelte/icons/rotate-ccw";
  import Help from "./Help.svelte";
  import type { Snippet } from "svelte";
  import BaselineIcon from "@lucide/svelte/icons/baseline";
  import LayersIcon from "@lucide/svelte/icons/layers-2";
  import TypeOutlineIcon from "@lucide/svelte/icons/type-outline";
  import { Button } from "$lib/components/ui/button";
  import * as Field from "$lib/components/ui/field";
  import { Switch } from "$lib/components/ui/switch";
  import type { TextLook } from "../../generated/TextLook";
  import {
    isSet,
    outlineStandard,
    shadowOn,
    shadowSet,
    type Look,
    type MergePatch,
    type TextStandard,
  } from "../../lib/text-style";
  import ColorField from "./ColorField.svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import StyleNumber from "./StyleNumber.svelte";
  import StyleTool from "./StyleTool.svelte";

  // 字幕とランクで共通の「文字の見た目」。項目ごとのボタンを 1 列の帯に並べ、押すとそばに枠が開く（StyleTool）。
  // 変えると表示中のオーバーレイとプレビューにそのまま届く
  let {
    look,
    standard,
    colorHint,
    onchange,
    onreset,
    fonts,
    tools,
  }: {
    /** 帯は字幕だけが持つ。帯があれば縁取りと影の標準が変わる */
    look: Look;
    standard: TextStandard;
    colorHint?: string;
    onchange: (patch: MergePatch<TextLook>) => Promise<boolean>;
    onreset: () => Promise<boolean>;
    /** 帯の頭に並べるフォントのボタン（字幕は、言語ごとの行に置くので渡さない） */
    fonts?: Snippet;
    /** 帯に続けて並べる、字幕とランクで違うボタン（字幕は行間と帯、ランクは字間） */
    tools: Snippet;
  } = $props();

  let confirming = $state(false);
  const OUTLINE_RANGE = { min: 0, max: 50, step: 1 };
  const BLUR_RANGE = { min: 0, max: 100, step: 1 };
  const outlineWidth = $derived(outlineStandard(look, standard));
</script>

<Field.Field>
  <div class="flex items-center justify-between">
    <Field.Label
      >文字の見た目<Help
        >ボタンを押すと、その項目を変えられます。標準から変えてある項目には、印が付きます{#if fonts}。フォントは、Google
          Fonts のフォントと、この PC
          に入っているフォントから選べます。太字の面がないフォントは、太字を合成して描きます{/if}</Help
      ></Field.Label
    >
    <Button
      variant="ghost"
      size="sm"
      class="-my-1.5"
      title="文字の見た目を標準に戻す"
      onclick={() => (confirming = true)}
    >
      <RotateCcwIcon />標準に戻す
    </Button>
  </div>
  <div class="flex flex-wrap items-center gap-2">
    {@render fonts?.()}
    <StyleTool label="色" name="文字の色" icon={BaselineIcon} changed={isSet(look.color)}>
      <ColorField
        label="文字の色"
        description={colorHint}
        value={look.color}
        standard={standard.color}
        onchange={(color) => onchange({ color })}
      />
    </StyleTool>
    <StyleTool
      label="縁取り"
      icon={TypeOutlineIcon}
      changed={isSet(look.outline.width, look.outline.color)}
    >
      <StyleNumber
        label="縁取りの幅"
        value={look.outline.width}
        standard={outlineWidth}
        presets={[0, 0.08, standard.outlineWidth, 0.3]}
        percent
        range={OUTLINE_RANGE}
        onchange={(width) => onchange({ outline: { width } })}
      />
      <ColorField
        label="縁取りの色"
        value={look.outline.color}
        standard={standard.outlineColor}
        onchange={(color) => onchange({ outline: { color } })}
      />
    </StyleTool>
    <StyleTool label="影" icon={LayersIcon} changed={shadowSet(look)}>
      <Field.Field orientation="horizontal">
        <Field.Label class="flex-1">影</Field.Label>
        <Switch
          aria-label="影"
          checked={shadowOn(look)}
          onCheckedChange={(enabled) => onchange({ shadow: { enabled } })}
        />
      </Field.Field>
      {#if shadowOn(look)}
        <StyleNumber
          label="影のぼかし"
          value={look.shadow.blur}
          standard={standard.shadowBlur}
          presets={[0, 0.1, 0.3, 0.6]}
          percent
          range={BLUR_RANGE}
          onchange={(blur) => onchange({ shadow: { blur } })}
        />
        <ColorField
          label="影の色"
          value={look.shadow.color}
          standard={standard.shadowColor}
          onchange={(color) => onchange({ shadow: { color } })}
        />
      {/if}
    </StyleTool>
    {@render tools()}
  </div>
</Field.Field>

<ConfirmDialog
  bind:open={confirming}
  title="文字の見た目を標準に戻しますか"
  action="標準に戻す"
  onconfirm={onreset}
>
  <p>フォント、色、縁取り、影などの設定を全部消します。</p>
</ConfirmDialog>
