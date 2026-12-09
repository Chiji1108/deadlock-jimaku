<script lang="ts">
  import * as Card from "#lib/components/ui/card/index.ts";
  import * as Table from "#lib/components/ui/table/index.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<Card.Root>
  <Card.Header>
    <Card.Title>足された用語（人の多い順）</Card.Title>
    <Card.Description>
      「用語を送って協力する」を選んだ人が、自分で足した用語です。誰のものかは分かりません。何人もが足している言葉は、標準の用語（アプリの
      vocabulary.rs）に手で足します。身内の呼び名も混ざるので、そのまま全員に配ることはしません
    </Card.Description>
    <Card.Action class="text-xs text-muted-foreground">送っている人 {data.people}</Card.Action>
  </Card.Header>
  <Card.Content>
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head>書き方</Table.Head>
          <Table.Head class="text-right">足した人</Table.Head>
          <Table.Head>最後に送られた日</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each data.added as word (JSON.stringify(word.names))}
          <Table.Row>
            <Table.Cell class="flex flex-wrap gap-x-4">
              {#each Object.entries(word.names) as [lang, name] (lang)}
                <span><span class="text-xs text-muted-foreground">{lang}</span> {name}</span>
              {/each}
            </Table.Cell>
            <Table.Cell class="text-right tabular-nums">{word.people}</Table.Cell>
            <Table.Cell>{word.lastDay}</Table.Cell>
          </Table.Row>
        {:else}
          <Table.Row>
            <Table.Cell colspan={3} class="py-6 text-center text-muted-foreground"
              >まだ送られていません</Table.Cell
            >
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  </Card.Content>
</Card.Root>

<Card.Root>
  <Card.Header>
    <Card.Title>切られた標準の用語（人の多い順）</Card.Title>
    <Card.Description>
      関係ない所で当たって邪魔だった、という合図です。何人もが切っている言葉は、標準から外すことを考えます
    </Card.Description>
  </Card.Header>
  <Card.Content>
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head>用語</Table.Head>
          <Table.Head class="text-right">切った人</Table.Head>
          <Table.Head>最後に送られた日</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each data.off as word (word.reference)}
          <Table.Row>
            <Table.Cell class="font-mono">{word.reference}</Table.Cell>
            <Table.Cell class="text-right tabular-nums">{word.people}</Table.Cell>
            <Table.Cell>{word.lastDay}</Table.Cell>
          </Table.Row>
        {:else}
          <Table.Row>
            <Table.Cell colspan={3} class="py-6 text-center text-muted-foreground"
              >まだ送られていません</Table.Cell
            >
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  </Card.Content>
</Card.Root>
