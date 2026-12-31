//! Reads the list of misspellings.

use std::collections::HashMap;
use std::error::Error;
use std::path::Path;

use crate::score::Part;

/// One misspelling with its correction.
#[derive(Debug, PartialEq, Eq)]
pub struct Pair {
    pub wrong: String,
    pub right: String,
    pub part: Part,
}

pub fn read(path: &Path) -> Result<Vec<Pair>, Box<dyn Error>> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(parse(&text).map_err(|e| format!("{}: {e}", path.display()))?)
}

/// The pairs in a text with `misspelling TAB correction TAB comment` on each line. A line that
/// starts with `#` is a comment. A correction that starts with `?` is a guess of the person
/// who made the list, and does not count. A correction that is the word itself says that the word
/// is not a mistake. It does not count either, but it keeps its place among the parts.
fn parse(text: &str) -> Result<Vec<Pair>, String> {
    let mut parts = HashMap::new();
    let mut pairs = Vec::new();
    for line in text.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let mut fields = line.split('\t').map(str::trim);
        let (Some(wrong), Some(right)) = (fields.next(), fields.next()) else {
            return Err(format!("no correction in {line:?}"));
        };
        if wrong.is_empty() || right.is_empty() {
            return Err(format!("a word is missing in {line:?}"));
        }
        if right.starts_with('?') {
            continue;
        }
        let position = parts.len() + 1;
        let part = *parts
            .entry(wrong.to_lowercase())
            .or_insert_with(|| Part::of(position));
        if wrong.to_lowercase() == right.to_lowercase() {
            continue;
        }
        pairs.push(Pair {
            wrong: wrong.into(),
            right: right.into(),
            part,
        });
    }
    Ok(pairs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fifth_misspelling_is_held_back() {
        let pairs =
            parse("# a\tb\na\t1\nb\t?2\nb\t2\nc\tc\nd\t4\nB\t2\ne\t5\nf\t6\ne\t7\n").unwrap();
        let held_out: Vec<&str> = pairs
            .iter()
            .filter(|pair| pair.part == Part::HeldOut)
            .map(|pair| pair.right.as_str())
            .collect();
        assert_eq!(pairs.len(), 7);
        assert_eq!(held_out, ["5", "7"]);
    }
}
