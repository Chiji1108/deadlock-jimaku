<script lang="ts">
  import Help from "../parts/Help.svelte";
  import CircleAlertIcon from "@lucide/svelte/icons/circle-alert";
  import * as Alert from "$lib/components/ui/alert";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import * as Select from "$lib/components/ui/select";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import AddToObs from "../parts/AddToObs.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import AnchorPicker from "../parts/AnchorPicker.svelte";
  import ItemHoldDialog from "../parts/ItemHoldDialog.svelte";
  import OverlayPreview from "../parts/OverlayPreview.svelte";
  import { ITEMS_SIZE } from "../../lib/overlay-size";
  import { overlayUrl, panel } from "../panel.svelte";

  const HOLDS = [4, 6, 8, 12];
  const FOLLOW = "";

  const s = $derived(panel.settings!);
  const c = $derived(s.itemCards);
  const language = $derived(c.language ?? FOLLOW);
</script>

<OverlayPage>
  {#snippet preview()}
    <div class="mx-auto w-full max-w-xs">
      <OverlayPreview
        src="/overlay/items.html?preview"
        title="アイテム説明オーバーレイのプレビュー"
        size={ITEMS_SIZE}
      />
    </div>
    <AddToObs
      url={overlayUrl("items")}
      name="アイテム説明"
      size={ITEMS_SIZE}
      hint="大きさは、ソースを引き伸ばさずにプロパティの幅と高さを同じ割合で変えてください"
    />
  {/snippet}

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >アイテム説明オーバーレイ<Help
          >字幕でアイテム名が出たら、そのアイテムの説明をゲーム内と同じカードで出します</Help
        ></Card.Title
      >
    </Card.Header>
    <Card.Content class="flex flex-col gap-6">
      {#if !s.deadlockMode}
        <Alert.Root>
          <CircleAlertIcon />
          <Alert.Title
            >デッドロックモードがオフなので、アイテム説明は出ません（ホームか「用語」のタブで変えられます）</Alert.Title
          >
        </Alert.Root>
      {/if}
      <Field.Group>
        <Field.Field>
          <div class="flex items-center justify-between">
            <Field.Label
              >出しておく時間<Help
                >続けて話したアイテムは順番に 1
                枚ずつ出します。出しているアイテムをもう一度話すと、最初から数え直します</Help
              ></Field.Label
            >
            <ItemHoldDialog />
          </div>
          <ToggleGroup.Root
            type="single"
            variant="outline"
            class="w-full"
            value={String(c.holdSeconds)}
            onValueChange={(v) => v && panel.update({ itemCards: { holdSeconds: Number(v) } })}
          >
            {#each HOLDS as n (n)}
              <ToggleGroup.Item value={String(n)} class="flex-1">{n} 秒</ToggleGroup.Item>
            {/each}
          </ToggleGroup.Root>
          {#if !HOLDS.includes(c.holdSeconds)}
            <Field.Description>数値で指定しています（{c.holdSeconds} 秒）</Field.Description>
          {/if}
        </Field.Field>
        <Field.Field>
          <Field.Label
            >説明の言語<Help>カードが対応していない言語は英語で出します</Help></Field.Label
          >
          <Select.Root
            type="single"
            value={language}
            onValueChange={(v) => panel.update({ itemCards: { language: v } })}
          >
            <Select.Trigger class="w-full">
              {language === FOLLOW
                ? `話す言語に合わせる（${panel.label(s.micLanguage)}）`
                : panel.label(language)}
            </Select.Trigger>
            <Select.Content>
              <Select.Item value={FOLLOW}>
                話す言語に合わせる（{panel.label(s.micLanguage)}）
              </Select.Item>
              {#each panel.languages as code (code)}
                <Select.Item value={code}>{panel.label(code)}</Select.Item>
              {/each}
            </Select.Content>
          </Select.Root>
        </Field.Field>
        <Field.Field>
          <Field.Label
            >カードの位置<Help>OBS のソースの箱の中で、カードを寄せる位置です</Help></Field.Label
          >
          <AnchorPicker
            label="カードの位置"
            value={c.anchor}
            onchange={(anchor) => panel.update({ itemCards: { anchor } })}
          />
        </Field.Field>
      </Field.Group>
    </Card.Content>
  </Card.Root>
</OverlayPage>
