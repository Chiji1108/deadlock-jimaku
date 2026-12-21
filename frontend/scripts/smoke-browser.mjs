import { chromium, webkit } from "playwright-core";

/** CI uses the installed Chrome. Local macOS checks can also run against Playwright WebKit. */
export const launchBrowser = () =>
  process.env.STUDIO_WEBKIT
    ? webkit.launch({ executablePath: process.env.STUDIO_WEBKIT })
    : chromium.launch({ channel: "chrome" });
