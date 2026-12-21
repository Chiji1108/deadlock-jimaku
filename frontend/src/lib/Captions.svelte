<script lang="ts">
  // 字幕の見た目。OBS のオーバーレイと LP の見本で同じものを使う。親の下の端に揃えて上へ積み重ねる
  // （`display.edge` が top なら、上の端に揃えて下へ積む）
  import { fade, fly } from "svelte/transition";
  import type { SubtitleDisplay } from "../generated/SubtitleDisplay";
  import type { SubtitleStyle } from "../generated/SubtitleStyle";
  import { clipped } from "./clipped";
  import { fitToSource } from "./fit-captions";
  import GrowingText from "./GrowingText.svelte";
  import { fontVar } from "./overlay-fonts";
  import Rich from "./Rich.svelte";
  import { slide } from "./slide";
  import {
    type Caption,
    draftTerms,
    rowOrder,
    showsSource,
    translationsOf,
  } from "./subtitle-lines";
  import { fontCss, textVars } from "./text-style";

  let {
    segments,
    display,
    look,
    targets,
  }: {
    segments: Caption[];
    display?: SubtitleDisplay;
    look?: SubtitleStyle;
    /** 翻訳の行の並び（操作パネルの「字幕に出す言葉」の順）。なければ届いた順 */
    targets?: string[];
  } = $props();
  /** 言語ごとに決めた大きさ。なければ、話した言葉か翻訳かで決まる大きさ（.captions の変数）のまま */
  const sizeOf = (lang: string) => {
    const size = look?.languages[lang]?.size;
    return size ? `${size}px` : undefined;
  };

  /** 1 行だけのとき、次の字幕に入れ替わるなら、古い行をフェードさせない（2 行に見える） */
  const replacing = () => display?.maxLines === 1 && segments.length > 0;
  const edge = $derived(display?.edge ?? "bottom");
  /** 新しい字幕は、出す端の外側から入ってくる */
  const from = $derived(edge === "top" ? -1 : 1);
  const nowrap = $derived(display?.wrap === false);
</script>

<!-- 見せ方は操作パネルから届く値を CSS 変数で当てる（操作パネルの値が優先。OBS のカスタム CSS で
     大きさを変えるときは .captions に !important で書く。色は、操作パネルで標準のままなら :root の
     変数を上書きする） -->
<ol
  class="captions"
  {@attach fitToSource}
  style:--caption-origin={`${display?.align ?? "center"} ${edge}`}
  data-align={display?.align ?? "center"}
  data-edge={edge}
  data-wrap={nowrap ? "off" : undefined}
  data-background={look?.background.enabled ? "band" : "outline"}
  style={look && textVars(look)}
  style:--line-height={look?.lineHeight}
  style:--source-size={display && `${display.fontSize}px`}
  style:--translation-size={display && `${display.translationFontSize}px`}
