# Deadlock Jimaku

[日本語](README.md) · [Project website](https://jimaku.deadlock.jp/en/) · [Releases](https://github.com/Chiji1108/deadlock-jimaku/releases) · [What’s new](CHANGELOG.en.md)

Live captions for Deadlock streams on OBS Studio. Viewers can follow what you say, see translations in up to four languages, and recognize heroes, abilities and items by their icons. You can also show rank, item details and purchases as separate browser sources. This is an unofficial community project.

These instructions cover **0.15 and later**. Check the version on the Releases page before downloading. Some operating systems still display the app’s original name, **Deadlock字幕**.

![Studio with English captions and two translations](web/public/announce/0.15.0-en.png)

## Set up your first scene

1. Install Jimaku on the computer running OBS Studio 31 or later. Start with Google Chrome installed. The default mode works without an API key.
2. Open **Studio**. Use the globe at the top to choose English or Japanese. Under **Speaking in**, choose the language you speak into your microphone. Choose a microphone and add any other languages under **Translate to**.
3. Drag **Drag to OBS** onto the scene preview in OBS. If dragging is unavailable, add a **Browser** source, paste the URL from **Copy URL** and use the dimensions in **Setup help**.
4. Click **Test in OBS** before going live. This sends a sample to the overlay without using your microphone. If you can see it, click **Start captions**, allow microphone access and say “Haze is pushing the left lane”. Keep the small Chrome window open while captioning.

**Nothing in OBS?** Check that the browser source is visible in the current scene and Jimaku is running. Try the sample again. If it appears but your speech does not, check the microphone and permissions in both the app and Chrome. A browser source can lose its connection when hidden, so test on the scene you plan to use.

### Downloads

| Platform | File on the [release page](https://github.com/Chiji1108/deadlock-jimaku/releases) |
|---|---|
| Windows 10 or 11, x64 | `deadlock-jimaku_x64-setup.exe`. The installer is unsigned. Verify its origin before opening. |
| macOS 11 or newer, Apple silicon or Intel | `deadlock-jimaku_universal.dmg`. Drag the app to Applications. |
| Linux, x86-64 | `deadlock-jimaku_amd64.AppImage`. Make the file executable. Install `ca-certificates` for online features. Some releases also offer a Debian or RPM package. |

## Choose what viewers see

- **Speaking in** controls recognition and the source dictionary. Changing the interface language preserves your microphone, overlays and translations. Existing installations keep their language choices.
- **Translate to** accepts up to four other languages. Leave it empty to show just your speech. Choosing one of your translation languages as the spoken language swaps it with the previous spoken language.
- **Deadlock mode** highlights game terms. The dictionary, test captions and overlay selectors cover the 29 game locales. For some locales the game data only contains English names. Recognition and translation availability depend on the engine and language pair. Japanese readings apply to Japanese text.
- To show rank or item information in a different language, set it on that overlay’s page. Test your scene after changing the layout or font size.

## Check a name before going live

Open **Glossary → Test**. Pick the language you speak, enter a sentence and select a numbered match to see the reason. With “Seven is down for seven seconds”, the first Seven is a hero and the second counts time. **Add rule** lets you change just the use before “seconds”. Plain text stays in the caption. The test stays on your device, even in Recommended mode. Visiting a new language can download a game dictionary.

**Rules** lists your conditions in priority order and lets you turn built-in exceptions on or off. Search **Dictionary** by a translated name, an English name or a nickname. Under **Your terms**, you can add a phrase with spellings in other languages. Add people and aliases under **Profiles**.

In Recommended mode, the PC handles interim terms. On final captions the server checks the remaining matches in context after applying your rules, names and personal terms. You can restrict AI checks to ambiguous matches or turn them off. Turning off term checks leaves your transcription and translation settings in place, including any paid services. The latest on-stream decision is shown separately from the local test. See the [English measurements and limitations](experiments/results/term-decisions-015.md). We also [checked two clear game names in each of the 29 languages](experiments/results/global-015.md). Recognition of everyday speech in those languages needs further testing.

## Cost and privacy

**Chrome** uses Google’s speech recognition. **Recommended** also sends speech and text through the project’s server to the model providers during the free beta. You can review the [active models](https://api.jimaku.deadlock.jp/v2/models), [terms](https://jimaku.deadlock.jp/en/terms) and [privacy policy](https://jimaku.deadlock.jp/en/privacy) before enabling it. A daily limit applies. Recommended continues in Chrome mode when the beta limit is reached, even if you saved paid API keys.

**Local** downloads models and processes your audio and captions on your computer. Some other modes use your own paid API keys. Check the selected mode before starting.

## Updating from 0.14

Update on the same computer and OS user profile to keep your settings, names, glossary and stats. Your free beta usage and daily limit stay with the same anonymous account. There’s no registration form or login step.

Jimaku saves settings, names, glossary entries and stats in `data.db`. It keeps a local copy in `data.db.backup`. If the database is damaged, Jimaku tries to recover it from local changes or the backup and leaves the mic off. If you see **Retry save** after stopping captions, check disk space and write permissions, then retry before quitting.

API keys and free beta credentials stay in your system credential manager. Copying the database to another computer won’t move your free beta access. If you lose all of your beta credentials, Jimaku can’t recover your previous account. See the [upgrade and recovery test results in Japanese](experiments/results/storage-015.md).

## Development

With [mise](https://mise.jdx.dev/) installed, run

```sh
mise install
mise exec -- pnpm install --frozen-lockfile
mise run dev
```

The [architecture notes](DESIGN.md) and [release procedure](README.md#リリースの作り方) are in Japanese. Run `mise exec -- pnpm --dir web build` before `mise run check` so the font tests see the current site. Run `mise run studio-smoke` with Google Chrome installed for a temporary, offline migration and overlay test. Run `mise run account-smoke` to test anonymous access and recovery with a temporary local Worker and database. See the [upgrade tests and storage measurements](experiments/results/storage-015.md) (Japanese). The [English speech evaluation](experiments/results/english-015.md) includes commands to reproduce the term checks and rate-limit scenarios without credentials.

See [LICENSE.md](LICENSE.md) and [third-party notices](notices/third-party.txt).

Run `mise exec -- node frontend/scripts/site-smoke.mjs` after the site build to check the English and Japanese pages, including the 29-language demo on a slow connection. It uses local files and Chrome. Set `STUDIO_WEBKIT` to a Playwright WebKit launcher to repeat the browser checks in WebKit.
