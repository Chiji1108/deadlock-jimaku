<script lang="ts">
  import { copy } from "../copy";

  // ゲームの画面をどこから読むか（DESIGN.md 18.8）。この PC の Deadlock のウィンドウ（Windows だけ）か、OBS のソース。
  // ゲーム用と配信用の PC を分けている人は、ゲームの画面がキャプチャーボードから OBS に入っているので、OBS からもらう
  import RefreshIcon from "@lucide/svelte/icons/refresh-cw";
  import TrashIcon from "@lucide/svelte/icons/trash-2";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import { Input } from "$lib/components/ui/input";
  import * as Select from "$lib/components/ui/select";
  import { Switch } from "$lib/components/ui/switch";
  import type { ScreenStatus } from "../../generated/ScreenStatus";
  import { api } from "../../lib/api";
  import { obsProblem } from "../status";
  import { panel } from "../panel.svelte";
  import Help from "./Help.svelte";

  const c = $derived(panel.settings!.purchaseCards);
  /** この PC の Deadlock のウィンドウを読める（Windows）。読めない OS では、いつも OBS から読む */
  const readsWindow = $derived(panel.view!.readsWindow);
  const fromObs = $derived(c.fromObs || !readsWindow);
  const saved = $derived(panel.view!.keys.obs.state === "saved");

  let password = $state("");
  let inputs = $state<string[]>([]);
  /** ソースの一覧を取れない理由 */
  let problem = $state<ScreenStatus>();
  /** 一覧にないもの（OBS で名前を変えた、消した）も、選んだままなら見せる */
  const choices = $derived(
    c.obsInput && !inputs.includes(c.obsInput) ? [c.obsInput, ...inputs] : inputs,
  );

  async function load() {
    const listed = await api.obsInputs();
    [inputs, problem] = "Ok" in listed ? [listed.Ok, undefined] : [[], listed.Err];
  }

  // OBS から読むことにしたときと、ポートを変えたときに、ソースの一覧を取り直す（ほかの設定を変えたときは取り直さない）
  const port = $derived(c.obsPort);
  $effect(() => {
    if (fromObs && port) void load();
  });

  async function savePassword(value: string) {
    // 失敗したら入れ直さずにやり直せるよう、入力は残す
    if (await panel.setObsPassword(value)) password = "";
    await load();
  }
</script>

<Card.Root>
  <Card.Header>
    <Card.Title class="flex items-center gap-1.5"
      >{copy.obs.dualPc}<Help>{copy.obs.dualHelp}</Help></Card.Title
    >
    <!-- 見出しは、設定の名前（「読む画面」）ではなく、誰に向けたものかにする。ほかの人は、このカードを読み飛ばせる -->
    <Card.Description>
      {copy.obs.captureHelp}
    </Card.Description>
  </Card.Header>
  <Card.Content>
    <Field.Group>
      {#if readsWindow}
        <Field.Field orientation="horizontal">
          <Field.Content>
            <Field.Label for="from-obs">{copy.obs.capture}</Field.Label>
            <Field.Description>
              {copy.obs.localGame}
            </Field.Description>
          </Field.Content>
          <Switch
            id="from-obs"
            checked={c.fromObs}
            onCheckedChange={(fromObs) => panel.update({ purchaseCards: { fromObs } })}
          />
        </Field.Field>
      {/if}
      {#if fromObs}
        <ol class="list-decimal pl-5 text-sm text-muted-foreground">
          <li>
            {copy.obs.enable}
          </li>
          <li>{copy.obs.connection}</li>
          <li>{copy.obs.choose}</li>
        </ol>
        <form
          onsubmit={(e) => {
            e.preventDefault();
            void savePassword(password);
          }}
        >
          <Field.Field>
            <div class="flex items-center gap-2">
              <Field.Label for="obs-password">{copy.obs.password}</Field.Label>
              {#if saved}
                <Badge variant="secondary">{copy.obs.stored}</Badge>
              {:else}
                <Badge variant="outline">{copy.obs.empty}</Badge>
              {/if}
            </div>
            <Field.Description>
              {copy.obs.storage}
            </Field.Description>
            <div class="flex gap-2">
              <Input
                id="obs-password"
                type="password"
                autocomplete="off"
                bind:value={password}
                placeholder={saved ? copy.obs.replace : copy.obs.paste}
              />
              <Button type="submit" disabled={!password}>{copy.obs.save}</Button>
              {#if saved}
                <Button type="button" variant="outline" onclick={() => savePassword("")}
                  ><TrashIcon />{copy.obs.remove}</Button
                >
              {/if}
            </div>
          </Field.Field>
        </form>
        <Field.Field>
          <Field.Label for="obs-port">{copy.obs.port}<Help>{copy.obs.portHint}</Help></Field.Label>
          <Input
            id="obs-port"
            type="number"
            min="1"
            max="65535"
            class="w-28"
            value={c.obsPort}
            onchange={(e) => {
              const port = Number(e.currentTarget.value);
              if (Number.isInteger(port) && port >= 1 && port <= 65535)
                void panel.update({ purchaseCards: { obsPort: port } });
              else e.currentTarget.value = String(c.obsPort);
            }}
          />
        </Field.Field>
        <Field.Field>
          <Field.Label>{copy.obs.source}</Field.Label>
          <div class="flex flex-wrap gap-2">
            <Select.Root
              type="single"
              value={c.obsInput}
              onValueChange={(v) => panel.update({ purchaseCards: { obsInput: v } })}
            >
              <Select.Trigger
                aria-label={copy.obs.source}
                class="max-w-full min-w-32 flex-1"
                disabled={choices.length === 0}
              >
                <span class="truncate">{c.obsInput || copy.obs.select}</span>
              </Select.Trigger>
              <Select.Content>
                {#each choices as name (name)}
                  <Select.Item value={name}>{name}</Select.Item>
                {/each}
              </Select.Content>
            </Select.Root>
            <Button type="button" variant="outline" onclick={load}
              ><RefreshIcon />{copy.obs.refresh}</Button
            >
          </div>
          {#if problem}
            <Field.Description class="text-destructive">{obsProblem(problem)}</Field.Description>
          {/if}
        </Field.Field>
      {/if}
    </Field.Group>
  </Card.Content>
</Card.Root>
