<script lang="ts">
  import { ui } from "../../lib/locale.svelte";
  import { copy } from "../copy";

  import SizeIcon from "@lucide/svelte/icons/a-large-small";
  import ThicknessIcon from "@lucide/svelte/icons/equal";
  import ColorIcon from "@lucide/svelte/icons/palette";
  import LetterSpacingIcon from "@lucide/svelte/icons/letter-spacing";
  import FontIcon from "@lucide/svelte/icons/type";
  import EyeIcon from "@lucide/svelte/icons/eye";
  import EyeOffIcon from "@lucide/svelte/icons/eye-off";
  import LanguageSelect from "../parts/LanguageSelect.svelte";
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
  import type { RankStyle } from "../../generated/RankStyle";
  import { overlayUrl, panel } from "../panel.svelte";

  /** プレビューに出すランク。自分のランクでは見られない形（長い名前、エターナスの文字）を確かめる。保存しない */
  const OWN = "";
  const SAMPLES: { value: RankSample; label: string }[] = $derived([
    { value: "long", label: copy.rank.long },
    { value: "placement", label: copy.rank.rankSample },
    { value: "points", label: copy.rank.pointsSample },
  ]);
  const LAYOUTS: { value: RankLayout; label: string }[] = $derived([
    { value: "row", label: copy.rank.row },
    { value: "column", label: copy.rank.column },
  ]);
  const regions = Object.entries(REGIONS);
  const NO_REGION = "";

  const s = $derived(panel.settings!);
  let sample = $state<RankSample | typeof OWN>(OWN);
  /** アカウントを入れる前は、自分のランクの代わりに見本が出る */
  const own = $derived(s.rankAccount == null ? copy.rank.sample : copy.rank.mine);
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
      toast.warning(copy.rank.resize, {
        id: "rank-size",
        description: copy.rank.size(width, height),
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
  /** 文字やゲージの見た目を変える。文字の大きさとゲージの太さは、ソースの大きさも変える */
  function setStyle(patch: MergePatch<RankStyle>) {
    const { size: textSize = s.rankStyle.size, gauge } = patch;
    // 書いていない項目は今のまま。null は標準に戻す
    const height =
      gauge === null ? null : gauge?.height === undefined ? s.rankStyle.gauge.height : gauge.height;
    resized(rankSize(s.rankContent, s.rankLayout, { size: textSize, gauge: { height } }));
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
    <OverlayPreview {src} title={copy.rank.preview} {size}>
      <Select.Root type="single" bind:value={sample}>
        <Select.Trigger size="sm" aria-label={copy.rank.previewRank}>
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
    <AddToObs url={overlayUrl("rank")} name={copy.rank.rank} {size} hint={copy.rank.resizeHelp} />
  {/snippet}

  <div class="flex flex-col gap-6">
    <SteamAccount />

    <Card.Root>
      <Card.Header>
        <Card.Title class="flex items-center gap-1.5"
          >{copy.rank.overlay}<Help>{copy.rank.help}</Help></Card.Title
        >
      </Card.Header>
      <Card.Content class="flex flex-col gap-6">
        <Field.Field>
          <Field.Label>{copy.rank.content}<Help>{copy.rank.contentHelp}</Help></Field.Label>
          <ul class="flex flex-col gap-2">
            <li class="flex flex-col gap-4 rounded-lg border bg-card p-3">
              <div class="flex items-center gap-1">
                <span class="flex-1 text-sm font-medium" class:text-muted-foreground={!named}
                  >{copy.rank.name}</span
                >
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label={named ? copy.rank.hideName : copy.rank.showName}
                  title={named ? copy.rank.hideName : copy.rank.showName}
                  onclick={() => toggle("name")}
                  >{#if named}<EyeIcon />{:else}<EyeOffIcon />{/if}</Button
                >
              </div>
              {#if named}
                <div class="flex flex-wrap items-center gap-2">
                  <StyleTool
                    label="{Math.round((s.rankStyle.size ?? 1) * 100)}%"
                    name={copy.rank.fontSize}
                    hint={copy.rank.sizeLabel}
                    icon={SizeIcon}
                    changed={isSet(s.rankStyle.size)}
                  >
                    <StyleNumber
                      label={copy.rank.sizeLabel}
                      value={s.rankStyle.size}
                      standard={1}
                      presets={[0.8, 1, 1.25, 1.5]}
                      percent
                      range={{ min: 50, max: 200, step: 5 }}
                      onchange={(size) => setStyle({ size })}
                    />
                  </StyleTool>
                  <StyleTool
                    label={s.rankStyle.font || copy.fonts.standard}
                    name={copy.rank.rankFont}
                    hint={copy.rank.weight}
                    icon={FontIcon}
                    changed={isSet(s.rankStyle.font, s.rankStyle.weight)}
                  >
                    <FontPicker
                      target={{ kind: "rank" }}
                      language={s.rankLanguage ?? s.micLanguage}
                      label={copy.rank.font}
                      subject={copy.rank.rank}
                      standardWeight={RANK_TEXT.weight}
                    />
                  </StyleTool>
                  <StyleTool
                    label={copy.rank.spacing}
                    icon={LetterSpacingIcon}
                    changed={isSet(s.rankStyle.letterSpacing)}
                  >
                    <StyleNumber
                      label={copy.rank.spacing}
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
                <p class="text-sm text-muted-foreground">{copy.rank.nameHidden}</p>
              {/if}
            </li>
            <li class="flex flex-col gap-4 rounded-lg border bg-card p-3">
              <div class="flex items-center gap-1">
                <span
                  class="flex flex-1 items-center gap-1.5 text-sm font-medium"
                  class:text-muted-foreground={!gauged}
                  >{copy.rank.progress}<Help>{copy.rank.progressHelp}</Help></span
                >
                <Button
                  variant="ghost"
                  size="icon-sm"
                  aria-label={gauged ? copy.rank.hideBar : copy.rank.showBar}
                  title={gauged ? copy.rank.hideBar : copy.rank.showBar}
                  onclick={() => toggle("gauge")}
                  >{#if gauged}<EyeIcon />{:else}<EyeOffIcon />{/if}</Button
                >
              </div>
              {#if gauged}
                <div class="flex flex-wrap items-center gap-2">
                  <StyleTool
                    label={copy.rank.thickness}
                    name={copy.rank.barHeight}
                    icon={ThicknessIcon}
                    changed={isSet(s.rankStyle.gauge.height)}
                  >
                    <StyleNumber
                      label={copy.rank.barHeight}
                      value={s.rankStyle.gauge.height}
                      standard={GAUGE.height}
                      presets={[8, 12, 16, 24]}
                      range={{ min: 4, max: 40, step: 1 }}
                      onchange={(height) => setStyle({ gauge: { height } })}
                    />
                  </StyleTool>
                  <StyleTool
                    label={copy.rank.color}
                    name={copy.rank.barColor}
                    icon={ColorIcon}
                    changed={isSet(s.rankStyle.gauge.color)}
                  >
                    <ColorField
                      label={copy.rank.barColor}
                      value={s.rankStyle.gauge.color}
                      standard={GAUGE.color}
                      onchange={(color) => setStyle({ gauge: { color } })}
                    />
                  </StyleTool>
                </div>
              {:else}
                <p class="text-sm text-muted-foreground">{copy.rank.barHidden}</p>
              {/if}
            </li>
          </ul>
        </Field.Field>

        {#if s.rankContent !== "icon"}
          <Field.Field>
            <Field.Label>{copy.rank.layout}<Help>{copy.rank.layoutHelp}</Help></Field.Label>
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
            <Field.Label>{copy.rank.align}<Help>{copy.rank.alignHelp}</Help></Field.Label>
            <AlignPicker
              value={s.rankAlign}
              onchange={(rankAlign) => panel.update({ rankAlign })}
            />
          </Field.Field>
        {/if}

        <Field.Field>
          <Field.Label>{copy.rank.position}<Help>{copy.rank.positionHelp}</Help></Field.Label>
          <AnchorPicker
            label={copy.rank.rankPosition}
            value={s.rankAnchor}
            onchange={(rankAnchor) => panel.update({ rankAnchor })}
          />
        </Field.Field>

        <Field.Field>
          <Field.Label>{copy.rank.leaderboard}<Help>{copy.rank.leaderboardHelp}</Help></Field.Label>
          <Select.Root
            type="single"
            value={s.rankRegion ?? NO_REGION}
            onValueChange={(v) => panel.update({ rankRegion: v })}
          >
            <Select.Trigger class="w-full" aria-label={copy.rank.leaderboard}>
              {s.rankRegion ? REGIONS[s.rankRegion][ui.locale] : copy.rank.off}
            </Select.Trigger>
            <Select.Content>
              <Select.Item value={NO_REGION}>{copy.rank.off}</Select.Item>
              {#each regions as [value, name] (value)}
                <Select.Item {value}>{copy.rank.region(name[ui.locale])}</Select.Item>
              {/each}
            </Select.Content>
          </Select.Root>
        </Field.Field>

        <Field.Field>
          <Field.Label>{copy.rank.language}</Field.Label>
          <LanguageSelect
            label={copy.rank.language}
            value={s.rankLanguage}
            follow={copy.items.match(panel.label(s.micLanguage))}
            onchange={(language) => panel.update({ rankLanguage: language })}
          />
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
