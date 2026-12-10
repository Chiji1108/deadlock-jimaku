<script lang="ts">
  import SizeIcon from "@lucide/svelte/icons/a-large-small";
  import ThicknessIcon from "@lucide/svelte/icons/equal";
  import ColorIcon from "@lucide/svelte/icons/palette";
  import LetterSpacingIcon from "@lucide/svelte/icons/letter-spacing";
  import FontIcon from "@lucide/svelte/icons/type";
  import EyeIcon from "@lucide/svelte/icons/eye";
  import EyeOffIcon from "@lucide/svelte/icons/eye-off";
  import Help from "../parts/Help.svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import * as Select from "$lib/components/ui/select";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import { toast } from "svelte-sonner";
  import type { RankContent } from "../../generated/RankContent";
  import type { RankLayout } from "../../generated/RankLayout";
  import type { RankSample } from "../../generated/RankSample";
  import type { Region } from "../../generated/Region";
  import { REGIONS } from "../../lib/regions";
  import AlignPicker from "../parts/AlignPicker.svelte";
  import AddToObs from "../parts/AddToObs.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import AnchorPicker from "../parts/AnchorPicker.svelte";
  import ColorField from "../parts/ColorField.svelte";
  import FontPicker from "../parts/FontPicker.svelte";
  import OverlayPreview from "../parts/OverlayPreview.svelte";
  import RankShapeIcon from "../parts/RankShapeIcon.svelte";
  import SteamAccount from "../parts/SteamAccount.svelte";
  import StyleNumber from "../parts/StyleNumber.svelte";
  import StyleTool from "../parts/StyleTool.svelte";
  import TextStyleFields from "../parts/TextStyleFields.svelte";
  import { GAUGE, rankSize } from "../../lib/overlay-size";
  import type { MergePatch } from "../../lib/text-style";
  import { cleared, isSet, RANK_TEXT } from "../../lib/text-style";
  import { STANDARD } from "../../lib/font-samples";
  import type { RankStyle } from "../../generated/RankStyle";
  import { overlayUrl, panel } from "../panel.svelte";

  /** プレビューに出すランク。自分のランクでは見られない形（長い名前、エターナスの文字）を確かめる。保存しない */
  const OWN = "";
  const SAMPLES: { value: RankSample; label: string }[] = [
    { value: "long", label: "長い名前" },
    { value: "placement", label: "エターナス（順位）" },
    { value: "points", label: "エターナス（ポイント）" },
  ];
  const LAYOUTS: { value: RankLayout; label: string }[] = [
    { value: "row", label: "横に並べる" },
    { value: "column", label: "縦に並べる" },
  ];
  const regions = Object.entries(REGIONS) as [Region, { ja: string }][];
  const NO_REGION = "";

  const s = $derived(panel.settings!);
  let sample = $state<RankSample | typeof OWN>(OWN);
  /** アカウントを入れる前は、自分のランクの代わりに見本が出る */
  const own = $derived(s.rankAccount == null ? "見本のランク" : "自分のランク");
  /** 順位の見本は、選んだ地域で出す。地域を変えたら読み直す */
  const src = $derived(
    `/overlay/rank.html?preview=${sample}${sample === "placement" ? `&region=${s.rankRegion ?? ""}` : ""}`,
  );
  /** 出すものは、名前とゲージを出すかどうかの組み合わせ（アイコンはいつも出す） */
  const partsOf = (content: RankContent) => ({
    name: content === "gauge" || content === "name",
    gauge: content === "gauge" || content === "bar",
  });
  const contentOf = ({ name, gauge }: { name: boolean; gauge: boolean }): RankContent =>
    name ? (gauge ? "gauge" : "name") : gauge ? "bar" : "icon";
  const { name: named, gauge: gauged } = $derived(partsOf(s.rankContent));
  const size = $derived(rankSize(s.rankContent, s.rankLayout, s.rankStyle));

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

  /** 並べ方を変える */
  function arrange(rankLayout: RankLayout) {
    resized(rankSize(s.rankContent, rankLayout, s.rankStyle));
    void panel.update({ rankLayout });
  }
  /** 名前かゲージを、出す・隠すで切り替える。続けて押しても前の変更を打ち消さないよう、保存するときの設定から決める */
  function toggle(part: "name" | "gauge") {
    void panel.update((now) => {
      const parts = partsOf(now.rankContent);
      const rankContent = contentOf({ ...parts, [part]: !parts[part] });
      resized(rankSize(rankContent, now.rankLayout, now.rankStyle));
      return { rankContent };
    });
  }
  // ランク名を取ってくる言語（話す言語・英語・翻訳先）から選ぶ
  const languages = $derived([...new Set([s.micLanguage, "en", ...s.translateTo])]);
  /** 選べる言語にないもの（翻訳先から外した）は、サーバーと同じく話す言語に合わせる */
  const FOLLOW = "";
  const language = $derived(
    s.rankLanguage && languages.includes(s.rankLanguage) ? s.rankLanguage : FOLLOW,
  );

  /** 文字やゲージの見た目を変える。文字の大きさとゲージの太さは、ソースの大きさも変える */
  function setStyle(patch: MergePatch<RankStyle>) {
    const { size = s.rankStyle.size, gauge } = patch;
    // 書いていない項目は今のまま。null は標準に戻す
    const height =
      gauge === null ? null : gauge?.height === undefined ? s.rankStyle.gauge.height : gauge.height;
    resized(rankSize(s.rankContent, s.rankLayout, { size, gauge: { height } }));
    return panel.update({ rankStyle: patch });
  }
  /** 「文字の見た目」を標準に戻す（名前の行の大きさ、フォント、字間も）。ゲージの見た目は残す */
  const resetText = () => {
    const { gauge: _, ...text } = s.rankStyle;
    return setStyle(cleared(text));
  };
