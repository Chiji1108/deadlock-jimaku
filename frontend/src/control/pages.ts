import BookAIcon from "@lucide/svelte/icons/book-a";
import CaptionsIcon from "@lucide/svelte/icons/captions";
import ChartColumnIcon from "@lucide/svelte/icons/chart-column";
import KeyRoundIcon from "@lucide/svelte/icons/key-round";
import MicIcon from "@lucide/svelte/icons/mic";
import PackageIcon from "@lucide/svelte/icons/package";
import PanelsIcon from "@lucide/svelte/icons/panels-top-left";
import ShoppingCartIcon from "@lucide/svelte/icons/shopping-cart";
import TrophyIcon from "@lucide/svelte/icons/trophy";
import UserRoundIcon from "@lucide/svelte/icons/user-round";
import WorkflowIcon from "@lucide/svelte/icons/workflow";
import type { Component } from "svelte";
import type { Overlay } from "../generated/Overlay";
import type { Page } from "./messages/studio";

export type Entry = {
  id: Page;
  icon: typeof PanelsIcon;
  load: () => Promise<{ default: Component }>;
  heading?: "overlays" | "setup";
  wide?: boolean;
  overlay?: Overlay;
};

export const pages: Entry[] = [
  { id: "home", icon: PanelsIcon, load: () => import("./tabs/HomeTab.svelte"), wide: true },
  { id: "stats", icon: ChartColumnIcon, load: () => import("./tabs/StatsTab.svelte") },
  {
    id: "display",
    icon: CaptionsIcon,
    load: () => import("./tabs/DisplayTab.svelte"),
    wide: true,
    heading: "overlays",
    overlay: "subtitles",
  },
  {
    id: "items",
    icon: PackageIcon,
    load: () => import("./tabs/ItemsTab.svelte"),
    wide: true,
    overlay: "items",
  },
  {
    id: "rank",
    icon: TrophyIcon,
    load: () => import("./tabs/RankTab.svelte"),
    wide: true,
    overlay: "rank",
  },
  {
    id: "purchases",
    icon: ShoppingCartIcon,
    load: () => import("./tabs/PurchasesTab.svelte"),
    wide: true,
    overlay: "purchases",
  },
  { id: "audio", icon: MicIcon, load: () => import("./tabs/AudioTab.svelte"), heading: "setup" },
  { id: "engines", icon: WorkflowIcon, load: () => import("./tabs/EnginesTab.svelte") },
  { id: "people", icon: UserRoundIcon, load: () => import("./tabs/PeopleTab.svelte"), wide: true },
  { id: "words", icon: BookAIcon, load: () => import("./tabs/WordsTab.svelte"), wide: true },
  { id: "keys", icon: KeyRoundIcon, load: () => import("./tabs/KeysTab.svelte") },
];
