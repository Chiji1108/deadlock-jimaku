<script lang="ts">
  import { copy } from "../copy";

  // PC の中の AI（Haas-ja、Whisper、Gemma）に使わせる GPU を選ぶ。GPU が 2 つ以上ある PC でだけ出す
  // （内蔵の GPU と、あとから付けた GPU がある PC。DESIGN.md 9.11）
  import Help from "./Help.svelte";
  import * as Card from "$lib/components/ui/card";
  import * as Select from "$lib/components/ui/select";
  import type { Gpus } from "../../generated/Gpus";
  import { api } from "../../lib/api";
  import { panel } from "../panel.svelte";

  const AUTO = "auto";
  const s = $derived(panel.settings!);
  let listed = $state<Gpus | null>(null);
  const load = async () => (listed = await api.gpus().catch(() => null));
  void load();

  const auto = $derived(`${copy.studio.automatic} (${listed?.auto ?? copy.modes.bestGpu})`);
  const label = (gpu: Gpus["gpus"][number]) =>
    `${gpu.name} (${gpu.integrated ? copy.modes.integrated : ""}${gpu.gb} GB)`;
</script>

{#if listed && listed.gpus.length > 1}
  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.modes.gpu}<Help>{copy.modes.gpuHelp}</Help></Card.Title
      >
    </Card.Header>
    <Card.Content>
      <Select.Root
        type="single"
        value={s.localGpu ?? AUTO}
        onValueChange={(v) => panel.update({ localGpu: v === AUTO ? "" : v })}
        onOpenChange={(open) => open && void load()}
      >
        <Select.Trigger class="w-full" aria-label={copy.modes.gpu}
          >{s.localGpu ?? auto}</Select.Trigger
        >
        <Select.Content>
          <Select.Item value={AUTO}>{auto}</Select.Item>
          {#each listed.gpus as gpu (gpu.id)}
            <Select.Item value={gpu.name}>{label(gpu)}</Select.Item>
          {/each}
        </Select.Content>
      </Select.Root>
    </Card.Content>
  </Card.Root>
{/if}
