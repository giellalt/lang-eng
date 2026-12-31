//! The answer key: example sentences and the words in them whose part of
//! speech the dictionary gives.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;

#[derive(Deserialize)]
struct Dictionary {
    dictionary: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    word: String,
    part_of_speech: Option<String>,
    approved: bool,
    #[serde(default)]
    forms: Vec<String>,
    senses: Vec<Sense>,
}

#[derive(Deserialize)]
struct Sense {
    #[serde(default)]
    alternatives: Option<Vec<Alternative>>,
    #[serde(default)]
    examples: Option<Vec<Pair>>,
}

#[derive(Deserialize)]
struct Alternative {
    text: String,
    part_of_speech: Option<String>,
    #[serde(default)]
    words: Vec<Word>,
}

#[derive(Deserialize)]
struct Word {
    text: String,
    part_of_speech: Option<String>,
}

#[derive(Deserialize)]
struct Pair {
    ste: Option<String>,
    non_ste: Option<String>,
}

/// The parts of speech of the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    Noun,
    Verb,
    Adjective,
    Adverb,
    Preposition,
    Conjunction,
    Pronoun,
    Article,
}

impl Class {
    fn new(name: &str) -> Option<Self> {
        Some(match name {
            "n" | "TN" => Self::Noun,
            "v" | "TV" => Self::Verb,
            "adj" => Self::Adjective,
            "adv" => Self::Adverb,
            "prep" => Self::Preposition,
            "conj" => Self::Conjunction,
            "pron" => Self::Pronoun,
            "art" => Self::Article,
            _ => return None,
        })
    }
}

/// A word that an example shows, and its part of speech there.
pub struct Target {
    pub lemma: String,
    pub forms: Vec<String>,
    pub class: Class,
}

pub struct Example {
    pub text: String,
    pub targets: Vec<Target>,
    pub held_out: bool,
}

impl Example {
    /// Adds a word, once.
    fn add(&mut self, target: Target) {
        let same = |have: &&mut Target| have.lemma == target.lemma && have.class == target.class;
        match self.targets.iter_mut().find(same) {
            Some(have) => have.forms.extend(target.forms),
            None => self.targets.push(target),
        }
    }
}

/// One entry in this many is held out.
const HELD_OUT: usize = 5;

fn target(word: &str, class: Option<&str>, forms: &[String]) -> Option<Target> {
    Some(Target {
        lemma: word.trim().to_lowercase(),
        forms: forms.iter().map(|form| form.to_lowercase()).collect(),
        class: Class::new(class?)?,
    })
}

/// The examples of the dictionary in `json`, each text once, with the words it
/// shows.
pub fn examples(json: &str) -> Result<Vec<Example>, serde_json::Error> {
    let Dictionary { dictionary } = serde_json::from_str(json)?;
    let mut examples = Vec::new();
    for (index, entry) in dictionary.iter().enumerate() {
        let held_out = index % HELD_OUT == 0;
        let mut add = |text: &Option<String>, targets: Vec<Target>| {
            if let Some(text) = text
                && !targets.is_empty()
            {
                let text = text.replace("\n\n", "\n");
                examples.push(Example {
                    text,
                    targets,
                    held_out,
                });
            }
        };
        let own = || target(&entry.word, entry.part_of_speech.as_deref(), &entry.forms);
        for sense in &entry.senses {
            let alternatives = sense.alternatives.as_deref().unwrap_or_default();
            for pair in sense.examples.iter().flatten() {
                let shown = if alternatives.is_empty() && entry.approved {
                    own().into_iter().collect()
                } else {
                    alternatives.iter().flat_map(shown).collect()
                };
                add(&pair.ste, shown);
                if !entry.approved {
                    add(&pair.non_ste, own().into_iter().collect());
                }
            }
        }
    }
    Ok(distinct(examples))
}

/// Gives each text once, with all the words that its entries show in it. Many
/// entries share a text: one that a held-out entry has is not in the open set,
/// where it would be listed among the failures.
fn distinct(examples: Vec<Example>) -> Vec<Example> {
    let held_out: HashSet<String> = (examples.iter())
        .filter(|example| example.held_out)
        .map(|example| plain(&example.text))
        .collect();
    let mut places = HashMap::new();
    let mut kept: Vec<Example> = Vec::new();
    for mut example in examples {
        let text = plain(&example.text);
        if !example.held_out && held_out.contains(&text) {
            continue;
        }
        let targets = std::mem::take(&mut example.targets);
        let place = *places.entry(text).or_insert(kept.len());
        if place == kept.len() {
            kept.push(example);
        }
        for target in targets {
            kept[place].add(target);
        }
    }
    kept
}

/// The text without what does not make it a different text: the case of its
/// letters and the space between its words.
fn plain(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").to_lowercase()
}

/// The words of an approved alternative.
fn shown(alternative: &Alternative) -> Vec<Target> {
    let whole = target(
        &alternative.text,
        alternative.part_of_speech.as_deref(),
        &[],
    );
    let words = (alternative.words.iter())
        .filter_map(|word| target(&word.text, word.part_of_speech.as_deref(), &[]));
    whole.into_iter().chain(words).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example(text: &str, word: &str, held_out: bool) -> Example {
        Example {
            text: text.into(),
            targets: target(word, Some("v"), &[]).into_iter().collect(),
            held_out,
        }
    }

    #[test]
    fn a_held_out_text_is_not_in_the_open_set() {
        let kept = distinct(vec![
            example("Open the valve.", "open", false),
            example("OPEN THE\nVALVE.", "open", true),
            example("Close the valve.", "close", false),
        ]);
        let left: Vec<_> = kept.iter().map(|e| (e.text.as_str(), e.held_out)).collect();
        assert_eq!(
            left,
            [("OPEN THE\nVALVE.", true), ("Close the valve.", false)]
        );
    }

    #[test]
    fn a_text_and_a_word_count_once() {
        let kept = distinct(vec![
            example("Stop and clean the pump.", "stop", false),
            example("Stop and clean the pump.", "clean", false),
            example("Stop and clean the pump.", "stop", false),
        ]);
        assert_eq!(kept.len(), 1);
        let words: Vec<_> = kept[0].targets.iter().map(|t| t.lemma.as_str()).collect();
        assert_eq!(words, ["stop", "clean"]);
    }
}
