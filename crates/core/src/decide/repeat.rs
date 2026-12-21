//! 同名の二箇所は「前だけ・後だけ・両方・どちらも違う」を 1 問で聞く。
//! 通信を増やさず、答えは元の出現箇所に戻す。3 回以上や複数の ID がある語は通常の個別質問。
use super::{Candidate, Glossary, Value, english_other_meaning, json, name};

pub(super) enum Target {
    Single(usize),
    Pair(usize, usize),
}

pub(super) fn group(language: &str, candidates: &[Candidate]) -> Vec<Target> {
    if language != "en" {
        return (0..candidates.len()).map(Target::Single).collect();
    }
    let mut targets = Vec::with_capacity(candidates.len());
    let mut used = vec![false; candidates.len()];
    for (i, c) in candidates.iter().enumerate() {
        if used[i] {
            continue;
        }
        // 候補は最大 40 件。3 件目を見つけたら、それ以上の照合は要らない。
        let mut occurrences = candidates
            .iter()
            .enumerate()
            .filter(|(_, other)| other.spoken.eq_ignore_ascii_case(&c.spoken));
        if let (Some((first, _)), Some((second, other)), None) =
            (occurrences.next(), occurrences.next(), occurrences.next())
            && first == i
            && c.refs.len() == 1
            && c.refs == other.refs
            && !c.guessed
            && !other.guessed
            && c.end() <= other.start
        {
            used[second] = true;
            targets.push(Target::Pair(i, second));
        } else {
            targets.push(Target::Single(i));
        }
    }
    targets
}

pub(super) fn question(
    n: usize,
    text: &str,
    a: &Candidate,
    b: &Candidate,
    glossary: &Glossary,
) -> Value {
    let marked = format!(
        "{}[1:{}]{}[2:{}]{}",
        &text[..a.start],
        a.spoken,
        &text[a.end()..b.start],
        b.spoken,
        &text[b.end()..]
    );
    let entity = &glossary.entities[&a.refs[0]];
    let english = entity.names.get("en").unwrap_or(&a.spoken);
    let instructions = format!(
        "Which occurrences refer to {english} in the game Deadlock? {marked} Consider each marked use separately. Alternative meaning: {}",
        english_other_meaning(a)
    );
    json!({
        "type":"choice","name":name(n),"instructions":instructions,
        "choices":[
            {"value":"first","description":"Only [1] refers to the game. [2] is ordinary speech."},
            {"value":"second","description":"Only [2] refers to the game. [1] is ordinary speech."},
            {"value":"both","description":"Both [1] and [2] refer to the game."},
            {"value":"none","description":"Neither [1] nor [2] refers to the game."}
        ]
    })
}

pub(super) fn expand(
    candidates: &[Candidate],
    targets: &[Target],
    choice: impl Fn(&str) -> Option<String>,
) -> Vec<Option<String>> {
    let mut answers = vec![None; candidates.len()];
    for (i, target) in targets.iter().enumerate() {
        let Some(value) = choice(&name(i)) else {
            continue;
        };
        match *target {
            Target::Single(n) => answers[n] = Some(value),
            Target::Pair(a, b) => {
                let keep = match value.as_str() {
                    "first" => [true, false],
                    "second" => [false, true],
                    "both" => [true, true],
                    "none" => [false, false],
                    _ => continue,
                };
                for (n, include) in [a, b].into_iter().zip(keep) {
                    answers[n] = Some(if include {
                        candidates[n].refs[0].clone()
                    } else {
                        "none".to_owned()
                    });
                }
            }
        }
    }
    answers
}
