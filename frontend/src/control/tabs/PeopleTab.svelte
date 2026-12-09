<script lang="ts">
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import XIcon from "@lucide/svelte/icons/x";
  import PlusIcon from "@lucide/svelte/icons/plus";
  import DownloadIcon from "@lucide/svelte/icons/download";
  import UploadIcon from "@lucide/svelte/icons/upload";
  // 「プロフィール」のタブ。人の辞書（自分と、よく名前を呼ぶ人。一緒に遊ぶ人やリスナー）の、名前・呼ばれ方・アイコンを入れる。
  // 1 つの一覧に並べ、選んだ人だけ入力欄を開く（自分はいちばん上で、印を付ける。違いは一人称の欄と Steam のアイコンだけ）。
  // 入れた名前は、ヒーローの名前と同じように、字幕で強調してアイコンを付け、翻訳ではその言語の名前にする（DESIGN.md 9.12）。
  // この PC にだけ保存する。変えたらすぐ保存する
  import Help from "../parts/Help.svelte";
  import ImageIcon from "@lucide/svelte/icons/image";
  import LinkIcon from "@lucide/svelte/icons/link";
  import TrashIcon from "@lucide/svelte/icons/trash-2";
  import UserIcon from "@lucide/svelte/icons/user";
  import { toast } from "svelte-sonner";
  import { slide } from "svelte/transition";
  import { Badge } from "$lib/components/ui/badge";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import * as Field from "$lib/components/ui/field";
  import { Input } from "$lib/components/ui/input";
  import * as Select from "$lib/components/ui/select";
  import type { Person } from "../../generated/Person";
  import type { Segment } from "../../generated/Segment";
  import Captions from "../../lib/Captions.svelte";
  import { api } from "../../lib/api";
  import { entityName, glossary, loadGlossary } from "../../lib/glossary.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import { panel } from "../panel.svelte";

  const MAX_PEOPLE = 50;
  const s = $derived(panel.settings!);
  const people = $derived(s.people);
  const me = $derived(people.find((p) => p.me));
  /** 一覧の並び（自分がいちばん上） */
  const listed = $derived([...people.filter((p) => p.me), ...people.filter((p) => !p.me)]);
  /** 入力欄を開いている人（1 人だけ開く）。初めは自分 */
  let open = $state(panel.settings!.people.find((p) => p.me)?.id);
  /** 一覧に出す名前（話す言語の名前。なければ、入っている名前） */
  const nameOf = (person: Person) =>
    person.names[s.micLanguage] || Object.values(person.names).find(Boolean) || "";
  // 名前を入れる言語（話す言語・英語・翻訳先）
  const languages = $derived([...new Set([s.micLanguage, "en", ...s.translateTo])]);
  const languageNames = new Intl.DisplayNames(["ja"], { type: "language" });

  // 見本の字幕。入れた名前と一人称が、字幕でどう見えるかを出す（開いている人。誰も開いていなければ、一覧の初めの人）
  const shown = $derived(people.find((p) => p.id === open) ?? listed[0]);
  const sample = $derived.by((): Segment[] => {
    const person = shown;
    const name = person && nameOf(person);
    if (!person || !name) return [];
    const ref = `person:${person.id}`;
    const line = (id: string, said: string, rest: string, en: Segment["tokens"]): Segment => ({
      id,
      startedAt: 0,
      stage: "enriched",
      lang: "ja",
      text: said + rest,
      enriched: {
        source: [
          { t: "entity", ref, spoken: said },
          { t: "text", text: rest },
        ],
        translations: { en: en ?? [] },
      },
    });
    const named = line("name", name, "、ナイス！", [
      { t: "entity", ref },
      { t: "text", text: ", nice!" },
    ]);
    const word = person.firstPerson[0];
    const first = word && line("first", word, "についてきて", [{ t: "text", text: "Follow me." }]);
    return first ? [named, first] : [named];
  });
  // 字幕の見た目は「字幕」のタブの設定のまま、欄に収まる大きさにする
  const display = $derived({
    ...s.subtitleDisplay,
    showSource: true,
    fontSize: 30,
    translationFontSize: 20,
  });

  /** 足すときの名前（自分、ほかの人） */
  let adding = $state({ me: "", other: "" });
  /** チャンネルの URL（人ごと） */
  let urls = $state<Record<string, string>>({});
  /** アイコンを取っている人 */
  let fetching = $state<string>();

  // 一覧は、送る番が来たときの値から作る（続けて変えても、前の変更を上書きしない）
  const save = (next: (people: Person[]) => Person[]) =>
    panel.update((settings) => ({ people: next(settings.people) }));
  const change = (id: string, patch: Partial<Person>) =>
    save((all) => all.map((p) => (p.id === id ? { ...p, ...patch } : p)));
  const newId = () => Math.random().toString(36).slice(2, 10);

  function add(isMe: boolean) {
    const name = (isMe ? adding.me : adding.other).trim();
    if (!name) return;
    const person: Person = {
      id: newId(),
      me: isMe,
      names: { [s.micLanguage]: name },
      aliases: [],
      firstPerson: [],
    };
    void save((all) => (isMe ? [person, ...all] : [...all, person]));
    adding = isMe ? { ...adding, me: "" } : { ...adding, other: "" };
    // 足した人の入力欄を開いて、続きを入れられるようにする
    open = person.id;
  }

  function rename(person: Person, lang: string, name: string) {
    const names = { ...person.names, [lang]: name.trim() };
    // 名前を全部消すと、その人は保存できない（消すなら「消す」を押す）
    if (!Object.values(names).some(Boolean)) return toast.error("名前を 1 つは入れてください");
    // 保存する名前は、送る番が来たときの名前から作る（別の言語の名前を続けて直しても、前の直しを戻さない）
    void save((all) =>
      all.map((p) =>
        p.id === person.id ? { ...p, names: { ...p.names, [lang]: name.trim() } } : p,
      ),
    );
  }

  /** 「、」で区切った言葉 */
  const words = (text: string) => text.split(/[、,，\n]/).map((word) => word.trim());
  const realias = (person: Person, text: string) => change(person.id, { aliases: words(text) });

  async function setIcon(person: Person, get: () => Promise<{ icon: string; name?: string }>) {
    fetching = person.id;
    try {
      const fetched = await get();
      await change(person.id, { icon: fetched.icon });
    } catch (e) {
      toast.error("アイコンを取れませんでした", { description: String(e) });
    } finally {
      fetching = undefined;
    }
  }

  async function exportPeople() {
    try {
      const { path } = await api.exportPeople();
      toast.success("書き出しました", { description: path });
    } catch (e) {
      toast.error("書き出せませんでした", { description: String(e) });
    }
  }

  async function importPeople(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    try {
      const before = people.length;
      panel.view = await api.importPeople(await file.text());
      toast.success(`読み込みました（${panel.view.settings.people.length - before} 人増えました）`);
    } catch (e) {
      toast.error("読み込めませんでした", { description: String(e) });
    }
  }

  function pick(person: Person, event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (file) void setIcon(person, () => api.savePersonIcon(file));
  }
