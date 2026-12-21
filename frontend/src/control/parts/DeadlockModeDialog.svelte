<script lang="ts">
  import { copy } from "../copy";

  import * as Dialog from "$lib/components/ui/dialog";
  import CircleQuestionMarkIcon from "@lucide/svelte/icons/circle-question-mark";

  const ROWS = $derived([
    { label: copy.glossary.transcription, on: copy.glossary.hintOn, off: copy.glossary.hintOff },
    { label: copy.glossary.highlights, on: copy.glossary.entities, off: copy.glossary.none },
    { label: copy.glossary.items, on: copy.glossary.shown, off: copy.glossary.hidden },
    { label: copy.glossary.translation, on: copy.glossary.official, off: copy.glossary.normal },
  ]);
</script>

<Dialog.Root>
  <Dialog.Trigger
    aria-label={copy.glossary.more}
    title={copy.glossary.more}
    class="inline-flex size-5 shrink-0 items-center justify-center rounded-full align-middle text-muted-foreground hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none"
  >
    <CircleQuestionMarkIcon class="size-4" />
  </Dialog.Trigger>
  <Dialog.Content class="max-h-[calc(100dvh-2rem)] overflow-y-auto sm:max-w-xl">
    <Dialog.Header>
      <Dialog.Title>{copy.glossary.deadlock}</Dialog.Title>
      <Dialog.Description>{copy.glossary.restart}</Dialog.Description>
    </Dialog.Header>
    <dl class="divide-y sm:hidden">
      {#each ROWS as row (row.label)}
        <div class="py-3 first:pt-0 last:pb-0">
          <dt class="mb-1 font-semibold">{row.label}</dt>
          {#each [[copy.glossary.on, row.on], [copy.glossary.off, row.off]] as [label, value] (label)}
            <dd class="grid grid-cols-[3rem_1fr] gap-1 text-sm">
              <span class="text-muted-foreground">{label}</span><span>{value}</span>
            </dd>
          {/each}
        </div>
      {/each}
    </dl>
    <table class="hidden w-full text-sm sm:table">
      <thead>
        <tr class="border-b text-left">
          <th scope="col"><span class="sr-only">{copy.glossary.feature}</span></th>
          <th scope="col" class="py-2 pr-3 font-medium">{copy.glossary.on}</th>
          <th scope="col" class="py-2 font-medium">{copy.glossary.off}</th>
        </tr>
      </thead>
      <tbody>
        {#each ROWS as row (row.label)}
          <tr class="border-b last:border-0">
            <th
              scope="row"
              class="py-2 pr-3 text-left font-normal whitespace-nowrap text-muted-foreground"
            >
              {row.label}
            </th>
            <td class="py-2 pr-3">{row.on}</td>
            <td class="py-2">{row.off}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </Dialog.Content>
</Dialog.Root>
