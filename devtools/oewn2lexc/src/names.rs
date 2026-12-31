//! Proper names among the nouns.
//!
//! The standard edition has no links from an individual to its class
//! (`instance_hypernym`): those come with the names of the "plus" edition. But it
//! has names, and their classes say so: `United States` is a country, `June` a
//! calendar month. A capital alone does not, as in `German`, `Allen wrench` and
//! `Acer`.

use std::collections::HashSet;

use crate::data::{Synset, Wordnet, push_new};

/// Classes whose members are names, by a word for the class and its
/// lexicographer file, with the semantic tag of the names.
const NAME_CLASSES: &[(&str, &str, &str)] = &[
    ("natural language", "noun.communication", "+Sem/Lang"),
    ("artificial language", "noun.communication", "+Sem/Lang"),
    ("programming language", "noun.communication", "+Sem/Lang"),
    ("sacred text", "noun.communication", "+Sem/Txt"),
    ("award", "noun.communication", "+Sem/Prod-ling"),
    ("calendar month", "noun.time", "+Sem/Time"),
    ("weekday", "noun.time", "+Sem/Time"),
    ("day of the week", "noun.time", "+Sem/Time"),
    ("day", "noun.time", "+Sem/Time"),
    ("season", "noun.time", "+Sem/Time"),
    ("civil time", "noun.time", "+Sem/Time"),
    ("era", "noun.time", "+Sem/Time"),
    ("geological time", "noun.time", "+Sem/Time"),
    ("organization", "noun.group", "+Sem/Org"),
    ("dynasty", "noun.group", "+Sem/Org"),
    ("religion", "noun.group", "+Sem/Org"),
    ("country", "noun.location", "+Sem/Plc"),
    ("region", "noun.location", "+Sem/Plc"),
    ("imaginary place", "noun.cognition", "+Sem/Plc"),
    ("religion", "noun.cognition", "+Sem/Ideol"),
    ("doctrine", "noun.cognition", "+Sem/Ideol"),
    ("spiritual being", "noun.person", "+Sem/Hum"),
    ("imaginary being", "noun.person", "+Sem/Hum"),
    ("event", "noun.event", "+Sem/Event"),
];

/// Words in a name that are not capitalised.
const SMALL_WORDS: &[&str] = &[
    "a", "and", "at", "by", "de", "del", "du", "for", "in", "la", "le", "of", "on", "or", "the",
    "to", "van", "von",
];

/// `United States of America`, not `Allen wrench`.
fn is_capitalised_throughout(lemma: &str) -> bool {
    lemma.split(' ').all(|word| {
        SMALL_WORDS.contains(&word)
            || word.starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit())
    }) && lemma.starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit())
}

fn has_capital(lemma: &str) -> bool {
    lemma.chars().any(char::is_uppercase)
}

/// The synset and all classes above it.
fn classes<'a>(wordnet: &'a Wordnet, synset: &str) -> Vec<&'a Synset> {
    let mut seen = HashSet::new();
    let mut open = vec![synset.to_owned()];
    let mut out = Vec::new();
    while let Some(id) = open.pop() {
        if seen.insert(id.clone())
            && let Some(synset) = wordnet.synsets.get(&id)
        {
            out.push(synset);
            open.extend(synset.hypernyms.iter().cloned());
        }
    }
    out
}

fn name_tag(wordnet: &Wordnet, synset: &str) -> Option<&'static str> {
    let classes = classes(wordnet, synset);
    // The synset itself is not its own class: `organization` is no name.
    NAME_CLASSES
        .iter()
        .find(|(class, lexfile, _)| {
            classes
                .iter()
                .skip(1)
                .any(|s| s.lexfile == *lexfile && s.members.iter().any(|m| m == class))
        })
        .map(|(.., tag)| *tag)
}

/// How the capitalised nouns were sorted.
#[derive(Default)]
pub struct Report {
    pub names: usize,
    /// `Allen wrench`: only the first word is a name.
    pub with_common_head: usize,
    /// `German`, `Acer`: people and living things.
    pub people_and_species: usize,
    pub undecided: Vec<String>,
}

/// Fills in `Entry::name` for the nouns.
pub fn assign(wordnet: &mut Wordnet, semantic_tag: fn(&str) -> Option<&'static str>) -> Report {
    let mut report = Report::default();
    let mut found = Vec::new();
    for (lemma, entry) in wordnet.nouns.iter().filter(|(l, _)| has_capital(l)) {
        let capitalised = is_capitalised_throughout(lemma);
        let tags: Vec<_> = entry
            .synsets
            .iter()
            .map(|s| (name_tag(wordnet, s), wordnet.synsets[s].lexfile.as_str()))
            .collect();
        if entry.is_brand || (capitalised && tags.iter().any(|(name, _)| name.is_some())) {
            let mut all = Vec::new();
            for tag in tags
                .iter()
                .filter_map(|(name, lexfile)| name.or_else(|| semantic_tag(lexfile)))
            {
                push_new(&mut all, tag);
            }
            found.push((lemma.clone(), all));
        } else if !capitalised {
            report.with_common_head += 1;
        } else if tags
            .iter()
            .all(|(_, f)| matches!(*f, "noun.person" | "noun.plant" | "noun.animal"))
        {
            report.people_and_species += 1;
        } else {
            report.undecided.push(lemma.clone());
        }
    }
    report.names = found.len();
    for (lemma, tags) in found {
        let entry = wordnet.nouns.get_mut(&lemma).expect("lemma from the nouns");
        entry.name = Some(tags);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals() {
        for name in ["June", "United States of America", "14 July", "EPA"] {
            assert!(is_capitalised_throughout(name), "{name}");
        }
        for noun in ["Allen wrench", "A battery", "of", "iPod"] {
            assert!(!is_capitalised_throughout(noun), "{noun}");
        }
    }
}
