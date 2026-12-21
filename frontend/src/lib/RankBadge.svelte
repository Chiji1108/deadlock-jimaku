<script lang="ts">
  // ランクの見た目。OBS のオーバーレイと LP の見本で同じものを使う
  import { TextMorph } from "torph/svelte";
  import type { LeaderboardRank } from "../generated/LeaderboardRank";
  import type { RankContent } from "../generated/RankContent";
  import type { Align } from "../generated/Align";
  import type { RankLayout } from "../generated/RankLayout";
  import type { RankState } from "../generated/RankState";
  import type { RankStyle } from "../generated/RankStyle";
  import { fontVar } from "./overlay-fonts";
  import { regionName } from "./regions";
  import { fontCss, textVars } from "./text-style";

  let {
    rank,
    lang,
    content,
    layout = "row",
    align = "center",
    look,
  }: {
    rank: RankState;
    lang: string;
    content: RankContent;
    /** アイコンと名前の並べ方。縦なら、アイコンの下に名前とゲージを出す */
    layout?: RankLayout;
    /** 縦に並べるときの揃え方 */
    align?: Align;
    look?: RankStyle;
  } = $props();

  /** 標準の影に合わせ、ぼかしは --scale に比例する 16px を元にする */
  const BLUR_EM = "calc(16px * var(--scale))";
  const font = $derived(fontCss(look));

  /** リーダーボードの順位。選んだ言語にそろえる（日本語は「アジア 12位」、ほかは「#12 Asia」） */
  const placement = (l: LeaderboardRank) =>
    lang === "ja"
      ? `${regionName(l.region, lang)} ${number(l.rank)}位`
      : `#${number(l.rank)} ${regionName(l.region, lang)}`;

  /** ランク名を出す言語（選んだ言語の名前がなければ英語） */
  const shown = $derived(rank.names[lang] ? lang : "en");
  const label = $derived.by(() => {
    const name = rank.names[shown];
    // 未ランクはサブランクを出さない。名前がまだ取れていなければ数字だけにしない。
    // サブランクはゲームと同じローマ数字
    const subrank = ["I", "II", "III", "IV", "V", "VI"][rank.subrank - 1];
    return [name, name && rank.subrank > 0 ? subrank : undefined].filter(Boolean).join(" ");
  });
  const ratio = $derived(rank.progress ? rank.progress.value / rank.progress.max : 0);
  const number = (n: number) => n.toLocaleString(lang);
</script>

<div
  class="rank"
  data-layout={layout}
  data-content={content}
  data-align={align}
  lang={shown}
  style={look && textVars(look, BLUR_EM)}
  style:--font={fontVar(look?.font)}
  style:--text-scale={look?.size}
  style:--gauge-height={look?.gauge.height}
  style:--gauge-color={look?.gauge.color}
