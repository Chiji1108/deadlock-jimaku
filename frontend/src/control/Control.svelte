<script lang="ts">
  import { ModeWatcher } from "mode-watcher";
  import { onMount, untrack, tick, type Component } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { Button } from "$lib/components/ui/button";
  import { Toaster } from "$lib/components/ui/sonner";
  import { ui } from "../lib/locale.svelte";
  import { panel } from "./panel.svelte";
  import { pages, type Entry } from "./pages";
  import type { Page } from "./messages/studio";
  import { copy } from "./copy";
  import AboutDialog from "./parts/AboutDialog.svelte";
  import BetaDialog from "./parts/BetaDialog.svelte";
  import WhatsNew from "./parts/WhatsNew.svelte";
  import StudioHeader from "./parts/StudioHeader.svelte";
  import Notices from "./parts/Notices.svelte";

  const startedAt = Date.now();
  onMount(() => panel.start());
  const t = $derived(copy.studio);
  const active = $derived(pages.find((p) => p.id === panel.tab)!);
  let content = $state<HTMLElement>();
  const loaded = new SvelteMap<Page, Component | "loading" | "failed">();
  $effect.pre(() => {
    ui.set(panel.view?.locale ?? ui.locale);
  });

  // 最初に開くまで重い処理（画面の取得など）は起動しない。開いたフォームの下書きは保持する。
  async function load(entry: Entry) {
    loaded.set(entry.id, "loading");
    try {
      loaded.set(entry.id, (await entry.load()).default);
    } catch (error) {
      console.error("Failed to load page", entry.id, error);
      loaded.set(entry.id, "failed");
    }
  }

  $effect.pre(() => {
    if (!loaded.has(active.id)) void load(active);
  });
  $effect(() => {
    const id = panel.tab;
    if (typeof loaded.get(id) !== "function") return;
    const anchor = untrack(() => panel.anchor);
    panel.anchor = undefined;
    void tick().then(() => {
      if (id !== panel.tab) return;
      const target = anchor && document.getElementById(anchor);
      if (target) target.scrollIntoView({ block: "start" });
      else content?.scrollTo({ top: 0 });
    });
  });
</script>

<ModeWatcher />
<Toaster richColors position="bottom-right" />

{#if panel.settings}
  <WhatsNew />
  <BetaDialog />
  <div class="flex h-dvh bg-background text-foreground">
    <button
      type="button"
      class="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-lg focus:bg-primary focus:px-3 focus:py-2 focus:text-primary-foreground"
      onclick={() => content?.focus()}>{t.skip}</button
    >
    <aside
      aria-label={ui.name}
      class="hidden w-[11.5rem] shrink-0 flex-col gap-3 overflow-y-auto border-r bg-sidebar p-3 md:flex lg:w-49"
    >
      <div class="flex min-h-11 items-center gap-2 pl-1 lg:pl-2">
        <img src="/icon.png" alt="" class="size-7 shrink-0 lg:size-8" />
        <span class="text-[15px] font-bold tracking-tight whitespace-nowrap lg:text-base"
          >{ui.locale === "ja" ? ui.name : "Jimaku"}</span
        >
      </div>
      <nav aria-label={t.navigate} class="flex flex-col gap-0.5">
        {#each pages as p (p.id)}
          {#if p.heading}
            <h2
              class="px-3 pt-5 pb-1 text-[11px] font-semibold tracking-wider text-muted-foreground uppercase"
            >
              {t[p.heading]}
            </h2>
          {/if}
          <button
            class="relative flex min-h-9 w-full items-center gap-2 rounded-lg py-2 pr-1.5 pl-3 text-left text-[13px] font-medium tracking-tight text-foreground/80 transition-colors hover:bg-foreground/5 lg:gap-2.5 lg:pr-3 lg:tracking-normal focus-visible:ring-2 aria-[current=page]:bg-card aria-[current=page]:text-foreground aria-[current=page]:shadow-sm"
            aria-current={panel.tab === p.id ? "page" : undefined}
            onclick={() => (panel.tab = p.id)}
          >
            {#if panel.tab === p.id}
              <span
                aria-hidden="true"
                class="absolute left-0 h-4 w-[3px] rounded-full bg-sidebar-primary"
              ></span>
            {/if}
            <p.icon class="size-4 shrink-0" strokeWidth={panel.tab === p.id ? 2.25 : 1.75} />
            <span>{t.pages[p.id]}</span>
            {#if p.overlay && panel.obs.includes(p.overlay)}
              <span
                class="ml-auto size-2 shrink-0 rounded-full bg-emerald-500"
                role="img"
                title={t.connected}
                aria-label={t.connected}
              ></span>
            {/if}
          </button>
        {/each}
      </nav>
      <div class="mt-auto flex px-3 py-2"><AboutDialog /></div>
    </aside>

    <div class="flex min-w-0 flex-1 flex-col">
      <StudioHeader />
      <main
        bind:this={content}
        tabindex="-1"
        aria-label={t.pages[panel.tab]}
        class="min-h-0 flex-1 overflow-y-auto"
      >
        <div
          class={[
            "mx-auto flex flex-col gap-4 px-3 py-4 sm:px-5 sm:py-5 lg:px-6 lg:py-6",
            active.wide ? "max-w-6xl" : "max-w-3xl",
          ]}
        >
          <Notices />
          {#each pages as entry (entry.id)}
            {@const Loaded = loaded.get(entry.id)}
            {#if typeof Loaded === "function"}
              <div hidden={panel.tab !== entry.id}>
                <Loaded />
              </div>
            {:else if panel.tab === entry.id}
              {#if Loaded === "failed"}
                <p role="alert">{t.pageError}</p>
                <Button variant="outline" class="self-start" onclick={() => load(entry)}
                  >{t.tryAgain}</Button
                >
              {:else}
                <p role="status" class="text-sm text-muted-foreground">{t.loading}</p>
              {/if}
            {/if}
          {/each}
          <div class="md:hidden"><AboutDialog /></div>
        </div>
      </main>
    </div>
  </div>
{:else}
  <main class="grid h-dvh place-content-center justify-items-center gap-3 p-4 text-center">
    <img src="/icon.png" alt="" class="size-12" />
    <h1 class="text-lg font-bold">{ui.name}</h1>
    <p role="status" class="text-sm text-muted-foreground">{t.connecting}</p>
    {#if panel.server === "closed" || panel.now - startedAt > 5000}
      <p class="text-sm text-muted-foreground">{t.noConnection}</p>
      <Button variant="outline" onclick={() => location.reload()}>{t.retry}</Button>
    {/if}
  </main>
{/if}
