<script lang="ts">
  import { onMount, untrack } from "svelte";
  import SwitchIcon from "@lucide/svelte/icons/arrow-left-right";
  import NextIcon from "@lucide/svelte/icons/arrow-right";
  import PauseIcon from "@lucide/svelte/icons/pause";
  import PlayIcon from "@lucide/svelte/icons/play";
  import Captions from "../../../frontend/src/lib/Captions.svelte";
  import RankBadge from "../../../frontend/src/lib/RankBadge.svelte";
  import { display, RANK } from "../lib/demo";
  import { languages, sample } from "../lib/samples";
  import poster from "../assets/hero.webp?url";
  import footage from "../assets/hero.mp4?url";

  let { locale, compact = false }: { locale: "ja" | "en"; compact?: boolean } = $props();
  const english = $derived(locale === "en");
  const names = $derived(new Intl.DisplayNames(locale, { type: "language" }));
  const label = (code: string) => names.of(code === "es" ? "es-ES" : code) ?? code;
  let from = $state(untrack(() => locale));
  let to = $state(untrack(() => locale === "ja" ? "en" : "ja"));
  let index = $state(0);
  let width = $state(840);
  let video = $state<HTMLVideoElement>();
  let playing = $state(false);
  let ready = $state(false);
  let userPaused = false;
  const narrow = $derived(width < 560);
  const style = $derived(display(Math.max(17, width * 0.04), Math.max(14, width * 0.029)));
  const caption = $derived(sample(from, to, index));
  const labelSwap = $derived(english ? "Swap languages" : "言語を入れ替える");
  const playPause = $derived(english ? (playing ? "Pause video" : "Play video") : (playing ? "動画を一時停止" : "動画を再生"));

  function swap() {
    if (!to) return;
    [from, to] = [to, from];
  }

  function toggle() {
    if (!video) return;
    userPaused = !video.paused;
    if (userPaused) video.pause();
    else void video.play().catch(() => {});
  }

  onMount(() => {
    ready = true;
    if (!video || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const observer = new IntersectionObserver(([entry]) => {
      if (entry?.isIntersecting && !userPaused) void video?.play().catch(() => {});
      else video?.pause();
    });
    observer.observe(video);
    return () => observer.disconnect();
  });
</script>

<figure aria-busy={!ready} class="min-w-0 rounded-3xl border border-line bg-panel p-2 shadow-[0_22px_55px_-36px_#3e341c80] sm:p-3">
  <div class="stream" class:narrow class:compact bind:clientWidth={width}>
    {#if !compact}
      <video
        bind:this={video} src={footage} {poster} muted loop playsinline preload="none"
        aria-label={english ? "Example of live captions and a rank badge on a Deadlock stream" : "Deadlock 配信での字幕とランクの表示例"}
        onplaying={() => (playing = true)} onpause={() => (playing = false)}
      ></video>
      <div class="stream-rank" style:--scale={Math.max(0.35, width / 1380)}>
        <RankBadge rank={RANK} lang="en" content="gauge" />
      </div>
      <button type="button" aria-label={playPause} disabled={!ready} onclick={toggle}
        class="absolute top-3 right-3 rounded-full bg-black/65 p-2.5 text-white hover:bg-black">
        {#if playing}<PauseIcon size={15} />{:else}<PlayIcon size={15} />{/if}
      </button>
    {/if}
    <div class="demo-captions" aria-live="polite" aria-atomic="true">
      <Captions display={style} segments={[caption]} />
    </div>
  </div>
  <figcaption class="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-end gap-1.5 px-1 pt-3 pb-1 sm:gap-3 sm:px-2">
    <label>
      {english ? "Speaking in" : "話す言語"}
      <select disabled={!ready} value={from} onchange={(e) => {
        const next = e.currentTarget.value;
        if (next === to) swap();
        else from = next;
      }}>
        {#each languages as { code } (code)}<option value={code}>{label(code)}</option>{/each}
      </select>
    </label>
    <button type="button" aria-label={labelSwap} title={labelSwap} disabled={!ready || !to}
      class="mb-0.5 rounded-full p-2.5 hover:bg-paper disabled:opacity-30" onclick={swap}>
      <SwitchIcon size={17} />
    </button>
    <label>
      {english ? "Translate to" : "翻訳先"}
      <select disabled={!ready} bind:value={to}>
        <option value="">{english ? "Off" : "翻訳なし"}</option>
        {#each languages.filter(({code}) => code !== from) as { code } (code)}
          <option value={code}>{label(code)}</option>
        {/each}
      </select>
    </label>
    <div class="col-span-3 flex flex-wrap items-center justify-between gap-2 pt-1 text-xs">
      <span class="text-muted">{english ? "Sample captions · No microphone needed" : "字幕の見本です。マイクは使いません。"}</span>
      <button type="button" disabled={!ready} class="ml-auto flex items-center gap-1 rounded-lg py-1.5 font-semibold hover:underline"
        onclick={() => index = (index + 1) % 3}>
        {english ? "Next line" : "次の字幕"} <NextIcon size={14} />
      </button>
    </div>
  </figcaption>
</figure>

<style>
  .stream {
    border-radius: 1.05rem;
    box-shadow: none;
  }
  .stream.compact {
    background: #142632 url("../../../frontend/public/skyline.svg") center / cover;
    aspect-ratio: 2.35;
  }
  .demo-captions {
    position: absolute;
    inset: 16% 2% 9%;
  }
  .compact .demo-captions {
    inset: 0 1% 6%;
  }
  label {
    min-width: 0;
    font-size: .75rem;
    font-weight: 600;
    color: var(--color-muted);
  }
  select {
    cursor: pointer;
    display: block;
    margin-top: .35rem;
    border-radius: .65rem;
    border: 1px solid var(--color-line);
    padding: 0 .5rem;
    background: white;
    width: 100%;
    height: 2.6rem;
    color: var(--color-ink);
    font-size: .92rem;
  }
  figure[aria-busy="true"] :is(select, button) {
    cursor: progress;
    opacity: 0.55;
  }
  @media (max-width: 420px) {
    .stream.narrow { aspect-ratio: 1.22; }
    .stream.compact { aspect-ratio: 1.6; }
    select { font-size: .84rem; }
  }
</style>
