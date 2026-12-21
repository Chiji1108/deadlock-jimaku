//! 用語辞書とアイコンのキャッシュ（DESIGN.md 8.2）。
//!
//! `{root}/{CACHE_FORMAT}/{clientVersion}/glossary.json` と `.../{clientVersion}/icons/{kind}/{id}.{ext}` に置き、
//! アイコンは `/assets/{clientVersion}/icons/...` で配信する（URL に版を含めるので、長くキャッシュできる）。
//! 起動時に最新の clientVersion を確認し、キャッシュがなければ作る。通信できなければ手元の最新を使う。

mod aliases;
pub(crate) mod api;
mod glossary;
mod readings;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use futures_util::{StreamExt, stream};

use crate::access::Access;
use crate::lang;
use crate::store::Store;
use crate::types::{Glossary, LangCode};
pub use aliases::Aliases;
use glossary::{Icon, Sources};

/// キャッシュの形式。Glossary の形やアイコンの置き方を変えたら上げる（古いキャッシュは読まない）
const CACHE_FORMAT: &str = "v11";

/// LLM で付けた読みのキャッシュ。名前ごとなので、パッチやキャッシュ形式をまたいで使い回す
const LLM_READINGS: &str = "readings-llm.ja.json";

/// 1 回の問い合わせで読ませる名前の数
const READINGS_PER_REQUEST: usize = 40;

/// LLM に作らせた別名のキャッシュ（`aliases`）
const LLM_ALIASES: &str = "aliases-llm.ja.json";

/// 1 回の問い合わせで別名を作らせる用語の数
const ALIASES_PER_REQUEST: usize = 60;

/// 同時にダウンロードするアイコンの数
const ICON_CONCURRENCY: usize = 8;

#[derive(Clone)]
pub struct Loaded {
    pub glossary: Arc<Glossary>,
    /// 頼んだ言語。名前のない言語は `glossary.languages` に載らないので、どの設定で作った辞書かはこちらで見る
    pub requested: Vec<LangCode>,
    /// clientVersion ごとのディレクトリを並べる場所
    pub root: PathBuf,
    /// 用語の別名（参照ごと）。用語を Decisions API で確かめるときだけ作る
    pub aliases: Arc<Aliases>,
}

impl Loaded {
    pub fn icons_dir(&self, version: u32) -> PathBuf {
        version_dir(&self.root, version).join("icons")
    }
}

