<script lang="ts">
  // 「用語」のタブ（DESIGN.md 8.6）。ゲームの言葉（ADS、ファーム、ディナイなど）を、正しく聞き取って、正しく訳すための一覧。
  // 標準の用語は見せて、1 つずつ切れるようにする。自分の言葉も足せる。別名は持たせない（言い換えを当てると、
  // 関係ない文で引っかかる）。略した言い方は、別の 1 行として足す。この PC にだけ保存する。変えたらすぐ保存する。
  // 「用語を送って協力する」を選んだ人の分だけ、足した用語と切った用語を開発者のサーバーに送る（DESIGN.md 8.7）
  import PlusIcon from "@lucide/svelte/icons/plus";
  import TrashIcon from "@lucide/svelte/icons/trash-2";
  import { toast } from "svelte-sonner";
  import { Button } from "$lib/components/ui/button";
  import * as Card from "$lib/components/ui/card";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Switch } from "$lib/components/ui/switch";
  import type { StandardWord } from "../../generated/StandardWord";
  import type { Word } from "../../generated/Word";
  import { api } from "../../lib/api";
  import { glossary } from "../../lib/glossary.svelte";
  import DeadlockModeCard from "../parts/DeadlockModeCard.svelte";
  import Help from "../parts/Help.svelte";
  import { panel } from "../panel.svelte";

  const MAX_WORDS = 100;
  const s = $derived(panel.settings!);
  /** 話す言語。英語で話す人は、英語の欄だけになる */
  const spoken = $derived(s.micLanguage);
  const languageNames = new Intl.DisplayNames(["ja"], { type: "language" });

  let standard = $state<StandardWord[]>([]);
  // 辞書が作り直されたら（起動のあと、言語を変えたあと）、名前を取り直す
  $effect(() => {
    void glossary.items;
    void api.standardWords().then((words) => (standard = words));
  });
  // 切ってあるかは設定から見る（辞書の作り直しを待たずに、スイッチが動く）
  const off = (reference: string) => s.wordsOff.includes(reference);
  const toggle = (reference: string, on: boolean) =>
    panel.update(({ wordsOff }) => ({
      wordsOff: on ? wordsOff.filter((r) => r !== reference) : [...wordsOff, reference],
    }));

  /** 足すときの言葉（話す言語での書き方と、英語） */
  let adding = $state({ spoken: "", en: "" });
  // 一覧は、送る番が来たときの値から作る（続けて変えても、前の変更を上書きしない）
  const save = (next: (words: Word[]) => Word[]) =>
    panel.update((settings) => ({ words: next(settings.words) }));
  // 標準の言葉（英字だけ）や API の用語（数字だけ）の id と重ならないよう、英字と数字を混ぜる
  const newId = () => `w${Math.random().toString(36).slice(2, 10)}0`;
  /** 1 字の言葉は、字幕の中で探さない */
  const usable = (name: string) => [...name.trim()].length >= 2;

  const KINDS = {
    hero: "ヒーローの名前",
    item: "アイテムの名前",
    ability: "スキルの名前",
    person: "人の名前",
    term: "用語",
  } as const;
  /** その書き方がもう入っていたら、何として入っているかを出して断る（同じ書き方が 2 つあると、字幕でどちらか決まらない） */
  function taken(said: string, id?: string) {
    const known = glossary.taken(said, spoken, id && `term:${id}`);
    // 足したばかりの言葉は、辞書の作り直しを待たずに設定から見る
    const own = s.words.some(
      (w) => w.id !== id && w.names[spoken]?.toLowerCase() === said.toLowerCase(),
    );
    if (!known && !own) return false;
    toast.error(`「${said}」は、${KINDS[known?.kind ?? "term"]}としてもう入っています`);
    return true;
  }

  function add() {
    const [said, en] = [adding.spoken.trim(), adding.en.trim()];
    if (!usable(said)) return toast.error("言葉は 2 文字以上で入れてください");
    if (en && !usable(en)) return toast.error("英語は 2 文字以上で入れてください");
    if (taken(said)) return;
    const word = { id: newId(), names: en ? { [spoken]: said, en } : { [spoken]: said } };
    void save((words) => [...words, word]);
    adding = { spoken: "", en: "" };
  }

  /** その言語の名前を替えた名前（空なら、その言語の名前を消す） */
  function renamed(names: Word["names"], lang: string, name: string) {
    const next = { ...names, [lang]: name.trim() };
    if (!next[lang]) delete next[lang];
    return next;
  }

  function rename(word: Word, lang: string, name: string) {
    const names = renamed(word.names, lang, name);
    if (!Object.values(names).length) return toast.error("言葉を 1 つは入れてください");
    if (!Object.values(names).every(usable)) return toast.error("2 文字以上で入れてください");
    if (lang === spoken && name.trim() && taken(name.trim(), word.id)) return;
    // 保存する名前は、送る番が来たときの名前から作る（別の言語の名前を続けて直しても、前の直しを戻さない）
    void save((words) =>
      words.map((w) => (w.id === word.id ? { ...w, names: renamed(w.names, lang, name) } : w)),
    );
  }
