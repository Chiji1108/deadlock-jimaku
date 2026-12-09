<script lang="ts">
  import { enhance } from "$app/forms";
  import { Badge } from "#lib/components/ui/badge/index.ts";
  import { Button } from "#lib/components/ui/button/index.ts";
  import * as Card from "#lib/components/ui/card/index.ts";
  import { Input } from "#lib/components/ui/input/index.ts";
  import * as NativeSelect from "#lib/components/ui/native-select/index.ts";
  import * as Table from "#lib/components/ui/table/index.ts";
  import { date } from "#lib/format.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  /** 秘密の設定（wrangler）に予備のキーがある会社 */
  const spare = $derived(
    Object.entries(data.fallback).flatMap(([provider, on]) => (on ? [provider] : [])),
  );
</script>

<Card.Root>
  <Card.Header>
    <Card.Title>開発者のキー</Card.Title>
    <Card.Description>
      会社ごとに複数置けます。断られたキー（使えない、残高がない、回数の上限）は後回しにして、ほかのキーに回します。キーそのものは表示しません
    </Card.Description>
  </Card.Header>
  <Card.Content>
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head>会社</Table.Head>
          <Table.Head>キー</Table.Head>
          <Table.Head>メモ</Table.Head>
          <Table.Head>状態</Table.Head>
          <Table.Head class="text-right">断られた回数</Table.Head>
          <Table.Head>最後に断られた</Table.Head>
          <Table.Head></Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each data.keys as key (key.id)}
          <Table.Row>
            <Table.Cell>{key.provider}</Table.Cell>
            <Table.Cell class="font-mono">…{key.tail}</Table.Cell>
            <Table.Cell>{key.memo}</Table.Cell>
            <Table.Cell>
              <Badge variant={key.enabled ? "outline" : "secondary"}
                >{key.enabled ? "有効" : "停止"}</Badge
              >
            </Table.Cell>
            <Table.Cell class="text-right tabular-nums">{key.failures}</Table.Cell>
            <Table.Cell>
              {#if key.failedAt}
                {date(key.failedAt)}（{key.failedStatus === 0 ? "読めない" : key.failedStatus}）
              {/if}
              {#if key.failedReason}
                <div class="max-w-sm text-xs wrap-anywhere whitespace-normal text-muted-foreground">
                  {key.failedReason}
                </div>
              {/if}
            </Table.Cell>
            <Table.Cell>
              <div class="flex justify-end gap-2">
                <form method="POST" action="?/enabled" use:enhance>
                  <input type="hidden" name="id" value={key.id} />
                  <input type="hidden" name="enabled" value={String(!key.enabled)} />
                  <Button type="submit" variant="outline" size="sm"
                    >{key.enabled ? "止める" : "戻す"}</Button
                  >
                </form>
                <form
                  method="POST"
                  action="?/remove"
                  use:enhance={({ cancel }) => {
                    if (!confirm("このキーを消しますか？")) cancel();
                  }}
                >
                  <input type="hidden" name="id" value={key.id} />
                  <Button type="submit" variant="destructive" size="sm">消す</Button>
                </form>
              </div>
            </Table.Cell>
          </Table.Row>
        {/each}
        {#each spare as provider (provider)}
          <Table.Row>
            <Table.Cell>{provider}</Table.Cell>
            <Table.Cell colspan={6} class="text-muted-foreground">
              秘密の設定（wrangler）のキー。ほかのキーが断られたときに使います
            </Table.Cell>
          </Table.Row>
        {/each}
        {#if data.keys.length + spare.length === 0}
          <Table.Row>
            <Table.Cell colspan={7} class="py-6 text-center text-muted-foreground">
              キーがありません。下から足すと、ベータが開きます
            </Table.Cell>
          </Table.Row>
        {/if}
      </Table.Body>
    </Table.Root>
  </Card.Content>
</Card.Root>

<Card.Root>
  <Card.Header><Card.Title>キーを足す</Card.Title></Card.Header>
  <Card.Content>
    <form method="POST" action="?/add" class="flex flex-wrap items-end gap-2" use:enhance>
      <NativeSelect.Root name="provider" aria-label="会社">
        <NativeSelect.Option value="qwen">Qwen（シンガポール）</NativeSelect.Option>
        <NativeSelect.Option value="openrouter">OpenRouter</NativeSelect.Option>
        <NativeSelect.Option value="perplexity">Perplexity</NativeSelect.Option>
        <NativeSelect.Option value="openai">OpenAI</NativeSelect.Option>
      </NativeSelect.Root>
      <Input
        name="key"
        type="password"
        placeholder="API キー"
        aria-label="API キー"
        autocomplete="off"
        required
        class="min-w-60 flex-1"
      />
      <Input name="memo" placeholder="メモ" aria-label="メモ" maxlength={100} class="w-48" />
      <Button type="submit">足す</Button>
    </form>
  </Card.Content>
</Card.Root>