</script>

<OverlayPage>
  {#snippet preview()}
    <OverlayPreview {src} title="ランクオーバーレイのプレビュー" {size}>
      <Select.Root type="single" bind:value={sample}>
        <Select.Trigger size="sm" aria-label="プレビューに出すランク">
          {SAMPLES.find((x) => x.value === sample)?.label ?? own}
        </Select.Trigger>
        <Select.Content>
          <Select.Item value={OWN}>{own}</Select.Item>
          {#each SAMPLES as x (x.value)}
            <Select.Item value={x.value}>{x.label}</Select.Item>
          {/each}
        </Select.Content>
      </Select.Root>
    </OverlayPreview>
    <AddToObs
      url={overlayUrl("rank")}
      name="ランク"
      {size}
      hint="大きさは、ソースを引き伸ばさずにプロパティの幅と高さを同じ割合で変え、出すものや並べ方、文字の大きさ、ゲージの太さを変えたらプレビューの下の大きさに合わせ直してください"
    />
  {/snippet}

  <div class="flex flex-col gap-6">
    <SteamAccount />

    <Card.Root>
      <Card.Header>
        <Card.Title class="flex items-center gap-1.5"
          >ランクオーバーレイ<Help
            >ランクのアイコン・ランク名・ゲージを出します。試合の結果が反映されるまで少しかかります</Help
          ></Card.Title
        >
      </Card.Header>
      <Card.Content class="flex flex-col gap-6">
        <Field.Field>
          <Field.Label
            >出すもの<Help
              >アイコンはいつも出します。ランク名とゲージは、目のボタンで出すか隠すかを選べます。フォントは、Google
              Fonts のフォントと、この PC
              に入っているフォントから選べます。太字の面がないフォントは、太字を合成して描きます</Help
            ></Field.Label
          >
          <ul class="flex flex-col gap-2">
            <li class="flex flex-col gap-4 rounded-lg border bg-card p-3">
              <div class="flex items-center gap-1">
                <span class="flex-1 text-sm font-medium" class:text-muted-foreground={!named}
                  >ランク名</span
                >
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label={named ? "ランク名を隠す" : "ランク名を出す"}
                  title={named ? "ランク名を隠す" : "ランク名を出す"}
                  onclick={() => toggle("name")}
                  >{#if named}<EyeIcon />{:else}<EyeOffIcon />{/if}</Button
                >
              </div>
              {#if named}
                <div class="flex flex-wrap items-center gap-2">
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
                  <StyleTool
                    label="字間"
                    icon={LetterSpacingIcon}
                    changed={isSet(s.rankStyle.letterSpacing)}
                  >
                    <StyleNumber
                      label="字間"
                      value={s.rankStyle.letterSpacing}
                      standard={RANK_TEXT.letterSpacing}
                      presets={[-0.05, 0, 0.05, 0.1]}
                      percent
                      range={{ min: -10, max: 10, step: 1 }}
                      onchange={(letterSpacing) => setStyle({ letterSpacing })}
                    />
                  </StyleTool>
                </div>
              {:else}
                <p class="text-sm text-muted-foreground">ランク名は出しません</p>
              {/if}
            </li>
            <li class="flex flex-col gap-4 rounded-lg border bg-card p-3">
              <div class="flex items-center gap-1">
                <span
                  class="flex flex-1 items-center gap-1.5 text-sm font-medium"
                  class:text-muted-foreground={!gauged}
                  >次のランクまでのゲージ<Help
                    >今のサブランクの中での進み具合です。エターナスは、ゲージの代わりに順位かポイントを出します</Help
                  ></span
                >
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label={gauged ? "ゲージを隠す" : "ゲージを出す"}
                  title={gauged ? "ゲージを隠す" : "ゲージを出す"}
                  onclick={() => toggle("gauge")}
                  >{#if gauged}<EyeIcon />{:else}<EyeOffIcon />{/if}</Button
                >
              </div>
              {#if gauged}
                <div class="flex flex-wrap items-center gap-2">
                  <StyleTool
                    label="太さ"
                    name="ゲージの太さ"
                    icon={ThicknessIcon}
                    changed={isSet(s.rankStyle.gauge.height)}
                  >
                    <StyleNumber
                      label="ゲージの太さ"
                      value={s.rankStyle.gauge.height}
                      standard={GAUGE.height}
                      presets={[8, 12, 16, 24]}
                      range={{ min: 4, max: 40, step: 1 }}
                      onchange={(height) => setStyle({ gauge: { height } })}
                    />
                  </StyleTool>
                  <StyleTool
                    label="色"
                    name="ゲージの色"
                    icon={ColorIcon}
                    changed={isSet(s.rankStyle.gauge.color)}
                  >
                    <ColorField
                      label="ゲージの色"
                      value={s.rankStyle.gauge.color}
                      standard={GAUGE.color}
                      onchange={(color) => setStyle({ gauge: { color } })}
                    />
                  </StyleTool>
                </div>
              {:else}
                <p class="text-sm text-muted-foreground">ゲージは出しません</p>
              {/if}
            </li>
          </ul>
        </Field.Field>

        {#if s.rankContent !== "icon"}
          <Field.Field>
            <Field.Label
              >並べ方<Help
                >「縦に並べる」は、アイコンの下にランク名やゲージを出します。カメラの横など、幅を取れない所に置けます</Help
              ></Field.Label
            >
            <ToggleGroup.Root
              type="single"
              variant="outline"
              class="w-full"
              value={s.rankLayout}
              onValueChange={(v) => v && arrange(v as RankLayout)}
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

        {#if s.rankLayout === "column" && named}
          <Field.Field>
            <Field.Label>揃え<Help>アイコンとランク名を、どちら側で揃えるかです</Help></Field.Label>
            <AlignPicker
              value={s.rankAlign}
              onchange={(rankAlign) => panel.update({ rankAlign })}
            />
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
          onreset={resetText}
        />
      </Card.Content>
    </Card.Root>
  </div>
</OverlayPage>
