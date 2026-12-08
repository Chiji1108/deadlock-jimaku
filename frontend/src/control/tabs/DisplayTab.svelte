<script lang="ts">
  import Help from "../parts/Help.svelte";
  import PlayIcon from "@lucide/svelte/icons/play";
  import AlignCenterIcon from "@lucide/svelte/icons/text-align-center";
  import AlignEndIcon from "@lucide/svelte/icons/text-align-end";
  import AlignStartIcon from "@lucide/svelte/icons/text-align-start";
  import ArrowDownToLineIcon from "@lucide/svelte/icons/arrow-down-to-line";
  import ArrowUpToLineIcon from "@lucide/svelte/icons/arrow-up-to-line";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import { Switch } from "$lib/components/ui/switch";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import type { Align } from "../../generated/Align";
  import type { Edge } from "../../generated/Edge";
  import type { SubtitleDisplayPatch } from "../../generated/SubtitleDisplayPatch";
  import type { MergePatch } from "../../lib/text-style";
  import { cleared, LINE_HEIGHT, SUBTITLE_TEXT } from "../../lib/text-style";
  import type { SubtitleStyle } from "../../generated/SubtitleStyle";
  import AddToObs from "../parts/AddToObs.svelte";
  import ColorField from "../parts/ColorField.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import OverlayPreview from "../parts/OverlayPreview.svelte";
  import DisplayTimingDialog from "../parts/DisplayTimingDialog.svelte";
  import FlowIcon from "../parts/FlowIcon.svelte";
  import FontPicker from "../parts/FontPicker.svelte";
  import FontSizeDialog from "../parts/FontSizeDialog.svelte";
  import StyleNumber from "../parts/StyleNumber.svelte";
  import TextStyleFields from "../parts/TextStyleFields.svelte";
  import { SUBTITLE_SIZE } from "../../lib/overlay-size";
  import { overlayUrl, panel } from "../panel.svelte";
  import { paidLive, usesChrome } from "../../lib/engines";
  import { translationOnly } from "../../lib/subtitle-lines";

  const ALIGNS: { value: Align; label: string; icon: typeof AlignStartIcon }[] = [
    { value: "left", label: "左寄せ", icon: AlignStartIcon },
    { value: "center", label: "中央", icon: AlignCenterIcon },
    { value: "right", label: "右寄せ", icon: AlignEndIcon },
  ];
  /** 文字の大きさ（px）。もっと大きくしたいときは「数値で指定」 */
  const SIZE_PRESETS = [12, 16, 20, 26, 32, 40];
  const SIZES = [
    { field: "fontSize", label: "話した言葉の大きさ" },
    { field: "translationFontSize", label: "翻訳の大きさ" },
  ] as const;
  /** 字幕を出す端。積み上げるときは、古い字幕が反対の端へ動く */
  const EDGES: { value: Edge; label: string; icon: typeof ArrowDownToLineIcon }[] = [
    { value: "bottom", label: "下寄せ", icon: ArrowDownToLineIcon },
    { value: "top", label: "上寄せ", icon: ArrowUpToLineIcon },
  ];
  /** 積み上げるときに、同時に出す字幕の数。0 は制限なし。1 は「入れ替える」で、出し方が違う */
  const LINES = [
    { value: 2, label: "2" },
    { value: 3, label: "3" },
    { value: 0, label: "制限なし" },
  ];
  /** 「積み上げる」を選んだときの数と、「待たせる」をオンにしたときの上限（秒）。どちらも既定の値 */
  const STACKED = 3;
  const WAIT = 6;
  const HOLDS = [2, 4, 6, 8];

  const s = $derived(panel.settings!);
  const d = $derived(s.subtitleDisplay);
  const noTargets = $derived(s.translateTo.length === 0);
  const languages = $derived([...new Set([s.micLanguage, ...s.translateTo])]);
  const onlyTranslation = $derived(translationOnly(s));
  /** 出し方。1 つだけ出して入れ替えるか、足して積み上げるか（`maxLines` が 1 かどうか） */
  const flow = $derived(d.maxLines === 1 ? "one" : "stack");
  const waits = $derived(d.maxWaitSeconds > 0);
  const bg = $derived(s.subtitleStyle.background);
  /** 変えた項目だけを送る（続けて変えても、前の変更を古い値で戻さない） */
  const set = (patch: SubtitleDisplayPatch) => panel.update({ subtitleDisplay: patch });
  const setStyle = (patch: MergePatch<SubtitleStyle>) => panel.update({ subtitleStyle: patch });
