//! Reduces the 1-grams of Google Books to the counts that rank the suggestions of the spellers.
//!
//! ```text
//! ngram-counts sum us.tsv eng-us/1-*.gz     adds up the years from 2000 on
//! ngram-counts sum gb.tsv eng-gb/1-*.gz
//! ngram-counts keep analyser.hfstol us.tsv gb.tsv > google-books.tsv
//! ngram-counts missing analyser.hfstol us.tsv gb.tsv
//! ```
//!
//! `keep` writes the words that the analyser accepts, with the American and the British count.
//! That leaves out names, other languages and scanning errors. `missing` writes the
//! lower-case words that it rejects, the most frequent first.
//!
//! The analyser must accept the words as they are in the lexicon, so without the capital at
//! the start of a sentence. `hfst-lookup` must be on the `PATH`.

mod analyser;
mod ngrams;

use std::collections::HashMap;
use std::error::Error;
use std::io::{BufWriter, Write};
use std::path::Path;

/// The American and the British count of a word.
type Counts = [u64; 2];

/// Words with fewer occurrences than this are left out.
const FEWEST: u64 = 40;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["sum", output, files @ ..] if !files.is_empty() => ngrams::sum(Path::new(output), files),
        ["keep", analyser, us, gb] => keep(analyser, us, gb),
        ["missing", analyser, us, gb] => missing(analyser, us, gb),
        _ => Err("use sum, keep or missing; the source has examples".into()),
    }
}

/// The American and the British count of each word, in the order of the alphabet.
fn counts(us: &str, gb: &str) -> Result<Vec<(String, Counts)>, Box<dyn Error>> {
    let mut counts: HashMap<String, Counts> = HashMap::new();
    for (column, path) in [us, gb].into_iter().enumerate() {
        for (word, count) in ngrams::read(path)? {
            counts.entry(word).or_default()[column] = count;
        }
    }
    let mut counts: Vec<_> = counts
        .into_iter()
        .filter(|(_, [us, gb])| us + gb >= FEWEST)
        .collect();
    counts.sort_unstable();
    Ok(counts)
}

fn keep(analyser: &str, us: &str, gb: &str) -> Result<(), Box<dyn Error>> {
    let counts = counts(us, gb)?;
    let accepted = analyser::accepted(analyser, counts.iter().map(|(word, _)| word.as_str()))?;
    let mut out = BufWriter::new(std::io::stdout().lock());
    for (word, [us, gb]) in counts {
        if accepted.contains(&word) {
            writeln!(out, "{word}\t{us}\t{gb}")?;
        }
    }
    Ok(out.flush()?)
}

fn missing(analyser: &str, us: &str, gb: &str) -> Result<(), Box<dyn Error>> {
    let mut counts = counts(us, gb)?;
    counts.retain(|(word, _)| !word.contains(char::is_uppercase));
    let accepted = analyser::accepted(analyser, counts.iter().map(|(word, _)| word.as_str()))?;
    counts.retain(|(word, _)| !accepted.contains(word));
    counts.sort_by_key(|(_, [us, gb])| std::cmp::Reverse(us + gb));
    let mut out = BufWriter::new(std::io::stdout().lock());
    for (word, [us, gb]) in counts {
        writeln!(out, "{word}\t{us}\t{gb}")?;
    }
    Ok(out.flush()?)
}
