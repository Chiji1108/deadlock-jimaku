<script lang="ts">
  import { enhance } from "$app/forms";
  import { Badge } from "#lib/components/ui/badge/index.ts";
  import { Button } from "#lib/components/ui/button/index.ts";
  import * as Card from "#lib/components/ui/card/index.ts";
  import * as NativeSelect from "#lib/components/ui/native-select/index.ts";
  import { each, usd } from "#lib/format.ts";
  import { byModel } from "#lib/spend.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const costs = $derived(byModel(data.spend));
</script>

<p class="text-xs text-muted-foreground">
  アプリは「何をしてほしいか」だけを送り、モデルはここで決めます。替えると、次の要求から効きます（アプリの更新は要りません）。止めた仕事は、その工程だけ断ります（アプリは、ほかの工程を続けます）。古い口を使う版（0.9.9
  まで）には効きません。0.10.0 のアプリは、読みも「用語を選ぶ」のモデルに頼みます
</p>

<div class="grid grid-cols-[repeat(auto-fit,minmax(340px,1fr))] gap-3">
  {#each data.tasks as task (task.name)}
    {@const cost = costs.find((row) => row.task === task.name && row.model === task.model)}
    <Card.Root>
      <Card.Header>
        <Card.Title>{task.label}</Card.Title>
        <Card.Action>
          {#if !task.enabled}
            <Badge variant="destructive">止めている</Badge>
          {:else if task.keyed}
            <Badge variant="outline">動かしている</Badge>
          {:else}
            <Badge variant="destructive">キーがないので頼めない</Badge>
          {/if}
        </Card.Action>
      </Card.Header>
      <Card.Content class="grid gap-3">
        <form
          method="POST"
          action="?/model"
          use:enhance={({ formElement }) =>
            async ({ result, update }) => {
              await update();
              // 断られたら、選択欄を今のモデルに戻す
              if (result.type === "failure") formElement.model.value = task.model;
            }}
        >
          <input type="hidden" name="task" value={task.name} />
          <NativeSelect.Root
            name="model"
            value={task.model}
            class="w-full"
            aria-label="{task.label}のモデル"
            onchange={(e) => e.currentTarget.form?.requestSubmit()}
          >
            {#each task.models as model (model.id)}
              <NativeSelect.Option
                value={model.id}
                disabled={!model.keyed && model.id !== task.model}
              >
                {model.label}{model.keyed ? "" : "（キーがない）"}
              </NativeSelect.Option>
            {/each}
          </NativeSelect.Root>
        </form>
        <div class="flex items-center justify-between gap-2">
          <span class="text-xs text-muted-foreground">
            {cost
              ? `この ${data.days} 日 ${usd(cost.usd)}・1 回 ${each(cost.usd, cost.count)}`
              : "このモデルの記録はまだありません"}
          </span>
          <form method="POST" action="?/enabled" use:enhance>
            <input type="hidden" name="task" value={task.name} />
            <input type="hidden" name="enabled" value={String(!task.enabled)} />
            <Button type="submit" variant="outline" size="sm"
              >{task.enabled ? "止める" : "動かす"}</Button
            >
          </form>
        </div>
      </Card.Content>
    </Card.Root>
  {/each}
</div>
