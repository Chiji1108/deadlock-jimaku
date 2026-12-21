<script lang="ts">
  import { copy } from "../copy";

  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import PlusIcon from "@lucide/svelte/icons/plus";
  import DownloadIcon from "@lucide/svelte/icons/download";
  import UploadIcon from "@lucide/svelte/icons/upload";
  // 「プロフィール」のタブ。人の辞書（自分と、よく名前を呼ぶ人。一緒に遊ぶ人やリスナー）の、名前・呼ばれ方・アイコンを入れる。
  // 1 つの一覧に並べ、選んだ人だけ入力欄を開く（自分はいちばん上で、印を付ける。違いは一人称の欄と Steam のアイコンだけ）。
  // 入れた名前は、ヒーローの名前と同じように、字幕で強調してアイコンを付け、翻訳ではその言語の名前にする（DESIGN.md 9.12）。
  // この PC にだけ保存する。変えたらすぐ保存する
  import ChipsInput from "../parts/ChipsInput.svelte";
  import Help from "../parts/Help.svelte";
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
  import { api } from "../../lib/api";
  import { entityName, glossary, loadGlossary } from "../../lib/glossary.svelte";
  import { firstPersonSample, nameSample, renamed } from "../../lib/names";
  import NameFields from "../parts/NameFields.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import SampleCaptions from "../parts/SampleCaptions.svelte";
  import PersonIcon from "../parts/PersonIcon.svelte";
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

  // 見本の字幕。入れた名前と一人称が、字幕でどう見えるかを出す（開いている人。誰も開いていなければ、一覧の初めの人）
  const shown = $derived(people.find((p) => p.id === open) ?? listed[0]);
  const sample = $derived.by((): Segment[] => {
    const person = shown;
    const name = person && nameOf(person);
    if (!person || !name) return [];
    const ref = `person:${person.id}`;
    const named = nameSample(s, ref, name);
    const word = person.firstPerson[0];
    return word ? [named, firstPersonSample(s, ref, word)] : [named];
  });

  /** 足すときの名前（自分、ほかの人） */
  let adding = $state({ me: "", other: "" });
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
    // 名前を全部消すと、その人は保存できない（消すなら「消す」を押す）
    if (!Object.keys(renamed(person.names, lang, name)).length) {
      toast.error(copy.profiles.missingName);
      return false;
    }
    // 保存する名前は、送る番が来たときの名前から作る（別の言語の名前を続けて直しても、前の直しを戻さない）
    void save((all) =>
      all.map((p) => (p.id === person.id ? { ...p, names: renamed(p.names, lang, name) } : p)),
    );
    return true;
  }

  /** 言葉の一覧（呼ばれ方、一人称）を、保存する番が来たときの一覧から作り直す */
  const reword = (id: string, key: "aliases" | "firstPerson", next: (now: string[]) => string[]) =>
    save((all) => all.map((p) => (p.id === id ? { ...p, [key]: next(p[key]) } : p)));

  async function setIcon(person: Person, get: () => Promise<{ icon: string; name?: string }>) {
    fetching = person.id;
    try {
      const fetched = await get();
      await change(person.id, { icon: fetched.icon });
    } catch (e) {
      toast.error(copy.profiles.iconFailed, { description: String(e) });
    } finally {
      fetching = undefined;
    }
  }

  async function exportPeople() {
    try {
      const path = await api.exportPeople();
      toast.success(copy.profiles.exported, { description: path });
    } catch (e) {
      toast.error(copy.profiles.exportFailed, { description: String(e) });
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
      toast.success(copy.profiles.imported(panel.view.settings.people.length - before));
    } catch (e) {
      toast.error(copy.profiles.importFailed, { description: String(e) });
    }
  }
</script>

