<script lang="ts">
  import { enhance } from "$app/forms";
  import { Button } from "#lib/components/ui/button/index.ts";
  import * as Card from "#lib/components/ui/card/index.ts";
  import { Input } from "#lib/components/ui/input/index.ts";
  import { Label } from "#lib/components/ui/label/index.ts";
  import * as Table from "#lib/components/ui/table/index.ts";
  import { each, usd } from "#lib/format.ts";
  import Meter from "#lib/Meter.svelte";
  import { byModel } from "#lib/spend.ts";
  import SpendChart from "#lib/SpendChart.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const s = $derived(data.summary);
  const work = $derived(byModel(data.spend));
  const spent = $derived(work.reduce((sum, row) => sum + row.usd, 0));
  const periods = [
    { days: "30", label: "30 日" },
    { days: "90", label: "90 日" },
    { days: "all", label: "全部" },
  ];
  const id = $props.id();
</script>

<div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
  {#snippet stat(label: string, value: string | number, note: string, meter?: [number, number])}
    <Card.Root class="gap-1 py-4">
      <Card.Content class="px-4">
        <div class="text-xs text-muted-foreground">{label}</div>
        <div class="text-2xl font-semibold tabular-nums">{value}</div>
        <div class="text-xs text-muted-foreground">{note}</div>
        {#if meter}<Meter value={meter[0]} max={meter[1]} />{/if}
      </Card.Content>
    </Card.Root>
  {/snippet}
  {@render stat("今日の費用", usd(s.today.usd), `上限 ${usd(s.today.limitUsd)}`, [
    s.today.usd,
    s.today.limitUsd,
  ])}
  {@render stat("今月の費用", usd(s.month.usd), "UTC の月")}
  {@render stat("今日使ったコード", s.codes.activeToday, `全部で ${s.codes.total}`)}
  {@render stat("今日出したコード", s.today.codes, `上限 ${s.today.codesLimit}`, [
    s.today.codes,
    s.today.codesLimit,
  ])}
</div>

<Card.Root>
  <Card.Header>
    <Card.Title>費用</Card.Title>
    <Card.Description>
      仕事とモデルごとの額です（UTC
      の日で数えます）。回数は、料金のかかった要求の数。翻訳は、翻訳先がいくつでも 1
      回です。コードごとには分けません
    </Card.Description>
  </Card.Header>
  <Card.Content class="grid gap-4">
    <div class="flex gap-1">
      {#each periods as period (period.days)}
        <Button
          href="?days={period.days}"
          size="sm"
          variant={data.period === period.days ? "secondary" : "ghost"}
          aria-current={data.period === period.days ? "true" : undefined}
          data-sveltekit-reset={false}
        >
          {period.label}
        </Button>
      {/each}
    </div>
    {#if work.length > 0}
      <SpendChart rows={data.spend} from={data.from} to={data.today} />
    {/if}
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head>仕事</Table.Head>
          <Table.Head>モデル</Table.Head>
          <Table.Head class="text-right">額</Table.Head>
          <Table.Head>割合</Table.Head>
          <Table.Head class="text-right">回数</Table.Head>
          <Table.Head class="text-right">1 回あたり</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each work as row (row.task + row.model)}
          <Table.Row>
            <Table.Cell>{row.label}</Table.Cell>
            <Table.Cell class="text-muted-foreground">{row.modelLabel}</Table.Cell>
            <Table.Cell class="text-right tabular-nums">{usd(row.usd)}</Table.Cell>
            <Table.Cell class="min-w-28">
              <span class="text-xs tabular-nums">{Math.round((row.usd / spent) * 100)}%</span>
              <Meter value={row.usd} max={spent} />
            </Table.Cell>
            <Table.Cell class="text-right tabular-nums">{row.count.toLocaleString()}</Table.Cell>
            <Table.Cell class="text-right tabular-nums">{each(row.usd, row.count)}</Table.Cell>
          </Table.Row>
        {:else}
          <Table.Row>
            <Table.Cell colspan={6} class="py-6 text-center text-muted-foreground">
              この期間の記録がありません。仕事を頼まれると、ここに出ます
            </Table.Cell>
          </Table.Row>
        {/each}
      </Table.Body>
      {#if work.length > 0}
        <Table.Footer>
          <Table.Row>
            <Table.Cell colspan={2}>合計</Table.Cell>
            <Table.Cell class="text-right tabular-nums">{usd(spent)}</Table.Cell>
            <Table.Cell colspan={3}></Table.Cell>
          </Table.Row>
        </Table.Footer>
      {/if}
    </Table.Root>
  </Card.Content>
</Card.Root>

<Card.Root>
  <Card.Header>
    <Card.Title>上限</Card.Title>
    <Card.Description>
      上限に届くと、その日は仕事を断ります（アプリは Chrome の作り方で字幕を続けます）。1
      つのコードの上限は、出してあるコードにも当てます
    </Card.Description>
  </Card.Header>
  <Card.Content>
    <form
      method="POST"
      action="?/limits"
      class="flex flex-wrap items-end gap-3"
      use:enhance={() =>
        ({ update }) =>
          update({ reset: false })}
    >
      <div class="grid gap-1.5">
        <Label for="{id}-daily">全体の 1 日の上限（ドル）</Label>
        <Input
          id="{id}-daily"
          name="dailyUsd"
          type="number"
          min="0.01"
          max={s.limits.maxUsd}
          step="0.01"
          value={s.today.limitUsd}
          required
        />
      </div>
      <div class="grid gap-1.5">
        <Label for="{id}-code">1 つのコードの 1 日の上限（ドル）</Label>
        <Input
          id="{id}-code"
          name="codeDailyUsd"
          type="number"
          min="0.01"
          max={s.limits.maxUsd}
          step="0.01"
          value={s.limits.codeDailyUsd}
          required
        />
      </div>
      <Button type="submit" variant="outline">上限を変える</Button>
    </form>
  </Card.Content>
</Card.Root>

<Card.Root>
  <Card.Header>
    <Card.Title>ベータを{s.closed ? "開ける" : "閉じる"}</Card.Title>
    <Card.Description
      >閉じると、新しいコードを出さず、どの仕事も断ります。出したコードは残り、開けるとまた使えます</Card.Description
    >
    <Card.Action>
      <form
        method="POST"
        action="?/closed"
        use:enhance={({ cancel }) => {
          if (
            !confirm(
              s.closed
                ? "ベータを開けますか？"
                : "ベータを閉じますか？ 新しいコードを出さず、どの仕事も断ります",
            )
          )
            cancel();
        }}
      >
        <input type="hidden" name="closed" value={String(!s.closed)} />
        <Button type="submit" variant={s.closed ? "default" : "destructive"}
          >{s.closed ? "開ける" : "閉じる"}</Button
        >
      </form>
    </Card.Action>
  </Card.Header>
</Card.Root>
