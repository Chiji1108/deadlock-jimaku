<script lang="ts">
  import "./layout.css";
  import { refreshAll } from "$app/navigation";
  import { page } from "$app/state";
  import { Badge } from "#lib/components/ui/badge/index.ts";
  import type { LayoutProps } from "./$types";

  let { data, children }: LayoutProps = $props();

  const tabs = [
    { href: "/", label: "概要" },
    { href: "/models", label: "モデル" },
    { href: "/keys", label: "キー" },
    { href: "/users", label: "利用者" },
    { href: "/words", label: "用語" },
    { href: "/versions", label: "アプリの版" },
  ];
  /** 断られた変更（フォームの失敗）の理由 */
  const refusals: Record<string, string> = {
    invalid: "値が読めないので、変えませんでした",
    notFound: "相手が見つかりません（消されたのかもしれません）",
    noKey: "その会社のキーがないので、替えられません。「キー」のタブで足してください",
  };
  const refused = $derived(refusals[page.form?.refused]);

  // 開いたままでも、1 分ごとに読み直す
  $effect(() => {
    const timer = setInterval(() => void refreshAll(), 60_000);
    return () => clearInterval(timer);
  });
</script>

<svelte:head><title>Deadlock字幕 管理</title></svelte:head>

<div class="sticky top-0 z-10 border-b bg-background/90 backdrop-blur">
  <div class="mx-auto max-w-5xl px-4">
    <header class="flex flex-wrap items-center gap-3 pt-4">
      <h1 class="font-semibold">Deadlock字幕 管理</h1>
      {#if data.summary.closed}
        <Badge variant="destructive">ベータ停止中</Badge>
      {:else}
        <Badge variant="outline">ベータ受付中</Badge>
      {/if}
      <span class="ml-auto text-xs text-muted-foreground">{data.email}</span>
    </header>
    <nav class="mt-2 flex gap-1 overflow-x-auto">
      {#each tabs as tab (tab.href)}
        {@const current = page.url.pathname === tab.href}
        <a
          href={tab.href}
          aria-current={current ? "page" : undefined}
          class="-mb-px border-b-2 border-transparent px-3 py-2 text-sm whitespace-nowrap text-muted-foreground hover:text-foreground aria-[current]:border-primary aria-[current]:font-semibold aria-[current]:text-foreground"
        >
          {tab.label}
        </a>
      {/each}
    </nav>
  </div>
</div>

<main class="mx-auto grid max-w-5xl gap-4 px-4 pt-5 pb-16">
  {#if refused}
    <p role="alert" class="rounded-lg border border-destructive px-4 py-2 text-sm text-destructive">
      {refused}
    </p>
  {/if}
  {@render children()}
</main>
