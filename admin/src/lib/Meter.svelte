<script lang="ts">
  /** 全体に対する割合の細い棒（上限までの残り、費用の割合） */
  let { value, max }: { value: number; max: number } = $props();
</script>

<div class="mt-1.5 h-1 overflow-hidden rounded-full bg-muted">
  <div
    class="h-full rounded-full bg-chart-1"
    style:width="{Math.min(100, max > 0 ? (value / max) * 100 : 0)}%"
  ></div>
</div>
