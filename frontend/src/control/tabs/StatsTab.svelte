<script lang="ts">
  import { ui } from "../../lib/locale.svelte";
  import { copy } from "../copy";

  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  // 「統計」のタブ。字幕を始めてから止めるまでを 1 回として、確定した字幕から数えた、
  // 字幕を出していた時間、喋った量と、よく呼んだヒーロー・アイテム・スキル。
  // 上から、前回（出している間は今回）、今週・今月・ぜんぶの合計、日ごとの草、時間帯の表、回ごとの一覧。
  // 数だけをこの PC に保存する（文そのものは残さない）
  import ConfirmDialog from "../parts/ConfirmDialog.svelte";
  import Help from "../parts/Help.svelte";
  import ChevronRightIcon from "@lucide/svelte/icons/chevron-right";
  import TrashIcon from "@lucide/svelte/icons/trash-2";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as ToggleGroup from "$lib/components/ui/toggle-group";
  import type { Session } from "../../generated/Session";
  import type { Totals } from "../../generated/Totals";
  import StatsGrass from "../parts/StatsGrass.svelte";
  import StatsHours from "../parts/StatsHours.svelte";
  import StatsNames from "../parts/StatsNames.svelte";
  import { count, hoursAndMinutes } from "../parts/stats";
  import { panel } from "../panel.svelte";

  const stats = $derived(panel.stats);
  /** 新しい順に、この窓が頼んだ数まで（「もっと見る」で増える。数を決めて送るのは core） */
  const sessions = $derived(stats?.sessions ?? []);
  /** 消すかを確かめている回 */
  let forgetting = $state<Session>();
  let confirmingSession = $state(false);
  let confirmingAll = $state(false);

  const PERIODS = $derived([
    { value: "week", label: copy.stats.week },
    { value: "month", label: copy.stats.month },
    { value: "all", label: copy.stats.all },
  ] as const);
  type Period = (typeof PERIODS)[number]["value"];
  let period = $state<Period>("week");
  const totals = $derived(stats?.[period]);
  const live = $derived(stats?.sessions.find((s) => s.live));
  /** 一番新しい回。出している間は、その回 */
  const last = $derived(stats?.sessions[0]);
  /** 今出している回は、最後に字幕が確定したところまでしか数えていないので、今までを足す */
  const duration = $derived(
    totals
      ? totals.durationMs +
          (live && live.startedAt >= totals.since ? Math.max(0, panel.now - live.endedAt) : 0)
      : 0,
  );
  /** 草は、今週の月曜から 52 週前の月曜から */
  const grassSince = $derived.by(() => {
    if (!stats) return 0;
    const monday = new Date(stats.week.since);
    return new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() - 364).getTime();
  });
  const lang = $derived(panel.settings?.micLanguage ?? "ja");
  // 空白で区切らない言語は文字数、ほかは語の数で見せる
  const byCharacter = $derived(
    ["ja", "zh", "th", "lo", "my", "km"].some((l) => lang === l || lang.startsWith(`${l}-`)),
  );
  const amount = (t: Totals) =>
    byCharacter ? copy.stats.characters(count(t.characters)) : copy.stats.wordCount(count(t.words));

  const when = $derived(
    new Intl.DateTimeFormat(ui.locale, {
      month: "numeric",
      day: "numeric",
      weekday: "short",
      hour: "2-digit",
      minute: "2-digit",
    }),
  );
  const until = $derived(
    new Intl.DateTimeFormat(ui.locale, { hour: "2-digit", minute: "2-digit" }),
  );
  /** 始めた日時から、止めた時刻まで（日付が変わっていたら、止めた日も） */
  function span(s: Session) {
    if (s.live) return copy.stats.ongoing(when.format(s.startedAt));
    const sameDay = new Date(s.startedAt).toDateString() === new Date(s.endedAt).toDateString();
    return copy.stats.span(when.format(s.startedAt), (sameDay ? until : when).format(s.endedAt));
  }
</script>

