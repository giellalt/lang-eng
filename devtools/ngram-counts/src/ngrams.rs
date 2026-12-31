//! Reads the 1-grams of Google Books, version 20200217.

use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

use flate2::read::MultiGzDecoder;

/// Older books have other words and spellings.
const FIRST_YEAR: u32 = 2000;

/// Adds up the counts of each word in the files, and writes `word TAB count`.
pub fn sum(output: &Path, files: &[&str]) -> Result<(), Box<dyn Error>> {
    let sums = std::thread::scope(|scope| {
        let threads: Vec<_> = files
            .iter()
            .map(|path| scope.spawn(move || sum_file(path).map_err(|e| format!("{path}: {e}"))))
            .collect();
        threads
            .into_iter()
            .map(|thread| thread.join().map_err(|_| "a thread stopped".to_string())?)
            .collect::<Result<Vec<_>, String>>()
    })?;
    let mut out = BufWriter::new(File::create(output)?);
    for (word, count) in sums.into_iter().flatten() {
        writeln!(out, "{word}\t{count}")?;
    }
    Ok(out.flush()?)
}

fn sum_file(path: &str) -> Result<Vec<(String, u64)>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut lines = BufReader::with_capacity(1 << 20, MultiGzDecoder::new(file));
    let mut line = String::new();
    let mut sums = Vec::new();
    loop {
        line.clear();
        if lines.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
            return Ok(sums);
        }
        if let Some((word, count)) = sum_line(line.trim_end())? {
            sums.push((word.into(), count));
        }
    }
}

/// The word of a line `word TAB year,match_count,volume_count TAB ...` with its count, or
/// nothing if it is not a word or is not in the later books.
fn sum_line(line: &str) -> Result<Option<(&str, u64)>, String> {
    let mut fields = line.split('\t');
    let word = fields.next().unwrap_or_default();
    if !is_word(word) {
        return Ok(None);
    }
    let mut count = 0;
    for field in fields {
        let mut numbers = field.split(',');
        let (Some(year), Some(matches)) = (numbers.next(), numbers.next()) else {
            return Err(format!("{word}: no count in {field:?}"));
        };
        let year: u32 = year.parse().map_err(|e| format!("{word}: {year}: {e}"))?;
        if year >= FIRST_YEAR {
            count += matches
                .parse::<u64>()
                .map_err(|e| format!("{word}: {matches}: {e}"))?;
        }
    }
    Ok((count > 0).then_some((word, count)))
}

/// Tells words from numbers and punctuation, and from the forms with a part of speech, such as
/// `book_NOUN`, which count the same occurrences again.
fn is_word(text: &str) -> bool {
    text.contains(char::is_alphabetic)
        && text
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, '\'' | '-' | '.' | '/'))
}

/// Reads what [`sum`] wrote.
pub fn read(path: &str) -> Result<Vec<(String, u64)>, Box<dyn Error>> {
    let mut words = Vec::new();
    for line in BufReader::new(File::open(path)?).lines() {
        let line = line?;
        let (word, count) = line.split_once('\t').ok_or(format!("{path}: {line:?}"))?;
        words.push((word.into(), count.parse()?));
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_later_years_count() {
        let line = "colour\t1999,5,1\t2000,7,2\t2019,30,9";
        assert_eq!(sum_line(line), Ok(Some(("colour", 37))));
        assert_eq!(sum_line("musick\t1720,5,1"), Ok(None));
    }

    #[test]
    fn a_tagged_form_is_not_a_word() {
        assert!(!is_word("book_NOUN"));
        assert!(!is_word("_VERB_"));
        assert!(!is_word("1,000"));
        assert!(!is_word("..."));
        assert!(is_word("don't"));
        assert!(is_word("e.g."));
    }
}
