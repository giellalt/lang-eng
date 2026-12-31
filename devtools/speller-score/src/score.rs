//! Judges the suggestions for each misspelling, and counts them.

use std::error::Error;
use std::fmt;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::speller::{SUGGESTIONS, Speller};
use crate::typos::Pair;

/// The part of the list that a misspelling is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Tuning,
    HeldOut,
}

impl Part {
    /// The part of the misspelling at a position, which starts at one.
    pub fn of(position: usize) -> Self {
        if position.is_multiple_of(5) {
            Self::HeldOut
        } else {
            Self::Tuning
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Tuning => "tuning",
            Self::HeldOut => "held-out",
        }
    }
}

/// What a speller does with one misspelling.
enum Outcome {
    /// The correction is not in the lexicon, so the speller cannot suggest it.
    Missing,
    /// The misspelling is in the lexicon, so the speller does not see a mistake.
    Accepted,
    /// The speller gives these suggestions, with the correction at this position.
    Suggested(Option<usize>, Vec<String>),
}

/// The outcome for each pair, and the time that the misspellings took.
pub struct Results<'a> {
    outcomes: Vec<(&'a Pair, Outcome)>,
    pub time: Time,
}

pub struct Time {
    words: usize,
    all: Duration,
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let seconds = self.all.as_secs_f64();
        let each = seconds * 1000.0 / self.words as f64;
        let words = self.words;
        write!(f, "{words} words in {seconds:.2} s, {each:.2} ms each")
    }
}

/// Asks a speller about each pair. Capitals do not matter.
pub fn judge<'a>(speller: &Speller, pairs: &'a [Pair]) -> Result<Results<'a>, Box<dyn Error>> {
    let right: Vec<&str> = pairs.iter().map(|pair| pair.right.as_str()).collect();
    let known = known(speller, &right)?;
    let wrong: Vec<&str> = pairs.iter().map(|pair| pair.wrong.as_str()).collect();
    let start = Instant::now();
    let answers = speller.ask(&wrong)?;
    let time = Time {
        words: wrong.len(),
        all: start.elapsed(),
    };
    let outcomes = pairs
        .iter()
        .zip(known.into_iter().zip(answers))
        .map(|(pair, (known, answer))| {
            let outcome = if !known {
                Outcome::Missing
            } else if answer.is_correct {
                Outcome::Accepted
            } else {
                let right = pair.right.to_lowercase();
                let suggestions: Vec<String> =
                    answer.suggestions.into_iter().map(|s| s.value).collect();
                let position = suggestions.iter().position(|s| s.to_lowercase() == right);
                Outcome::Suggested(position, suggestions)
            };
            (pair, outcome)
        })
        .collect();
    Ok(Results { outcomes, time })
}

/// Tells which words the lexicon has. A name can be without its capital in the list.
fn known(speller: &Speller, words: &[&str]) -> Result<Vec<bool>, Box<dyn Error>> {
    let capitalised: Vec<String> = words.iter().map(|word| capitalise(word)).collect();
    let capitalised: Vec<&str> = capitalised.iter().map(String::as_str).collect();
    let answers = speller
        .ask(words)?
        .into_iter()
        .zip(speller.ask(&capitalised)?);
    Ok(answers.map(|(a, b)| a.is_correct || b.is_correct).collect())
}

fn capitalise(word: &str) -> String {
    let mut letters = word.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

pub const HEADER: &str = "speller    part      pairs  not in lexicon  accepted  scored  \
                          first           first five      first ten";

/// The counts for one speller and one part of the list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub struct Score {
    pub pairs: usize,
    /// Pairs whose correction is not in the lexicon.
    pub missing: usize,
    /// Pairs whose misspelling is in the lexicon.
    pub accepted: usize,
    /// Of the other pairs, those with the correction in first place, among the first five and
    /// among the first ten suggestions.
    pub first: usize,
    pub first_five: usize,
    pub first_ten: usize,
}

impl Score {
    pub fn of(results: &Results, part: Part) -> Self {
        let mut score = Self::default();
        for (_, outcome) in results
            .outcomes
            .iter()
            .filter(|(pair, _)| pair.part == part)
        {
            score.pairs += 1;
            match outcome {
                Outcome::Missing => score.missing += 1,
                Outcome::Accepted => score.accepted += 1,
                Outcome::Suggested(None, _) => {}
                Outcome::Suggested(Some(position), _) => {
                    score.first += usize::from(*position == 0);
                    score.first_five += usize::from(*position < 5);
                    score.first_ten += usize::from(*position < SUGGESTIONS);
                }
            }
        }
        score
    }

    fn scored(&self) -> usize {
        self.pairs - self.missing - self.accepted
    }
}

impl fmt::Display for Score {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let scored = self.scored();
        let share = |count: usize| {
            let percent = 100.0 * count as f64 / scored.max(1) as f64;
            format!("{count:>4} ({percent:>5.1} %)")
        };
        write!(
            f,
            "{:>5}  {:>14}  {:>8}  {scored:>6}  {}  {}  {}",
            self.pairs,
            self.missing,
            self.accepted,
            share(self.first),
            share(self.first_five),
            share(self.first_ten),
        )
    }
}

/// Prints pairs of the tuning part: `misspelling TAB correction TAB position TAB suggestions`.
pub fn list(results: &Results, kind: &str) -> Result<(), String> {
    if !["wrong", "accepted", "missing"].contains(&kind) {
        return Err(format!("--list cannot show {kind}"));
    }
    let tuning = results
        .outcomes
        .iter()
        .filter(|(pair, _)| pair.part == Part::Tuning);
    for (pair, outcome) in tuning {
        let (wrong, right) = (&pair.wrong, &pair.right);
        match (kind, outcome) {
            ("accepted", Outcome::Accepted) | ("missing", Outcome::Missing) => {
                println!("{wrong}\t{right}");
            }
            ("wrong", Outcome::Suggested(position, suggestions)) if *position != Some(0) => {
                let position = position.map_or("-".into(), |position| (position + 1).to_string());
                println!("{wrong}\t{right}\t{position}\t{}", suggestions.join(" "));
            }
            _ => {}
        }
    }
    Ok(())
}
