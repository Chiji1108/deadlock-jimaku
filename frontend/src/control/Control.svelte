<script lang="ts">
  import BookAIcon from "@lucide/svelte/icons/book-a";
  import CaptionsIcon from "@lucide/svelte/icons/captions";
  import ChartColumnIcon from "@lucide/svelte/icons/chart-column";
  import CheckIcon from "@lucide/svelte/icons/check";
  import CircleAlertIcon from "@lucide/svelte/icons/circle-alert";
  import HouseIcon from "@lucide/svelte/icons/house";
  import KeyRoundIcon from "@lucide/svelte/icons/key-round";
  import MicIcon from "@lucide/svelte/icons/mic";
  import PackageIcon from "@lucide/svelte/icons/package";
  import ShoppingCartIcon from "@lucide/svelte/icons/shopping-cart";
  import SquareIcon from "@lucide/svelte/icons/square";
  import TrophyIcon from "@lucide/svelte/icons/trophy";
  import UserRoundIcon from "@lucide/svelte/icons/user-round";
  import WorkflowIcon from "@lucide/svelte/icons/workflow";
  import { ModeWatcher } from "mode-watcher";
  import { onMount, untrack, type Component } from "svelte";
  import type { Overlay } from "../generated/Overlay";
  import * as Alert from "$lib/components/ui/alert";
  import { Button } from "$lib/components/ui/button";
  import { Toaster } from "$lib/components/ui/sonner";
  import * as Tabs from "$lib/components/ui/tabs";
  import AboutDialog from "./parts/AboutDialog.svelte";
  import BetaDialog from "./parts/BetaDialog.svelte";
  import UpdateNotice from "./parts/UpdateNotice.svelte";
  import MicAlerts from "./parts/MicAlerts.svelte";
  import WhatsNew from "./parts/WhatsNew.svelte";
  import { STATUS_DOTS, fallbackText, panel, transcriptionErrorText } from "./panel.svelte";
  import { total, unpriced, usd } from "./usage";
  import AudioTab from "./tabs/AudioTab.svelte";
  import HomeTab from "./tabs/HomeTab.svelte";
  import DisplayTab from "./tabs/DisplayTab.svelte";
  import EnginesTab from "./tabs/EnginesTab.svelte";
  import PeopleTab from "./tabs/PeopleTab.svelte";
  import PurchasesTab from "./tabs/PurchasesTab.svelte";
  import ItemsTab from "./tabs/ItemsTab.svelte";
  import KeysTab from "./tabs/KeysTab.svelte";
  import RankTab from "./tabs/RankTab.svelte";
  import StatsTab from "./tabs/StatsTab.svelte";
  import WordsTab from "./tabs/WordsTab.svelte";
  import { ENTER_KEYS, keyNames } from "../lib/engines";

  onMount(() => panel.start());

  const s = $derived(panel.settings);
  /** 中身の欄（広い画面ではここだけがスクロールする） */
  let content = $state<HTMLElement>();

  const TABS: {
    value: string;
    label: string;
    icon: typeof HouseIcon;
    page: Component;
    heading?: string;
    wide?: boolean;
    /** OBS に置くオーバーレイのタブなら、その種類 */
    overlay?: Overlay;
  }[] = [
    { value: "home", label: "ホーム", icon: HouseIcon, page: HomeTab, wide: true },
    {
      value: "audio",
      label: "マイク",
      icon: MicIcon,
      page: AudioTab,
      heading: "字幕の作り方",
    },
    { value: "engines", label: "モード", icon: WorkflowIcon, page: EnginesTab },
    { value: "people", label: "プロフィール", icon: UserRoundIcon, page: PeopleTab, wide: true },
    { value: "words", label: "用語", icon: BookAIcon, page: WordsTab },
    {
      value: "display",
      label: "字幕",
      icon: CaptionsIcon,
      page: DisplayTab,
      heading: "オーバーレイ",
      wide: true,
      overlay: "subtitles",
    },
    {
      value: "items",
      label: "アイテム説明",
      icon: PackageIcon,
      page: ItemsTab,
      wide: true,
      overlay: "items",
    },
    {
      value: "rank",
      label: "ランク",
      icon: TrophyIcon,
      page: RankTab,
      wide: true,
      overlay: "rank",
    },
    {
      value: "purchases",
      label: "買ったアイテム",
      icon: ShoppingCartIcon,
      page: PurchasesTab,
      wide: true,
      overlay: "purchases",
    },
    { value: "stats", label: "統計", icon: ChartColumnIcon, page: StatsTab, heading: "" },
    // 自分の API キーを使う人だけが開く。料金も同じタブに置く
    { value: "keys", label: "API キーと料金", icon: KeyRoundIcon, page: KeysTab },
  ];
  /** 見本のあるタブ（ホーム、プロフィール、オーバーレイ）は 2 列に並べるので広く取る。ほかは読みやすい幅に留める */
  const pageWidth = $derived(
    TABS.find((t) => t.value === panel.tab)?.wide ? "max-w-6xl" : "max-w-3xl",
  );

  // タブを変えたら（サイドバーからでも、注意のリンクからでも）先頭から見せる。
  // 料金へのリンクだけは、タブの中の料金の欄まで送る
  $effect(() => {
    void panel.tab;
    // 送り先は読むだけで、この処理をやり直すきっかけにしない（消したときに、先頭へ戻さない）
    untrack(() => {
      const target = panel.anchor && document.getElementById(panel.anchor);
      panel.anchor = undefined;
      if (target) return target.scrollIntoView({ block: "start" });
      content?.scrollTo({ top: 0 });
      window.scrollTo({ top: 0 });
    });
  });

  const status = $derived(panel.status);
  /** 「日本語 → 英語、ロシア語」。翻訳先がなければ、話す言語だけ */
  const languages = $derived(
    s &&
      [panel.label(s.micLanguage), s.translateTo.map(panel.label).join("、")]
        .filter(Boolean)
        .join(" → "),
  );
  /** 狭いときの形。翻訳先は 1 つ目だけ出し、残りは数にする（「日本語 → 英語 ほか 1」） */
  const languagesShort = $derived.by(() => {
    if (!s || s.translateTo.length < 2) return languages;
    const [first, ...rest] = s.translateTo;
    return `${panel.label(s.micLanguage)} → ${panel.label(first!)} ほか ${rest.length}`;
  });
