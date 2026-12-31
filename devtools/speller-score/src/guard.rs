//! Stops a change that makes the scores worse.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;

use crate::score::Score;

/// The scores by speller, and then by part of the list.
pub type Scores = BTreeMap<String, BTreeMap<String, Score>>;

/// How many pairs in a hundred can get worse. Versions of `divvunspell` differ a little.
const SLACK: f64 = 0.5;

pub fn record(path: &Path, scores: &Scores) -> Result<(), Box<dyn Error>> {
    let mut text = serde_json::to_string_pretty(scores)?;
    text.push('\n');
    Ok(fs::write(path, text)?)
}

pub fn check(path: &Path, scores: &Scores) -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let last: Scores = serde_json::from_str(&text)?;
    let mut problems = Vec::new();
    for (speller, parts) in scores {
        for (part, now) in parts {
            match last.get(speller).and_then(|parts| parts.get(part)) {
                Some(last) => problems.extend(
                    worse(now, last)
                        .into_iter()
                        .map(|problem| format!("{speller}, {part}: {problem}")),
                ),
                None => problems.push(format!("{speller}, {part}: no scores to compare")),
            }
        }
    }
    if problems.is_empty() {
        println!("the scores are not worse than in {}", path.display());
        Ok(())
    } else {
        Err(problems.join("\n").into())
    }
}

/// What is worse now than it was.
fn worse(now: &Score, last: &Score) -> Vec<String> {
    if now.pairs != last.pairs {
        return vec![format!(
            "{} pairs, but the scores are for {}; record them again",
            now.pairs, last.pairs
        )];
    }
    let slack = (SLACK / 100.0 * last.pairs as f64).ceil() as usize;
    let fewer = [
        ("in first place", now.first, last.first),
        ("in the first five", now.first_five, last.first_five),
        ("in the first ten", now.first_ten, last.first_ten),
    ];
    let more = [
        ("not in the lexicon", now.missing, last.missing),
        ("accepted", now.accepted, last.accepted),
    ];
    let fewer = fewer.iter().filter(|(_, now, last)| now + slack < *last);
    let more = more.iter().filter(|(_, now, last)| *now > last + slack);
    fewer
        .chain(more)
        .map(|(what, now, last)| format!("{now} {what}, was {last}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(first: usize, accepted: usize) -> Score {
        Score {
            pairs: 1000,
            missing: 10,
            accepted,
            first,
            first_five: 700,
            first_ten: 720,
        }
    }

    #[test]
    fn a_few_pairs_can_move() {
        assert!(worse(&score(596, 204), &score(600, 200)).is_empty());
    }

    #[test]
    fn more_pairs_are_a_problem() {
        assert_eq!(
            worse(&score(590, 210), &score(600, 200)),
            ["590 in first place, was 600", "210 accepted, was 200"]
        );
    }

    #[test]
    fn a_different_list_needs_new_scores() {
        let last = Score {
            pairs: 999,
            ..score(600, 200)
        };
        assert_eq!(worse(&score(600, 200), &last).len(), 1);
    }
}
