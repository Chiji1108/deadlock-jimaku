<script lang="ts">
  import { onMount } from "svelte";
  import { inUse, type InUse } from "../lib/in-use";

  let models = $state<InUse>({});
  onMount(() => {
    void inUse().then((answer) => (models = answer));
  });

  const label = (model: InUse[string]) => model?.label.replace("（", " (").replace("）", ")");
</script>

<div class="mt-6 rounded-xl border border-line bg-panel p-5">
  <h2 class="font-bold">Current free beta</h2>
  {#if models.transcribe && models.translate}
    <dl class="mt-2 grid gap-1 text-sm">
      <div class="flex flex-wrap gap-x-4">
        <dt class="w-28 text-muted">Transcription</dt>
        <dd>{label(models.transcribe)}</dd>
      </div>
      <div class="flex flex-wrap gap-x-4">
        <dt class="w-28 text-muted">Translation</dt>
        <dd>{label(models.translate)}</dd>
      </div>
    </dl>
  {/if}
  <a class="mt-3 inline-block text-sm underline" href="https://api.jimaku.deadlock.jp/v2/models">Check the live model list</a>
</div>
