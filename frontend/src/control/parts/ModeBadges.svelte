<script lang="ts">
  import { copy } from "../copy";

  // モードの名前の横に並べる札。料金（「ベータ期間中は無料」のようなひとことがあれば、その代わりに）と、選ぶ理由。
  // 「モード」のタブの一覧と、「マイク」のタブの今のモードで、同じものを出す
  import { Badge } from "$lib/components/ui/badge";
  import type { Mode } from "../../lib/engines";

  let { mode }: { mode: Mode } = $props();
</script>

<Badge variant="secondary" class="tabular-nums">
  {mode.badge ?? copy.engines.price(mode.hourlyUsd)}{#if mode.hourlyUsd}{copy.modes.perMonth(
      copy.engines.monthly(mode.hourlyUsd),
    )}{/if}
</Badge>
{#each mode.traits as trait (trait)}
  <Badge variant="outline">{trait}</Badge>
{/each}
