//! 実況の言語に応じて用語の候補を作り、この発話で確かめる箇所とローカルで決まる箇所を分ける。
//! どちらも元の発話の位置を持つので、同じ語が二度出ても答えを取り違えない。
use super::{Candidate, Index, candidates, index};
use crate::assets::Loaded;
use crate::terms::rules::{CheckScope, RuleAction, TermRules, builtin_at, custom_reference};
use crate::terms::words::Words;
use crate::types::Glossary;

pub(super) enum Lexicon {
    Japanese(Index),
    Other(Words),
}

pub(crate) struct Proposal {
    pub(super) candidate: Candidate,
    pub(super) local: Option<String>,
    pub(super) ask: bool,
}

impl Lexicon {
    pub fn new(loaded: &Loaded, language: &str) -> Self {
        if language == "ja" {
            Self::Japanese(index(loaded, language))
        } else {
            Self::Other(Words::new(&loaded.glossary, language))
        }
    }

    pub fn propose(
        &self,
        language: &str,
        text: &str,
        context: &[String],
        glossary: &Glossary,
        rules: &TermRules,
    ) -> Vec<Proposal> {
        match self {
            Self::Other(words) => {
                let hits = words.candidates(text);
                let decisions =
                    crate::terms::evidence::weigh(words, language, text, context, rules, &hits);
                hits.iter()
                    .zip(decisions)
                    .map(|(hit, decision)| Proposal::occurrence(text, hit, &decision))
                    .collect()
            }
            Self::Japanese(index) => candidates(text, context, index, glossary)
                .into_iter()
                .map(|mut candidate| {
                    // 日本語には辞書にないカタカナの略称と、直前のヒーローに続く番号の候補もある。
                    let range = candidate.start..candidate.end();
                    let rule = rules.custom_at(language, text, range.start, range.end);
                    // 明示された語を近くの同名候補と一緒に落とさない。
                    if rule.is_some() {
                        candidate.guessed = false;
                    }
                    let first = candidate.refs.first();
                    let personal =
                        first.is_some_and(|r| r.starts_with("person:") || custom_reference(r));
                    let excluded = first
                        .and_then(|r| builtin_at(language, text, range.start, range.end, r))
                        .is_some_and(|id| !rules.disabled.contains(&id));
                    let keep = match rule {
                        Some(rule) => rule.action == RuleAction::Keep,
                        None => !candidate.guessed && !excluded,
                    };
                    let local = first.filter(|_| keep).cloned();
                    let ask = !personal
                        && rule.is_none()
                        && match rules.scope {
                            CheckScope::Auto => !excluded,
                            CheckScope::All => true,
                            CheckScope::Local => false,
                        };
                    Proposal {
                        candidate,
                        local,
                        ask,
                    }
                })
                .collect(),
        }
    }
}

/// 形態素・読みから拾った名前やユーザーの指定を残し、重ならない略称・スキル番号を補う。
/// 同じ範囲の別の候補も判定先に提示する。略称だけで見つけた候補は、未回答時には強調しない。
pub(super) fn supplement(mut reviewed: Vec<Proposal>, extra: Vec<Proposal>) -> Vec<Proposal> {
    for mut proposal in extra {
        let c = &proposal.candidate;
        if let Some(hit) = reviewed
            .iter_mut()
            .find(|p| p.candidate.start < c.end() && c.start < p.candidate.end())
        {
            if hit.candidate.start == c.start && hit.candidate.end() == c.end() && hit.ask {
                for id in &c.refs {
                    if !hit.candidate.refs.contains(id) {
                        hit.candidate.refs.push(id.clone());
                    }
                }
            }
        } else {
            if proposal.ask {
                proposal.local = None;
            }
            reviewed.push(proposal);
        }
    }
    reviewed.sort_by_key(|p| p.candidate.start);
    reviewed
}

impl Proposal {
    pub(crate) fn fixed(&self) -> Option<(std::ops::Range<usize>, Option<&str>)> {
        (!self.ask).then(|| {
            (
                self.candidate.start..self.candidate.end(),
                self.local.as_deref(),
            )
        })
    }

    pub(crate) fn occurrence(
        text: &str,
        hit: &crate::terms::Found<'_>,
        decision: &crate::terms::rules::Assessment,
    ) -> Self {
        let mut refs = vec![hit.term.reference.clone()];
        refs.extend_from_slice(hit.alternatives);
        let candidate = Candidate {
            start: hit.start,
            spoken: text[hit.start..hit.end].to_owned(),
            refs,
            guessed: hit.approximate,
            ends: Vec::new(),
            sole: None,
        };
        Self {
            candidate,
            local: decision.include.then(|| hit.term.reference.clone()),
            ask: decision.ask,
        }
    }
}
