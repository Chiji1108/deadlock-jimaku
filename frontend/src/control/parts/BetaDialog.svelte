<script lang="ts">
  import CircleAlertIcon from "@lucide/svelte/icons/circle-alert";
  import KeyRoundIcon from "@lucide/svelte/icons/key-round";
  import * as Alert from "$lib/components/ui/alert";
  import { ui } from "../../lib/locale.svelte";
  import { copy } from "../copy";

  // 無料ベータを有効にする前の同意（DESIGN.md 17.2）。音声と文字の送り先が変わるので、変える前に聞く
  import { providers, usesChrome, usesServer } from "../../lib/engines";
  import { site } from "../../lib/site";
  import { panel } from "../panel.svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import CreditCopy from "./CreditCopy.svelte";

  const missing = $derived(
    panel.view?.keys.beta.state === "missing" && usesServer(panel.view.settings.engines),
  );
  const locked = $derived(panel.view?.keys.beta.state === "unreadable");
  /** 選ぼうとしている作り方に、サーバーのほかに要る会社のキー（「クラウド」の途中の字幕の Qwen など） */
  const keys = $derived(panel.betaOffer ? providers(panel.betaOffer) : []);
  /** 断られても Chrome の作り方で続けられる（途中の字幕が Chrome のときだけ。core の `Store::fall_back`） */
  const continues = $derived(!panel.betaOffer || usesChrome(panel.betaOffer));
</script>

{#snippet conditions()}
  <ul class="flex list-disc flex-col gap-2 pl-5">
    {#if keys.length}
      <li>
        {copy.beta.otherKeys(copy.engines.keyNames(keys))}
      </li>
    {:else}
      <li>{copy.beta.free}</li>
    {/if}
    <li>
      {copy.beta.limits}
      {continues ? copy.beta.fallback : copy.beta.paid}
    </li>
    <li>
      {copy.beta.data}<a
        class="underline"
        href={`${site(ui.locale)}/privacy`}
        target="_blank"
        rel="noreferrer">{copy.beta.privacy}</a
      >{copy.beta.period}
    </li>
  </ul>
{/snippet}

<ConfirmDialog
  bind:open={
    () => !!panel.betaOffer,
    (open) => {
      if (!open) panel.dismissBeta();
    }
  }
  title={locked ? copy.keys.storage : copy.beta.title}
  action={locked ? copy.keys.retry : panel.betaProblem ? copy.beta.retry : copy.beta.enable}
  onconfirm={panel.acceptBeta}
>
  {#if locked}
    <p role="alert">{copy.beta.storage}</p>
    <p>{copy.keys.unlock}</p>
  {:else}
    {#if missing}
      <Alert.Root class="bg-muted/60">
        <KeyRoundIcon />
        <Alert.Title>{copy.beta.missingTitle}</Alert.Title>
        <Alert.Description>{copy.beta.missing}</Alert.Description>
      </Alert.Root>
    {/if}
    {#if panel.betaProblem}
      <Alert.Root variant="destructive">
        <CircleAlertIcon />
        <Alert.Title>{copy.beta.failed}</Alert.Title>
        <Alert.Description>{panel.betaProblem}</Alert.Description>
      </Alert.Root>
      <details>
        <summary class="cursor-pointer py-1 font-medium text-foreground"
          >{copy.beta.details}</summary
        >
        {@render conditions()}
      </details>
    {:else}
      {@render conditions()}
      {#if !missing}
        <div class="mt-2 flex flex-col gap-2 rounded-lg border p-3">
          <p>{copy.beta.credit}</p>
          <CreditCopy />
        </div>
      {/if}
    {/if}
  {/if}
</ConfirmDialog>
