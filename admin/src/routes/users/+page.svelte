<script lang="ts">
  import { enhance } from "$app/forms";
  import { Badge } from "#lib/components/ui/badge/index.ts";
  import { Button } from "#lib/components/ui/button/index.ts";
  import * as Card from "#lib/components/ui/card/index.ts";
  import * as Table from "#lib/components/ui/table/index.ts";
  import { date, usd, version } from "#lib/format.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<Card.Root>
  <Card.Header>
    <Card.Title>コード（今日よく使った順）</Card.Title>
    <Card.Description>
      アプリが自動でもらうコードです。誰のものかは分かりません。止めたコードは、仕事を頼めなくなります
    </Card.Description>
    <Card.Action class="text-xs text-muted-foreground">
      今日 {data.summary.codes.activeToday}・全部で {data.summary.codes.total}
    </Card.Action>
  </Card.Header>
  <Card.Content>
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head>作った日</Table.Head>
          <Table.Head>最後に来た日</Table.Head>
          <Table.Head>版</Table.Head>
          <Table.Head class="text-right">今日</Table.Head>
          <Table.Head class="text-right">今月</Table.Head>
          <Table.Head class="text-right">全部</Table.Head>
          <Table.Head>状態</Table.Head>
          <Table.Head></Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each data.codes as code (code.id)}
          <Table.Row>
            <Table.Cell>{date(code.createdAt)}</Table.Cell>
            <Table.Cell>{code.seenDay}</Table.Cell>
            <Table.Cell>{code.seenDay ? version(code.version) : ""}</Table.Cell>
            <Table.Cell class="text-right tabular-nums">{usd(code.todayUsd)}</Table.Cell>
            <Table.Cell class="text-right tabular-nums">{usd(code.monthUsd)}</Table.Cell>
            <Table.Cell class="text-right tabular-nums">{usd(code.usd)}</Table.Cell>
            <Table.Cell
              >{#if code.revoked}<Badge variant="destructive">停止</Badge>{/if}</Table.Cell
            >
            <Table.Cell class="text-right">
              <form method="POST" action="?/revoked" use:enhance>
                <input type="hidden" name="id" value={code.id} />
                <input type="hidden" name="revoked" value={String(!code.revoked)} />
                <Button type="submit" variant="outline" size="sm"
                  >{code.revoked ? "戻す" : "止める"}</Button
                >
              </form>
            </Table.Cell>
          </Table.Row>
        {:else}
          <Table.Row>
            <Table.Cell colspan={8} class="py-6 text-center text-muted-foreground"
              >まだコードがありません</Table.Cell
            >
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  </Card.Content>
</Card.Root>
