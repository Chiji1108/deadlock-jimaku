<script lang="ts">
  import CheckIcon from "@lucide/svelte/icons/check";
  import XIcon from "@lucide/svelte/icons/x";
  import { Button } from "$lib/components/ui/button";
  import { panel } from "../panel.svelte";
  import { copy } from "../copy";

  const t = $derived(copy.studio);
  const s = $derived(panel.settings!);
  const step = $derived(
    !s.obsSeen && !panel.obsSubtitles ? 0 : !panel.running ? 1 : !panel.subtitled ? 2 : 3,
  );
  const hint = $derived(
    [
      [t.welcome, t.welcomeBody],
      [t.begin, t.beginBody],
      [t.speak, t.speakBody],
      [t.done, t.doneBody],
    ][step]!,
  );
  let finished = $state(false);
  $effect(() => {
    if (step !== 3 || s.onboardingClosed || finished) return;
    finished = true;
    void panel.update({ onboardingClosed: true });
  });

  function close() {
    finished = false;
    if (!s.onboardingClosed) void panel.update({ onboardingClosed: true });
  }
</script>

{#if (!s.onboardingClosed || finished) && !panel.needsKey && !panel.transcriptionError}
  <aside
    class="flex items-center gap-3 rounded-xl border border-[#edce73]/60 bg-[#fffae8] px-3 py-3 sm:px-4 dark:border-amber-500/20 dark:bg-amber-400/7"
  >
    <div
      class="grid size-9 shrink-0 place-items-center rounded-full text-xs font-semibold tabular-nums"
      style:background="conic-gradient(#ebbb32 {((step + 1) / 3) * 100}%, #d7bd772e 0)"
    >
      <span class="grid size-[30px] place-items-center rounded-full bg-[#fffae8] dark:bg-[#2a2519]">
        {#if step === 3}<CheckIcon class="size-4" />{:else}{step + 1}/3{/if}
      </span>
    </div>
    <div class="flex-1" role="status">
      <h2 class="text-sm font-semibold">{hint[0]}</h2>
      <p class="mt-0.5 text-xs leading-relaxed text-foreground/75">{hint[1]}</p>
    </div>
    <Button variant="ghost" size="icon-sm" aria-label={t.close} onclick={close}><XIcon /></Button>
  </aside>
{/if}
