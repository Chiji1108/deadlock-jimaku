<script lang="ts">
  // デッドロックモードのスイッチ。ホーム（配信のたびに切り替える）と「用語」のタブ（切ると中身がまるごと効かなくなる）に、同じものを出す
  import * as Card from "$lib/components/ui/card";
  import { Label } from "$lib/components/ui/label";
  import { Switch } from "$lib/components/ui/switch";
  import { panel } from "../panel.svelte";
  import DeadlockModeDialog from "./DeadlockModeDialog.svelte";

  const id = $props.id();
</script>

<Card.Root>
  <Card.Header>
    <Card.Title><Label for={id}>デッドロックモード</Label></Card.Title>
    <Card.Description>
      ヒーロー・スキル・アイテムを強調し、アイテム説明を出します。雑談の配信ではオフにします
      <DeadlockModeDialog />
    </Card.Description>
    <Card.Action>
      <Switch
        {id}
        checked={panel.settings!.deadlockMode}
        onCheckedChange={(v) => panel.update({ deadlockMode: v })}
      />
    </Card.Action>
  </Card.Header>
</Card.Root>