/// 辞書を用意して store に載せる。失敗してもアプリは辞書なしで動き続ける。
/// 漢字名の読みは手書きの読みと、キャッシュ済みの LLM の読みを重ねて配信し、
/// 足りない名前は配信した後に問い合わせて配信し直す（`access` がなければ手書きとキャッシュの読みだけ）。
/// `with_aliases` なら、用語の別名も同じように作る
pub async fn load_into(
    store: Arc<Store>,
    root: PathBuf,
    access: Option<Access>,
    with_aliases: bool,
) {
    let settings = store.settings();
    let loaded = match load(&root, &settings.glossary_languages()).await {
        Ok(loaded) => loaded,
        Err(e) => {
            tracing::error!("glossary unavailable: {e:#}");
            return;
        }
    };
    let cache_path = root.join(LLM_READINGS);
    let cache = readings::load_cache::<readings::Cache>(&cache_path).await;
    let aliases_path = root.join(LLM_ALIASES);
    // 読めなければ別名なしで動く（問い合わせて上書きしない）
    let mut aliases = match with_aliases {
        true => readings::load_cache::<aliases::Cache>(&aliases_path)
            .await
            .inspect_err(|e| tracing::warn!("aliases cache unreadable, aliases are off: {e:#}"))
            .ok(),
        false => None,
    };
    let publish = |cache: &readings::Cache, aliases: Option<&aliases::Cache>| {
        let mut glossary = (*loaded.glossary).clone();
        readings::apply(&mut glossary, cache);
        // 人の辞書（設定）を、用語として足す
        crate::people::apply(&mut glossary, &settings.people);
        // 手で登録する用語（標準の言葉と、自分で足した言葉）を足し、切ってある標準の用語を外す
        let standard =
            crate::vocabulary::apply(&mut glossary, &settings.words, &settings.words_off);
        store.set_standard_words(standard);
        let aliases = aliases.map(|a| aliases::by_reference(&glossary, a));
        tracing::info!(
            "glossary {} ({} entities, {:?})",
            glossary.client_version,
            glossary.entities.len(),
            glossary.languages,
        );
        store.set_glossary(Loaded {
            glossary: Arc::new(glossary),
            requested: loaded.requested.clone(),
            root: loaded.root.clone(),
            aliases: Arc::new(aliases.unwrap_or_default()),
        });
    };
    // キャッシュを読めないまま問い合わせると、保存で上書きしてしまうので、LLM の読みは使わない
    let (mut cache, readable) = match cache {
        Ok(cache) => (cache, true),
        Err(e) => {
            tracing::warn!("readings cache unreadable, LLM readings are off: {e:#}");
            (readings::Cache::new(), false)
        }
    };
    publish(&cache, aliases.as_ref());

    let Some(access) = access else {
        return;
    };
    let model = readings::ReadingModel {
        access,
        model: settings.models.readings.clone(),
        reasoning_effort: settings.models.reasoning_effort.clone(),
        meter: store.meter(),
    };
    let missing = match readable {
        true => readings::missing(&loaded.glossary, &cache),
        false => Vec::new(),
    };
    let missing_aliases = aliases
        .as_ref()
        .map(|a| aliases::missing(&loaded.glossary, a))
        .unwrap_or_default();
    if missing.is_empty() && missing_aliases.is_empty() {
        return;
    }
    // 1 回の問い合わせを小さくし、届いた分ずつ保存する。失敗した分は次の起動で問い直す
    for names in missing.chunks(READINGS_PER_REQUEST) {
        match readings::ask(crate::http(), &model, names).await {
            Ok(found) => {
                tracing::info!("readings: {}/{} names", found.len(), names.len());
                cache.extend(found);
                if let Err(e) = readings::save_cache(&cache_path, &cache).await {
                    tracing::warn!("readings cache: {e:#}");
                }
            }
            Err(e) => tracing::warn!("readings: {e:#}"),
        }
    }
    if let Some(aliases) = &mut aliases {
        for terms in missing_aliases.chunks(ALIASES_PER_REQUEST) {
            match aliases::ask(crate::http(), &model, terms).await {
                Ok(found) => {
                    tracing::info!("aliases: {}/{} terms", found.len(), terms.len());
                    aliases.extend(found);
                    if let Err(e) = readings::save_cache(&aliases_path, aliases).await {
                        tracing::warn!("aliases cache: {e:#}");
                    }
                }
                Err(e) => tracing::warn!("aliases: {e:#}"),
            }
        }
    }
    publish(&cache, aliases.as_ref());
}

/// 字幕を始めるときに、新しい版の辞書を裏で確かめる（DESIGN.md 8.2）。トレイに常駐すると、
/// パッチが来ても起動し直さない。字幕の開始は待たせず、できたら差し替える
pub async fn watch_versions(store: Arc<Store>) {
    let mut settings = store.watch_settings();
    let mut enabled = settings.borrow_and_update().transcription_enabled;
    while settings.changed().await.is_ok() {
        let now = settings.borrow_and_update().transcription_enabled;
        let started = now && !enabled;
        enabled = now;
        if !started {
            continue;
        }
        match api::Client::default().latest_client_version().await {
            Ok(latest) if is_newer(latest, store.glossary().as_ref()) => store.refresh_glossary(),
            Ok(_) => {}
            Err(e) => tracing::warn!("client-versions: {e:#}"),
        }
    }
}

/// 辞書がなければ起動のときの処理に任せる
fn is_newer(latest: u32, current: Option<&Loaded>) -> bool {
    current.is_some_and(|loaded| loaded.glossary.client_version < latest)
}

pub async fn load(root: &Path, languages: &[LangCode]) -> anyhow::Result<Loaded> {
    let root = &root.join(CACHE_FORMAT);
    // どのエンティティを載せるかは英語版で決めるので、en は常に取る
    let languages = lang::normalize(languages.iter().cloned().chain(["en".to_owned()]));
    let client = api::Client::default();

    let built = async {
        let version = client.latest_client_version().await?;
        if let Some(mut cached) = read_version(root, version) {
            let missing = missing_languages(&cached, &languages);
            if !missing.is_empty() {
                let extra = fetch_languages(&client, version, missing).await?;
                let glossary = Arc::make_mut(&mut cached.glossary);
                let previous = glossary.languages.len();
                glossary::extend_names(glossary, &extra);
                if previous < glossary.languages.len() {
                    let path = version_dir(root, version).join("glossary.json");
                    crate::write_atomic(&path, &serde_json::to_vec(glossary)?).await?;
                }
            }
            return Ok(cached);
        }
        build_and_save(&client, root, version, &languages).await
    };
    let mut loaded = match built.await {
        Ok(loaded) => loaded,
        Err(e) => {
            tracing::warn!("using cached glossary: {e:#}");
            newest_cached(root).ok_or(e)?
        }
    };
    // キャッシュには過去の言語も保存する。配信する辞書と、読み・別名を用意する対象は今回必要な分だけ。
    let view = Arc::make_mut(&mut loaded.glossary);
    view.languages.retain(|code| languages.contains(code));
    for entity in view.entities.values_mut() {
        entity.names.retain(|code, _| languages.contains(code));
    }
    Ok(Loaded {
        requested: languages,
        ..loaded
    })
}

