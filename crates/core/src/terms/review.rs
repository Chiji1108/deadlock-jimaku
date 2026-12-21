//! 操作画面の用語テスト。辞書の取得と、入力された文の判定は別の RPC にする。
//! check はマイク、外部通信、用語の共有、OBS への送信を行わない。
use super::rules::{BuiltinExample, EXAMPLES, TermReason};
use crate::annotate::Dictionary;
use crate::assets::{self, Loaded};
use crate::reading::Furigana;
use crate::rpc::{Failure, internal};
use crate::settings::{EmphasisSource, Settings, TermsEngine};
use crate::store::Store;
use crate::types::{Glossary, LangCode};
use crate::{lang, people, vocabulary};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::OnceCell;
use ts_rs::TS;

/// 配信に使わない言語は、画面で選んだものの公式名だけをこの起動の間覚える。
type Names = Arc<BTreeMap<String, String>>;
#[derive(Default)]
pub(crate) struct LibraryCache {
    names: Mutex<BTreeMap<(u32, LangCode), Names>>,
    // 同じ言語を同時に選んだときはダウンロードを共有する。
    fetching: tokio::sync::Mutex<()>,
    prepared: Mutex<VecDeque<Prepared>>,
}

// 読みのある辞書をキー入力ごとに作り直さない。話す言語とテスト中の言語を行き来できるよう
// 直近の 2 言語だけ保持する。設定・ルールや入力した字幕はキャッシュしない。
struct Prepared {
    source: Weak<Glossary>,
    language: LangCode,
    dictionary: Arc<OnceCell<Arc<Dictionary>>>,
}

impl LibraryCache {
    fn slot(&self, glossary: &Arc<Glossary>, language: &str) -> Arc<OnceCell<Arc<Dictionary>>> {
        let mut recent = self.prepared.lock().unwrap();
        let source = Arc::downgrade(glossary);
        recent.retain(|entry| entry.source.ptr_eq(&source));
        if let Some(index) = recent.iter().position(|entry| entry.language == language) {
            recent.swap(0, index);
            return recent[0].dictionary.clone();
        }
        let dictionary = Arc::new(OnceCell::new());
        recent.truncate(1);
        recent.push_front(Prepared {
            source,
            language: language.into(),
            dictionary: dictionary.clone(),
        });
        dictionary
    }

    async fn dictionary(
        &self,
        store: &Store,
        loaded: &Loaded,
        language: &str,
    ) -> Result<Arc<Dictionary>, Failure> {
        // view は未使用の言語の名前を重ねたコピーなので、元の辞書で世代を区別する。
        self.slot(&loaded.glossary, language)
            .get_or_try_init(|| async {
                let glossary = view(store, loaded, language).ok_or_else(unavailable)?;
                let language = language.to_owned();
                tokio::task::spawn_blocking(move || {
                    let furigana = (language == "ja").then(Furigana::shared).flatten();
                    Arc::new(Dictionary::new(&glossary, &language, furigana))
                })
                .await
                .map_err(|e| internal(e.into()))
            })
            .await
            .cloned()
    }
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub(crate) struct TermLibrary {
    language: LangCode,
    glossary: Arc<Glossary>,
    examples: Vec<BuiltinExample>,
    sample: String,
    method: TermMethod,
    interim: bool,
}

#[derive(Clone, Copy, Serialize, TS, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub(crate) enum TermMethod {
    Off,
    Dictionary,
    Server,
    LocalAi,
    PersonalApi,
    Translation,
}

impl TermMethod {
    fn of(settings: &Settings) -> Self {
        match settings.plan().finals.emphasis {
            None => Self::Off,
            Some(EmphasisSource::Terms) => Self::Dictionary,
            Some(EmphasisSource::Chrome) => Self::LocalAi,
            Some(EmphasisSource::Llm) => Self::Translation,
            Some(EmphasisSource::Decisions) => match settings.engines_for_language().terms {
                TermsEngine::Server => Self::Server,
                TermsEngine::Gemma => Self::LocalAi,
                _ => Self::PersonalApi,
            },
        }
    }
    fn checks(self) -> bool {
        matches!(
            self,
            Self::Server | Self::PersonalApi | Self::LocalAi | Self::Translation
        )
    }
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct TermTest {
    language: LangCode,
    text: String,
    #[serde(default)]
    #[ts(optional)]
    previous: Option<String>,
}

#[derive(Serialize, TS, Debug)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub(crate) enum ReviewedText {
    Text {
        text: String,
    },
    Match {
        text: String,
        reference: String,
        alternatives: Vec<String>,
        include: bool,
        reason: TermReason,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        evidence: Option<super::evidence::Evidence>,
        check: bool,
    },
}

