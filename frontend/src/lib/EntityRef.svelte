<script lang="ts">
  import type { RubySegment } from "../generated/RubySegment";
  import { entityName, glossary } from "./glossary.svelte";
  import "./game-icon.css";
  import Ruby from "./Ruby.svelte";

  let {
    ref,
    spoken,
    ruby: spokenRuby,
    lang,
    furigana,
    fresh = false,
  }: {
    ref: string;
    /** 話した言葉（原文）。あればそのまま出す。翻訳では無く、公式名を出す */
    spoken?: string;
    /** 話した言葉のふりがな */
    ruby?: RubySegment[];
    lang: string;
    furigana: boolean;
    /** 確定で初めて現れた用語（`Captions` が演出する） */
    fresh?: boolean;
  } = $props();

  const entity = $derived(glossary.entity(ref));
  const label = $derived(spoken ?? (entity ? entityName(entity, lang) : ref));
  // 公式名どおりなら、名前ごとに確かめた辞書の読み（造語に強い）。別名なら文の読み
  const ruby = $derived.by(() => {
    if (lang !== "ja" || !furigana) return undefined;
    if (entity?.ruby && label === entityName(entity, "ja")) return entity.ruby;
    return spokenRuby;
  });
</script>

<!-- 辞書からアイコンと色（と翻訳での公式名）を引く。辞書にない（まだ読み込んでいない）ときは文字だけ -->
{#if entity}<span class="entity {entity.kind} {entity.slot ?? ''}" class:fresh
    >{#if entity.icon}<img
        class="icon"
        data-game-icon={entity.kind}
        src={entity.icon}
        alt=""
      />{/if}{#if ruby}{#each ruby as seg, i (i)}<Ruby
          text={seg.text}
          ruby={seg.ruby}
        />{/each}{:else}{label}{/if}</span
  >{:else}<span class="entity" class:fresh>{label}</span>{/if}

<style>
  /* 種類ごとの色。アイテムはゲーム内と同じくスロット（武器 / バイタリティ / スピリット）で分ける。
     ヒーローは武器のオレンジと見分けやすいピンク。縁取りより暗い文字を選ぶと、明るさを反転した色が入る（text-style.ts） */
  /* 種類の分からない用語（辞書を読む前など）は、どれかの種類に見えないよう文字の色のまま。
     基本用語（`term`）も、普通の言葉が多いので色を付けない */
  .entity {
    color: var(--entity-color, inherit);
    display: inline-block;
    max-width: 100%;
    overflow-wrap: anywhere;
  }
  .hero {
    color: var(--hero-color, #ff7ab6);
  }
  .ability {
    color: var(--ability-color, #8fd8ff);
  }
  /* 人（配信者と、よく一緒に遊ぶ人）。用語のどれとも違う、黄みの色 */
  .person {
    color: var(--person-color, #ffe27a);
  }
  /* 人のアイコンは顔なので、丸く切り抜く */
  .person .icon {
    aspect-ratio: 1;
    object-fit: cover;
    border-radius: 50%;
  }
  .hero .icon {
    aspect-ratio: 1;
  }
  .weapon {
    color: var(--weapon-color, #ffb35c);
  }
  .vitality {
    color: var(--vitality-color, #98e36b);
  }
  .spirit {
    color: var(--spirit-color, #cfa2ff);
  }
  .icon {
    display: inline;
    height: 1.1em;
    /* アイテムのアイコンは色付きの四角なので、前の文字にくっつかないよう左右に空ける */
    margin: 0 0.16em 0 0.2em;
    vertical-align: -0.18em;
  }
  .icon[data-game-icon="item"] {
    border-radius: 0.18em;
  }
  .icon:not([data-game-icon="hero"], [data-game-icon="ability"]) {
    /* 文字の縁取り（-webkit-text-stroke）がかからないので影で浮かせる */
    filter: drop-shadow(0 0 0.06em rgb(0 0 0 / 0.9));
  }
</style>
