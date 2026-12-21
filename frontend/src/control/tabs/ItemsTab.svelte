<script lang="ts">
  import { copy } from "../copy";

  import LanguageSelect from "../parts/LanguageSelect.svelte";
  import Help from "../parts/Help.svelte";
  import CircleAlertIcon from "@lucide/svelte/icons/circle-alert";
  import * as Alert from "$lib/components/ui/alert";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import AddToObs from "../parts/AddToObs.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import AnchorPicker from "../parts/AnchorPicker.svelte";
  import ItemHoldDialog from "../parts/ItemHoldDialog.svelte";
  import OverlayPreview from "../parts/OverlayPreview.svelte";
  import { ITEMS_SIZE } from "../../lib/overlay-size";
  import { overlayUrl, panel } from "../panel.svelte";

  const HOLDS = [4, 6, 8, 12];

  const s = $derived(panel.settings!);
  const c = $derived(s.itemCards);
</script>

<OverlayPage>
  {#snippet preview()}
    <div class="mx-auto w-full max-w-xs">
      <OverlayPreview
        src="/overlay/items.html?preview"
        title={copy.items.preview}
        size={ITEMS_SIZE}
      />
    </div>
    <AddToObs
      url={overlayUrl("items")}
      name={copy.items.title}
      size={ITEMS_SIZE}
      hint={copy.items.resize}
    />
  {/snippet}

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.items.overlay}<Help>{copy.items.help}</Help></Card.Title
      >
    </Card.Header>
    <Card.Content class="flex flex-col gap-6">
      {#if !s.deadlockMode}
        <Alert.Root>
          <CircleAlertIcon />
          <Alert.Title>{copy.items.disabled}</Alert.Title>
        </Alert.Root>
      {/if}
      <Field.Group>
        <Field.Field>
          <div class="flex items-center justify-between">
            <Field.Label>{copy.items.hold}<Help>{copy.items.holdHint}</Help></Field.Label>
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
              <ToggleGroup.Item value={String(n)} class="flex-1"
                >{copy.items.seconds(n)}</ToggleGroup.Item
              >
            {/each}
          </ToggleGroup.Root>
          {#if !HOLDS.includes(c.holdSeconds)}
            <Field.Description>{copy.items.custom(c.holdSeconds)}</Field.Description>
          {/if}
        </Field.Field>
        <Field.Field>
          <Field.Label>{copy.items.language}<Help>{copy.items.notSupported}</Help></Field.Label>
          <LanguageSelect
            label={copy.items.language}
            value={c.language}
            follow={copy.items.match(panel.label(s.micLanguage))}
            onchange={(language) => panel.update({ itemCards: { language } })}
          />
        </Field.Field>
        <Field.Field>
          <Field.Label>{copy.items.position}<Help>{copy.items.positionHint}</Help></Field.Label>
          <AnchorPicker
            label={copy.items.position}
            value={c.anchor}
            onchange={(anchor) => panel.update({ itemCards: { anchor } })}
          />
        </Field.Field>
      </Field.Group>
    </Card.Content>
  </Card.Root>
</OverlayPage>
