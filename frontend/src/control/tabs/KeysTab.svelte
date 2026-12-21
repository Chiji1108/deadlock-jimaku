<script lang="ts">
  import { copy } from "../copy";

  import TrashIcon from "@lucide/svelte/icons/trash-2";
  import Help from "../parts/Help.svelte";
  import ChevronIcon from "@lucide/svelte/icons/chevron-down";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import { Input } from "$lib/components/ui/input";
  import { PROVIDERS } from "../../generated/catalog";
  import type { Provider } from "../../generated/Provider";
  import { providers } from "../../lib/engines";
  import { panel } from "../panel.svelte";
  import UsageTab from "./UsageTab.svelte";

  /** 入れる前に知らないと、保存しても使えないことだけを書く。使い道は「モード」のタブに出ている */
  const NOTES: Partial<Record<Provider, string>> = $derived({
    qwen: copy.keys.qwen,
  });

  let inputs = $state(
    Object.fromEntries(PROVIDERS.map((p) => [p.id, ""])) as Record<Provider, string>,
  );

  /** 今のモードが使う会社と、キーを保存してある会社を上に出す。ほかの会社は、開いたときに出す */
  const used = $derived(providers(panel.view!.running));
  const shown = (id: Provider) => used.includes(id) || panel.view?.keys[id].state !== "missing";
  const main = $derived(PROVIDERS.filter((p) => shown(p.id)));
  const rest = $derived(PROVIDERS.filter((p) => !shown(p.id)));
  const locked = $derived(PROVIDERS.every((p) => panel.view?.keys[p.id].state === "unreadable"));
  let opened = $state(false);

  async function save(provider: Provider, key: string) {
    // 失敗したら貼り直さずにやり直せるよう、入力は残す
    if (await panel.setKey(provider, key)) inputs[provider] = "";
  }
</script>

{#snippet field(p: (typeof PROVIDERS)[number])}
  {@const key = panel.view?.keys[p.id]}
  {@const note = NOTES[p.id]}
  {@const saved = key?.state === "saved"}
  {@const needed = used.includes(p.id)}
  <form
    onsubmit={(e) => {
      e.preventDefault();
      void save(p.id, inputs[p.id]);
    }}
  >
    <Field.Field>
      <div class="flex items-center gap-2">
        <Field.Label for={p.id}>{p.name}</Field.Label>
        {#if needed}<Badge>{copy.keys.used}</Badge>{/if}
        {#if saved}
          <Badge variant="secondary">{copy.keys.stored}</Badge>
        {:else if key?.state === "unreadable"}
          <Badge variant="destructive">{copy.keys.locked}</Badge>
        {:else}
          <Badge variant="outline">{copy.keys.empty}</Badge>
        {/if}
      </div>
      {#if note}<Field.Description>{note}</Field.Description>{/if}
      {#if key?.state === "unreadable"}
        <Field.Description class="text-destructive">
          {copy.keys.error(key.reason)}
        </Field.Description>
      {/if}
      <div class="flex gap-2">
        <Input
          id={p.id}
          type="password"
          autocomplete="off"
          bind:value={inputs[p.id]}
          placeholder={saved ? copy.keys.replace : copy.keys.paste}
        />
        <Button type="submit" disabled={!inputs[p.id]}>{copy.keys.save}</Button>
        {#if saved}
          <Button type="button" variant="outline" onclick={() => save(p.id, "")}
            ><TrashIcon />{copy.keys.delete}</Button
          >
        {/if}
      </div>
    </Field.Field>
  </form>
{/snippet}

<div class="flex flex-col gap-6">
  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.keys.title}<Help>{copy.keys.help}</Help></Card.Title
      >
    </Card.Header>
    <Card.Content>
      {#if locked}
        <div role="status" class="flex flex-col items-start gap-3 text-sm">
          <p class="font-medium">{copy.keys.storage}</p>
          <p class="text-muted-foreground">{copy.keys.unlock}</p>
          <Button size="sm" variant="outline" onclick={panel.refreshSettings}
            >{copy.keys.retry}</Button
          >
        </div>
      {:else}
        <Field.Group>
          {#if main.length === 0}
            <p class="text-sm text-muted-foreground">{copy.keys.free}</p>
          {/if}
          {#each main as p, i (p.id)}
            {#if i > 0}<Field.Separator />{/if}
            {@render field(p)}
          {/each}
          {#if rest.length}
            <Field.Separator />
            <Button
              variant="ghost"
              size="sm"
              class="h-auto max-w-full justify-start self-start py-2 text-left whitespace-normal text-muted-foreground"
              aria-expanded={opened}
              onclick={() => (opened = !opened)}
            >
              <ChevronIcon class={["transition-transform", opened && "rotate-180"]} />
              {copy.keys.others}{rest.map((p) => p.name).join(copy.keys.comma)}{copy.keys.closing}
            </Button>
            {#if opened}
              {#each rest as p (p.id)}
                <Field.Separator />
                {@render field(p)}
              {/each}
            {/if}
          {/if}
        </Field.Group>
      {/if}
    </Card.Content>
  </Card.Root>
  <!-- 上の帯の「起動してからの料金」から、ここへ送る（`panel.show`） -->
  <div id="usage" class="scroll-mt-6"><UsageTab /></div>
</div>
