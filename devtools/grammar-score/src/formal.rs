//! Counts the notes about style in formal text.

use std::collections::BTreeMap;

use crate::Result;
use crate::checker::{Checker, Flag};
use crate::corpus::hash;

const CONTRACTION: &str = "formal-contraction";

/// These take a short "is" or "has", and have no genitive with an apostrophe.
const WITH_S: [&str; 15] = [
    "he",
    "she",
    "it",
    "that",
    "this",
    "there",
    "here",
    "what",
    "who",
    "where",
    "when",
    "why",
    "how",
    "let",
    "everything",
];

/// What the letters of a word with an apostrophe say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Short {
    /// Don't, I'm, it's: always a contraction.
    Certain,
    /// The pump's: a genitive, or "is" or "has".
    Genitive,
}

fn short(form: &str) -> Option<Short> {
    let form = form.to_lowercase().replace('’', "'");
    let ends = ["n't", "'m", "'re", "'ve", "'ll", "'d"];
    if form.starts_with("y'all") || form.starts_with("ain't") {
        return None;
    }
    if ends
        .iter()
        .any(|end| form.len() > end.len() && form.ends_with(end))
        || form.starts_with("'t")
    {
        return Some(Short::Certain);
    }
    let owner = form.strip_suffix("'s")?;
    Some(if WITH_S.contains(&owner) {
        Short::Certain
    } else {
        Short::Genitive
    })
}

/// Counts the contractions that get a note, and the genitives that get one.
pub fn measure(
    checker: &mut Checker,
    texts: &[String],
    part: &str,
    judge: usize,
    list: Option<&str>,
) -> Result<()> {
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let words = checker.words(&refs)?;
    checker.formal = false;
    let plain = checker.flags(&refs)?;
    checker.formal = true;
    let formal = checker.flags(&refs)?;
    let (mut certain, mut found, mut genitives) = (0, 0, 0);
    let (mut missed, mut marked, mut notes): (Vec<String>, Vec<String>, Vec<(u64, String)>) =
        Default::default();
    let mut by_id: BTreeMap<&str, usize> = BTreeMap::new();
    let mut changed = 0;
    for (index, text) in texts.iter().enumerate() {
        let is_style = |flag: &&Flag| flag.id.starts_with("formal-");
        for flag in formal[index].iter().filter(is_style) {
            *by_id.entry(&flag.id).or_default() += 1;
            let show = format!(
                "[{}] {} -> {}",
                &text[flag.span.clone()],
                text,
                flag.suggestions.join(" / ")
            );
            if list == Some(&flag.id) {
                println!("{show}");
            }
            if flag.id == CONTRACTION {
                notes.push((hash(&show), show));
            }
        }
        // The speller leaves the informal words to the notes, so its flags do not count here.
        let mistakes = |flags: &[Flag]| -> Vec<Flag> {
            let is_mistake = |flag: &&Flag| {
                !flag.id.starts_with("formal-") && flag.id != crate::report::SPELLING
            };
            flags.iter().filter(is_mistake).cloned().collect()
        };
        changed += usize::from(mistakes(&plain[index]) != mistakes(&formal[index]));
        for word in &words[index] {
            let Some(kind) = short(&word.form) else {
                continue;
            };
            let is_marked = formal[index].iter().any(|flag| {
                flag.id == CONTRACTION
                    && flag.span.start <= word.span.start
                    && flag.span.end >= word.span.end
            });
            let show = || format!("[{}] {text}", word.form);
            match kind {
                Short::Certain => {
                    certain += 1;
                    found += usize::from(is_marked);
                    if !is_marked {
                        missed.push(show());
                    }
                }
                Short::Genitive => {
                    genitives += 1;
                    if is_marked {
                        marked.push(show());
                    }
                }
            }
        }
    }
    println!("{part}: {} sentences in formal mode", texts.len());
    println!("  {certain} contractions, {found} with a note");
    println!(
        "  {genitives} nouns and names with 's, {} with a note",
        marked.len()
    );
    println!("  {changed} sentences with other mistakes than without formal mode");
    for (id, count) in by_id {
        println!("  {id:<22} {count:>6} notes");
    }
    if list == Some("missed") {
        missed.iter().for_each(|line| println!("missed {line}"));
    }
    if list == Some("nouns") || judge > 0 {
        marked.iter().for_each(|line| println!("noun {line}"));
    }
    notes.sort();
    for (_, note) in notes.iter().take(judge) {
        println!("judge {note}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_noun_with_s_can_be_a_genitive() {
        assert_eq!(short("It's"), Some(Short::Certain));
        assert_eq!(short("shouldn't've"), Some(Short::Certain));
        assert_eq!(short("pump's"), Some(Short::Genitive));
        assert_eq!(short("o'clock"), None);
        assert_eq!(short("pumps"), None);
    }
}
