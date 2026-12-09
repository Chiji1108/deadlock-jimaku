<script lang="ts">
  // 左寄せ・中央・右寄せの選択肢。字幕とランクで同じ言葉とアイコンにする
  import AlignCenterIcon from "@lucide/svelte/icons/text-align-center";
  import AlignEndIcon from "@lucide/svelte/icons/text-align-end";
  import AlignStartIcon from "@lucide/svelte/icons/text-align-start";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import type { Align } from "../../generated/Align";

  let { value, onchange }: { value: Align; onchange: (value: Align) => void } = $props();

  const ALIGNS: { value: Align; label: string; icon: typeof AlignStartIcon }[] = [
    { value: "left", label: "左寄せ", icon: AlignStartIcon },
    { value: "center", label: "中央", icon: AlignCenterIcon },
    { value: "right", label: "右寄せ", icon: AlignEndIcon },
  ];
</script>

<ToggleGroup.Root
  type="single"
  variant="outline"
  class="w-full"
  {value}
  onValueChange={(v) => v && onchange(v as Align)}
>
  {#each ALIGNS as a (a.value)}
    <ToggleGroup.Item value={a.value} class="flex-1"><a.icon />{a.label}</ToggleGroup.Item>
  {/each}
</ToggleGroup.Root>