fn unavailable() -> Failure {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        "game dictionary not loaded".into(),
    )
}

fn active(store: &Store, language: &str) -> Result<Loaded, Failure> {
    if lang::find(language).is_none() {
        return Err((StatusCode::BAD_REQUEST, "unknown language".into()));
    }
    store.glossary().ok_or_else(unavailable)
}

/// 合成後の名前には、人名・別名とこの PC の用語だけを重ねる。
fn view(store: &Store, loaded: &Loaded, language: &str) -> Option<Arc<Glossary>> {
    if loaded
        .glossary
        .languages
        .iter()
        .any(|code| code == language)
    {
        return Some(loaded.glossary.clone());
    }
    let key = (loaded.glossary.client_version, language.to_string());
    let names = store.term_library.names.lock().unwrap().get(&key)?.clone();
    let mut glossary = (*loaded.glossary).clone();
    glossary.languages.push(language.to_owned());
    for (id, e) in &mut glossary.entities {
        if let Some(name) = names.get(id) {
            e.names.insert(language.to_owned(), name.clone());
        }
    }
    let settings = store.saved();
    people::apply(&mut glossary, &settings.people);
    vocabulary::apply(&mut glossary, &settings.words, &settings.words_off);
    Some(Arc::new(glossary))
}

pub(crate) async fn library(store: Arc<Store>, language: LangCode) -> Result<TermLibrary, Failure> {
    let loaded = active(&store, &language)?;
    let glossary = if let Some(g) = view(&store, &loaded, &language) {
        g
    } else {
        let _guard = store.term_library.fetching.lock().await;
        if view(&store, &loaded, &language).is_none() {
            let names = assets::review_names(&loaded, &language)
                .await
                .map_err(internal)?;
            if names.is_empty() {
                return Err(unavailable());
            }
            let current = loaded.glossary.client_version;
            let mut cache = store.term_library.names.lock().unwrap();
            cache.retain(|(version, _), _| *version == current);
            cache.insert((current, language.clone()), Arc::new(names));
        }
        view(&store, &loaded, &language).ok_or_else(unavailable)?
    };
    let examples = EXAMPLES
        .iter()
        .filter(|e| e.language == language)
        .cloned()
        .collect();
    let settings = store.settings_for_language(Some(&language));
    let sample = crate::demo::preview(&settings, Some(&glossary)).text;
    Ok(TermLibrary {
        language,
        sample,
        glossary,
        examples,
        method: TermMethod::of(&settings),
        interim: settings.plan().partial.emphasis.is_some(),
    })
}

pub(crate) async fn check(
    store: Arc<Store>,
    input: TermTest,
) -> Result<Vec<ReviewedText>, Failure> {
    let TermTest {
        language,
        text,
        previous,
    } = input;
    let previous = previous.unwrap_or_default();
    if text.chars().count() > 1000 || previous.chars().count() > 1000 {
        return Err((StatusCode::BAD_REQUEST, "text too long".into()));
    }
    let loaded = active(&store, &language)?;
    let dictionary = store
        .term_library
        .dictionary(&store, &loaded, &language)
        .await?;
    let settings = store.settings_for_language(Some(&language));
    tokio::task::spawn_blocking(move || {
        let context = previous.lines().map(String::from).collect::<Vec<_>>();
        simulate(&dictionary, &settings, &text, &context)
    })
    .await
    .map_err(|e| internal(e.into()))
}

fn simulate(
    dictionary: &Dictionary,
    settings: &Settings,
    text: &str,
    context: &[String],
) -> Vec<ReviewedText> {
    let language = &settings.mic_language;
    let furigana = (language == "ja").then(Furigana::shared).flatten();
    let text = dictionary.prepare(text, settings);
    let morph = furigana.map(|f| f.morphemes(&text)).unwrap_or_default();
    let mut parts = Vec::new();
    let method = TermMethod::of(settings);
    let mut at = 0;
    for (hit, assessment) in
        dictionary.review(language, &text, &morph, context, &settings.term_rules)
    {
        if at < hit.start {
            parts.push(ReviewedText::Text {
                text: text[at..hit.start].to_owned(),
            })
        }
        parts.push(ReviewedText::Match {
            text: text[hit.start..hit.end].to_owned(),
            reference: hit.term.reference.clone(),
            alternatives: hit.alternatives.to_vec(),
            include: assessment.include,
            reason: assessment.reason,
            evidence: assessment.evidence,
            check: method.checks() && assessment.ask,
        });
        at = hit.end;
    }
    if at < text.len() {
        parts.push(ReviewedText::Text {
            text: text[at..].to_owned(),
        })
    }
    parts
}

#[cfg(test)]
mod tests;
