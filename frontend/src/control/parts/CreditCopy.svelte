<script lang="ts">
  import { ui } from "../../lib/locale.svelte";
  import { copy } from "../copy";

  // 配信の概要欄などに載せてもらう 1 行と、コピーのボタン
  import CheckIcon from "@lucide/svelte/icons/check";
  import CopyIcon from "@lucide/svelte/icons/copy";
  import { Button } from "$lib/components/ui/button";
  import { site } from "../../lib/site";
  import { toast } from "svelte-sonner";
  const credit = $derived(`${ui.name} ${site(ui.locale)}`);

  let copied = $state(false);

  async function copyText() {
    try {
      await navigator.clipboard.writeText(credit);
    } catch {
      toast.error(copy.about.copyFailed);
      return;
    }
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }
</script>

<div class="flex items-center gap-1">
  <code class="min-w-0 flex-1 rounded bg-muted px-2 py-1 text-xs wrap-anywhere text-foreground">
    {credit}
  </code>
  <Button variant="ghost" size="icon-sm" aria-label={copy.about.copyCredit} onclick={copyText}>
    {#if copied}<CheckIcon />{:else}<CopyIcon />{/if}
  </Button>
</div>
