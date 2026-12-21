<script lang="ts">
  import CheckIcon from "@lucide/svelte/icons/check";
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import GlobeIcon from "@lucide/svelte/icons/globe";
  import MenuIcon from "@lucide/svelte/icons/menu";
  import PlayIcon from "@lucide/svelte/icons/play";
  import SquareIcon from "@lucide/svelte/icons/square";
  import { Button } from "$lib/components/ui/button";
  import { ui } from "../../lib/locale.svelte";
  import { STATUS_DOTS, panel } from "../panel.svelte";
  import { pages } from "../pages";
  import { copy } from "../copy";
  import { total, unpriced, usd } from "../usage";

  const s = $derived(panel.settings!);
  const t = $derived(copy.studio);
  const status = $derived(panel.status);
  const languages = $derived(
    [panel.label(s.micLanguage), ui.list(s.translateTo.map(panel.label))]
      .filter(Boolean)
      .join(" → "),
  );

  function selectLanguage(choice: string) {
    if (choice === "system" || choice === "en" || choice === "ja")
      void panel.update({ uiLanguage: choice });
  }
</script>

<header
  class="flex shrink-0 flex-wrap items-center justify-between gap-x-3 gap-y-2 border-b bg-card/80 px-3 py-3 sm:px-5 md:min-h-17 lg:px-6"
>
  <h1 class="sr-only md:hidden">{t.pages[panel.tab]}</h1>
  <div class="hidden min-w-0 flex-1 md:block">
    <h1 class="text-lg font-bold tracking-tight">{t.pages[panel.tab]}</h1>
    {#if panel.tab !== "home"}
      <button
        onclick={() => (panel.tab = "home")}
        class="block max-w-full truncate text-xs text-muted-foreground hover:underline"
        title={languages}
      >
        {languages}
      </button>
    {/if}
  </div>
  <label
    class="relative flex min-h-9 min-w-0 items-center gap-2 rounded-md pr-1 text-sm font-semibold focus-within:ring-2 md:hidden"
  >
    <MenuIcon class="size-4" />
    {t.pages[panel.tab]}
    <ChevronDownIcon class="size-3.5" />
    <select
      aria-label={t.navigate}
      class="absolute inset-0 w-full cursor-pointer opacity-0"
      value={panel.tab}
      onchange={(e) => {
        const entry = pages.find((p) => p.id === e.currentTarget.value);
        if (entry) panel.tab = entry.id;
      }}
    >
      {#each pages as p (p.id)}
        <option value={p.id}>{t.pages[p.id]}</option>
      {/each}
    </select>
  </label>
  <div class="flex items-center gap-2 sm:gap-3">
    <div role="status" class="hidden text-xs text-muted-foreground lg:flex">
      {#if panel.now - panel.savedAt < 2000}
        <span class="flex items-center gap-1"><CheckIcon class="size-3.5" />{t.saved}</span>
      {/if}
    </div>
    <label
      class="relative flex min-h-9 cursor-pointer items-center gap-1.5 rounded-md px-1.5 text-xs font-medium hover:bg-muted focus-within:ring-2"
      title={t.interface}
    >
      <GlobeIcon class="size-4 text-muted-foreground" />
      {ui.locale === "ja" ? "日本語" : "English"}
      <ChevronDownIcon class="size-3.5 text-muted-foreground" />
      <select
        aria-label={t.interface}
        value={s.uiLanguage}
        class="absolute inset-0 w-full cursor-pointer opacity-0"
        onchange={(e) => selectLanguage(e.currentTarget.value)}
      >
        <option value="system">{t.automatic}</option>
        <option value="en">English</option>
        <option value="ja">日本語</option>
      </select>
    </label>
  </div>
  <div class="flex min-w-0 items-center justify-between gap-3 max-sm:w-full sm:gap-4">
    <div class="min-w-0 text-xs text-muted-foreground">
      <p role="status" class="flex max-w-60 items-center gap-1.5 font-medium">
        <span class="size-2 shrink-0 rounded-full {STATUS_DOTS[status.tone]}"></span>
        <span class="wrap-anywhere">{status.label}</span>
      </p>
      {#if panel.pays && panel.server === "open" && panel.usage}
        <button class="tabular-nums hover:underline" onclick={() => panel.show("keys", "usage")}>
          {t.sessionCost}
          {usd(total(panel.usage.session))}{unpriced(panel.usage.session) ? "+" : ""}
        </button>
      {/if}
    </div>
    {#if s.transcriptionEnabled}
      <Button
        class="h-10 rounded-lg border-destructive/35 bg-card px-4 font-semibold text-destructive shadow-xs hover:bg-destructive/10"
        onclick={() => panel.setTranscription(false)}
      >
        <SquareIcon class="size-3.5 fill-current" />{t.started}
      </Button>
    {:else}
      <Button
        class="h-10 rounded-lg border-[#e9b727] bg-(--gold) px-4 font-semibold text-[#211c0f] shadow-xs hover:bg-[#ffdc6a]"
        disabled={panel.incompatibleSpeech || panel.needsKey || panel.server !== "open"}
        onclick={() => panel.setTranscription(true)}
      >
        <PlayIcon class="size-3.5 fill-current" />{t.start}
      </Button>
    {/if}
  </div>
</header>
