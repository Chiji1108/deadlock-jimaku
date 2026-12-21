<script lang="ts">
  import { copy } from "../copy";

  // 言葉をいくつも入れる欄。入れた言葉はチップで並び、× で消す。
  // Enter か、欄を離れると足される。「、」や「,」を打っても、そこで足される（貼り付けた一覧も分ける）。
  // 区切りのことは案内に書かない（決まりを覚えなくても Enter で足せて、癖で「、」を打った人も困らない）
  import XIcon from "@lucide/svelte/icons/x";

  let {
    id,
    values,
    placeholder,
    onchange,
  }: {
    id: string;
    values: string[];
    /** 1 つも入っていないときに出す */
    placeholder?: string;
    /** 今の一覧から、次の一覧を作る。保存する番が来たときの一覧に当てる（続けて足しても、前の言葉を落とさない） */
    onchange: (next: (current: string[]) => string[]) => void;
  } = $props();

  // 打ちかけの言葉は、欄そのものが持つ（状態に写すと、1 回の入力で足して空にしたときに、欄が空にならない）
  let input = $state<HTMLInputElement>();
  const shown = $derived(values.filter(Boolean));

  const SEPARATOR = /[、,，\n]/;
  /** かな漢字変換の途中（途中の「、」では分けない） */
  let composing = false;
  /** 打ちかけの言葉に、区切りが入っている */
  const separated = () => SEPARATOR.test(input?.value ?? "");

  /** 打ちかけの言葉（か、渡した文字）を足して、欄を空にする（区切りがあれば分ける。同じ言葉は足さない） */
  function commit(text = input?.value ?? "") {
    if (!input) return;
    const added = text
      .split(SEPARATOR)
      .map((word) => word.trim())
      .filter(Boolean);
    input.value = "";
    if (added.length) onchange((current) => [...new Set([...current.filter(Boolean), ...added])]);
  }

  const remove = (word: string) => onchange((current) => current.filter((other) => other !== word));

  function keydown(event: KeyboardEvent) {
    // 変換を確定する Enter では足さない
    if (event.isComposing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      commit();
    } else if (event.key === "Backspace" && !input?.value && shown.length) {
      remove(shown.at(-1)!);
    }
  }
</script>

<!-- 見た目は Input と同じ枠。中のどこを押しても、入力欄に入る -->
<label
  class="flex min-h-9 w-full cursor-text flex-wrap items-center gap-1.5 rounded-md border border-input bg-transparent px-2 py-1.5 shadow-xs transition-[color,box-shadow] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 dark:bg-input/30"
>
  {#each shown as word (word)}
    <span
      class="inline-flex h-6 max-w-full items-center gap-0.5 rounded-full bg-secondary pr-1 pl-2.5 text-sm text-secondary-foreground"
    >
      <span class="truncate">{word}</span>
      <button
        type="button"
        class="flex size-4 shrink-0 items-center justify-center rounded-full text-muted-foreground hover:bg-foreground/10 hover:text-foreground"
        aria-label={copy.profiles.remove(word)}
        onclick={() => remove(word)}
      >
        <XIcon class="size-3" />
      </button>
    </span>
  {/each}
  <input
    {id}
    class="min-w-24 flex-1 bg-transparent px-0.5 text-base outline-none placeholder:text-muted-foreground md:text-sm"
    placeholder={shown.length ? undefined : placeholder}
    enterkeyhint="done"
    bind:this={input}
    onkeydown={keydown}
    oninput={() => !composing && separated() && commit()}
    oncompositionstart={() => (composing = true)}
    oncompositionend={() => ((composing = false), separated() && commit())}
    onpaste={(e) => {
      // 1 行の欄は、貼り付けた文字の改行を捨てる。改行で並べた一覧も分けられるよう、捨てられる前に読む
      const text = e.clipboardData?.getData("text") ?? "";
      if (!SEPARATOR.test(text)) return;
      e.preventDefault();
      commit(e.currentTarget.value + text);
    }}
    onblur={() => commit()}
  />
</label>
