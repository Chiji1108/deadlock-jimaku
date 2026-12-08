<script lang="ts">
  // ランクの「出すもの」と「並べ方」の、小さな見本。丸がアイコン、太い線が名前、細い線がゲージ。
  // 選択肢ごとに、いま選んでいるもう片方の設定と組み合わせた形を描く
  import type { RankContent } from "../../generated/RankContent";
  import type { RankLayout } from "../../generated/RankLayout";

  let { content, layout }: { content: RankContent; layout: RankLayout } = $props();
</script>

<span class="icon" data-layout={layout} aria-hidden="true">
  <i class="badge"></i>
  {#if content !== "icon"}
    <span class="text">
      {#if content !== "bar"}<i class="name"></i>{/if}
      {#if content !== "name"}<i class="gauge"></i>{/if}
    </span>
  {/if}
</span>

<style>
  .icon {
    display: inline-flex;
    width: 46px;
    height: 32px;
    flex: none;
    align-items: center;
    justify-content: center;
    gap: 4px;
  }
  .icon[data-layout="column"] {
    flex-direction: column;
    gap: 3px;
  }
  i {
    display: block;
    flex: none;
  }
  .badge {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: currentColor;
  }
  .text {
    display: flex;
    width: 24px;
    flex-direction: column;
    gap: 3px;
  }
  .name {
    height: 5px;
    border-radius: 2.5px;
    background: currentColor;
  }
  /* ゲージは、薄い棒の左側だけを塗って、名前の線と見分ける */
  .gauge {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(
      to right,
      currentColor 60%,
      color-mix(in srgb, currentColor 35%, transparent) 60%
    );
  }
</style>