{#snippet tile(label: string, value: string)}
  <div class="min-w-0">
    <div class="text-xs text-muted-foreground">{label}</div>
    <div class="truncate text-2xl font-medium tabular-nums" title={value}>{value}</div>
  </div>
{/snippet}

<div class="flex flex-col gap-6">
  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{last?.live ? copy.stats.current : copy.stats.previous}<Help>{copy.stats.sessionHint}</Help
        ></Card.Title
      >
      {#if last}
        <Card.Description>
          {span(last)}
        </Card.Description>
      {/if}
    </Card.Header>
    <Card.Content class="flex flex-col gap-6">
      {#if !last}
        <div class="text-sm text-muted-foreground">{copy.stats.noSessions}</div>
      {:else}
        <div class="grid grid-cols-2 gap-4 sm:grid-cols-3">
          {@render tile(
            copy.stats.time,
            hoursAndMinutes((last.live ? panel.now : last.endedAt) - last.startedAt),
          )}
          {@render tile(copy.stats.speech, amount(last))}
          {@render tile(copy.stats.captions, count(last.utterances))}
        </div>
        <StatsNames names={last.names} {lang} />
      {/if}
    </Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.stats.totals}<Help>{copy.stats.totalsHint}</Help></Card.Title
      >
    </Card.Header>
    <Card.Content class="flex flex-col gap-6">
      <ToggleGroup.Root
        type="single"
        variant="outline"
        class="w-full"
        value={period}
        onValueChange={(v) => v && (period = v as Period)}
      >
        {#each PERIODS as p (p.value)}
          <ToggleGroup.Item value={p.value} class="flex-1">{p.label}</ToggleGroup.Item>
        {/each}
      </ToggleGroup.Root>
      <div class="grid grid-cols-2 gap-4 sm:grid-cols-4">
        {@render tile(copy.stats.time, hoursAndMinutes(duration))}
        {@render tile(copy.stats.speech, totals ? amount(totals) : "—")}
        {@render tile(copy.stats.captions, count(totals?.utterances ?? 0))}
        {@render tile(copy.stats.activeDays, copy.stats.days(count(totals?.activeDays ?? 0)))}
      </div>
      <StatsNames names={totals?.names ?? {}} {lang} />
    </Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.stats.daily}<Help>{copy.stats.dailyHint}</Help></Card.Title
      >
    </Card.Header>
    <Card.Content>
      <StatsGrass days={stats?.days ?? []} since={grassSince} now={panel.now} {byCharacter} />
    </Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.stats.hourly}<Help>{copy.stats.hourlyHint}</Help></Card.Title
      >
    </Card.Header>
    <Card.Content>
      <StatsHours hours={stats?.hours ?? []} />
    </Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >{copy.stats.sessions}<Help>{copy.stats.sessionHelp}</Help></Card.Title
      >
    </Card.Header>
    <Card.Content>
      {#if !sessions.length}
        <div class="text-sm text-muted-foreground">{copy.stats.noSessions}</div>
      {:else}
        <ul class="flex flex-col divide-y">
          {#each sessions as s (s.id)}
            <li>
              <details class="group">
                <summary
                  class="flex cursor-pointer list-none items-center gap-3 py-3 text-sm [&::-webkit-details-marker]:hidden"
                >
                  <ChevronRightIcon
                    class="size-4 shrink-0 text-muted-foreground transition-transform group-open:rotate-90"
                  />
                  <div class="min-w-0 flex-1">
                    <div class="flex items-center gap-2">
                      <span class="font-medium">
                        {span(s)}
                      </span>
                      {#if s.live}<Badge>{copy.stats.live}</Badge>{/if}
                    </div>
                    <div class="text-xs text-muted-foreground">
                      {hoursAndMinutes((s.live ? panel.now : s.endedAt) - s.startedAt)}
                    </div>
                  </div>
                  <div class="text-right tabular-nums">
                    <div>{amount(s)}</div>
                    <div class="text-xs text-muted-foreground">
                      {copy.stats.utterances(count(s.utterances))}
                    </div>
                  </div>
                </summary>
                <div class="flex flex-col items-start gap-3 pb-4 pl-7">
                  <StatsNames names={s.names} {lang} />
                  <Button
                    variant="ghost"
                    size="sm"
                    class="-ml-2.5 text-muted-foreground"
                    onclick={() => {
                      forgetting = s;
                      confirmingSession = true;
                    }}><TrashIcon />{copy.stats.deleteSession}</Button
                  >
                </div>
              </details>
            </li>
          {/each}
        </ul>
        {#if sessions.length >= panel.statsSessions}
          <Button
            variant="outline"
            size="sm"
            class="mt-2 w-full"
            onclick={() => panel.showMoreSessions()}
            ><ChevronDownIcon />{copy.stats.moreSessions}</Button
          >
        {/if}
      {/if}
    </Card.Content>
  </Card.Root>

  {#if sessions.length}
    <div class="flex justify-end">
      <Button
        variant="ghost"
        size="sm"
        class="text-muted-foreground"
        onclick={() => (confirmingAll = true)}><TrashIcon />{copy.stats.clear}</Button
      >
    </div>
  {/if}
</div>

<ConfirmDialog
  bind:open={confirmingSession}
  title={copy.stats.confirmOne}
  action={copy.stats.delete}
  destructive
  onconfirm={() => (forgetting ? panel.forgetSession(forgetting.id) : Promise.resolve(true))}
>
  {#if forgetting}
    <p>
      {copy.stats.deleteHelp(span(forgetting))}
    </p>
    {#if forgetting.live}<p>{copy.stats.newSession}</p>{/if}
  {/if}
</ConfirmDialog>

<ConfirmDialog
  bind:open={confirmingAll}
  title={copy.stats.confirmAll}
  action={copy.stats.deleteAll}
  destructive
  onconfirm={panel.forgetStats}
>
  <p>{copy.stats.deleteAllHelp}</p>
</ConfirmDialog>
