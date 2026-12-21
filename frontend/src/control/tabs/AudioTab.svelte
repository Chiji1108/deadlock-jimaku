<script lang="ts">
  import { copy } from "../copy";

  import Help from "../parts/Help.svelte";
  import ChromeWindow from "../parts/ChromeWindow.svelte";
  import MicrophonePicker from "../parts/MicrophonePicker.svelte";
  import SpokenLanguage from "../parts/SpokenLanguage.svelte";
  import HotkeyCard from "../parts/HotkeyCard.svelte";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import LevelMeter from "../parts/LevelMeter.svelte";
  import PauseDialog from "../parts/PauseDialog.svelte";
  import { panel } from "../panel.svelte";
  import { chromeFinals, usesChrome } from "../../lib/engines";

  /** 何 ms 黙ったら区切るか */
  const PAUSES = $derived([
    { ms: 500, label: copy.audio.short, hint: copy.audio.shortHint },
    { ms: 750, label: copy.audio.standard, hint: copy.audio.recommended },
    { ms: 1000, label: copy.audio.long, hint: copy.audio.longHint },
  ]);

  const s = $derived(panel.settings!);
  const t = $derived(s.engines);
  const pause = $derived(s.segmentation.minSilenceMs);
  const preset = $derived(PAUSES.find((p) => p.ms === pause));
</script>

<div class="flex flex-col gap-6">
  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.audio.microphone}<Help>{copy.audio.help}</Help></Card.Title
      >
    </Card.Header>
    <Card.Content class="flex flex-col gap-5">
      <MicrophonePicker refresh />
      <SpokenLanguage />
      {#if !chromeFinals(t)}
        <Field.Field>
          <Field.Label>{copy.audio.level}</Field.Label>
          <LevelMeter />
          {#if !panel.running}
            <Field.Description>{copy.audio.meterHint}</Field.Description>
          {/if}
        </Field.Field>
      {/if}
    </Card.Content>
  </Card.Root>

  {#if usesChrome(t)}
    <Card.Root>
      <Card.Header><Card.Title>Google Chrome</Card.Title></Card.Header>
      <Card.Content><ChromeWindow /></Card.Content>
    </Card.Root>
  {/if}
  <HotkeyCard />

  <Card.Root>
    <Card.Header>
      <Card.Title>{copy.audio.pause}</Card.Title>
      <Card.Description>{copy.audio.pauseHint}</Card.Description>
      <Card.Action><PauseDialog /></Card.Action>
    </Card.Header>
    <Card.Content class="flex flex-col gap-3">
      <ToggleGroup.Root
        type="single"
        variant="outline"
        class="w-full"
        value={preset ? String(pause) : ""}
        onValueChange={(v) => v && panel.update({ minSilenceMs: Number(v) })}
      >
        {#each PAUSES as p (p.ms)}
          <ToggleGroup.Item value={String(p.ms)} class="flex-1 flex-col gap-0 py-6">
            <span>{p.label}</span>
            <span class="text-xs text-muted-foreground">{copy.audio.seconds(p.ms / 1000)}</span>
          </ToggleGroup.Item>
        {/each}
      </ToggleGroup.Root>
      <p class="text-sm text-muted-foreground">
        {preset ? preset.hint : copy.audio.custom(pause)}
      </p>
    </Card.Content>
  </Card.Root>
</div>
