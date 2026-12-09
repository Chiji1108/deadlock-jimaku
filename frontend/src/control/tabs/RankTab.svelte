<script lang="ts">
  import SizeIcon from "@lucide/svelte/icons/a-large-small";
  import AlignCenterIcon from "@lucide/svelte/icons/align-center-vertical";
  import AlignRightIcon from "@lucide/svelte/icons/align-end-vertical";
  import AlignLeftIcon from "@lucide/svelte/icons/align-start-vertical";
  import LetterSpacingIcon from "@lucide/svelte/icons/letter-spacing";
  import FontIcon from "@lucide/svelte/icons/type";
  import Help from "../parts/Help.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import * as Select from "$lib/components/ui/select";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import { toast } from "svelte-sonner";
  import type { RankAlign } from "../../generated/RankAlign";
  import type { RankContent } from "../../generated/RankContent";
  import type { RankLayout } from "../../generated/RankLayout";
  import type { Region } from "../../generated/Region";
  import { REGIONS } from "../../lib/regions";
  import AddToObs from "../parts/AddToObs.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import AnchorPicker from "../parts/AnchorPicker.svelte";
  import FontPicker from "../parts/FontPicker.svelte";
  import OverlayPreview from "../parts/OverlayPreview.svelte";
  import RankShapeIcon from "../parts/RankShapeIcon.svelte";
  import SteamAccount from "../parts/SteamAccount.svelte";
  import StyleNumber from "../parts/StyleNumber.svelte";
  import StyleTool from "../parts/StyleTool.svelte";
  import TextStyleFields from "../parts/TextStyleFields.svelte";
  import { rankSize } from "../../lib/overlay-size";
  import type { MergePatch } from "../../lib/text-style";
  import { cleared, isSet, RANK_TEXT } from "../../lib/text-style";
  import { STANDARD } from "../../lib/font-samples";
  import type { RankStyle } from "../../generated/RankStyle";
  import { overlayUrl, panel } from "../panel.svelte";

  const CONTENTS: { value: RankContent; label: string }[] = [
    { value: "gauge", label: "すべて" },
    { value: "name", label: "名前" },
    { value: "bar", label: "ゲージ" },
    { value: "icon", label: "アイコン" },
  ];
  const LAYOUTS: { value: RankLayout; label: string }[] = [
    { value: "row", label: "横に並べる" },
    { value: "column", label: "縦に並べる" },
  ];
  const ALIGNS = [
    { value: "left", label: "左", icon: AlignLeftIcon },
    { value: "center", label: "中央", icon: AlignCenterIcon },
    { value: "right", label: "右", icon: AlignRightIcon },
  ] satisfies { value: RankAlign; label: string; icon: typeof AlignLeftIcon }[];
  const regions = Object.entries(REGIONS) as [Region, { ja: string }][];
  const NO_REGION = "";

  const s = $derived(panel.settings!);
  const size = $derived(rankSize(s.rankContent, s.rankLayout, s.rankStyle.size ?? 1));

  /**
   * ソースの大きさが変わるのに OBS にもう置いてあるなら、合わせ直すよう知らせる
   * （OBS のソースの大きさは、アプリからは変えられない。合わせないと、小さく出る）。続けて変えたら、知らせは 1 つにまとめる
   */
  function resized([width, height]: [number, number]) {
    if (panel.obs.includes("rank") && (width !== size[0] || height !== size[1])) {
      toast.warning("OBS のランクの大きさを合わせ直してください", {
        id: "rank-size",
        description: `ソースのプロパティで、幅 ${width}、高さ ${height} にします`,
        duration: 15_000,
      });
    }
  }

  /** 出すものや並べ方を変える */
  function reshape(patch: { rankContent?: RankContent; rankLayout?: RankLayout }) {
    resized(
      rankSize(
        patch.rankContent ?? s.rankContent,
        patch.rankLayout ?? s.rankLayout,
        s.rankStyle.size ?? 1,
      ),
    );
    void panel.update(patch);
  }
  // ランク名を取ってくる言語（話す言語・英語・翻訳先）から選ぶ
  const languages = $derived([...new Set([s.micLanguage, "en", ...s.translateTo])]);
  /** 選べる言語にないもの（翻訳先から外した）は、サーバーと同じく話す言語に合わせる */
  const FOLLOW = "";
  const language = $derived(
    s.rankLanguage && languages.includes(s.rankLanguage) ? s.rankLanguage : FOLLOW,
  );

  /** 文字の見た目を変える。文字の大きさは、ソースの大きさも変える */
  function setStyle(patch: MergePatch<RankStyle>) {
    if (patch.size !== undefined) resized(rankSize(s.rankContent, s.rankLayout, patch.size ?? 1));
    return panel.update({ rankStyle: patch });
  }
