//! WebView が閉じていても使う、OS の通知とメニューの文言。
use std::sync::Arc;

use overlays_core::{locale::Locale, store::Store};
use tauri::{AppHandle, Manager};

pub struct Strings {
    pub title: &'static str,
    pub started: &'static str,
    pub stopped: &'static str,
    pub interrupted: [&'static str; 2],
    pub shortcut_error: [&'static str; 2],
    pub update_title: &'static str,
    pub update: &'static str,
    pub later: &'static str,
    pub update_failed: &'static str,
    pub confirm: fn(&str, &str) -> String,
    #[cfg(not(target_os = "linux"))]
    pub tray: Tray,
}

#[cfg(not(target_os = "linux"))]
pub struct Tray {
    pub open: &'static str,
    pub quit: &'static str,
    pub start: &'static str,
    pub stop: &'static str,
    pub idle: &'static str,
    pub live: &'static str,
    pub failed: &'static str,
    pub close: &'static str,
}

pub fn current(app: &AppHandle) -> &'static Strings {
    labels(app.state::<Arc<Store>>().saved().ui_language.resolve())
}

pub fn labels(locale: Locale) -> &'static Strings {
    match locale {
        Locale::En => &EN,
        Locale::Ja => &JA,
    }
}

const EN: Strings = Strings {
    title: "Deadlock Jimaku",
    started: "Captions started",
    stopped: "Captions stopped",
    interrupted: [
        "Captions interrupted",
        "Open Deadlock Jimaku to see what went wrong.",
    ],
    shortcut_error: [
        "Shortcut unavailable",
        "Another app may be using this shortcut. Choose a different one in Deadlock Jimaku.",
    ],
    update_title: "Update Deadlock Jimaku",
    update: "Update and restart",
    later: "Later",
    update_failed: "Couldn’t install the update. Try again in a moment.",
    confirm: |new, current| {
        format!(
            "Version {new} is available. You’re using {current}.\nUpdate and restart? This will interrupt captions."
        )
    },
    #[cfg(not(target_os = "linux"))]
    tray: Tray {
        open: "Open Deadlock Jimaku",
        quit: "Quit",
        start: "Start captions",
        stop: "Stop captions",
        idle: "Deadlock Jimaku · Captions off",
        live: "Deadlock Jimaku · Captioning",
        failed: "Deadlock Jimaku · Captions interrupted",
        close: if cfg!(target_os = "macos") {
            "Deadlock Jimaku keeps running when you close this window. To exit, choose Quit from its menu bar icon."
        } else {
            "Deadlock Jimaku keeps running when you close this window. To exit, choose Quit from its system tray icon."
        },
    },
};

const JA: Strings = Strings {
    title: "Deadlock字幕",
    started: "字幕を始めました",
    stopped: "字幕を止めました",
    interrupted: [
        "字幕が止まりました",
        "Deadlock字幕を開いて、理由を確かめてください",
    ],
    shortcut_error: [
        "ホットキーを登録できませんでした",
        "ほかのアプリが使っているキーかもしれません。Deadlock字幕で、別のキーを選んでください",
    ],
    update_title: "Deadlock字幕の更新",
    update: "更新する",
    later: "あとで",
    update_failed: "更新できませんでした。少し待って、もう一度試してください。",
    confirm: |new, current| {
        format!(
            "新しい版（{new}）があります。今の版は {current} です。\n更新して再起動しますか？（字幕は一度止まります）"
        )
    },
    #[cfg(not(target_os = "linux"))]
    tray: Tray {
        open: "開く",
        quit: "終了",
        start: "字幕を始める",
        stop: "字幕を止める",
        idle: "Deadlock字幕（停止中）",
        live: "Deadlock字幕（字幕を出しています）",
        failed: "Deadlock字幕（字幕が止まっています）",
        close: if cfg!(target_os = "macos") {
            "Deadlock字幕は閉じても動き続けます。終了するときは、メニューバーのアイコンから「終了」を選んでください。"
        } else {
            "Deadlock字幕は閉じても動き続けます。終了するときは、タスクバーの通知領域のアイコンから「終了」を選んでください。"
        },
    },
};
