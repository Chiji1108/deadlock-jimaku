//! 韓国語は分かち書きされていても助詞が直前の名前と一語になる。
//! 一覧にある助詞が語尾を占め、残りが辞書の名前に一致するときだけ分ける。
use std::sync::LazyLock;
use unicode_segmentation::UnicodeSegmentation;

static PARTICLES: LazyLock<Vec<&str>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("korean-particles.json")).expect("valid Korean particles")
});

/// 正規化で文字数が変わっても、返す位置は元の字幕の書記素の境目。
pub(super) fn stems<'a>(key: &'a str, original: &'a str) -> impl Iterator<Item = (&'a str, usize)> {
    PARTICLES.iter().filter_map(move |suffix| {
        let stem = key.strip_suffix(suffix)?;
        if !stem.ends_with(|c| matches!(c, '가'..='힣')) {
            return None;
        }
        let (end, _) = original
            .grapheme_indices(true)
            .rev()
            .nth(suffix.chars().count() - 1)?;
        Some((stem, end))
    })
}

pub(super) fn starts_with_particle(after: &str) -> bool {
    let part = after
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or_default();
    PARTICLES.contains(&part)
}
