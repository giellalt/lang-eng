//! Entries left out because the closed-class lexicons cover the word.

use crate::data::{Lexicon, Pos, Wordnet};

/// Letters of the alphabet, symbols of chemical elements and symbols of units.
/// Each is spelled like a function word, at the start of a sentence if not
/// everywhere, so nearly every sentence would get a noun reading that is never
/// meant: `in` (inch), `As` (arsenic), `he` (Hebrew letter), `are` (100 m²).
const NOUNS: &[&str] = &[
    "A", "Am", "As", "At", "Be", "He", "I", "In", "No", "a", "am", "are", "at", "he", "i", "in",
];

/// `10`, `1000th`: numerals.lexc analyses all numbers written with digits.
fn is_written_with_digits(lemma: &str) -> bool {
    let digits = ["st", "nd", "rd", "th"]
        .iter()
        .find_map(|e| lemma.strip_suffix(e))
        .unwrap_or(lemma);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

/// Takes the entries out and returns them.
pub fn remove(wordnet: &mut Wordnet) -> Vec<(Pos, String)> {
    let mut removed = Vec::new();
    let mut take = |pos: Pos, lexicon: &mut Lexicon, covered: &dyn Fn(&str) -> bool| {
        lexicon.retain(|lemma, _| {
            let keep = !covered(lemma);
            if !keep {
                removed.push((pos, lemma.clone()));
            }
            keep
        });
    };
    take(Pos::Noun, &mut wordnet.nouns, &|l| {
        NOUNS.contains(&l) || is_written_with_digits(l)
    });
    take(
        Pos::Adjective,
        &mut wordnet.adjectives,
        &is_written_with_digits,
    );
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits() {
        for lemma in ["10", "200th", "1st"] {
            assert!(is_written_with_digits(lemma), "{lemma}");
        }
        for lemma in ["th", "10-k", "3D", "1530s", "ten"] {
            assert!(!is_written_with_digits(lemma), "{lemma}");
        }
    }
}
