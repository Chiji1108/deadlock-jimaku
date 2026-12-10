<script lang="ts">
  import { enhance } from "$app/forms";
  import { Badge } from "#lib/components/ui/badge/index.ts";
  import { Button } from "#lib/components/ui/button/index.ts";
  import * as Card from "#lib/components/ui/card/index.ts";
  import { Input } from "#lib/components/ui/input/index.ts";
  import { Label } from "#lib/components/ui/label/index.ts";
  import * as Table from "#lib/components/ui/table/index.ts";
  import { old, version } from "#lib/format.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const s = $derived(data.summary);
  /** 古い口（/v1）を使う版 */
  const behind = $derived(s.versions.filter((v) => old(v.version)));
  const count = $derived(behind.reduce((sum, v) => sum + v.users, 0));
  const id = $props.id();
</script>

<Card.Root>
  <Card.Header>
    <Card.Title>来ている版</Card.Title>
    <Card.Description>
      アプリが確かめに来た利用者の数と、その版が最後に来た日（UTC）です（止めた利用者は除く）。アプリは、字幕を始めるときと「おすすめ」を選ぶときにサーバーに確かめ、版を伝えます（0.9.7
      から）
    </Card.Description>
  </Card.Header>
  <Card.Content>
    <Table.Root>
      <Table.Header>
        <Table.Row>
          <Table.Head>版</Table.Head>
          <Table.Head>頼む口</Table.Head>
          <Table.Head>最後に来た日</Table.Head>
          <Table.Head class="text-right">利用者</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each s.versions as v (v.version)}
          <Table.Row>
            <Table.Cell>
              {version(v.version)}
              {#if v.refused}<Badge variant="destructive">断っている</Badge>{/if}
            </Table.Cell>
            <Table.Cell class="text-muted-foreground"
              >{old(v.version) ? "古い口（/v1）" : "新しい口（/v2）"}</Table.Cell
            >
            <Table.Cell>{v.lastDay}</Table.Cell>
            <Table.Cell class="text-right tabular-nums">{v.users}</Table.Cell>
          </Table.Row>
        {:else}
          <Table.Row>
            <Table.Cell colspan={4} class="py-6 text-center text-muted-foreground"
              >まだ、どの版も来ていません</Table.Cell
            >
          </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
  </Card.Content>
</Card.Root>

<Card.Root>
  <Card.Header>
    <Card.Title>古い口（/v1）</Card.Title>
    <Card.Description>
      0.9.9
      までのアプリは、モデルを自分で決めて古い口に頼みます。「モデル」タブで替えても効かず、下のモデルに決まっています。使う版が来なくなったら、この口をやめられます
    </Card.Description>
  </Card.Header>
  <Card.Content class="grid gap-3 text-sm">
    <p>
      {#if count === 0}
        古い口を使う版は、もう来ていません
      {:else}
        <b>{count}</b> 人の利用者が、古い口を使う版です。最後に来たのは {behind
          .map((v) => v.lastDay)
          .sort()
          .at(-1)}
      {/if}
    </p>
    <dl class="grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1.5">
      <dt class="text-muted-foreground">翻訳</dt>
      <dd>Hy-MT2（OpenRouter）</dd>
      <dt class="text-muted-foreground">用語と読みを選ぶ</dt>
      <dd>Perplexity Decider V1.2（OpenRouter）</dd>
      <dt class="text-muted-foreground">確定の文字起こし</dt>
      <dd>Qwen-Audio-3.1-ASR-Flash</dd>
      <dt class="text-muted-foreground">途中の文字起こし</dt>
      <dd>Qwen-Audio-3.1-ASR-Flash-Streaming</dd>
    </dl>
  </Card.Content>
</Card.Root>

<Card.Root>
  <Card.Header>
    <Card.Title>古い版を断る</Card.Title>
    <Card.Description>
      決めた版より前のアプリには、字幕を始めるときの確かめで「更新が要る」と答えます。0.9.7
      からのアプリは「アプリを更新してください」と出して、サーバーを使わない作り方で字幕を続けます。0.9.6
      以前は更新が要ることを伝えられないので、使う人がいなくなってから決めます。空にすると、どの版も断りません
    </Card.Description>
    <Card.Action>
      {#if s.minVersion}
        <Badge variant="destructive">{s.minVersion} より前を断っている</Badge>
      {:else}
        <Badge variant="secondary">どの版も断っていない</Badge>
      {/if}
    </Card.Action>
  </Card.Header>
  <Card.Content>
    <form
      method="POST"
      action="?/oldest"
      class="flex flex-wrap items-end gap-3"
      use:enhance={({ formData, cancel }) => {
        const min = String(formData.get("minVersion")).trim();
        const ask = min
          ? `${min} より前の版を断ります（版を伝えない 0.9.6 以前も断ります）。よいですか？`
          : "どの版も断らないようにします。よいですか？";
        if (!confirm(ask)) cancel();
        return ({ update }) => update({ reset: false });
      }}
    >
      <div class="grid gap-1.5">
        <Label for="{id}-min">この版より前は断る</Label>
        <Input
          id="{id}-min"
          name="minVersion"
          value={s.minVersion}
          placeholder="0.9.7"
          pattern={"\\d+\\.\\d+\\.\\d+(-[0-9A-Za-z.]+)?"}
          class="w-40"
        />
      </div>
      <Button type="submit" variant="outline">決める</Button>
    </form>
  </Card.Content>
</Card.Root>
