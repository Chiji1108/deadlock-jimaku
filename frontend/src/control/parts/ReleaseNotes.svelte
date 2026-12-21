<script lang="ts">
  // 版ごとの更新の内容（マークダウン）。1 つの版だけなら、版の見出しは出さない
  import { copy } from "../copy";
  import type { Release } from "../../lib/changelog";

  let { releases }: { releases: Release[] } = $props();
</script>

{#await import("@humanspeak/svelte-markdown")}
  <p class="text-sm text-muted-foreground">{copy.about.loading}</p>
{:then { default: SvelteMarkdown }}
  <div class="flex flex-col gap-4 text-sm">
    {#each releases as release (release.version)}
      <section class="flex flex-col gap-2">
        {#if releases.length > 1}
          <h3 class="font-medium tabular-nums">v{release.version}</h3>
        {/if}
        <div class="flex flex-col gap-3 text-muted-foreground">
          <SvelteMarkdown source={release.body}>
            {#snippet list({ ordered, children })}
              <svelte:element
                this={ordered ? "ol" : "ul"}
                class={["flex flex-col gap-2 pl-5", ordered ? "list-decimal" : "list-disc"]}
              >
                {@render children?.()}
              </svelte:element>
            {/snippet}
            {#snippet link({ href, children })}
              <a {href} class="underline" target="_blank" rel="noreferrer">{@render children?.()}</a
              >
            {/snippet}
            <!-- 押すと、元の大きさで開く -->
            {#snippet image({ href, text })}
              <a {href} target="_blank" rel="noreferrer">
                <img src={href} alt={text} class="w-full rounded-lg border" />
              </a>
            {/snippet}
          </SvelteMarkdown>
        </div>
      </section>
    {/each}
  </div>
{:catch}
  {#each releases as release (release.version)}
    <section class="text-sm whitespace-pre-line">{release.body}</section>
  {/each}
{/await}
