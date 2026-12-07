<script lang="ts">
  // 字幕の出し方の、小さな動く見本。「入れ替える」は 1 本の線が入れ替わり、「積み上げる」は線が出す端から足されて
  // 反対の端へ動く。動きを減らす設定の人には、止まった絵を出す
  import type { Edge } from "../../generated/Edge";

  let { flow, edge = "bottom" }: { flow: "one" | "stack"; edge?: Edge } = $props();
</script>

<span class="icon" data-edge={edge} aria-hidden="true">
  {#if flow === "one"}
    <i class="swap long"></i><i class="swap short"></i>
  {:else}
    <span class="roll"><i></i><i></i><i></i><i></i></span>
  {/if}
</span>

<style>
  /* 線は高さ 4px、間は 3px。3 本ぶんの高さだけを見せる */
  .icon {
    position: relative;
    display: inline-flex;
    width: 20px;
    height: 18px;
    flex: none;
    flex-direction: column;
    justify-content: flex-end;
    overflow: hidden;
  }
  .icon[data-edge="top"] {
    justify-content: flex-start;
  }
  i {
    display: block;
    height: 4px;
    flex: none;
    border-radius: 2px;
    background: currentColor;
  }
  /* 入れ替える: 長い線と短い線が、同じ場所で入れ替わる。積まないので端には寄せず、真ん中に置く */
  .swap {
    position: absolute;
    inset: 0;
    margin: auto;
    animation: swap 3s infinite;
  }
  .short {
    width: 60%;
    animation-delay: -1.5s;
  }
  @keyframes swap {
    0%,
    45% {
      opacity: 1;
    }
    50%,
    100% {
      opacity: 0;
    }
  }
  /* 積み上げる: 4 本を 1 本ぶんずらした所から戻す。線はどれも同じなので、繰り返しの継ぎ目は見えない */
  .roll {
    display: flex;
    flex-direction: column;
    gap: 3px;
    animation: roll 1.8s infinite;
    --from: 7px;
  }
  .icon[data-edge="top"] .roll {
    --from: -7px;
  }
  @keyframes roll {
    0% {
      transform: translateY(var(--from));
    }
    35%,
    100% {
      transform: translateY(0);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .swap,
    .roll {
      animation: none;
    }
    .short {
      display: none;
    }
  }
</style>