</script>

<div class="flex flex-col gap-6">
  <DeadlockModeCard />
  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >自分の用語<Help
          >身内の呼び名や、下の一覧にないゲームの言葉を足せます。入れた言葉は、文字起こしに教えて、翻訳では英語の欄の書き方にします。英語を空にすると、そのまま出します。この
          PC に保存します</Help
        ></Card.Title
      >
      <Card.Description>
        聞き取ってほしい言葉を、そのままの書き方で入れます。略した言い方は、別の言葉として足してください
      </Card.Description>
    </Card.Header>
    <Card.Content class="flex flex-col gap-2">
      {#each s.words as word (word.id)}
        <div class="flex gap-2">
          <Input
            aria-label="言葉"
            value={word.names[spoken] ?? ""}
            placeholder={languageNames.of(spoken)}
            onchange={(e) => rename(word, spoken, e.currentTarget.value)}
          />
          {#if spoken !== "en"}
            <Input
              aria-label="英語"
              value={word.names.en ?? ""}
              placeholder="英語（空なら、そのまま）"
              onchange={(e) => rename(word, "en", e.currentTarget.value)}
            />
          {/if}
          <Button
            variant="outline"
            size="icon"
            aria-label="削除"
            onclick={() => save((words) => words.filter((w) => w.id !== word.id))}
            ><TrashIcon /></Button
          >
        </div>
      {/each}
      {#if s.words.length < MAX_WORDS}
        <form
          class="flex gap-2"
          onsubmit={(e) => {
            e.preventDefault();
            add();
          }}
        >
          <Input
            aria-label="足す言葉"
            bind:value={adding.spoken}
            placeholder="言葉（例: ガンク）"
          />
          {#if spoken !== "en"}
            <Input
              aria-label="足す言葉の英語"
              bind:value={adding.en}
              placeholder="英語（例: Gank）"
            />
          {/if}
          <Button type="submit" disabled={!adding.spoken.trim()}><PlusIcon />追加</Button>
        </form>
      {/if}
    </Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >標準の用語<Help
          >はじめから入っているゲームの言葉です。ヒーロー、アイテム、スキルの名前は、ここには出しませんが、ゲームのデータから全部入っています。関係ない所で当たる言葉は、スイッチで切れます</Help
        ></Card.Title
      >
    </Card.Header>
    <Card.Content>
      <ul class="grid gap-x-6 gap-y-1 sm:grid-cols-2">
        {#each standard as word (word.reference)}
          {@const said = word.names[spoken] ?? word.names.en}
          <li class="flex items-center gap-3 py-1 text-sm">
            <Switch
              aria-label={said}
              checked={!off(word.reference)}
              onCheckedChange={(on) => toggle(word.reference, on)}
            />
            <span class={off(word.reference) ? "text-muted-foreground line-through" : ""}
              >{said}</span
            >
            {#if word.names.en && word.names.en !== said}
              <span class="text-muted-foreground">{word.names.en}</span>
            {/if}
          </li>
        {/each}
      </ul>
    </Card.Content>
  </Card.Root>

  <Card.Root>
    <Card.Header>
      <Card.Title class="flex items-center gap-1.5"
        >用語の改善に協力する<Help
          >送るのは、上の「自分の用語」の言葉と、切った標準の用語だけです。声や字幕は送りません。誰のものかは記録しません。何人もが足している言葉を、標準の用語に入れていきます。オフに戻すと、送った分はサーバーから消えます</Help
        ></Card.Title
      >
    </Card.Header>
    <Card.Content>
      <Label class="flex items-center gap-3 font-normal">
        <Switch
          checked={s.shareWords}
          onCheckedChange={(shareWords) => panel.update({ shareWords })}
        />
        足した用語と切った用語を Deadlock字幕のサーバーに送って、標準の用語の改善に協力する
      </Label>
    </Card.Content>
  </Card.Root>
</div>
