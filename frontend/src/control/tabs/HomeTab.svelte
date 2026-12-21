<script lang="ts">
  import ArrowUpRightIcon from "@lucide/svelte/icons/arrow-up-right";
  import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
  import PlayIcon from "@lucide/svelte/icons/play";
  import { Button } from "$lib/components/ui/button";
  import { Switch } from "$lib/components/ui/switch";
  import { panel, overlayUrl } from "../panel.svelte";
  import { copy } from "../copy";
  import { chromeFinals, usesChrome } from "../../lib/engines";
  import { subtitleSize } from "../../lib/overlay-size";
  import { glossary } from "../../lib/glossary.svelte";
  import { ui } from "../../lib/locale.svelte";
  import { captionPreview } from "../../lib/caption-languages";
  import ChromeWindow from "../parts/ChromeWindow.svelte";
  import AddToObs from "../parts/AddToObs.svelte";
  import LevelMeter from "../parts/LevelMeter.svelte";
  import MicrophonePicker from "../parts/MicrophonePicker.svelte";
  import SpokenLanguage from "../parts/SpokenLanguage.svelte";
  import TranslationPicker from "../parts/TranslationPicker.svelte";
  import Onboarding from "../parts/Onboarding.svelte";
  import OverlayPreview from "../parts/OverlayPreview.svelte";

  const s = $derived(panel.settings!);
  const t = $derived(copy.studio);
  const mode = $derived(copy.engines.modeOf(s.engines));
  const size = $derived(subtitleSize(s));
  const englishNames = $derived(
    [s.micLanguage, ...s.translateTo].filter((code) => glossary.gameNamesInEnglish(code)),
  );
  const usingChrome = $derived(usesChrome(panel.view!.running));
</script>

<div class="@container flex flex-col gap-4 sm:gap-5">
  <Onboarding />
  <div
    class="grid grid-cols-[minmax(0,1fr)] items-start gap-4 @[39rem]:grid-cols-[minmax(0,3fr)_minmax(16rem,2fr)] @[49rem]:gap-5"
  >
    <section class="studio-card">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h2>{panel.running ? t.live : t.preview}</h2>
        <Button variant="outline" size="sm" class="text-xs" onclick={() => (panel.tab = "display")}>
          {t.customize}<ArrowUpRightIcon class="size-3.5" />
        </Button>
      </div>
      <OverlayPreview src={captionPreview(panel.running)} title={t.preview} {size}>
        <Button variant="outline" size="sm" class="text-xs" onclick={panel.demo}>
          <PlayIcon class="size-3.5" />{t.test}
        </Button>
      </OverlayPreview>
      {#if panel.running && !chromeFinals(panel.view!.running)}
        <LevelMeter />
      {/if}
      <hr />
      <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
        <h2>OBS Studio</h2>
        <span class="flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
          <span
            class={[
              "size-2 rounded-full",
              panel.obsSubtitles ? "bg-emerald-500" : "border border-current",
            ]}
          ></span>
          {panel.obsSubtitles ? t.connected : t.disconnected}
        </span>
      </div>
      <AddToObs
        url={overlayUrl("subtitles")}
        name={t.pages.display}
        {size}
        hint={t.resize}
        compact
      />
    </section>

    <section class="studio-card">
      <h2>{t.settings}</h2>
      <SpokenLanguage />
      <TranslationPicker />
      {#if s.deadlockMode && englishNames.length}
        <p class="text-xs leading-relaxed text-muted-foreground">
          {t.namesInEnglish(ui.list(englishNames.map(panel.label)))}
        </p>
      {/if}
      <hr />
      <MicrophonePicker />
      <div class="field-label">
        {t.mode}
        <button
          onclick={() => (panel.tab = "engines")}
          class="studio-select flex items-center gap-2 pr-2.5! text-left"
        >
          <span class="min-w-0 flex-1 truncate">{mode?.label ?? t.custom}</span>
          {#if mode}<span class="text-xs text-muted-foreground"
              >{mode.badge ?? (mode.hourlyUsd ? copy.engines.price(mode.hourlyUsd) : t.free)}</span
            >{/if}
          <ChevronRightIcon class="size-4 shrink-0 text-muted-foreground" />
        </button>
      </div>
      {#if usingChrome}
        {#if s.transcriptionEnabled}<ChromeWindow />
        {:else}<p class="text-xs leading-relaxed text-muted-foreground">{t.chrome}</p>{/if}
      {/if}
      <hr />
      <label
        class="flex items-center justify-between gap-2 text-sm font-medium"
        title={t.deadlockHint}
      >
        {t.deadlock}
        <Switch
          checked={s.deadlockMode}
          onCheckedChange={(deadlockMode) => panel.update({ deadlockMode })}
        />
      </label>
    </section>
  </div>
</div>
