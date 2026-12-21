//! ダミーの Segment を partial → final → enriched と流す（動作確認用）。
//! 「おすすめ」のモードと同じく、話している途中からふりがな・用語・訳を付ける。

use crate::settings::Settings;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use tokio::time::sleep;

use crate::markup::{parse, plain};
use crate::now_ms;
use crate::store::Store;
use crate::types::{Enriched, Glossary, Segment, Stage, Token, Translations};

/// プレビューとテスト字幕は同じ文を使う。外部の翻訳サービスには送らない。
const COUNT: usize = 3;
static LINES: LazyLock<BTreeMap<&str, [&str; COUNT]>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("demo-lines.json")).expect("valid caption samples")
});

fn caption(settings: &Settings, index: usize, glossary: Option<&Glossary>) -> Enriched {
    let line = |lang: &str| {
        let mut tokens = parse(LINES.get(lang).unwrap_or(&LINES["en"])[index]);
        for token in &mut tokens {
            let Token::Entity {
                reference,
                spoken: Some(spoken),
                ..
            } = token
            else {
                continue;
            };
            if let Some(name) = glossary.and_then(|g| g.entities.get(reference)?.names.get(lang)) {
                spoken.clone_from(name);
            }
            if !settings.deadlock_mode {
                *token = Token::Text {
                    text: std::mem::take(spoken),
                    ruby: None,
                };
            }
        }
        tokens
    };
    Enriched {
        term_audit: None,
        source: line(&settings.mic_language),
        translations: settings
            .translate_to
            .iter()
            .map(|lang| (lang.clone(), line(lang)))
            .collect(),
    }
}

/// 見本は操作パネルのプレビューにだけ返す。OBS へ送るのは明示的なテストのときだけ。
pub fn preview(settings: &Settings, glossary: Option<&Glossary>) -> Segment {
    let enriched = caption(settings, 0, glossary);
    Segment {
        id: "sample".into(),
        stage: Stage::Enriched,
        text: plain(&enriched.source),
        enriched: Some(enriched),
        ..new_segment(&settings.mic_language)
    }
}

static RUNNING: AtomicBool = AtomicBool::new(false);

/// デモを 1 周流す。すでに流れていれば何もしない
pub fn spawn_once(store: Arc<Store>) {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    tokio::spawn(async move {
        play(&store, false).await;
        RUNNING.store(false, Ordering::SeqCst);
    });
}

pub async fn run(store: &Store) {
    play(store, true).await;
}

async fn play(store: &Store, with_noise: bool) {
    for i in 0..COUNT {
        play_line(store, i).await;
        if with_noise && i == 0 {
            play_noise(store).await;
        }
        sleep(Duration::from_millis(1500)).await;
    }
}

/// 途中の訳が、話した文字より何文字ぶん遅れるか
const DRAFT_LAG: usize = 4;

async fn play_line(store: &Store, index: usize) {
    let settings = store.settings();
    let Enriched {
        source,
        translations,
        ..
    } = caption(
        &settings,
        index,
        store.glossary().as_ref().map(|l| l.glossary.as_ref()),
    );
    let final_text = plain(&source);
    let mut seg = new_segment(&settings.mic_language);
    let total = final_text.chars().count();
    for end in (2..=total).step_by(2).chain([total]) {
        seg.text = final_text.chars().take(end).collect();
        seg.tokens = Some(revealed(&source, end, false));
        // 訳は、話した分だけ、少し遅れて進む
        let spoken = if end == total {
            total
        } else {
            end.saturating_sub(DRAFT_LAG)
        };
        let draft = translations.iter().filter_map(|(lang, tokens)| {
            let shown = revealed(tokens, length(tokens) * spoken / total, true);
            (!shown.is_empty()).then(|| (lang.clone(), shown))
        });
        seg.draft = Some(draft.collect()).filter(|draft: &Translations| !draft.is_empty());
        store.upsert_segment(seg.clone());
        sleep(Duration::from_millis(120)).await;
    }

    sleep(Duration::from_millis(800)).await;
    seg.stage = Stage::Final;
    store.upsert_segment(seg.clone());

    sleep(Duration::from_millis(2000)).await;
    seg.stage = Stage::Enriched;
    seg.draft = None;
    seg.enriched = Some(Enriched {
        term_audit: None,
        source,
        translations,
    });
    seg.settled_at = Some(now_ms());
    store.upsert_segment(seg);
}

/// トークンの、字幕に出る文字
fn written(token: &Token) -> &str {
    match token {
        Token::Text { text, .. } => text,
        Token::Entity { spoken, .. } => spoken.as_deref().unwrap_or_default(),
    }
}

fn length(tokens: &[Token]) -> usize {
    tokens.iter().map(|t| written(t).chars().count()).sum()
}

