//! ウィンドウを閉じても字幕とオーバーレイを止めないよう、トレイに常駐する（DESIGN.md 13.6）。
//! Linux はトレイの出ない環境があり、閉じると戻せなくなるので使わない。

use std::sync::Arc;

use overlays_core::settings::SettingsPatch;
use overlays_core::store::Store;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, Manager, Window};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::broadcast::error::RecvError;

use crate::strings::Tray;
use crate::{show_window, strings, toggle_subtitles};

const OPEN: &str = "open";
const TOGGLE: &str = "toggle";
const QUIT: &str = "quit";

/// トレイに出す状態。字幕が止まったことは、ウィンドウを閉じていてもここで分かるようにする
#[derive(Clone, Copy, PartialEq)]
enum State {
    Stopped,
    Running,
    Failed,
}

impl State {
    fn of(store: &Store) -> Self {
        match (
            store.settings().transcription_enabled,
            store.transcription_error(),
        ) {
            (false, _) => Self::Stopped,
            (true, None) => Self::Running,
            (true, Some(_)) => Self::Failed,
        }
    }

    fn toggle_label(self, labels: &Tray) -> &'static str {
        match self {
            Self::Stopped => labels.start,
            Self::Running | Self::Failed => labels.stop,
        }
    }

    fn tooltip(self, labels: &Tray) -> &'static str {
        match self {
            Self::Stopped => labels.idle,
            Self::Running => labels.live,
            Self::Failed => labels.failed,
        }
    }
}

pub fn install(app: &App, store: Arc<Store>) -> tauri::Result<()> {
    let mut locale = store.settings().ui_language.resolve();
    let labels = &strings::labels(locale).tray;
    let mut state = State::of(&store);
    let open = MenuItem::with_id(app, OPEN, labels.open, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT, labels.quit, true, None::<&str>)?;
    let toggle = MenuItem::with_id(app, TOGGLE, state.toggle_label(labels), true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[&open, &toggle, &PredefinedMenuItem::separator(app)?, &quit],
    )?;
    let on_menu = store.clone();
    let tray = TrayIconBuilder::new()
        .icon(tauri::include_image!("icons/32x32.png"))
        .tooltip(state.tooltip(labels))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id.as_ref() {
            OPEN => show_window(app),
            TOGGLE => toggle_subtitles(app.clone(), on_menu.clone(), false),
            QUIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        })
        .build(app)?;

    let mut messages = store.subscribe();
    tauri::async_runtime::spawn(async move {
        loop {
            if let Err(RecvError::Closed) = messages.recv().await {
                return;
            }
            let next = State::of(&store);
            let language = store.settings().ui_language.resolve();
            if next == state && language == locale {
                continue;
            }
            let labels = &strings::labels(language).tray;
            if locale != language {
                if let Err(e) = open
                    .set_text(labels.open)
                    .and_then(|_| quit.set_text(labels.quit))
                {
                    tracing::warn!("tray language: {e}");
                }
                locale = language;
            }
            state = next;
            if let Err(e) = toggle.set_text(state.toggle_label(labels)) {
                tracing::warn!("tray menu: {e}");
            }
            if let Err(e) = tray.set_tooltip(Some(state.tooltip(labels))) {
                tracing::warn!("tray tooltip: {e}");
            }
        }
    });
    Ok(())
}

/// 閉じるボタンで WebView ごとウィンドウを閉じ、メモリを空ける。字幕はアプリの本体で動き続ける。
/// 動き続けていることは初回だけ、閉じる前に知らせる
pub fn close(window: &Window) {
    let store = window.state::<Arc<Store>>();
    if store.settings().tray_notice_seen {
        destroy(window);
        return;
    }
    let shown = window.clone();
    let labels = strings::current(window.app_handle());
    window
        .dialog()
        .message(labels.tray.close)
        .title(labels.title)
        .parent(window)
        .show(move |_| {
            let patch = SettingsPatch {
                tray_notice_seen: Some(true),
                ..Default::default()
            };
            if let Err(e) = shown.state::<Arc<Store>>().update_settings(patch) {
                tracing::warn!("tray notice: {e}");
            }
            destroy(&shown);
        });
}

fn destroy(window: &Window) {
    if let Err(e) = window.destroy() {
        tracing::warn!("close window: {e}");
    }
}
