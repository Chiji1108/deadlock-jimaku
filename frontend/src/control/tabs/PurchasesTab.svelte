<script lang="ts">
  import { copy } from "../copy";

  // 買ったアイテムのオーバーレイの設定（DESIGN.md 18.5）。ゲームの画面を、この PC の Deadlock のウィンドウ（Windows）か、
  // OBS のソース（どの OS でも。2 PC 配信）から読む（18.8）
  import LanguageSelect from "../parts/LanguageSelect.svelte";
  import Help from "../parts/Help.svelte";
  import PlayIcon from "@lucide/svelte/icons/play";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import { Switch } from "$lib/components/ui/switch";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import AddToObs from "../parts/AddToObs.svelte";
  import AnchorPicker from "../parts/AnchorPicker.svelte";
  import ObsSource from "../parts/ObsSource.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import OverlayPreview from "../parts/OverlayPreview.svelte";
  import ScreenReading from "../parts/ScreenReading.svelte";
  import { PURCHASES_SIZE } from "../../lib/overlay-size";
  import { overlayUrl, panel } from "../panel.svelte";

  const HOLDS = [4, 6, 8, 12];

  const s = $derived(panel.settings!);
  const c = $derived(s.purchaseCards);
  /** このオーバーレイが OBS につながっている */
  const inObs = $derived(panel.obs.includes("purchases"));
</script>

<OverlayPage>
  {#snippet preview()}
    <OverlayPreview
      src="/overlay/purchases.html?preview"
      title={copy.items.purchasePreview}
      size={PURCHASES_SIZE}
    />
    <AddToObs
      url={overlayUrl("purchases")}
      name={copy.items.purchases}
      size={PURCHASES_SIZE}
      hint={copy.items.resize}
    />
    <!-- ゲームで買わなくても、OBS での位置や大きさを確かめられるようにする（字幕の「テスト字幕を流す」と同じ） -->
    <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
      <Button variant="outline" size="sm" disabled={!inObs} onclick={panel.demoPurchase}>
        <PlayIcon />{copy.items.test}
      </Button>
      <p class="text-xs text-muted-foreground">
        {inObs ? copy.items.testHint : copy.items.connect}
      </p>
    </div>
  {/snippet}

  <div class="flex flex-col gap-6">
    <!-- いちばん上に、動いているかどうか。その下に、読めないときに直す所（2 PC 配信の設定）を置いて、
         変えた結果を同じ画面で見られるようにする。右の列に置くと、読めているときに縦に長くなって、低いウィンドウで下が隠れる -->
    <ScreenReading />
    <ObsSource />
    <Card.Root>
      <Card.Header>
        <Card.Title class="flex items-center gap-1.5"
          >{copy.items.purchaseOverlay}<Help>{copy.items.purchaseHint}</Help></Card.Title
        >
        <!-- スイッチは置かない。OBS に足すことが、画面を読んでよいという本人の選択（ほかのオーバーレイと同じく、足せば出る） -->
        <Card.Description>
          {copy.items.detection}
        </Card.Description>
      </Card.Header>
      <Card.Content class="flex flex-col gap-6">
        <Field.Group>
          <Field.Field>
            <Field.Label>{copy.items.hold}</Field.Label>
            <ToggleGroup.Root
              type="single"
              variant="outline"
              class="w-full"
              value={String(c.holdSeconds)}
              onValueChange={(v) =>
                v && panel.update({ purchaseCards: { holdSeconds: Number(v) } })}
            >
              {#each HOLDS as n (n)}
                <ToggleGroup.Item value={String(n)} class="flex-1"
                  >{copy.items.seconds(n)}</ToggleGroup.Item
                >
              {/each}
            </ToggleGroup.Root>
          </Field.Field>
          <Field.Field>
            <Field.Label>{copy.items.placement}<Help>{copy.items.alignHint}</Help></Field.Label>
            <AnchorPicker
              label={copy.items.purchasesPosition}
              value={c.anchor}
              onchange={(anchor) => panel.update({ purchaseCards: { anchor } })}
            />
          </Field.Field>
          <Field.Field>
            <Field.Label
              >{copy.items.displayLanguage}<Help>{copy.items.available}</Help></Field.Label
            >
            <LanguageSelect
              label={copy.items.displayLanguage}
              value={c.language}
              follow={copy.items.match(panel.label(s.micLanguage))}
              onchange={(language) => panel.update({ purchaseCards: { language } })}
            />
          </Field.Field>
          <Field.Field orientation="horizontal">
            <Field.Content>
              <Field.Label>{copy.items.stats}<Help>{copy.items.statsHelp}</Help></Field.Label>
            </Field.Content>
            <Switch
              aria-label={copy.items.stats}
              checked={c.showRate}
              onCheckedChange={(showRate) => panel.update({ purchaseCards: { showRate } })}
            />
          </Field.Field>
        </Field.Group>
      </Card.Content>
    </Card.Root>
  </div>
</OverlayPage>