/// 初めの `count` 文字までのトークン。途中で切れた語はただの文字にする。`words` なら、語の途中では切らない
fn revealed(tokens: &[Token], count: usize, words: bool) -> Vec<Token> {
    let mut rest = count;
    let mut shown = Vec::new();
    for token in tokens {
        if rest == 0 {
            break;
        }
        let text = written(token);
        let len = text.chars().count();
        if len <= rest {
            shown.push(token.clone());
            rest -= len;
            continue;
        }
        let cut: String = text.chars().take(rest).collect();
        // 訳では、語の途中で切らない。用語の名前は、全部の字が出るまで出さない
        let cut = match (words, token, cut.rfind(' ')) {
            (false, ..) => cut,
            (true, Token::Text { .. }, Some(space)) => cut[..=space].to_owned(),
            (true, ..) => String::new(),
        };
        if !cut.is_empty() {
            shown.push(Token::Text {
                text: cut,
                ruby: None,
            });
        }
        break;
    }
    shown
}

/// 咳や「えー」などの断片が discarded で消えることを確かめる
async fn play_noise(store: &Store) {
    let mut seg = new_segment(&store.settings().mic_language);
    seg.text = if seg.lang == "ja" { "えー" } else { "…" }.into();
    store.upsert_segment(seg.clone());
    sleep(Duration::from_millis(1200)).await;
    seg.stage = Stage::Discarded;
    store.upsert_segment(seg);
}

fn new_segment(lang: &str) -> Segment {
    let started_at = now_ms();
    Segment {
        id: format!("demo-{started_at}"),
        started_at,
        spoken_at: started_at,
        stage: Stage::Partial,
        lang: lang.into(),
        text: String::new(),
        enriched: None,
        tokens: None,
        draft: None,
        settled_at: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_parses() {
        assert_eq!(LINES.len(), crate::lang::LANGUAGES.len());
        for language in crate::lang::LANGUAGES.iter() {
            for markup in LINES[language.code] {
                let text = plain(&parse(markup));
                assert!(
                    !text.is_empty() && !text.contains(['[', ']', '{', '}', '|']),
                    "{markup}"
                );
            }
        }
    }

    #[test]
    fn samples_use_the_selected_languages_and_highlighting() {
        let mut settings = Settings {
            mic_language: "en".into(),
            translate_to: vec!["ja".into(), "es".into()],
            ..Default::default()
        };
        let seg = preview(&settings, None);
        assert_eq!(seg.lang, "en");
        assert_eq!(seg.text, "Haze is pushing the left lane.");
        let line = seg.enriched.unwrap();
        assert_eq!(line.translations.len(), 2);
        assert_eq!(
            plain(&line.translations["ja"]),
            "ヘイズが左レーンを押してる。"
        );
        assert!(plain(&line.translations["es"]).contains("izquierda"));
        assert!(matches!(&line.source[0], Token::Entity { .. }));
        settings.deadlock_mode = false;
        settings.translate_to.clear();
        let line = caption(&settings, 2, None);
        assert!(line.translations.is_empty());
        assert!(
            line.source
                .iter()
                .all(|token| matches!(token, Token::Text { .. }))
        );
    }

    #[test]
    fn preview_prefers_game_names_from_the_current_build() {
        let settings = Settings {
            mic_language: "ru".into(),
            translate_to: vec!["zh-Hant".into()],
            ..Default::default()
        };
        let glossary: Glossary = serde_json::from_value(serde_json::json!({
            "clientVersion": 1, "languages": ["ru", "zh-Hant"],
            "entities": {"hero:13": {"kind": "hero", "className": "hero_haze", "names": {"ru": "Новая", "zh-Hant": "新名"}}}
        })).unwrap();
        let shown = preview(&settings, Some(&glossary)).enriched.unwrap();
        assert!(plain(&shown.source).contains("Новая"));
        assert!(plain(&shown.translations["zh-Hant"]).contains("新名"));
    }

    #[test]
    fn a_draft_grows_by_words_and_keeps_whole_terms() {
        let tokens = parse("{hero:13|Haze}'s {ability:1|Bullet Dance} is strong.");
        let text = |count| plain(&revealed(&tokens, count, true));
        assert_eq!(text(0), "");
        assert_eq!(text(4), "Haze");
        // 用語は、全部の字が出るまで出さない
        assert_eq!(text(8), "Haze's ");
        assert_eq!(text(14), "Haze's ");
        assert_eq!(text(19), "Haze's Bullet Dance");
        assert_eq!(text(24), "Haze's Bullet Dance is ");
        assert_eq!(revealed(&tokens, length(&tokens), true), tokens);
        // 話した文は、字で切る
        let source = parse("[強|つよ]い{hero:13|ヘイズ}");
        assert_eq!(plain(&revealed(&source, 3, false)), "強いヘ");
    }
}
