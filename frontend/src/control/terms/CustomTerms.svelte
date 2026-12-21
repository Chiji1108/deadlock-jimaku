<script lang="ts">
  import { copy } from "../copy";

  // 「用語」のタブ（DESIGN.md 8.6）。ゲームの言葉（ADS、ファーム、ディナイなど）を、正しく聞き取って、正しく訳すための一覧。
  // 標準の用語は見せて、1 つずつ切れるようにする。自分の言葉も足せる。別名は持たせない（言い換えを当てると、
  // 関係ない文で引っかかる）。略した言い方は、別の 1 行として足す。この PC にだけ保存する。変えたらすぐ保存する。
  // 「用語を送って協力する」を選んだ人の分だけ、足した用語と切った用語を開発者のサーバーに送る（DESIGN.md 8.7）
  import ChevronDownIcon from "@lucide/svelte/icons/chevron-down";
  import PlusIcon from "@lucide/svelte/icons/plus";
  import TrashIcon from "@lucide/svelte/icons/trash-2";
  import { toast } from "svelte-sonner";
  import { slide } from "svelte/transition";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Switch } from "$lib/components/ui/switch";
  import type { StandardWord } from "../../generated/StandardWord";
  import type { Word } from "../../generated/Word";
  import { api } from "../../lib/api";
  import { glossary } from "../../lib/glossary.svelte";
  import { fallbackName, nameLanguages, nameSample, renamed, type Names } from "../../lib/names";
  import type { Glossary } from "../../generated/Glossary";
  import Help from "../parts/Help.svelte";
  import NameFields from "../parts/NameFields.svelte";
  import OverlayPage from "../parts/OverlayPage.svelte";
  import SampleCaptions from "../parts/SampleCaptions.svelte";
  import { panel } from "../panel.svelte";

  const MAX_WORDS = 100;
  let { spoken, dictionary }: { spoken: string; dictionary?: Glossary } = $props();
  const s = $derived({
    ...panel.settings!,
    micLanguage: spoken,
    translateTo: panel.settings!.translateTo.filter((code) => code !== spoken),
  });

  let standard = $state<StandardWord[]>([]);
  // 辞書が作り直されたら（起動のあと、言語を変えたあと）、名前を取り直す
  $effect(() => {
    void glossary.items;
    const controller = new AbortController();
    void api
      .standardWords(null, controller.signal)
      .then((words) => (standard = words))
      .catch(() => {});
    return () => controller.abort();
  });
  // 切ってあるかは設定から見る（辞書の作り直しを待たずに、スイッチが動く）
  const off = (reference: string) => s.wordsOff.includes(reference);
  const toggle = (reference: string, on: boolean) =>
    panel.update(({ wordsOff }) => ({
      wordsOff: on ? wordsOff.filter((r) => r !== reference) : [...wordsOff, reference],
    }));

  /** 足すときの言葉（話す言語での書き方） */
  let adding = $state("");
  /** 入力欄を開いている言葉（1 つだけ開く） */
  let open = $state<string>();
  // 一覧は、送る番が来たときの値から作る（続けて変えても、前の変更を上書きしない）
  const save = (next: (words: Word[]) => Word[]) =>
    panel.update((settings) => ({ words: next(settings.words) }));
  // 標準の言葉（英字だけ）や API の用語（数字だけ）の id と重ならないよう、英字と数字を混ぜる
  const newId = () => `w${Math.random().toString(36).slice(2, 10)}0`;
  // Core と同じく Unicode の文字数で判定する。
  const usable = (name: string) => {
    const length = [...name.trim()].length;
    return length >= 2 && length <= 40;
  };
  let saving = $state(false);

  // 名前を入れる言語（話す言語・英語・翻訳先）。一覧では、話す言語のほかの名前を横に並べる
  const others = $derived(nameLanguages(s).filter((lang) => lang !== spoken));
  /** 一覧に出す書き方（話す言語の書き方。なければ、入っている書き方） */
  const saidOf = (names: Names) => names[spoken] ?? fallbackName(names, spoken) ?? "";
  /** 話す言語のほかの言語での書き方（入れていなければ、字幕に出る書き方）。同じものは 1 つに */
  const translated = (names: Names) => [
    ...new Set(
      others
        .map((lang) => names[lang] ?? fallbackName(names, lang))
        .filter((name) => name && name !== saidOf(names)),
    ),
  ];

  // 見本の字幕。入れた言葉が、字幕と訳文でどう見えるかを出す（開いている言葉。開いていなければ、一覧の初めの言葉）
  const shown = $derived(s.words.find((w) => w.id === open) ?? s.words[0]);
  const sample = $derived(
    shown && saidOf(shown.names) ? [nameSample(s, `term:${shown.id}`, saidOf(shown.names))] : [],
  );

  const KINDS = $derived({
    hero: copy.glossary.hero,
    item: copy.glossary.item,
    ability: copy.glossary.skill,
    person: copy.glossary.person,
    term: copy.glossary.term,
  } as const);
  /** その書き方がもう入っていたら、何として入っているかを出して断る（同じ書き方が 2 つあると、字幕でどちらか決まらない） */
  function taken(said: string, id?: string) {
    const known = glossary.taken(said, spoken, id && `term:${id}`, dictionary);
    // 足したばかりの言葉は、辞書の作り直しを待たずに設定から見る
    const own = s.words.some(
      (w) => w.id !== id && w.names[spoken]?.toLowerCase() === said.toLowerCase(),
    );
    if (!known && !own) return false;
    toast.error(copy.glossary.duplicate(said, KINDS[known?.kind ?? "term"]));
    return true;
  }

  async function add() {
    if (saving) return;
    const said = adding.trim();
    if (!usable(said)) return toast.error(copy.glossary.minLength);
    if (taken(said)) return;
    const word = { id: newId(), names: { [spoken]: said } };
    saving = true;
    const saved = await save((words) => [...words, word]);
    saving = false;
    if (!saved) return;
    adding = "";
    // 足した言葉の入力欄を開いて、ほかの言語の書き方を続けて入れられるようにする
    open = word.id;
  }

  function refuse(why: string) {
    toast.error(why);
    return false;
  }

  /** その言語の書き方を替える。断ったら false */
  function rename(word: Word, lang: string, name: string) {
    const names = renamed(word.names, lang, name);
    if (!Object.values(names).length) return refuse(copy.glossary.required);
    if (!Object.values(names).every(usable)) return refuse(copy.glossary.short);
    if (lang === spoken && name.trim() && taken(name.trim(), word.id)) return false;
    // 保存する名前は、送る番が来たときの名前から作る（別の言語の名前を続けて直しても、前の直しを戻さない）
    void save((words) =>
      words.map((w) => (w.id === word.id ? { ...w, names: renamed(w.names, lang, name) } : w)),
    );
    return true;
  }
