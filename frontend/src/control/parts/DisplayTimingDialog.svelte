<script lang="ts">
  import { copy } from "../copy";

  import * as Field from "$lib/components/ui/field";
  import { Input } from "$lib/components/ui/input";
  import type { SubtitleDisplayPatch } from "../../generated/SubtitleDisplayPatch";
  import { panel } from "../panel.svelte";
  import SettingsDialog from "./SettingsDialog.svelte";

  // 字幕をどれだけ出しておくかを決める秒数（範囲はサーバーと同じ）
  const FIELDS = $derived([
    {
      key: "holdSeconds",
      label: copy.captions.hold,
      hint: copy.captions.holdHelp,
      min: 2,
      max: 30,
    },
    {
      key: "perCharSeconds",
      label: copy.captions.perCharacter,
      hint: copy.captions.characterHelp,
      min: 0,
      max: 1,
    },
    {
      key: "minReadSeconds",
      label: copy.captions.read,
      hint: copy.captions.readHelp,
      min: 1,
      max: 30,
    },
    {
      key: "maxWaitSeconds",
      label: copy.captions.delay,
      hint: copy.captions.delayHelp,
      min: 0,
      max: 30,
    },
  ] as const);
  type Key = (typeof FIELDS)[number]["key"];
  const read = () =>
    Object.fromEntries(
      FIELDS.map(({ key }) => [key, panel.settings!.subtitleDisplay[key]]),
    ) as Record<Key, number>;

  let values = $state({} as Record<Key, number>);
  /** 開いたときの値。変えた項目だけを送る（ほかの画面で変えた値を戻さない） */
  let opened = {} as Record<Key, number>;
  const valid = $derived(
    FIELDS.every(({ key, min, max }) => {
      const n = values[key];
      return Number.isFinite(n) && n >= min && n <= max;
    }),
  );

  function open() {
    opened = read();
    values = read();
  }

  async function save() {
    const patch: SubtitleDisplayPatch = {};
    for (const { key } of FIELDS) if (values[key] !== opened[key]) patch[key] = values[key];
    return Object.keys(patch).length === 0 || panel.update({ subtitleDisplay: patch });
  }
</script>

<SettingsDialog
  trigger={copy.captions.timingButton}
  title={copy.captions.timing}
  description={copy.captions.timingHelp}
  {valid}
  onopen={open}
  onsave={save}
>
  <Field.Group>
    {#each FIELDS as f (f.key)}
      <Field.Field>
        <div class="flex items-center gap-4">
          <Field.Label for={f.key} class="flex-1">{copy.captions.timeField(f.label)}</Field.Label>
          <Input
            id={f.key}
            type="number"
            class="w-24"
            min={f.min}
            max={f.max}
            step="any"
            bind:value={values[f.key]}
          />
        </div>
        <Field.Description>{f.hint}</Field.Description>
      </Field.Field>
    {/each}
  </Field.Group>
</SettingsDialog>
