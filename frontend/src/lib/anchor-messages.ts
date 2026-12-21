import type { Locale } from "../generated/Locale";

const ja = {
  topLeft: "左上",
  top: "上",
  topRight: "右上",
  left: "左",
  center: "中央",
  right: "右",
  bottomLeft: "左下",
  bottom: "下",
  bottomRight: "右下",
};

const en: typeof ja = {
  topLeft: "Top left",
  top: "Top",
  topRight: "Top right",
  left: "Left",
  center: "Center",
  right: "Right",
  bottomLeft: "Bottom left",
  bottom: "Bottom",
  bottomRight: "Bottom right",
};

export const anchor = { ja, en } satisfies Record<Locale, typeof ja>;