</script>

{#snippet editor(person: Person)}
  <div
    id="{person.id}-editor"
    class="flex flex-col gap-4 px-4 pt-1 pb-4"
    transition:slide={{ duration: 150 }}
  >
    <div class="flex flex-wrap items-start gap-4">
      <div
        class="flex size-16 shrink-0 items-center justify-center overflow-hidden rounded-full bg-muted"
      >
        {#if person.icon}
          <img class="size-full object-cover" src="/people/{person.icon}" alt="" />
        {:else}
          <UserIcon class="size-7 text-muted-foreground" />
        {/if}
      </div>
      <div class="flex min-w-0 flex-1 flex-col gap-2">
        <div class="flex flex-wrap gap-2">
          <Button
            variant="outline"
            size="sm"
            disabled={fetching === person.id}
            onclick={(e) =>
              (e.currentTarget.nextElementSibling as HTMLInputElement | null)?.click()}
          >
            <ImageIcon />画像を選ぶ
          </Button>
          <input
            type="file"
            accept="image/png,image/jpeg,image/webp,image/gif"
            class="hidden"
            onchange={(e) => pick(person, e)}
          />
          {#if person.me && s.rankAccount}
            <Button
              variant="outline"
              size="sm"
              disabled={fetching === person.id}
              onclick={() => setIcon(person, () => api.fetchPersonIcon({ steam: true }))}
            >
              Steam のアイコンを使う
            </Button>
          {/if}
          {#if person.icon}
            <Button
              variant="ghost"
              size="sm"
              onclick={() => change(person.id, { icon: undefined })}
            >
              <XIcon />アイコンを外す
            </Button>
          {/if}
        </div>
      </div>
      <Button
        variant="ghost"
        size="icon"
        aria-label="この人を消す"
        onclick={() => save((all) => all.filter((p) => p.id !== person.id))}
      >
        <TrashIcon />
      </Button>
    </div>
    <!-- 幅いっぱいに取る（アイコンの横に置くと、狭いときに入力欄がつぶれる） -->
    <form
      class="flex flex-wrap gap-2"
      onsubmit={(e) => {
        e.preventDefault();
        const url = urls[person.id]?.trim();
        if (url) void setIcon(person, () => api.fetchPersonIcon({ url }));
      }}
    >
      <Input
        class="min-w-48 flex-1"
        placeholder="Twitch か YouTube のチャンネルの URL"
        bind:value={urls[person.id]}
      />
      <Button
        type="submit"
        variant="outline"
        size="sm"
        disabled={fetching === person.id || !urls[person.id]?.trim()}
      >
        <LinkIcon />アイコンを取る
      </Button>
    </form>
    <div class="grid gap-3 sm:grid-cols-2">
      {#each languages as lang (lang)}
        <Field.Field>
          <Field.Label for="{person.id}-{lang}"
            >名前（{languageNames.of(lang) ?? lang}）</Field.Label
          >
          <Input
            id="{person.id}-{lang}"
            value={person.names[lang] ?? ""}
            onchange={(e) => rename(person, lang, e.currentTarget.value)}
          />
        </Field.Field>
      {/each}
    </div>
    <Field.Field>
      <Field.Label for="{person.id}-aliases"
        >呼ばれ方<Help
          >あだ名など。ひらがなとカタカナの違いは自動で拾います。漢字の名前は、かなも足してください</Help
        ></Field.Label
      >
      <Input
        id="{person.id}-aliases"
        placeholder="あだ名など。「、」で区切る"
        value={person.aliases.join("、")}
        onchange={(e) => realias(person, e.currentTarget.value)}
      />
    </Field.Field>
    {#if person.me}
      <Field.Field>
        <Field.Label for="{person.id}-first-person"
          >一人称<Help
            >字幕の「私」「俺」などにも、自分のアイコンが付きます（翻訳は変わりません）。「自分」は相手を指すこともあるので、入れないのがおすすめです</Help
          ></Field.Label
        >
        <Input
          id="{person.id}-first-person"
          placeholder="私、わたし、俺、僕 など。「、」で区切る"
          value={person.firstPerson.join("、")}
          onchange={(e) => change(person.id, { firstPerson: words(e.currentTarget.value) })}
        />
      </Field.Field>
    {/if}
  </div>
{/snippet}

<!-- 見本を右に止めておき、名前を入れながら見え方を確かめられるようにする（オーバーレイのタブと同じ並び） -->
<OverlayPage>
  {#snippet preview()}
    <figure class="flex flex-col gap-1.5">
      <div
        class="relative h-48 overflow-hidden rounded-lg border bg-[radial-gradient(ellipse_at_30%_20%,#3b4a5e,#11151c_70%)]"
      >
        {#if sample.length}
          <Captions segments={sample} {display} look={s.subtitleStyle} targets={s.translateTo} />
        {:else}
          <p class="absolute inset-0 flex items-center justify-center text-sm text-white/70">
            名前を入れると、字幕での見え方がここに出ます
          </p>
        {/if}
      </div>
      <figcaption class="text-xs text-muted-foreground">
        見本の字幕です。名前{#if shown?.firstPerson.length}と一人称{/if}に、アイコンと色が付きます。翻訳では、名前はその言語の名前になり、一人称はそのままです
      </figcaption>
    </figure>
  {/snippet}

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex flex-wrap items-center gap-2">
        プロフィール
        {#if people.length}<Badge variant="secondary">{people.length}</Badge>{/if}
        <Help>
          <p>
            自分と、よく名前を呼ぶ人（一緒に遊ぶ人やリスナーさん）を入れておくと、文字起こしが名前を書き間違えにくくなります。字幕では、ヒーローの名前と同じように強調され、翻訳ではその言語の名前になります
          </p>
          <p>
            名前とアイコンは、この PC
            にだけ保存します。名前は、用語と同じように、文字起こしや翻訳のサービスに送られることがあります（Chrome・Chrome+・ローカルのモードでは送りません）。アイコンは送りません
          </p>
          <p>
            書き出すと、アイコンごと 1
            つのファイルになり、一緒に配信する人に渡せます。読み込むと、一覧に足されます
          </p>
        </Help>
        <span class="ml-auto flex gap-2">
          <Button variant="outline" size="sm" disabled={!people.length} onclick={exportPeople}>
            <DownloadIcon />書き出す
          </Button>
          <Button
            variant="outline"
            size="sm"
            onclick={(e) =>
              (e.currentTarget.nextElementSibling as HTMLInputElement | null)?.click()}
          >
            <UploadIcon />読み込む
          </Button>
          <input
            type="file"
            accept="application/json,.json"
            class="hidden"
            onchange={importPeople}
          />
        </span>
      </Card.Title>
    </Card.Header>
    <Card.Content>
      <ul class="divide-y rounded-lg border">
        {#if !me && people.length < MAX_PEOPLE}
          <li>
            <form
              class="flex gap-2 p-3"
              onsubmit={(e) => {
                e.preventDefault();
                add(true);
              }}
            >
              <Input class="flex-1" placeholder="自分の名前" bind:value={adding.me} />
              <Button type="submit" disabled={!adding.me.trim()}><PlusIcon />自分を追加</Button>
            </form>
          </li>
        {/if}
        {#each listed as person (person.id)}
          {@const opened = open === person.id}
          <li>
            <button
              type="button"
              class="flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-muted/50"
              aria-expanded={opened}
              aria-controls="{person.id}-editor"
              onclick={() => (open = opened ? undefined : person.id)}
            >
              <span
                class="flex size-9 shrink-0 items-center justify-center overflow-hidden rounded-full bg-muted"
              >
                {#if person.icon}
                  <img class="size-full object-cover" src="/people/{person.icon}" alt="" />
                {:else}
                  <UserIcon class="size-4 text-muted-foreground" />
                {/if}
              </span>
              <span class="truncate font-medium">{nameOf(person)}</span>
              {#if person.me}<Badge variant="secondary">自分</Badge>{/if}
              <span class="min-w-0 flex-1 truncate text-sm text-muted-foreground">
                {person.aliases.filter(Boolean).join("、")}
              </span>
              <ChevronDownIcon
                class="size-4 shrink-0 text-muted-foreground transition-transform {opened
                  ? 'rotate-180'
                  : ''}"
              />
            </button>
            {#if opened}{@render editor(person)}{/if}
          </li>
        {/each}
        {#if people.length < MAX_PEOPLE}
          <li>
            <form
              class="flex gap-2 p-3"
              onsubmit={(e) => {
                e.preventDefault();
                add(false);
              }}
            >
              <Input class="flex-1" placeholder="足す人の名前" bind:value={adding.other} />
              <Button type="submit" variant="outline" disabled={!adding.other.trim()}
                ><PlusIcon />追加</Button
              >
            </form>
          </li>
        {/if}
      </ul>
    </Card.Content>
  </Card.Root>
</OverlayPage>
