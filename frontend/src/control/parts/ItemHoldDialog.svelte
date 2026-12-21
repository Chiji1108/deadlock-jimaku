<script lang="ts">
  import { copy } from "../copy";

  import * as Field from "$lib/components/ui/field";
  import { Input } from "$lib/components/ui/input";
  import { panel } from "../panel.svelte";
  import SettingsDialog from "./SettingsDialog.svelte";

  // アイテム説明のカードを出しておく秒数（範囲はサーバーと同じ）
  const RANGE = { min: 3, max: 30 };

  let seconds = $state(0);
  /** 開いたときの値。変えていなければ送らない */
  let opened = 0;
  const valid = $derived(Number.isFinite(seconds) && seconds >= RANGE.min && seconds <= RANGE.max);
</script>

<SettingsDialog
  trigger={copy.items.customTime}
  title={copy.items.itemTime}
  description={copy.items.itemTimeHelp(RANGE.min, RANGE.max)}
  {valid}
  onopen={() => (seconds = opened = panel.settings!.itemCards.holdSeconds)}
  onsave={async () => seconds === opened || panel.update({ itemCards: { holdSeconds: seconds } })}
>
  <Field.Field orientation="horizontal">
    <Field.Label for="item-hold" class="flex-1">{copy.items.duration}</Field.Label>
    <Input
      id="item-hold"
      type="number"
      class="w-24"
      min={RANGE.min}
      max={RANGE.max}
      step="any"
      bind:value={seconds}
    />
  </Field.Field>
</SettingsDialog>
