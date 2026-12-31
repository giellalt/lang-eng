//! The answer key: example sentences and the words in them whose part of
//! speech the dictionary gives.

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

/// One entry in this many is held out.
const HELD_OUT: usize = 5;

fn target(word: &str, class: Option<&str>, forms: &[String]) -> Option<Target> {
    Some(Target {
        lemma: word.trim().to_lowercase(),
        forms: forms.iter().map(|form| form.to_lowercase()).collect(),
        class: Class::new(class?)?,
    })
}

/// Every example of the dictionary in `json`, with the words it shows.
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
    Ok(examples)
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
