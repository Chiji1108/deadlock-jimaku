<script lang="ts">
  import { BarChart } from "layerchart";
  import * as Chart from "#lib/components/ui/chart/index.ts";
  import { usd } from "#lib/format.ts";
  import { bars, labels, type Spend } from "#lib/spend.ts";

  /** 日ごと（長い期間は月ごと）の費用を、仕事ごとに積んだ棒グラフ */
  let { rows, from, to }: { rows: Spend[]; from: string; to: string } = $props();

  const stacked = $derived(bars(rows, from, to));
  const series = $derived(
    labels(rows).map(({ key, label }) => ({ key, label, color: `var(--color-${key})` })),
  );
  const config = {
    transcribe: { color: "var(--chart-1)" },
    translate: { color: "var(--chart-2)" },
    decide: { color: "var(--chart-3)" },
    read: { color: "var(--chart-4)" },
    other: { color: "var(--chart-5)" },
  } satisfies Chart.ChartConfig;
  /** 軸に出す日付。月ごとなら「2026-11」、日ごとなら「11/30」 */
  const tick = (bucket: string) =>
    stacked.monthly ? bucket : `${Number(bucket.slice(5, 7))}/${Number(bucket.slice(8))}`;
</script>

<Chart.Container {config} class="aspect-auto h-56 w-full">
  <BarChart
    data={stacked.bars}
    x="bucket"
    {series}
    seriesLayout="stack"
    legend
    padding={{ left: 44, bottom: 48 }}
    props={{
      bars: { stroke: "none", radius: 2 },
      highlight: { area: { fill: "none" } },
      xAxis: {
        format: tick,
        ticks: (scale) =>
          scale
            .domain()
            .filter((_: string, i: number, all: string[]) => i % Math.ceil(all.length / 10) === 0),
      },
      yAxis: { format: (value: number) => "$" + value.toFixed(2), ticks: 4 },
    }}
  >
    {#snippet tooltip()}
      <Chart.Tooltip>
        {#snippet formatter({ value, name, item })}
          <span class="size-2.5 shrink-0 rounded-[2px]" style:background={item.color}></span>
          <span class="flex-1 text-muted-foreground">{name}</span>
          <span class="font-mono tabular-nums">{usd(Number(value))}</span>
        {/snippet}
      </Chart.Tooltip>
    {/snippet}
  </BarChart>
</Chart.Container>