</script>

<OverlayPage>
  {#snippet preview()}
    <OverlayPreview
      src="/overlay/subtitles.html?preview={languages.join(',')}"
      title="字幕オーバーレイのプレビュー"
      size={SUBTITLE_SIZE}
    >
      <Button variant="outline" size="sm" onclick={panel.demo}>
        <PlayIcon />テスト字幕を流す
      </Button>
    </OverlayPreview>
    <AddToObs
      url={overlayUrl("subtitles")}
      name="字幕"
      size={SUBTITLE_SIZE}
      hint="大きさは、ソースを引き伸ばさずにプロパティの幅と高さで変えてください"
    />
  {/snippet}

  <Card.Root>
    <Card.Header>
      <Card.Title>字幕オーバーレイ</Card.Title>
      <Card.Description
        >ここで変えた見せ方は、OBS に表示中の字幕にもそのまま反映されます</Card.Description
      >
    </Card.Header>
    <Card.Content class="flex flex-col gap-6">
      <Field.Group>
        <Field.Field>
          <Field.Label
            >横の揃え<Help>OBS で字幕を置く位置に合わせます（画面の左に置くなら左寄せ）</Help
            ></Field.Label
          >
          <ToggleGroup.Root
            type="single"
            variant="outline"
            class="w-full"
            value={d.align}
            onValueChange={(v) => v && set({ align: v as Align })}
          >
            {#each ALIGNS as a (a.value)}
              <ToggleGroup.Item value={a.value} class="flex-1"><a.icon />{a.label}</ToggleGroup.Item
              >
            {/each}
          </ToggleGroup.Root>
        </Field.Field>
        <Field.Field>
          <Field.Label
            >縦の揃え<Help
              >OBS
              で字幕を置く位置に合わせます（画面の上に置くなら上寄せ）。新しい字幕は寄せた側に出て、積み上げるときは古い字幕が反対へ動きます</Help
            ></Field.Label
          >
          <ToggleGroup.Root
            type="single"
            variant="outline"
            class="w-full"
            value={d.edge}
            onValueChange={(v) => v && set({ edge: v as Edge })}
          >
            {#each EDGES as e (e.value)}
              <ToggleGroup.Item value={e.value} class="flex-1"><e.icon />{e.label}</ToggleGroup.Item
              >
            {/each}
          </ToggleGroup.Root>
        </Field.Field>
        <Field.Field orientation="horizontal">
          <Field.Content>
            <Field.Label for="wrap">長い字幕を折り返す</Field.Label>
            <Field.Description>
              {#if d.wrap}
                ソースの幅に収まらない字幕を、次の行へ折り返します
              {:else}
                1 行のまま出します。ソースの幅に収まらない字幕は、終わりのほうを残して頭を切ります
              {/if}
            </Field.Description>
          </Field.Content>
          <Switch id="wrap" checked={d.wrap} onCheckedChange={(v) => set({ wrap: v })} />
        </Field.Field>
        {#each SIZES as f (f.field)}
          <Field.Field>
            <div class="flex items-center justify-between">
              <Field.Label>{f.label}</Field.Label>
              <FontSizeDialog field={f.field} label={f.label} />
            </div>
            <!-- 数値で指定して選択肢から外れたら、どれも選ばない -->
            <ToggleGroup.Root
              type="single"
              variant="outline"
              class="w-full"
              value={String(d[f.field])}
              onValueChange={(v) => v && set({ [f.field]: Number(v) })}
            >
              {#each SIZE_PRESETS as px (px)}
                <ToggleGroup.Item value={String(px)} class="flex-1">{px}px</ToggleGroup.Item>
              {/each}
            </ToggleGroup.Root>
            {#if !SIZE_PRESETS.includes(d[f.field])}
              <Field.Description>数値で指定しています（{d[f.field]}px）</Field.Description>
            {/if}
            {#if f.field === "fontSize" && d.fontSize < 16 && d.furigana && !onlyTranslation && s.micLanguage === "ja"}
              <Field.Description>小さくすると、ふりがなが読みにくくなります</Field.Description>
            {/if}
          </Field.Field>
        {/each}

        <Field.Separator />

        <TextStyleFields
          look={s.subtitleStyle}
          standard={SUBTITLE_TEXT}
          colorHint="ヒーロー名、スキル名、アイテム名の色分けは残します"
          onchange={setStyle}
          onreset={() => setStyle(cleared(s.subtitleStyle))}
          detailValues={[
            s.subtitleStyle.lineHeight,
            ...languages.map((language) => s.subtitleStyle.languages[language]?.letterSpacing),
          ]}
        >
          {#snippet fonts()}
            {#each languages as language (language)}
              <FontPicker
                target={{ kind: "subtitle", language }}
                {language}
                label={panel.label(language)}
                standardWeight={SUBTITLE_TEXT.weight}
              />
            {/each}
          {/snippet}
          {#snippet band()}
            <Field.Field orientation="horizontal">
              <Field.Content>
                <Field.Label
                  >半透明の帯<Help>明るい場面でも読めるよう、行の後ろに帯を敷きます</Help
                  ></Field.Label
                >
              </Field.Content>
              <Switch
                aria-label="半透明の帯"
                checked={bg.enabled}
                onCheckedChange={(enabled) => setStyle({ background: { enabled } })}
              />
            </Field.Field>
          {/snippet}
          {#snippet details()}
            <StyleNumber
              label="行間"
              value={s.subtitleStyle.lineHeight}
              standard={LINE_HEIGHT}
              presets={[1.2, 1.5, 1.8, 2]}
              range={{ min: 1, max: 3, step: 0.1 }}
              onchange={(lineHeight) => setStyle({ lineHeight })}
            />
            {#each languages as language (language)}
              <StyleNumber
                label="{panel.label(language)}の字間"
                value={s.subtitleStyle.languages[language]?.letterSpacing ?? null}
                standard={SUBTITLE_TEXT.letterSpacing}
                presets={[0, 0.02, 0.05, 0.1]}
                percent
                range={{ min: -10, max: 50, step: 1 }}
                onchange={(letterSpacing) =>
                  panel.setFontStyle({ kind: "subtitle", language }, { letterSpacing })}
              />
            {/each}
            {#if bg.enabled}
              <ColorField
                label="帯の色"
                value={bg.color}
                standard={SUBTITLE_TEXT.bandColor}
                onchange={(color) => setStyle({ background: { color } })}
              />
              <StyleNumber
                label="帯の濃さ"
                value={bg.opacity}
                standard={SUBTITLE_TEXT.bandOpacity}
                presets={[0.25, 0.4, 0.8, 1]}
                percent
                range={{ min: 0, max: 100, step: 1 }}
                onchange={(opacity) => setStyle({ background: { opacity } })}
              />
            {/if}
          {/snippet}
        </TextStyleFields>

        <Field.Separator />

        <Field.Field orientation="horizontal">
          <Field.Content>
            <Field.Label for="only-translation">翻訳だけを出す</Field.Label>
            <Field.Description>
              {#if noTargets}
                翻訳先を選ぶと使えます
              {:else}
                話した言葉は出しません。{#if paidLive(s.engines) || s.engines.furigana === "llm"}途中の字幕とふりがなの料金がかかりません。{/if}{#if usesChrome(s.engines)}訳は、話している途中から出ます。{:else}今のモードでは、訳は話し終えてから出ます（話している途中の訳は、途中の字幕が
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
              {/if}
            </Field.Description>
          </Field.Content>
          <Switch
            id="only-translation"
            checked={onlyTranslation}
            disabled={noTargets}
            onCheckedChange={(v) => set({ showSource: !v })}
          />
        </Field.Field>

        <Field.Field orientation="horizontal">
          <Field.Content>
            <Field.Label for="translation-first">翻訳を上に出す</Field.Label>
            <Field.Description>翻訳を、話した言葉の上に出します</Field.Description>
          </Field.Content>
          <Switch
            id="translation-first"
            checked={d.translationFirst}
            disabled={noTargets || onlyTranslation}
            onCheckedChange={(v) => set({ translationFirst: v })}
          />
        </Field.Field>

        <Field.Field orientation="horizontal">
          <Field.Content>
            <Field.Label for="furigana"
              >ふりがなを付ける<Help>漢字に読みを付けます（日本語を学んでいる視聴者向け）</Help
              ></Field.Label
            >
          </Field.Content>
          <Switch
            id="furigana"
            checked={d.furigana}
            disabled={onlyTranslation && !s.translateTo.includes("ja")}
            onCheckedChange={(v) => set({ furigana: v })}
          />
        </Field.Field>

        <Field.Separator />

        <Field.Field>
          <Field.Label>字幕の出し方</Field.Label>
          <ToggleGroup.Root
            type="single"
            variant="outline"
            class="w-full"
            value={flow}
            onValueChange={(v) => v && v !== flow && set({ maxLines: v === "one" ? 1 : STACKED })}
          >
            <ToggleGroup.Item value="one" class="flex-1"
              ><FlowIcon flow="one" edge={d.edge} />入れ替える</ToggleGroup.Item
            >
            <ToggleGroup.Item value="stack" class="flex-1"
              ><FlowIcon flow="stack" edge={d.edge} />積み上げる</ToggleGroup.Item
            >
          </ToggleGroup.Root>
          <Field.Description>
            {#if flow === "one"}
              字幕を 1 つだけ出して、次の字幕と入れ替えます
            {:else}
              新しい字幕を足して、古い字幕を{d.edge === "top" ? "下" : "上"}へ動かします
            {/if}
          </Field.Description>
        </Field.Field>
        <!-- 出し方ごとの設定は、選んだほうだけを出す（入れ替えるときだけ、次の字幕を待たせるかを選ぶ） -->
        {#if flow === "one"}
          <Field.Field orientation="horizontal">
            <Field.Content>
              <Field.Label for="wait">前の字幕を読み終えるまで、次を待たせる</Field.Label>
              <Field.Description>
                {#if waits}
                  翻訳が届いてから {d.minReadSeconds} 秒は前の字幕を残し、その間に話した字幕は出しません（長くても
                  {d.maxWaitSeconds} 秒で入れ替えます）
                {:else}
                  話し始めたら、前の字幕をすぐ入れ替えます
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
            <Field.Label>同時に出す数</Field.Label>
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
              <Field.Description>数値で指定しています（{d.maxLines}）</Field.Description>
            {/if}
          </Field.Field>
        {/if}
        <Field.Field>
          <div class="flex items-center justify-between">
            <Field.Label>消すまでの時間</Field.Label>
            <DisplayTimingDialog />
          </div>
          <Field.Description>長い文は、そのぶん長く出します</Field.Description>
          <ToggleGroup.Root
            type="single"
            variant="outline"
            class="w-full"
            value={String(d.holdSeconds)}
            onValueChange={(v) => v && set({ holdSeconds: Number(v) })}
          >
            {#each HOLDS as n (n)}
              <ToggleGroup.Item value={String(n)} class="flex-1">{n} 秒</ToggleGroup.Item>
            {/each}
          </ToggleGroup.Root>
          {#if !HOLDS.includes(d.holdSeconds)}
            <Field.Description>数値で指定しています（{d.holdSeconds} 秒）</Field.Description>
          {/if}
        </Field.Field>
      </Field.Group>
    </Card.Content>
  </Card.Root>
</OverlayPage>