</script>

<!-- 見本を右に止めておき、言葉を入れながら見え方を確かめられるようにする（「プロフィール」と同じ並び） -->
<OverlayPage>
  {#snippet preview()}
    <SampleCaptions segments={sample} targets={s.translateTo} empty={copy.glossary.preview}>
      {copy.glossary.previewHelp}
    </SampleCaptions>
  {/snippet}

  <div class="flex flex-col gap-6">
    <Card.Root>
      <Card.Header>
        <Card.Title class="flex items-center gap-1.5"
          >{copy.glossary.custom}<Help>{copy.glossary.customHelp}</Help></Card.Title
        >
        <Card.Description>
          {copy.glossary.spelling}
        </Card.Description>
      </Card.Header>
      <Card.Content>
        <ul class="divide-y rounded-lg border">
          {#each s.words as word (word.id)}
            {@const opened = open === word.id}
            <li>
              <button
                type="button"
                class="flex w-full items-center gap-3 px-4 py-3 text-left hover:bg-muted/50"
                aria-expanded={opened}
                aria-controls="{word.id}-editor"
                onclick={() => (open = opened ? undefined : word.id)}
              >
                <span class="truncate font-medium">{saidOf(word.names)}</span>
                <span class="min-w-0 flex-1 truncate text-sm text-muted-foreground">
                  {translated(word.names).join(copy.glossary.comma)}
                </span>
                <ChevronDownIcon
                  class="size-4 shrink-0 text-muted-foreground transition-transform {opened
                    ? 'rotate-180'
                    : ''}"
                />
              </button>
              {#if opened}
                <div
                  id="{word.id}-editor"
                  class="flex flex-col gap-4 px-4 pt-1 pb-4"
                  transition:slide={{ duration: 150 }}
                >
                  <NameFields
                    id={word.id}
                    {spoken}
                    names={word.names}
                    noun={copy.glossary.label}
                    onrename={(lang, name) => rename(word, lang, name)}
                  />
                  <Button
                    variant="ghost"
                    size="sm"
                    class="self-end"
                    onclick={() => save((words) => words.filter((w) => w.id !== word.id))}
                  >
                    <TrashIcon />{copy.glossary.delete}
                  </Button>
                </div>
              {/if}
            </li>
          {/each}
          {#if s.words.length < MAX_WORDS}
            <li>
              <form
                class="flex gap-2 p-3"
                onsubmit={(e) => {
                  e.preventDefault();
                  void add();
                }}
              >
                <Input
                  class="flex-1"
                  aria-label={copy.glossary.newTerm}
                  readonly={saving}
                  bind:value={adding}
                  placeholder={copy.glossary.example}
                />
                <Button type="submit" variant="outline" disabled={saving || !adding.trim()}
                  ><PlusIcon />{copy.glossary.add}</Button
                >
              </form>
            </li>
          {/if}
        </ul>
      </Card.Content>
    </Card.Root>

    <Card.Root>
      <Card.Header>
        <Card.Title class="flex items-center gap-1.5"
          >{copy.glossary.included}<Help>{copy.glossary.includedHelp}</Help></Card.Title
        >
      </Card.Header>
      <Card.Content>
        <div class="@container">
          <ul class="grid gap-x-6 gap-y-1 @md:grid-cols-2">
            {#each standard as word (word.reference)}
              {@const names = dictionary?.entities[word.reference]?.names ?? word.names}
              {@const said = saidOf(names)}
              <li class="flex items-center gap-3 py-1 text-sm">
                <Switch
                  aria-label={said}
                  checked={!off(word.reference)}
                  onCheckedChange={(on) => toggle(word.reference, on)}
                />
                <div class="flex min-w-0 flex-wrap items-baseline gap-x-2 wrap-anywhere">
                  <span class={off(word.reference) ? "text-muted-foreground line-through" : ""}
                    >{said}</span
                  >
                  <span class="text-xs text-muted-foreground"
                    >{translated(names).join(copy.glossary.comma)}</span
                  >
                </div>
              </li>
            {/each}
          </ul>
        </div>
      </Card.Content>
    </Card.Root>

    <Card.Root>
      <Card.Header>
        <Card.Title class="flex items-center gap-1.5"
          >{copy.glossary.improve}<Help>{copy.glossary.shareHelp}</Help></Card.Title
        >
      </Card.Header>
      <Card.Content>
        <Label class="flex items-center gap-3 font-normal">
          <Switch
            checked={s.shareWords}
            onCheckedChange={(shareWords) => panel.update({ shareWords })}
          />
          {copy.glossary.share}
        </Label>
      </Card.Content>
    </Card.Root>
  </div>
</OverlayPage>
