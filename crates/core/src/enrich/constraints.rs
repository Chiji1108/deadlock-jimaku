//! 用語と翻訳を一度に頼む場合も、利用者が指定した箇所と辞書のみの判定は変えない。
//! 送るのはこの発話での区切りと結果だけ。ルールそのものやテスト文は含めない。
use std::ops::Range;

use super::{Span, Value, json};
use crate::decide::Proposal;

#[derive(Default)]
pub(crate) enum Constraints<'a> {
    #[default]
    Free,
    Fixed(Vec<(Range<usize>, Option<&'a str>)>),
    Dictionary(&'a [Span]),
}

impl<'a> Constraints<'a> {
    pub(crate) fn from_review(reviewed: &'a [Proposal]) -> Self {
        let fixed: Vec<_> = reviewed.iter().filter_map(Proposal::fixed).collect();
        if fixed.is_empty() {
            Self::Free
        } else {
            Self::Fixed(fixed)
        }
    }

    pub(super) fn input(&self, text: &str) -> Option<Vec<Value>> {
        match self {
            Self::Free => None,
            Self::Dictionary(local) => Some(
                local
                    .iter()
                    .map(|part| match part {
                        Span::Text(s) => json!({"text":s,"ref":null}),
                        Span::Entity { spoken, reference } => {
                            json!({"text":spoken,"ref":reference})
                        }
                    })
                    .collect(),
            ),
            Self::Fixed(fixed) => {
                let mut parts = Vec::new();
                let mut at = 0;
                for (range, id) in fixed {
                    if at < range.start {
                        parts.push(json!({"text":&text[at..range.start]}));
                    }
                    parts.push(json!({"text":&text[range.clone()], "ref":id}));
                    at = range.end;
                }
                if at < text.len() {
                    parts.push(json!({"text":&text[at..]}));
                }
                Some(parts)
            }
        }
    }

    /// モデルが指定を守らなくても、強制した区間に重なる判定だけを退ける。
    /// 残りの文字は必ず元の文字起こしから復元する。
    pub(super) fn apply(&self, text: &str, answer: Vec<Span>) -> Vec<Span> {
        let fixed = match self {
            Self::Free => return answer,
            Self::Dictionary(spans) => return spans.to_vec(),
            Self::Fixed(fixed) => fixed,
        };
        let mut terms: Vec<_> = fixed
            .iter()
            .filter_map(|(range, id)| id.map(|id| (range.clone(), id.to_owned())))
            .collect();
        let mut at = 0;
        for part in answer {
            match part {
                Span::Text(s) => at += s.len(),
                Span::Entity { spoken, reference } => {
                    let end = at + spoken.len();
                    if !fixed.iter().any(|(r, _)| r.start < end && at < r.end) {
                        terms.push((at..end, reference));
                    }
                    at = end;
                }
            }
        }
        terms.sort_by_key(|(r, _)| r.start);
        let mut spans = Vec::new();
        at = 0;
        for (range, reference) in terms {
            if at < range.start {
                spans.push(Span::Text(text[at..range.start].to_owned()));
            }
            at = range.end;
            spans.push(Span::Entity {
                reference,
                spoken: text[range].to_owned(),
            });
        }
        if at < text.len() {
            spans.push(Span::Text(text[at..].to_owned()));
        }
        spans
    }
}