{#snippet editor(person: Person)}
  <div
    id="{person.id}-editor"
    class="flex flex-col gap-4 px-4 pt-1 pb-4"
    transition:slide={{ duration: 150 }}
  >
    <div class="flex items-start justify-between gap-4">
      <PersonIcon
        icon={person.icon}
        busy={fetching === person.id}
        onfile={(file) => setIcon(person, () => api.savePersonIcon(file))}
        onurl={(url) => setIcon(person, () => api.fetchPersonIcon({ url }))}
        onsteam={person.me && s.rankAccount
          ? () => setIcon(person, () => api.fetchPersonIcon("steam"))
          : undefined}
        onremove={() => change(person.id, { icon: undefined })}
      />
      <Button
        variant="ghost"
        size="icon"
        aria-label={copy.profiles.delete}
        onclick={() => save((all) => all.filter((p) => p.id !== person.id))}
      >
        <TrashIcon />
      </Button>
    </div>
    <NameFields
      id={person.id}
      names={person.names}
      noun={copy.profiles.name}
      onrename={(lang, name) => rename(person, lang, name)}
    />
    <Field.Field>
      <Field.Label for="{person.id}-aliases"
        >{copy.profiles.aliases}<Help>{copy.profiles.aliasesHelp}</Help></Field.Label
      >
      <ChipsInput
        id="{person.id}-aliases"
        placeholder={copy.profiles.enter}
        values={person.aliases}
        onchange={(next) => reword(person.id, "aliases", next)}
      />
    </Field.Field>
    {#if person.me}
      <Field.Field>
        <Field.Label for="{person.id}-first-person"
          >{copy.profiles.pronouns}<Help>{copy.profiles.pronounsHelp}</Help></Field.Label
        >
        <ChipsInput
          id="{person.id}-first-person"
          placeholder={copy.profiles.enter}
          values={person.firstPerson}
          onchange={(next) => reword(person.id, "firstPerson", next)}
        />
      </Field.Field>
    {/if}
  </div>
{/snippet}

<!-- 見本を右に止めておき、名前を入れながら見え方を確かめられるようにする（オーバーレイのタブと同じ並び） -->
<OverlayPage>
  {#snippet preview()}
    <SampleCaptions segments={sample} empty={copy.profiles.empty}>
      {copy.profiles.preview}{#if sample.length > 1}{copy.profiles.and}{/if}{copy.profiles
        .highlighted}
    </SampleCaptions>
  {/snippet}

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex flex-wrap items-center gap-2">
        {copy.profiles.title}
        <!-- 上限も出す（足せなくなってから気づくのを避ける） -->
        <Badge
          variant="secondary"
          class="tabular-nums"
          aria-label={copy.profiles.count(people.length, MAX_PEOPLE)}
          >{people.length} / {MAX_PEOPLE}</Badge
        >
        <Help>
          <p>
            {copy.profiles.help}
          </p>
          <p>
            {copy.profiles.privacy}
          </p>
          <p>
            {copy.profiles.exportHelp}
          </p>
        </Help>
        <span class="ml-auto flex gap-2">
          <Button variant="outline" size="sm" disabled={!people.length} onclick={exportPeople}>
            <DownloadIcon />{copy.profiles.exportAction}
          </Button>
          <Button
            variant="outline"
            size="sm"
            onclick={(e) =>
              (e.currentTarget.nextElementSibling as HTMLInputElement | null)?.click()}
          >
            <UploadIcon />{copy.profiles.importAction}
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
              <Input class="flex-1" placeholder={copy.profiles.myName} bind:value={adding.me} />
              <Button type="submit" disabled={!adding.me.trim()}
                ><PlusIcon />{copy.profiles.addMe}</Button
              >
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
              {#if person.me}<Badge variant="secondary">{copy.profiles.me}</Badge>{/if}
              <span class="min-w-0 flex-1 truncate text-sm text-muted-foreground">
                {person.aliases.filter(Boolean).join(copy.profiles.comma)}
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
              <Input class="flex-1" placeholder={copy.profiles.newName} bind:value={adding.other} />
              <Button type="submit" variant="outline" disabled={!adding.other.trim()}
                ><PlusIcon />{copy.profiles.add}</Button
              >
            </form>
          </li>
        {/if}
      </ul>
    </Card.Content>
  </Card.Root>
</OverlayPage>