/// 操作画面で別言語の辞書を開いたときだけ呼ぶ。取得するのは公式名だけで、
/// 配信中の辞書、マイクと翻訳先、読みのモデルには触れない。
pub(crate) async fn review_names(
    loaded: &Loaded,
    language: &str,
) -> anyhow::Result<std::collections::BTreeMap<String, String>> {
    let version = loaded.glossary.client_version;
    let cached = read_version(&loaded.root, version)
        .filter(|g| g.glossary.languages.iter().any(|code| code == language));
    let source = if let Some(cached) = cached {
        cached.glossary
    } else {
        let data =
            fetch_languages(&api::Client::default(), version, vec![language.to_owned()]).await?;
        let mut view = (*loaded.glossary).clone();
        glossary::extend_names(&mut view, &data);
        Arc::new(view)
    };
    Ok(source
        .entities
        .iter()
        .filter_map(|(id, e)| Some((id.clone(), e.names.get(language)?.clone())))
        .collect())
}

/// 1 言語につき 3 種類を取る。一部の言語に障害があっても他の言語を使えるようにする。
async fn fetch_languages(
    client: &api::Client,
    version: u32,
    languages: Vec<LangCode>,
) -> anyhow::Result<Sources> {
    let fetch = |code: LangCode| async move {
        let name = lang::find(&code).expect("normalized").api;
        let data = tokio::try_join!(
            client.heroes(name, version),
            client.items(name, version),
            client.units(name, version)
        );
        (code, data)
    };
    let mut requests = stream::iter(languages).map(fetch).buffer_unordered(2);
    let mut sources = Sources::default();
    while let Some((code, response)) = requests.next().await {
        match response {
            Ok((heroes, items, _)) if heroes.is_empty() || items.is_empty() => {
                anyhow::ensure!(code != "en", "Empty English game data");
                tracing::warn!("empty game data for {code}");
            }
            Ok((heroes, items, units)) => {
                sources.heroes.insert(code.clone(), heroes);
                sources.items.insert(code.clone(), items);
                sources.units.insert(code, units);
            }
            Err(error) if code == "en" => return Err(error),
            Err(error) => tracing::warn!("game names for {code} unavailable: {error:#}"),
        }
    }
    Ok(sources)
}

async fn build_and_save(
    client: &api::Client,
    root: &Path,
    version: u32,
    languages: &[LangCode],
) -> anyhow::Result<Loaded> {
    tracing::info!("building glossary {version} for {languages:?}");
    let sources = fetch_languages(client, version, languages.to_vec()).await?;
    anyhow::ensure!(
        sources.heroes.contains_key("en"),
        "English game data unavailable"
    );

    // 名前の読みは保存せず、読み込むたびに重ねる（`load_into`）
    let (mut glossary, icons) = glossary::build(version, &sources);
    let dir = version_dir(root, version);
    let failed = download_icons(client, &dir.join("icons"), icons).await;
    // 取れなかったアイコンは表示しない（404 を出さない）
    for reference in &failed {
        if let Some(e) = glossary.entities.get_mut(reference) {
            e.icon = None;
        }
    }

    // アイコンが欠けていれば保存しない。次の起動で作り直し、欠けた分だけ取り直す
    if failed.is_empty() {
        crate::write_atomic(&dir.join("glossary.json"), &serde_json::to_vec(&glossary)?).await?;
    } else {
        tracing::warn!(
            "{} icons missing; the glossary will be rebuilt next time",
            failed.len()
        );
    }
    Ok(Loaded {
        glossary: Arc::new(glossary),
        requested: Vec::new(),
        root: root.to_owned(),
        aliases: Default::default(),
    })
}

/// 取れなかったアイコンのエンティティの参照を返す
async fn download_icons(client: &api::Client, icons_dir: &Path, icons: Vec<Icon>) -> Vec<String> {
    stream::iter(icons)
        .map(|icon| async move {
            let path = icons_dir.join(&icon.path);
            if path.exists() {
                return None;
            }
            let saved =
                async { crate::write_atomic(&path, &client.bytes(&icon.url).await?).await }.await;
            saved.err().map(|e| {
                tracing::warn!("icon {}: {e:#}", icon.url);
                icon.reference
            })
        })
        .buffer_unordered(ICON_CONCURRENCY)
        .filter_map(std::future::ready)
        .collect()
        .await
}