</script>

<OverlayPage>
  {#snippet preview()}
    <OverlayPreview
      src="/overlay/rank.html?preview"
      title="ランクオーバーレイのプレビュー"
      {size}
    />
    <AddToObs
      url={overlayUrl("rank")}
      name="ランク"
      {size}
      hint="大きさは、ソースを引き伸ばさずにプロパティの幅と高さを同じ割合で変え、出すものや並べ方、文字の大きさを変えたらプレビューの下の大きさに合わせ直してください"
    />
  {/snippet}

  <div class="flex flex-col gap-6">
    <SteamAccount />

    <Card.Root>
      <Card.Header>
        <Card.Title class="flex items-center gap-1.5"
          >ランクオーバーレイ<Help
            >ランクのアイコン・名前・ゲージを出します。試合の結果が反映されるまで少しかかります</Help
          ></Card.Title
        >
      </Card.Header>
      <Card.Content class="flex flex-col gap-6">
        <Field.Field>
          <Field.Label
            >出すもの<Help
              >「すべて」はアイコン・名前・ゲージ、「名前」はアイコンと名前、「ゲージ」はアイコンとゲージを出します</Help
            ></Field.Label
          >
          <ToggleGroup.Root
            type="single"
            variant="outline"
            class="w-full"
            value={s.rankContent}
            onValueChange={(v) => v && reshape({ rankContent: v as RankContent })}
          >
            {#each CONTENTS as c (c.value)}
              <ToggleGroup.Item value={c.value} class="h-auto flex-1 flex-col gap-1 py-2"
                ><RankShapeIcon
                  content={c.value}
                  layout={s.rankLayout}
                />{c.label}</ToggleGroup.Item
              >
            {/each}
          </ToggleGroup.Root>
        </Field.Field>

        {#if s.rankContent !== "icon"}
          <Field.Field>
            <Field.Label
              >並べ方<Help
                >「縦に並べる」は、アイコンの下に名前やゲージを出します。カメラの横など、幅を取れない所に置けます</Help
              ></Field.Label
            >
            <ToggleGroup.Root
              type="single"
              variant="outline"
              class="w-full"
              value={s.rankLayout}
              onValueChange={(v) => v && reshape({ rankLayout: v as RankLayout })}
            >
              {#each LAYOUTS as l (l.value)}
                <ToggleGroup.Item value={l.value} class="h-auto flex-1 flex-col gap-1 py-2"
                  ><RankShapeIcon
                    content={s.rankContent}
                    layout={l.value}
                  />{l.label}</ToggleGroup.Item
                >
              {/each}
            </ToggleGroup.Root>
          </Field.Field>
        {/if}

        {#if s.rankLayout === "column" && (s.rankContent === "gauge" || s.rankContent === "name")}
          <Field.Field>
            <Field.Label>揃え方<Help>アイコンと名前を、どちら側で揃えるかです</Help></Field.Label>
            <ToggleGroup.Root
              type="single"
              variant="outline"
              class="w-full"
              value={s.rankAlign}
              onValueChange={(v) => v && panel.update({ rankAlign: v as RankAlign })}
            >
              {#each ALIGNS as a (a.value)}
                <ToggleGroup.Item value={a.value} class="flex-1"
                  ><a.icon />{a.label}</ToggleGroup.Item
                >
              {/each}
            </ToggleGroup.Root>
          </Field.Field>
        {/if}

        <Field.Field>
          <Field.Label>位置<Help>OBS のソースの箱の中で、ランクを寄せる位置です</Help></Field.Label>
          <AnchorPicker
            label="ランクの位置"
            value={s.rankAnchor}
            onchange={(rankAnchor) => panel.update({ rankAnchor })}
          />
        </Field.Field>

        <Field.Field>
          <Field.Label
            >エターナスの順位<Help
              >エターナスのときだけ、ポイントの代わりにリーダーボードの順位（例: アジア
              123位）を出します。更新は 1 時間ごとで、順位が分からないときはポイントを出します</Help
            ></Field.Label
          >
          <Select.Root
            type="single"
            value={s.rankRegion ?? NO_REGION}
            onValueChange={(v) => panel.update({ rankRegion: v })}
          >
            <Select.Trigger class="w-full">
              {s.rankRegion ? REGIONS[s.rankRegion].ja : "出さない"}
            </Select.Trigger>
            <Select.Content>
              <Select.Item value={NO_REGION}>出さない</Select.Item>
              {#each regions as [value, name] (value)}
                <Select.Item {value}>{name.ja}のリーダーボード</Select.Item>
              {/each}
            </Select.Content>
          </Select.Root>
        </Field.Field>

        <Field.Field>
          <Field.Label>ランク名の言語</Field.Label>
          <Select.Root
            type="single"
            value={language}
            onValueChange={(v) => panel.update({ rankLanguage: v })}
          >
            <Select.Trigger class="w-full">
              {language === FOLLOW
                ? `話す言語に合わせる（${panel.label(s.micLanguage)}）`
                : panel.label(language)}
            </Select.Trigger>
            <Select.Content>
              <Select.Item value={FOLLOW}
                >話す言語に合わせる（{panel.label(s.micLanguage)}）</Select.Item
              >
              {#each languages as code (code)}
                <Select.Item value={code}>{panel.label(code)}</Select.Item>
              {/each}
            </Select.Content>
          </Select.Root>
        </Field.Field>

        <Field.Separator />

        <TextStyleFields
          look={s.rankStyle}
          standard={RANK_TEXT}
          onchange={setStyle}
          onreset={() => setStyle(cleared(s.rankStyle))}
        >
          {#snippet fonts()}
            <StyleTool
              label={s.rankStyle.font || STANDARD}
              name="ランクのフォント"
              hint="フォントと太さ"
              icon={FontIcon}
              changed={isSet(s.rankStyle.font, s.rankStyle.weight)}
            >
              <FontPicker
                target={{ kind: "rank" }}
                language={language || s.micLanguage}
                label="フォント"
                subject="ランク"
                standardWeight={RANK_TEXT.weight}
              />
            </StyleTool>
          {/snippet}
          {#snippet tools()}
            <StyleTool
              label="{Math.round((s.rankStyle.size ?? 1) * 100)}%"
              name="ランクの文字の大きさ"
              hint="文字の大きさ"
              icon={SizeIcon}
              changed={isSet(s.rankStyle.size)}
            >
              <StyleNumber
                label="文字の大きさ"
                value={s.rankStyle.size}
                standard={1}
                presets={[0.8, 1, 1.25, 1.5]}
                percent
                range={{ min: 50, max: 200, step: 5 }}
                onchange={(size) => setStyle({ size })}
              />
            </StyleTool>
            <StyleTool
              label="字間"
              icon={LetterSpacingIcon}
              changed={isSet(s.rankStyle.letterSpacing)}
            >
              <StyleNumber
                label="字間"
                value={s.rankStyle.letterSpacing}
                standard={RANK_TEXT.letterSpacing}
                presets={[0, 0.02, 0.05, 0.1]}
                percent
                range={{ min: -10, max: 10, step: 1 }}
                onchange={(letterSpacing) => setStyle({ letterSpacing })}
              />
            </StyleTool>
          {/snippet}
        </TextStyleFields>
      </Card.Content>
    </Card.Root>
  </div>
</OverlayPage>
