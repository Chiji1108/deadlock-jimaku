<script lang="ts">
  import { copy } from "../copy";

  import Help from "../parts/Help.svelte";
  import LineHeightIcon from "@lucide/svelte/icons/line-height";
  import BandIcon from "@lucide/svelte/icons/panel-bottom";
  import PlayIcon from "@lucide/svelte/icons/play";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import { Switch } from "$lib/components/ui/switch";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import type { Align } from "../../generated/Align";
  import type { Edge } from "../../generated/Edge";
  import type { SubtitleDisplayPatch } from "../../generated/SubtitleDisplayPatch";
  import type { MergePatch } from "../../lib/text-style";
  import { cleared, isSet, LINE_HEIGHT, SUBTITLE_TEXT } from "../../lib/text-style";
  import type { SubtitleStyle } from "../../generated/SubtitleStyle";
  import AddToObs from "../parts/AddToObs.svelte";
  import ColorField from "../parts/ColorField.svelte";
  import AlignPicker from "../parts/AlignPicker.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import OverlayPreview from "../parts/OverlayPreview.svelte";
  import DisplayTimingDialog from "../parts/DisplayTimingDialog.svelte";
  import FlowIcon from "../parts/FlowIcon.svelte";
  import SpokenLanguage from "../parts/SpokenLanguage.svelte";
  import CaptionLanguages from "../parts/CaptionLanguages.svelte";
  import StyleNumber from "../parts/StyleNumber.svelte";
  import StyleTool from "../parts/StyleTool.svelte";
  import TextStyleFields from "../parts/TextStyleFields.svelte";
  import { subtitleSize } from "../../lib/overlay-size";
  import { captionPreview } from "../../lib/caption-languages";
  import { overlayUrl, panel } from "../panel.svelte";

  /** 積み重ねる方向。新しい字幕は反対の端に出る（上へ積むなら下の端） */
  const EDGES: { value: Edge; label: string }[] = $derived([
    { value: "bottom", label: copy.captions.up },
    { value: "top", label: copy.captions.down },
  ]);
  /** 積み重ねる字幕の数。0 は制限なし。1 は「入れ替える」で、出し方が違う */
  const LINES = $derived([
    { value: 2, label: "2" },
    { value: 3, label: "3" },
    { value: 0, label: copy.captions.unlimited },
  ]);
  /** 「積み重ねる」を選んだときの数と、「待たせる」をオンにしたときの上限（秒）。どちらも既定の値 */
  const STACKED = 3;
  const WAIT = 6;
  const HOLDS = [2, 4, 6, 8];

  const s = $derived(panel.settings!);
  const d = $derived(s.subtitleDisplay);
  /** 出し方。1 つだけ出して入れ替えるか、足して積み重ねるか（`maxLines` が 1 かどうか） */
  const flow = $derived(d.maxLines === 1 ? "one" : "stack");
  const size = $derived(subtitleSize(s));
  const waits = $derived(d.maxWaitSeconds > 0);
  const bg = $derived(s.subtitleStyle.background);
  /** 変えた項目だけを送る（続けて変えても、前の変更を古い値で戻さない） */
  const set = (patch: SubtitleDisplayPatch) => panel.update({ subtitleDisplay: patch });
  const setStyle = (patch: MergePatch<SubtitleStyle>) => panel.update({ subtitleStyle: patch });
</script>