fn version_dir(root: &Path, version: u32) -> PathBuf {
    root.join(version.to_string())
}

fn missing_languages(loaded: &Loaded, languages: &[LangCode]) -> Vec<LangCode> {
    languages
        .iter()
        .filter(|code| !loaded.glossary.languages.contains(code))
        .cloned()
        .collect()
}

/// 言語が足りなくても、ないよりはましなので使う
fn newest_cached(root: &Path) -> Option<Loaded> {
    std::fs::read_dir(root)
        .ok()?
        .filter_map(|e| e.ok()?.file_name().to_str()?.parse::<u32>().ok())
        .max()
        .and_then(|version| read_version(root, version))
}

fn read_version(root: &Path, version: u32) -> Option<Loaded> {
    let json = std::fs::read(version_dir(root, version).join("glossary.json")).ok()?;
    let glossary = serde_json::from_slice(&json).ok()?;
    Some(Loaded {
        glossary: Arc::new(glossary),
        requested: Vec::new(),
        root: root.to_owned(),
        aliases: Default::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 実データで全言語の名前の取得・単語境界・同名の衝突を確認する。音声認識や翻訳の料金は発生しない。
    /// `DEADLOCK_JIMAKU_DATA_DIR=/tmp/jimaku-test cargo test -p overlays-core game_names_for_all_languages -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "downloads game data from deadlock-api"]
    async fn game_names_for_all_languages() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let data = crate::data_dir_override().expect("use a separate DEADLOCK_JIMAKU_DATA_DIR");
        let languages: Vec<_> = lang::LANGUAGES.iter().map(|l| l.code.to_owned()).collect();
        let loaded = load(&data.join("assets"), &languages).await.unwrap();
        let glossary = &loaded.glossary;
        println!(
            "version {} ({} entities)",
            glossary.client_version,
            glossary.entities.len()
        );
        for code in &languages {
            let names: Vec<_> = glossary
                .entities
                .iter()
                .filter_map(|(id, e)| Some((id, e.names.get(code)?)))
                .collect();
            if code == "ja" {
                println!("ja: {} names, separate Japanese tokenizer", names.len());
                continue;
            }
            let index = crate::terms::words::Words::new(glossary, code);
            let mut matched = 0;
            let mut exact = 0;
            for (id, name) in &names {
                // タイ語の公式データには改行候補を表すゼロ幅スペースが入る。発話には含めない。
                let name = name.replace('\u{200b}', "");
                if let [found] = index.find(&name).as_slice()
                    && found.start == 0
                    && found.end == name.len()
                {
                    matched += 1;
                    if &found.term.reference == *id {
                        exact += 1;
                    }
                }
            }
            println!(
                "{code}: {} names, {matched} whole matches, {exact} exact IDs",
                names.len()
            );
        }
        assert!(
            missing_languages(&loaded, &languages).is_empty(),
            "missing: {:?}",
            missing_languages(&loaded, &languages)
        );
    }

    #[test]
    fn only_a_newer_version_rebuilds_the_glossary() {
        let loaded = |client_version| Loaded {
            glossary: Arc::new(Glossary {
                client_version,
                languages: Vec::new(),
                entities: Default::default(),
            }),
            requested: Vec::new(),
            root: PathBuf::new(),
            aliases: Default::default(),
        };
        assert!(is_newer(6519, Some(&loaded(6518))));
        assert!(!is_newer(6518, Some(&loaded(6518))));
        assert!(!is_newer(6517, Some(&loaded(6518))));
        assert!(!is_newer(6519, None));
    }

    #[test]
    fn newest_cached_picks_highest_version() {
        let root = tempfile::tempdir().unwrap();
        for v in [6500u32, 6518, 6510] {
            let dir = version_dir(root.path(), v);
            std::fs::create_dir_all(&dir).unwrap();
            let g = Glossary {
                client_version: v,
                languages: vec!["en".into()],
                entities: Default::default(),
            };
            std::fs::write(dir.join("glossary.json"), serde_json::to_vec(&g).unwrap()).unwrap();
        }
        std::fs::create_dir_all(root.path().join("not-a-version")).unwrap();

        let loaded = newest_cached(root.path()).unwrap();
        assert_eq!(loaded.glossary.client_version, 6518);
        let cached = read_version(root.path(), 6510).unwrap();
        assert!(missing_languages(&cached, &["en".into()]).is_empty());
        assert_eq!(
            missing_languages(&cached, &["en".into(), "ja".into()]),
            ["ja"]
        );
    }
}
