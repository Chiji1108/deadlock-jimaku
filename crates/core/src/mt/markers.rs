//! 訳文から、原文で用語にした出現回数まで英語名を復元する。
//! 例「seven seconds until ⟦Seven⟧」では大小文字を無視した先頭の一致より、印のある後者を優先。
use std::collections::{HashMap, HashSet};

use super::{QUOTES, Span, Token, push_text};
use unicode_segmentation::UnicodeSegmentation;

struct Hit<'a> {
    start: usize,
    end: usize,
    reference: &'a str,
    priority: u8,
}

fn matches<'a>(translation: &str, terms: &'a [(String, String)]) -> Vec<Hit<'a>> {
    // 英語の所有格や短縮形でも名前の終わりを見分ける。アクセント付きの字やロシア語の単語の一部は拾わない。
    let boundaries: HashSet<_> = translation
        .split_word_bound_indices()
        .map(|(pos, _)| pos)
        .collect();
    let mut hits = Vec::new();
    let mut taken = 0;
    for (start, _) in translation.char_indices() {
        if start < taken {
            continue;
        }
        let before = &translation[..start];
        if !boundaries.contains(&start) && !before.ends_with(['\'', '’']) {
            continue;
        }
        // 同じ開始位置では最長の名前から試す。
        for (name, reference) in terms {
            if name.trim().is_empty() {
                continue;
            }
            let end = start + name.len();
            let Some(found) = translation.get(start..end) else {
                continue;
            };
            if !found.eq_ignore_ascii_case(name)
                && (name.is_ascii() || found.to_lowercase() != name.to_lowercase())
            {
                continue;
            }
            let after = &translation[end..];
            if !after.is_empty() && !boundaries.contains(&end) && !after.starts_with(['\'', '’'])
            {
                continue;
            }
            let (start, end, priority) = match QUOTES.iter().find(|(open, close)| {
                before.ends_with(*open)
                    && after.starts_with(*close)
                    && start - open.len_utf8() >= taken
            }) {
                Some((open, close)) => (
                    start - open.len_utf8(),
                    end + close.len_utf8(),
                    if *open == '⟦' { 3 } else { 2 },
                ),
                None => (start, end, u8::from(found == name)),
            };
            hits.push(Hit {
                start,
                end,
                reference,
                priority,
            });
            taken = end;
            break;
        }
    }
    hits
}

pub(super) fn restore(
    translation: &str,
    terms: &[(String, String)],
    source: Option<&[Span]>,
) -> Vec<Token> {
    let mut hits = if terms.is_empty() {
        vec![]
    } else {
        matches(translation, terms)
    };
    // 集計用の shown_names は原文の個数を知らないので、訳文で見つかったすべての出現を返す。
    if let Some(source) = source {
        let mut remaining = HashMap::new();
        for part in source {
            if let Span::Entity { reference, .. } = part {
                *remaining.entry(reference.as_str()).or_insert(0usize) += 1;
            }
        }
        hits.sort_by_key(|h| std::cmp::Reverse(h.priority));
        hits.retain(|h| match remaining.get_mut(h.reference) {
            Some(n) if *n > 0 => {
                *n -= 1;
                true
            }
            _ => false,
        });
        hits.sort_by_key(|h| h.start);
    }

    let mut tokens = Vec::new();
    let mut at = 0;
    for hit in hits {
        push_text(&mut tokens, &translation[at..hit.start]);
        tokens.push(Token::Entity {
            reference: hit.reference.to_owned(),
            spoken: None,
            ruby: None,
        });
        at = hit.end;
    }
    push_text(&mut tokens, &translation[at..]);
    tokens
}