>
  <!-- アイコンが届くまでは同じ大きさの枠だけを出し、届いたときに文字がずれないようにする -->
  {#if rank.image}<img class="badge" src={rank.image} alt="" />{:else}<span class="badge pending"
    ></span>{/if}
  <!-- 1 行目: ランク名、2 行目: ゲージ。出すものは操作パネルで選ぶ -->
  {#if content !== "icon"}<div class="text">
      {#if label && content !== "bar"}<p class="name" style={font}>{label}</p>{/if}
      {#if content === "name"}
        <!-- 名前だけ -->
      {:else if rank.leaderboard}
        <!-- エターナスは上のティアがないので、リーダーボードの順位を出す -->
        <p class="points" {lang} style={font}>{placement(rank.leaderboard)}</p>
      {:else if rank.progress}
        <div class="bar">
          <div class="fill" style:width="{ratio * 100}%"></div>
        </div>
      {:else if rank.points !== undefined}
        <!-- 順位が取れないエターナスは、累積のポイントを出す。変わったら桁ごとに数字を動かす -->
        <p class="points" {lang} style={font}>
          <TextMorph text={number(rank.points)} as="span" duration={600} />
          <span class="unit">RP</span>
        </p>
      {/if}
    </div>{/if}
</div>

<style>
  /* OBS の「カスタム CSS」で上書きできるよう、見た目は変数にまとめる。
     大きさは基準のソース（rankBasis）での px に、ソースの大きさとの比（--scale）を掛ける。
     --scale は親で変えられるよう、掛け算は使う場所に置く */
  :global(:root) {
    --scale: 1;
    --text-color: #fff;
    --gauge-color: rgb(255 255 255 / 0.9);
    --outline-color: rgb(0 0 0 / 0.85);
  }
  .rank {
    display: inline-flex;
    align-items: center;
    gap: calc(14px * var(--scale));
    padding: calc(8px * var(--scale));
    /* 太い縁取りや大きな影が箱の右端で切れないよう、余白を超えた分だけ広げる */
    padding-inline-end: max(calc(8px * var(--scale)), var(--edge, 0px));
    color: var(--text-color);
    -webkit-text-stroke: var(--outline-width, 0.16em) var(--outline-color);
    paint-order: stroke fill;
    text-shadow: var(
      --text-shadow,
      0 calc(2px * var(--scale)) var(--shadow-blur, calc(6px * var(--scale)))
        var(--shadow-color, rgb(0 0 0 / 0.6))
    );
  }
  /* 縦に並べる: アイコンの下に名前とゲージ。左右の余白は同じにして、選んだ側（標準は真ん中）で揃える */
  .rank[data-layout="column"] {
    flex-direction: column;
    gap: calc(4px * var(--scale));
    padding-inline: max(calc(8px * var(--scale)), var(--edge, 0px));
    text-align: center;
  }
  .rank[data-layout="column"] .text {
    align-items: center;
    gap: calc(4px * var(--scale));
  }
  .rank[data-layout="column"][data-align="left"] {
    align-items: flex-start;
    text-align: start;
  }
  .rank[data-layout="column"][data-align="right"] {
    align-items: flex-end;
    text-align: end;
  }
  .rank[data-layout="column"][data-align="left"] .text {
    align-items: flex-start;
  }
  .rank[data-layout="column"][data-align="right"] .text {
    align-items: flex-end;
  }
  /* 縦は幅を取れない所に置くので、名前はアイコンに添える大きさにする（横と同じ大きさだと、名前がアイコンの 3 倍の幅になる） */
  .rank[data-layout="column"] .name {
    font-size: var(--name-size, calc(20px * var(--scale) * var(--text-scale, 1)));
  }
  .rank[data-layout="column"] .points {
    font-size: var(--points-size, calc(16px * var(--scale) * var(--text-scale, 1)));
  }
  /* ゲージは名前の幅に伸ばす（中央で揃えると、中身のない棒は最小の幅に縮む） */
  .rank[data-layout="column"] .bar {
    align-self: stretch;
  }
  /* 名前を出さないときは、ゲージをアイコンの見えている形の幅に合わせる（名前の幅に合わせる長さだと、アイコンより横に出る） */
  .rank[data-layout="column"][data-content="bar"] .bar {
    align-self: center;
    width: var(--gauge-thin-width, calc(72px * var(--scale)));
    min-width: 0;
  }
  .badge {
    width: var(--badge-size, calc(96px * var(--scale)));
    height: var(--badge-size, calc(96px * var(--scale)));
    object-fit: contain;
    filter: drop-shadow(0 calc(2px * var(--scale)) calc(6px * var(--scale)) rgb(0 0 0 / 0.6));
  }
  .pending {
    box-sizing: border-box;
    border: calc(3px * var(--scale)) solid rgb(255 255 255 / 0.3);
    border-radius: 50%;
    /* アイコンの画像は透明な縁を含むので、見えている形の大きさに合わせる */
    scale: 0.8;
    filter: none;
  }
  p {
    margin: 0;
    font-weight: 800;
    line-height: 1.2;
  }
  /* ティアの色はゲームの中で見かけないので使わず、字幕と同じく白に黒の縁取り */
  .name {
    font-size: var(--name-size, calc(34px * var(--scale) * var(--text-scale, 1)));
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: calc(6px * var(--scale));
  }
  /* 幅はランク名に合わせる（短い名前でも進み具合が読める長さは残す）。変数の名前は、ポイントを重ねる太いゲージがあったころのまま */
  .bar {
    position: relative;
    min-width: var(--gauge-thin-width, calc(120px * var(--scale)));
    height: var(--gauge-thin-height, calc(var(--gauge-height, 12) * 1px * var(--scale)));
    border-radius: 999px;
    background: rgb(0 0 0 / 0.55);
    box-shadow: 0 0 0 calc(2px * var(--scale)) rgb(0 0 0 / 0.6);
    overflow: hidden;
  }
  .fill {
    position: absolute;
    inset: 0 auto 0 0;
    background: var(--gauge-color);
    transition: width 0.6s ease-out;
  }
  .points {
    font-size: var(--points-size, calc(20px * var(--scale) * var(--text-scale, 1)));
    font-variant-numeric: tabular-nums;
  }
  .unit {
    font-size: 0.7em;
    opacity: 0.75;
  }
</style>
