<script lang="ts">
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import { panel } from "../panel.svelte";

  let {
    label,
    value,
    onchange,
    follow,
  }: {
    label: string;
    value?: string | null;
    onchange: (code: string) => Promise<unknown>;
    /** 空文字を選んだときは話す言語に追従する。 */
    follow?: string;
  } = $props();

  async function select(event: Event & { currentTarget: HTMLSelectElement }) {
    const input = event.currentTarget;
    const chosen = input.value;
    await onchange(chosen);
    if (input.value === chosen) input.value = value ?? "";
  }
</script>

<span class="relative block min-w-0">
  <select class="studio-select" aria-label={label} value={value ?? ""} onchange={select}>
    {#if follow}<option value="">{follow}</option>{/if}
    {#each panel.languages as code (code)}
      <option value={code}>{panel.label(code)}</option>
    {/each}
  </select>
  <ChevronDownIcon
    class="pointer-events-none absolute top-1/2 right-2.5 size-4 -translate-y-1/2 text-muted-foreground"
  />
</span>