>
  {#each segments as s (s.id)}
    {@const known = draftTerms(s)}
    {@const translations = translationsOf(s)}
    <li
      class="caption {s.stage}"
      animate:slide={{ duration: 200, edge }}
      in:fly={{ y: 16 * from, duration: 200 }}
      out:fade={{ duration: replacing() ? 0 : 400 }}
    >
      {#snippet source()}
        {#if showsSource(s, display)}
          <p
            class="source"
            lang={s.lang}
            style={fontCss(look?.languages[s.lang])}
            style:--font={fontVar(look?.languages[s.lang]?.font)}
            style:--source-size={sizeOf(s.lang)}
            {@attach nowrap && clipped}
          >
            <!-- partial / final は増えた文字だけをフェードさせ、enriched ではふりがなとアイコンを足す。
                 途中から付いていたものは、出し直して見えないよう足し直さない。確定で初めて見つかった
                 用語にだけ演出を付ける -->
            <span class="line"
              >{#if s.enriched}<span class:fresh={!s.tokens}
                  ><Rich
                    tokens={s.enriched.source}
                    lang={s.lang}
                    furigana={display?.furigana}
                    {known}
                  /></span
                >{:else}<GrowingText
                  text={s.text}
                  tokens={s.tokens}
                  furigana={display?.furigana}
                />{/if}</span
            >
          </p>
        {/if}
      {/snippet}
      <!-- 並びは DOM の順で決める（端の余白や動きの向きを、そのまま使えるように） -->
      {#each rowOrder(Object.keys(translations), s.fixedRows?.targets ?? targets, s.fixedRows?.position ?? display?.sourcePosition ?? 0) as lang (lang ?? "")}
        {#if lang === null}
          {@render source()}
        {:else}
          <p
            class="translation"
            {lang}
            style={fontCss(look?.languages[lang])}
            style:--font={fontVar(look?.languages[lang]?.font)}
            style:--translation-size={sizeOf(lang)}
            in:fly={{ y: 8 * from, duration: 250 }}
            {@attach nowrap && clipped}
          >
            <span class="line"
              ><Rich
                tokens={translations[lang] ?? []}
                {lang}
                furigana={display?.furigana}
                known={s.enriched && known}
              /></span
            >
          </p>
        {/if}
      {/each}
    </li>
  {/each}
</ol>

<style>
  /* OBS の「カスタム CSS」で上書きできるよう、見た目は変数にまとめる */
  :global(:root) {
    --source-size: 40px;
    --translation-size: 26px;
    --text-color: #fff;
    --hero-color: #ff7ab6;
    --ability-color: #8fd8ff;
    --person-color: #ffe27a;
    --pending-color: #c8c8c8;
    --outline-color: rgb(0 0 0 / 0.85);
    --gap: 12px;
  }
  /* オーバーレイは字幕の箱（置く場所は OBS で決める）。下から積み重ね、標準では箱の幅で折り返す */
  .captions {
    position: absolute;
    inset: auto 0 0 0;
    margin: 0;
    padding: 0 12px 8px;
    list-style: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--gap);
    text-align: center;
    color: var(--text-color);
  }
  /* 半透明の帯: 明るい場面でも読めるよう、行ごとに帯を敷く（標準では縁取りを細くし、影を消す。text-style.ts） */
  .captions[data-background="band"] p {
    padding: 0.08em 0.45em;
    border-radius: 0.2em;
    background: var(--band-color, rgb(0 0 0 / 0.62));
  }
  /* 帯は行の幅だけにする（揃えは .captions の align-items に合わせる） */
  .caption {
    display: flex;
    flex-direction: column;
    align-items: inherit;
    max-width: 100%;
    transform-origin: var(--caption-origin);
  }
  .caption:global([data-overflow]) {
    visibility: hidden;
  }
  /* 上の端に出す: 新しい字幕がいちばん上で、古い字幕は下へ下がる。1 つの字幕の中の並び（話した言葉、翻訳）は変えない */
  .captions[data-edge="top"] {
    inset: 0 0 auto 0;
    flex-direction: column-reverse;
    padding: 8px 12px 0;
  }
  .captions[data-align="left"] {
    align-items: flex-start;
    text-align: left;
  }
  .captions[data-align="right"] {
    align-items: flex-end;
    text-align: right;
  }
  /* 縁取りの太さは行ごとの文字の大きさに合わせる（em は要素自身の font-size で決まる） */
  p {
    margin: 0;
    /* 太い縁取りや大きな影が箱の端で切れないよう、余白に収まらない分だけ内側に寄せる */
    margin-inline: max(0px, calc(var(--edge, 0px) - 12px));
    line-height: var(--line-height, 1.5);
    font-weight: 700;
    /* 文節で折り返す。ふりがなの付いた文は長い 1 文節に見えることがあるので、箱に収まらなければ途中でも折る */
    word-break: auto-phrase;
    overflow-wrap: anywhere;
    -webkit-text-stroke: var(--outline-width, 0.18em) var(--outline-color);
    paint-order: stroke fill;
    text-shadow: var(
      --text-shadow,
      0 0.05em var(--shadow-blur, 0.15em) var(--shadow-color, rgb(0 0 0 / 0.6))
    );
  }
  /* 折り返さない: 1 行のまま出す。箱に収まらなければ、最新の側（行の終わり）を残して頭を切る。
     縁取り、影、ふりがなは行の上下にはみ出すので、切るのは横だけにする */
  .captions[data-wrap="off"] p {
    --inset: max(0px, var(--edge, 0px) - 12px);
    display: flex;
    justify-content: flex-end;
    box-sizing: border-box;
    margin-inline: var(--inset);
    max-width: calc(100% - 2 * var(--inset));
    overflow-x: clip;
    white-space: nowrap;
  }
  /* 帯がないときは、行の終わりの縁取りが切れないよう、切る位置を縁取りのぶん外へ広げる（文字の位置は変えない） */
  .captions[data-wrap="off"][data-background="outline"] p {
    --inset: calc(-1 * min(var(--edge, 0px), 12px));
    padding-inline: var(--edge, 0px);
  }
  /* 頭が切れているときは、切れ目から文字をぼかして消す（続きが左にあると分かるように。切れ目の位置は clipped.ts が
     --cut に入れる。収まっていれば、どこも消さない）。マスクは箱の外を描かないので、縁取り、影、ふりがなのぶん
     箱を広げておく（文字の位置は変えない） */
  .captions[data-wrap="off"] .line {
    --room: max(1em, var(--edge, 0px));
    flex: none;
    margin: calc(-1 * var(--room));
    padding: var(--room);
    -webkit-mask-image: linear-gradient(
      to right,
      transparent var(--cut, -2em),
      #000 calc(var(--cut, -2em) + 1.5em)
    );
    mask-image: linear-gradient(
      to right,
      transparent var(--cut, -2em),
      #000 calc(var(--cut, -2em) + 1.5em)
    );
  }
  .caption:last-child p:last-child {
    margin-bottom: max(0px, calc(var(--edge, 0px) - 8px));
  }
  .captions[data-edge="top"] .caption:last-child p:last-child {
    margin-bottom: 0;
  }
  .captions[data-edge="top"] .caption:last-child p:first-child {
    margin-top: max(0px, calc(var(--edge, 0px) - 8px));
  }
  .source {
    font-size: var(--source-size);
  }
  .translation {
    font-size: var(--translation-size);
  }
  /* 確定前（partial / final）は色を落とし、enriched で白くなる */
  .source {
    transition: color 300ms ease-out;
  }
  .partial .source,
  .final .source {
    color: var(--pending-color);
  }
  /* enriched になったら、ふりがな・アイコン・用語の色を後から重ねる（文字の位置は変えない） */
  .caption :global(.fresh rt),
  .caption :global(.fresh .icon) {
    animation: reveal 300ms ease-out;
  }
  .caption :global(.fresh .entity),
  .caption :global(.entity.fresh) {
    animation: tint 400ms ease-out;
  }
  @keyframes reveal {
    from {
      opacity: 0;
    }
  }
  @keyframes tint {
    from {
      color: var(--text-color);
    }
  }
</style>
