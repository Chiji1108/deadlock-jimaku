import { engineCatalog } from "../lib/engines";
import { status } from "./messages/status";
import { about } from "./messages/about";
import { style } from "./messages/style";
import { beta } from "./messages/beta";
import { captions } from "./messages/captions";
import { profiles } from "./messages/profiles";
import { audio } from "./messages/audio";
import { common } from "./messages/common";
import { termReview } from "./messages/term-review";
import { glossary } from "./messages/glossary";
import { fonts } from "./messages/fonts";
import { items } from "./messages/items";
import { modes } from "./messages/modes";
import { keys } from "./messages/keys";
import { obs } from "./messages/obs";
import { stats } from "./messages/stats";
import { rank } from "./messages/rank";
import { ui } from "../lib/locale.svelte";
import { studio } from "./messages/studio";

/** 画面を作り直さずに、入力途中の値を残したまま切り替える。 */
export const copy = {
  get engines() {
    return engineCatalog[ui.locale];
  },
  get studio() {
    return studio[ui.locale];
  },
  get status() {
    return status[ui.locale];
  },
  get about() {
    return about[ui.locale];
  },
  get style() {
    return style[ui.locale];
  },
  get beta() {
    return beta[ui.locale];
  },
  get captions() {
    return captions[ui.locale];
  },
  get profiles() {
    return profiles[ui.locale];
  },
  get audio() {
    return audio[ui.locale];
  },
  get common() {
    return common[ui.locale];
  },
  get review() {
    return termReview[ui.locale];
  },
  get glossary() {
    return glossary[ui.locale];
  },
  get fonts() {
    return fonts[ui.locale];
  },
  get items() {
    return items[ui.locale];
  },
  get modes() {
    return modes[ui.locale];
  },
  get keys() {
    return keys[ui.locale];
  },
  get obs() {
    return obs[ui.locale];
  },
  get stats() {
    return stats[ui.locale];
  },
  get rank() {
    return rank[ui.locale];
  },
};
