//! The false alarms on correct text, and the mistakes that the checker finds.

use std::collections::BTreeMap;

use crate::Result;
use crate::checker::{Checker, Flag};
use crate::corpus::{Part, hash};
use crate::mistakes::{Forms, KINDS, Mistake, Sentence};

/// The error of the speller. A word that the lexicon does not have says nothing about the
/// grammar, so it is counted apart.
pub const SPELLING: &str = "typo";

/// Counts the flags on correct sentences.
pub fn correct(checker: &Checker, texts: &[String], part: &str, list: Option<&str>) -> Result<()> {
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let answers = checker.flags(&refs)?;
    let mut by_id: BTreeMap<&str, usize> = BTreeMap::new();
    let mut flagged = 0;
    let mut misspelt = 0;
    for (text, flags) in texts.iter().zip(&answers) {
        flagged += usize::from(flags.iter().any(|flag| flag.id != SPELLING));
        misspelt += usize::from(flags.iter().any(|flag| flag.id == SPELLING));
        for flag in flags {
            *by_id.entry(&flag.id).or_default() += 1;
            let is_wanted = |id: &str| id == flag.id || id == "all" && flag.id != SPELLING;
            if list.is_some_and(is_wanted) {
                println!(
                    "{}\t{}\t{}",
                    flag.id,
                    show(text, flag),
                    flag.suggestions.join(" / ")
                );
            }
        }
    }
    println!("{part}: {} sentences", texts.len());
    for (id, count) in by_id {
        println!("  {id:<22} {count:>6} flags");
    }
    let rate = |count: usize| 100.0 * count as f64 / texts.len().max(1) as f64;
    println!(
        "  with a grammar flag    {flagged:>6} sentences, {:.2} in 100",
        rate(flagged)
    );
    println!(
        "  with a spelling flag   {misspelt:>6} sentences, {:.2} in 100",
        rate(misspelt)
    );
    Ok(())
}

/// The sentence with the flag in brackets.
fn show(text: &str, flag: &Flag) -> String {
    let (before, after) = (&text[..flag.span.start], &text[flag.span.end..]);
    format!("{before}[{}]{after}", &text[flag.span.clone()])
}

/// Puts each kind of mistake into the correct sentences, and counts what the checker finds.
pub fn mistakes(
    checker: &mut Checker,
    texts: Vec<String>,
    part: Part,
    limit: usize,
    only: Option<&str>,
    list: Option<&str>,
) -> Result<()> {
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let words = checker.words(&refs)?;
    let mut sentences: Vec<Sentence> = Vec::new();
    for (text, words) in texts.into_iter().zip(words) {
        sentences.push(Sentence { text, words });
    }
    let forms = Forms::new(&sentences);
    println!(
        "{:<32} {:<22} {:>6} {:>6} {:>8} {:>10} {:>6}",
        part.name(),
        "error",
        "tried",
        "found",
        "in 100",
        "suggestion",
        "wrong"
    );
    for kind in KINDS
        .iter()
        .filter(|kind| only.is_none_or(|only| only == kind.id))
    {
        let mut tried: Vec<Mistake> = sentences
            .iter()
            .flat_map(|s| (kind.make)(s, &forms))
            .collect();
        tried.sort_by_key(|mistake| (hash(&mistake.wrong), mistake.span.start));
        tried.truncate(limit);
        let texts: Vec<&str> = tried.iter().map(|mistake| mistake.wrong.as_str()).collect();
        checker.formal = kind.id.starts_with("formal-");
        let answers = checker.flags(&texts)?;
        let (mut found, mut right, mut wrong) = (0, 0, 0);
        for (mistake, flags) in tried.iter().zip(&answers) {
            let near = around(&mistake.wrong, &mistake.span);
            let is_it = |flag: &&Flag| {
                flag.id == kind.id && flag.span.start < near.end && flag.span.end > near.start
            };
            let own = flags.iter().find(is_it);
            let is_right =
                own.is_some_and(|flag| flag.corrected(&mistake.wrong).contains(&mistake.right));
            let others = flags
                .iter()
                .filter(|flag| !is_it(flag) && flag.id != SPELLING)
                // The sentence can have other contractions.
                .filter(|flag| !kind.id.starts_with("formal-") || !flag.id.starts_with("formal-"))
                .count();
            found += usize::from(own.is_some());
            right += usize::from(is_right);
            wrong += others;
            let is_listed = match list {
                Some("missed") => own.is_none(),
                Some("found") => own.is_some(),
                Some("suggestions") => own.is_some() && !is_right,
                Some("wrong") => others > 0,
                _ => false,
            };
            if is_listed {
                let mut line = mistake.wrong.clone();
                line.insert(mistake.span.end, ']');
                line.insert(mistake.span.start, '[');
                let show = |f: &Flag| {
                    format!(
                        "{} on “{}”: {}",
                        f.id,
                        &mistake.wrong[f.span.clone()],
                        f.suggestions.join(" / ")
                    )
                };
                println!(
                    "  {line}\t{}",
                    flags.iter().map(show).collect::<Vec<_>>().join("; ")
                );
            }
        }
        println!(
            "{:<32} {:<22} {:>6} {found:>6} {:>8.0} {right:>10} {wrong:>6}",
            kind.name,
            kind.id,
            tried.len(),
            100.0 * found as f64 / tried.len().max(1) as f64
        );
    }
    Ok(())
}

/// The mistake and the word on each side of it: a flag can be on either word of a pair.
fn around(text: &str, span: &std::ops::Range<usize>) -> std::ops::Range<usize> {
    let before = text[..span.start].trim_end();
    let start = before.rfind(' ').map_or(0, |at| at + 1);
    let after = &text[span.end..];
    let skipped = after.len() - after.trim_start().len();
    let end = after
        .trim_start()
        .find(' ')
        .map_or(text.len(), |at| span.end + skipped + at);
    start..end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_can_be_on_the_next_word() {
        let text = "The two pump are hot.";
        assert_eq!(around(text, &(8..12)), 4..16);
        assert_eq!(around(text, &(0..3)), 0..7);
    }
}