<OverlayPage>
  {#snippet preview()}
    <OverlayPreview src={captionPreview()} title={copy.captions.preview} {size}>
      <Button variant="outline" size="sm" onclick={panel.demo}>
        <PlayIcon />{copy.captions.test}
      </Button>
    </OverlayPreview>
    <AddToObs
      url={overlayUrl("subtitles")}
      name={copy.captions.source}
      {size}
      hint={copy.captions.resize}
    />
  {/snippet}

  <Card.Root>
    <Card.Header>
      <Card.Title>{copy.captions.heading}</Card.Title>
      <Card.Description>{copy.captions.liveHint}</Card.Description>
    </Card.Header>
    <Card.Content class="flex flex-col gap-6">
      <Field.Group>
        <SpokenLanguage />
        <CaptionLanguages />

        <Field.Separator />

        <TextStyleFields
          look={s.subtitleStyle}
          standard={SUBTITLE_TEXT}
          colorHint={copy.captions.colors}
          onchange={setStyle}
          onreset={() => setStyle(cleared(s.subtitleStyle))}
        >
          {#snippet tools()}
            <StyleTool
              label={copy.captions.lineHeight}
              icon={LineHeightIcon}
              changed={isSet(s.subtitleStyle.lineHeight)}
            >
              <StyleNumber
                label={copy.captions.lineHeight}
                value={s.subtitleStyle.lineHeight}
                standard={LINE_HEIGHT}
                presets={[1.2, 1.5, 1.8, 2]}
                range={{ min: 1, max: 3, step: 0.1 }}
                onchange={(lineHeight) => setStyle({ lineHeight })}
              />
            </StyleTool>
            <!-- 帯を敷いていないときの色と濃さは効かないので、出さない（印も、敷いているかだけで付ける） -->
            <StyleTool
              label={copy.captions.band}
              name={copy.captions.bandHeading}
              icon={BandIcon}
              changed={bg.enabled}
            >
              <Field.Field orientation="horizontal">
                <Field.Content>
                  <Field.Label for="band">{copy.captions.bandHeading}</Field.Label>
                  <Field.Description>{copy.captions.bandHint}</Field.Description>
                </Field.Content>
                <Switch
                  id="band"
                  checked={bg.enabled}
                  onCheckedChange={(enabled) => setStyle({ background: { enabled } })}
                />
              </Field.Field>
              {#if bg.enabled}
                <ColorField
                  label={copy.captions.bandColor}
                  value={bg.color}
                  standard={SUBTITLE_TEXT.bandColor}
                  onchange={(color) => setStyle({ background: { color } })}
                />
                <StyleNumber
                  label={copy.captions.opacity}
                  value={bg.opacity}
                  standard={SUBTITLE_TEXT.bandOpacity}
                  presets={[0.25, 0.4, 0.8, 1]}
                  percent
                  range={{ min: 0, max: 100, step: 1 }}
                  onchange={(opacity) => setStyle({ background: { opacity } })}
                />
              {/if}
            </StyleTool>
          {/snippet}
        </TextStyleFields>

        <Field.Separator />

        <Field.Field>
          <Field.Label>{copy.captions.flow}</Field.Label>
          <ToggleGroup.Root
            type="single"
            variant="outline"
            class="w-full"
            value={flow}
            onValueChange={(v) => v && v !== flow && set({ maxLines: v === "one" ? 1 : STACKED })}
          >
            <ToggleGroup.Item value="one" class="flex-1"
              ><FlowIcon flow="one" edge={d.edge} />{copy.captions.replace}</ToggleGroup.Item
            >
            <ToggleGroup.Item value="stack" class="flex-1"
              ><FlowIcon flow="stack" edge={d.edge} />{copy.captions.stack}</ToggleGroup.Item
            >
          </ToggleGroup.Root>
          <Field.Description>
            {#if flow === "one"}
              {copy.captions.replaceHint}
            {:else}
              {copy.captions.newCaption}{d.edge === "top"
                ? copy.captions.top
                : copy.captions.bottom}{copy.captions.push}{d.edge === "top"
                ? copy.captions.bottom
                : copy.captions.top}{copy.captions.period}
            {/if}
          </Field.Description>
        </Field.Field>
        <!-- 出し方ごとの設定は、選んだほうだけを出す（入れ替えるときだけ、次の字幕を待たせるかを選ぶ） -->
        {#if flow === "one"}
          <Field.Field orientation="horizontal">
            <Field.Content>
              <Field.Label for="wait">{copy.captions.wait}</Field.Label>
              <Field.Description>
                {#if waits}
                  {copy.captions.waitHint(d.minReadSeconds, d.maxWaitSeconds)}
                {:else}
                  {copy.captions.immediate}
                {/if}
              </Field.Description>
            </Field.Content>
            <Switch
              id="wait"
              checked={waits}
              onCheckedChange={(v) => set({ maxWaitSeconds: v ? WAIT : 0 })}
            />
          </Field.Field>
        {:else}
          <Field.Field>
            <Field.Label
              >{copy.captions.direction}<Help>{copy.captions.directionHint}</Help></Field.Label
            >
            <ToggleGroup.Root
              type="single"
              variant="outline"
              class="w-full"
              value={d.edge}
              onValueChange={(v) => v && set({ edge: v as Edge })}
            >
              {#each EDGES as e (e.value)}
                <ToggleGroup.Item value={e.value} class="flex-1"
                  ><FlowIcon flow="stack" edge={e.value} />{e.label}</ToggleGroup.Item
                >
              {/each}
            </ToggleGroup.Root>
          </Field.Field>
          <Field.Field>
            <Field.Label>{copy.captions.count}</Field.Label>
            <ToggleGroup.Root
              type="single"
              variant="outline"
              class="w-full"
              value={String(d.maxLines)}
              onValueChange={(v) => v && set({ maxLines: Number(v) })}
            >
              {#each LINES as n (n.value)}
                <ToggleGroup.Item value={String(n.value)} class="flex-1">{n.label}</ToggleGroup.Item
                >
              {/each}
            </ToggleGroup.Root>
            {#if !LINES.some((n) => n.value === d.maxLines)}
              <Field.Description>{copy.captions.customCount(d.maxLines)}</Field.Description>
            {/if}
          </Field.Field>
        {/if}
        <Field.Field orientation="horizontal">
          <Field.Content>
            <Field.Label for="wrap">{copy.captions.wrap}</Field.Label>
            <Field.Description>
              {#if d.wrap}
                {copy.captions.wrapHint}
              {:else}
                {copy.captions.noWrap}
              {/if}
            </Field.Description>
          </Field.Content>
          <Switch id="wrap" checked={d.wrap} onCheckedChange={(v) => set({ wrap: v })} />
        </Field.Field>
        <Field.Field>
          <div class="flex items-center justify-between">
            <Field.Label>{copy.captions.duration}</Field.Label>
            <DisplayTimingDialog />
          </div>
          <Field.Description>{copy.captions.longer}</Field.Description>
          <ToggleGroup.Root
            type="single"
            variant="outline"
            class="w-full"
            value={String(d.holdSeconds)}
            onValueChange={(v) => v && set({ holdSeconds: Number(v) })}
          >
            {#each HOLDS as n (n)}
              <ToggleGroup.Item value={String(n)} class="flex-1"
                >{copy.captions.seconds(n)}</ToggleGroup.Item
              >
            {/each}
          </ToggleGroup.Root>
          {#if !HOLDS.includes(d.holdSeconds)}
            <Field.Description>{copy.captions.customTime(d.holdSeconds)}</Field.Description>
          {/if}
        </Field.Field>
        <Field.Field>
          <Field.Label>{copy.captions.alignment}<Help>{copy.captions.alignHint}</Help></Field.Label>
          <AlignPicker value={d.align} onchange={(align) => set({ align })} />
        </Field.Field>
      </Field.Group>
    </Card.Content>
  </Card.Root>
</OverlayPage>
