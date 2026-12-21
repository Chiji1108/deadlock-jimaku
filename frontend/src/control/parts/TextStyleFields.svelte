<script lang="ts">
  import { copy } from "../copy";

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
    tools,
  }: {
    /** 帯は字幕だけが持つ。帯があれば縁取りと影の標準が変わる */
    look: Look;
    standard: TextStandard;
    colorHint?: string;
    onchange: (patch: MergePatch<TextLook>) => Promise<boolean>;
    onreset: () => Promise<boolean>;
    /** 帯に続けて並べる、字幕だけのボタン（行間と帯） */
    tools?: Snippet;
  } = $props();

  let confirming = $state(false);
  const OUTLINE_RANGE = { min: 0, max: 50, step: 1 };
  const BLUR_RANGE = { min: 0, max: 100, step: 1 };
  const outlineWidth = $derived(outlineStandard(look, standard));
</script>

<Field.Field>
  <div class="flex items-center justify-between">
    <Field.Label>{copy.style.text}<Help>{copy.style.editHint}</Help></Field.Label>
    <Button
      variant="ghost"
      size="sm"
      class="-my-1.5"
      title={copy.style.resetText}
      onclick={() => (confirming = true)}
    >
      <RotateCcwIcon />{copy.style.reset}
    </Button>
  </div>
  <div class="flex flex-wrap items-center gap-2">
    <StyleTool
      label={copy.style.color}
      name={copy.style.textColor}
      icon={BaselineIcon}
      changed={isSet(look.color)}
    >
      <ColorField
        label={copy.style.textColor}
        description={colorHint}
        value={look.color}
        standard={standard.color}
        onchange={(color) => onchange({ color })}
      />
    </StyleTool>
    <StyleTool
      label={copy.style.outline}
      icon={TypeOutlineIcon}
      changed={isSet(look.outline.width, look.outline.color)}
    >
      <StyleNumber
        label={copy.style.width}
        value={look.outline.width}
        standard={outlineWidth}
        presets={[0, 0.08, standard.outlineWidth, 0.3]}
        percent
        range={OUTLINE_RANGE}
        onchange={(width) => onchange({ outline: { width } })}
      />
      <ColorField
        label={copy.style.outlineColor}
        value={look.outline.color}
        standard={standard.outlineColor}
        onchange={(color) => onchange({ outline: { color } })}
      />
    </StyleTool>
    <StyleTool label={copy.style.shadow} icon={LayersIcon} changed={shadowSet(look)}>
      <Field.Field orientation="horizontal">
        <Field.Label class="flex-1">{copy.style.shadow}</Field.Label>
        <Switch
          aria-label={copy.style.shadow}
          checked={shadowOn(look)}
          onCheckedChange={(enabled) => onchange({ shadow: { enabled } })}
        />
      </Field.Field>
      {#if shadowOn(look)}
        <StyleNumber
          label={copy.style.blur}
          value={look.shadow.blur}
          standard={standard.shadowBlur}
          presets={[0, 0.1, 0.3, 0.6]}
          percent
          range={BLUR_RANGE}
          onchange={(blur) => onchange({ shadow: { blur } })}
        />
        <ColorField
          label={copy.style.shadowColor}
          value={look.shadow.color}
          standard={standard.shadowColor}
          onchange={(color) => onchange({ shadow: { color } })}
        />
      {/if}
    </StyleTool>
    {@render tools?.()}
  </div>
</Field.Field>

<ConfirmDialog
  bind:open={confirming}
  title={copy.style.confirm}
  action={copy.style.reset}
  onconfirm={onreset}
>
  <p>{copy.style.confirmHint}</p>
</ConfirmDialog>