</script>

<ModeWatcher />
<Toaster richColors position="bottom-right" />

<div class="flex h-screen flex-col bg-background text-foreground">
  <header class="sticky top-0 z-10 shrink-0 border-b bg-background/80 backdrop-blur">
    <!-- 狭いときはボタンを次の行に回す -->
    <div class="flex flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3">
      <!-- 名前はウィンドウ（OBS ならドックのタブ）に出ているので、状態と今回の料金を置く -->
      <h1 class="sr-only">Deadlock字幕</h1>
      <div class="flex min-w-40 flex-1 flex-col gap-0.5">
        <p class="flex items-center gap-2 text-sm font-medium">
          <span class="size-2 shrink-0 rounded-full {STATUS_DOTS[status.tone]}"></span>
          {status.label}
        </p>
        <!-- 2 行目に、何語から何語へ訳すかと、今回の料金を並べる（狭いときは、料金が次の行に回る） -->
        <div class="flex flex-wrap gap-x-3 text-xs text-muted-foreground">
          <!-- 言語を選ぶ所（「字幕」）と、その結果が出る所（「プロフィール」「用語」の名前の欄）が別のタブなので、いつも見える所に出す。
               狭いときは、翻訳先の 2 つ目からを数にする（全部の名前は入りきらない） -->
          {#if languages}
            <button
              class="min-w-0 truncate hover:text-foreground hover:underline"
              aria-label="話す言語と翻訳先: {languages}（「字幕」のタブで選ぶ）"
              onclick={() => (panel.tab = "display")}
            >
              <span class="sm:hidden">{languagesShort}</span>
              <span class="max-sm:hidden">{languages}</span>
            </button>
          {/if}
          <!-- 料金は、自分で払う分があるときだけ出す（無料のモードや、コードで使うだけなら、増えていく額を見せない） -->
          {#if s && panel.pays && panel.server === "open" && panel.usage}
            <button
              class="tabular-nums hover:text-foreground hover:underline"
              onclick={() => panel.show("keys", "usage")}
            >
              起動してからの料金 {usd(total(panel.usage.session))}{unpriced(panel.usage.session)
                ? " ＋α"
                : ""}
            </button>
          {/if}
        </div>
      </div>
      <!-- 設定は変えたらすぐ保存する。保存できたことを、少しの間だけ出す -->
      {#if panel.now - panel.savedAt < 2000}
        <p class="flex items-center gap-1 text-xs text-muted-foreground" role="status">
          <CheckIcon class="size-3.5" />保存しました
        </p>
      {/if}
      {#if s}
        {#if s.transcriptionEnabled}
          <Button variant="outline" onclick={() => panel.setTranscription(false)}>
            <SquareIcon />字幕を止める
          </Button>
        {:else}
          <!-- ボタンはいつも同じ所に置く。鍵が足りないときは押せず、下の注意が入れ方を案内する -->
          <Button disabled={panel.needsKey} onclick={() => panel.setTranscription(true)}>
            <MicIcon />字幕を始める
          </Button>
        {/if}
      {/if}
    </div>
  </header>

  {#if s}
    <WhatsNew />
    <!-- 「おすすめ」は、どのタブからも選べる（モードのタブ、マイクの提案、更新の知らせ） -->
    <BetaDialog />
    <Tabs.Root bind:value={panel.tab} orientation="vertical" class="min-h-0 flex-1 gap-0">
      <!-- サイドバーは高さいっぱいに伸ばし、入りきらなければサイドバーだけスクロールする。
           狭いとき（OBS のドックや、細くしたウィンドウ）は、アイコンだけの細い帯にする（名前は title で出す）。
           開け閉めのボタンは置かない（幅で決まるので、畳んだまま忘れない） -->
      <div
        class="flex w-14 shrink-0 flex-col overflow-y-auto border-r bg-muted/30 p-2 md:w-48 md:p-3"
      >
        <Tabs.List class="w-full shrink-0 justify-start gap-1 bg-transparent">
          {#each TABS as t (t.value)}
            <!-- 種類ごとに分ける。広いときは見出し（空なら余白だけ）、狭いときは線 -->
            {#if t.heading !== undefined}
              <p
                role="presentation"
                class="hidden self-stretch px-[15px] pt-3 text-xs text-muted-foreground md:block"
              >
                {t.heading}
              </p>
              <span role="presentation" class="my-1 h-px self-stretch bg-border md:hidden"></span>
            {/if}
            <Tabs.Trigger
              value={t.value}
              title={t.label}
              aria-label={t.label}
              class="h-9 flex-none px-0 group-data-vertical/tabs:justify-center md:px-3 md:group-data-vertical/tabs:justify-start"
            >
              <!-- OBS につながっているオーバーレイには、緑の丸を付ける（何が配信に出ているかが、どのタブからも分かる）。
                   狭いときはアイコンの右上に、広いときは名前の右に置く -->
              <span class="relative flex">
                <t.icon />
                {#if t.overlay && panel.obs.includes(t.overlay)}
                  <span
                    class="absolute -top-0.5 -right-0.5 size-1.5 rounded-full bg-emerald-500 md:hidden"
                  ></span>
                {/if}
              </span>
              <span class="hidden md:inline">{t.label}</span>
              {#if t.overlay && panel.obs.includes(t.overlay)}
                <span
                  class="ml-auto hidden size-2 shrink-0 rounded-full bg-emerald-500 md:block"
                  role="img"
                  aria-label="OBS に表示中"
                  title="OBS に表示中"
                ></span>
              {/if}
            </Tabs.Trigger>
          {/each}
        </Tabs.List>
        <!-- 不具合の報告や、更新できたかの確認に使う。狭いときはページの一番下に出す -->
        <div class="mt-auto hidden self-start px-[15px] pt-3 tabular-nums md:block">
          <AboutDialog />
        </div>
      </div>
      <main bind:this={content} class="min-w-0 flex-1 overflow-y-auto">
        <div class="mx-auto flex {pageWidth} flex-col gap-4 px-4 py-6">
          <!-- 狭いときはタブがアイコンだけなので、開いているタブの名前を出す -->
          <h2 class="text-lg font-semibold md:hidden">
            {TABS.find((t) => t.value === panel.tab)?.label}
          </h2>
          <UpdateNotice />
          {#if panel.view?.fallback}
            {@const ownKeys = panel.view.continuesWith === "ownKeys"}
            <Alert.Root>
              <CircleAlertIcon />
              <Alert.Title
                >{ownKeys
                  ? "自分の API キーで続けています"
                  : "Chrome の作り方で続けています"}</Alert.Title
              >
              <Alert.Description>{fallbackText(panel.view.fallback, ownKeys)}</Alert.Description>
            </Alert.Root>
          {/if}
          {#if panel.view?.unsaved}
            <Alert.Root variant="destructive">
              <CircleAlertIcon />
              <Alert.Title>設定を保存できません</Alert.Title>
              <Alert.Description>
                設定ファイルを読めないため、変更は保存されません（{panel.view.unsaved}）
              </Alert.Description>
            </Alert.Root>
          {/if}
          <!-- ホームで「はじめかた」が同じ案内を出している間は、重ねない -->
          {#if panel.needsKey && !s.transcriptionEnabled && (s.onboardingClosed || panel.tab !== "home")}
            <Alert.Root>
              <KeyRoundIcon />
              <Alert.Title>このモードには {keyNames(panel.missingKeys)}が要ります</Alert.Title>
              <Alert.Description class="flex flex-wrap gap-2 pt-1">
                <Button size="sm" onclick={() => (panel.tab = "keys")}>{ENTER_KEYS}</Button>
                <Button size="sm" variant="outline" onclick={panel.startWithChrome}>
                  無料の Chrome モードで始める
                </Button>
              </Alert.Description>
            </Alert.Root>
          {/if}
          <!-- ホームでは、状態の帯が同じことを出す -->
          {#if s.transcriptionEnabled && panel.transcriptionError && panel.tab !== "home"}
            <Alert.Root variant="destructive">
              <CircleAlertIcon />
              <Alert.Title>字幕が止まっています</Alert.Title>
              <Alert.Description>
                {transcriptionErrorText(
                  panel.transcriptionError,
                )}。直したら「字幕を止める」→「字幕を始める」で始め直してください
              </Alert.Description>
            </Alert.Root>
          {/if}
          <MicAlerts />

          {#each TABS as t (t.value)}
            <Tabs.Content value={t.value}><t.page /></Tabs.Content>
          {/each}
          <div class="tabular-nums md:hidden">
            <AboutDialog />
          </div>
        </div>
      </main>
    </Tabs.Root>
  {/if}
</div>
