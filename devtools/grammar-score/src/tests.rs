//! The sentences that `make check` tests.
//!
//! ```text
//! # A comment
//! [agreement-verb]
//! The pumps {is|are} hot.       the checker must say agreement-verb, and suggest "are"
//! The pumps {is|} hot.          it must say agreement-verb; the suggestion does not matter
//! The pump is hot.              it must say nothing
//! ```

use std::collections::BTreeMap;
use std::ops::Range;
use std::path::Path;

use crate::Result;
use crate::checker::{Checker, Flag};
use crate::report::SPELLING;

#[derive(Debug, PartialEq, Eq)]
struct Test {
    id: String,
    /// The text that goes to the checker.
    text: String,
    /// The text without the mistake, or nothing if there is no mistake.
    right: Option<String>,
    /// The mistake can have a different correction, or none.
    any_suggestion: bool,
    place: String,
    /// Where the mistake is in the text.
    span: Range<usize>,
}

fn read(path: &Path, text: &str) -> Result<Vec<Test>> {
    let mut tests = Vec::new();
    let mut id = None;
    for (number, line) in text.lines().enumerate() {
        let place = format!(
            "{}:{}",
            path.file_name().unwrap_or_default().display(),
            number + 1
        );
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            id = Some(name.to_owned());
            continue;
        }
        let id = id.clone().ok_or(format!("{place}: no [error] before it"))?;
        let mut test = Test {
            id,
            text: line.to_owned(),
            right: None,
            any_suggestion: false,
            place,
            span: 0..0,
        };
        if let Some((before, rest)) = line.split_once('{') {
            let parts = rest.split_once('}').and_then(|(pair, after)| {
                pair.split_once('|')
                    .map(|(wrong, right)| (wrong, right, after))
            });
            let (wrong, right, after) =
                parts.ok_or(format!("{}: no {{wrong|right}}", test.place))?;
            test.text = format!("{before}{wrong}{after}");
            test.right = Some(format!("{before}{right}{after}"));
            test.any_suggestion = right.is_empty();
            test.span = before.len()..before.len() + wrong.len();
        }
        tests.push(test);
    }
    Ok(tests)
}

fn problem(test: &Test, flags: &[Flag]) -> Option<String> {
    let show = |flags: &[&Flag]| {
        let show = |flag: &&Flag| {
            format!(
                "{} on “{}” {:?}",
                flag.id,
                &test.text[flag.span.clone()],
                flag.suggestions
            )
        };
        flags.iter().map(show).collect::<Vec<_>>().join("; ")
    };
    let (own, others): (Vec<&Flag>, Vec<&Flag>) = flags
        .iter()
        .partition(|flag| test.right.is_some() && flag.id == test.id);
    if !others.is_empty() {
        return Some(format!("must not say {}", show(&others)));
    }
    let right = test.right.as_ref()?;
    if own.is_empty() {
        return Some(format!("must say {}", test.id));
    }
    let is_right = |flag: &&Flag| flag.corrected(&test.text).contains(right);
    (!test.any_suggestion && !own.iter().any(is_right))
        .then(|| format!("has a different suggestion: {}", show(&own)))
}

/// Counts what the checker says about sentences that are not a test: how many mistakes it finds,
/// with any error that is on the mistake, and how many correct sentences it flags.
pub fn score(checker: &Checker, paths: &[std::path::PathBuf]) -> Result<()> {
    let mut tests = Vec::new();
    for path in paths {
        tests.extend(read(path, &std::fs::read_to_string(path)?)?);
    }
    let texts: Vec<&str> = tests.iter().map(|test| test.text.as_str()).collect();
    let answers = checker.flags(&texts)?;
    let (mut wrong, mut found, mut right, mut correct, mut alarms) = (0, 0, 0, 0, 0);
    for (test, flags) in tests.iter().zip(&answers) {
        let grammar = || flags.iter().filter(|flag| flag.id != SPELLING);
        let shown: Vec<String> = grammar()
            .map(|f| {
                format!(
                    "{} on “{}” {:?}",
                    f.id,
                    &test.text[f.span.clone()],
                    f.suggestions
                )
            })
            .collect();
        if let Some(good) = &test.right {
            wrong += 1;
            let is_on =
                |flag: &Flag| flag.span.start < test.span.end && flag.span.end > test.span.start;
            let is_found = grammar().any(is_on);
            let is_right = grammar().any(|flag| flag.corrected(&test.text).contains(good));
            found += usize::from(is_found);
            right += usize::from(is_right);
            if !is_right {
                println!("not corrected: {}\n    {}", test.text, shown.join("; "));
            }
        } else {
            correct += 1;
            alarms += usize::from(grammar().next().is_some());
            if !shown.is_empty() {
                println!("false alarm: {}\n    {}", test.text, shown.join("; "));
            }
        }
    }
    println!("{wrong} with a mistake: {found} found, {right} with the right suggestion");
    println!("{correct} correct: {alarms} with a flag");
    Ok(())
}

/// The notes about style have names that start like this.
const FORMAL: &str = "formal-";

/// Runs the tests twice, without the notes about style and with them, and says which do not pass.
///
/// A note must be there only if it is on. The mistakes must be the same both times.
pub fn check(checker: &mut Checker, paths: &[std::path::PathBuf]) -> Result<()> {
    let mut tests = Vec::new();
    for path in paths {
        tests.extend(read(path, &std::fs::read_to_string(path)?)?);
    }
    let texts: Vec<&str> = tests.iter().map(|test| test.text.as_str()).collect();
    let mut answers = Vec::new();
    for formal in [false, true] {
        checker.formal = formal;
        answers.push(checker.flags(&texts)?);
    }
    let mut failed = 0;
    let mut counts: BTreeMap<&str, [usize; 2]> = BTreeMap::new();
    for (index, test) in tests.iter().enumerate() {
        counts.entry(&test.id).or_default()[usize::from(test.right.is_none())] += 1;
        // The words of a test need not be in the lexicon.
        let is_style = test.id.starts_with(FORMAL);
        let counts_here = |flag: &&Flag| {
            (flag.id != SPELLING || test.id == SPELLING) && flag.id.starts_with(FORMAL) == is_style
        };
        let found = |answers: &Vec<Vec<Flag>>| -> Vec<Flag> {
            answers[index].iter().filter(counts_here).cloned().collect()
        };
        let (plain, formal) = (found(&answers[0]), found(&answers[1]));
        let problem = if is_style && !plain.is_empty() {
            Some("must say nothing about style if the text is not formal".to_owned())
        } else if !is_style && plain != formal {
            Some("has other mistakes in formal text".to_owned())
        } else {
            problem(test, &formal)
        };
        if let Some(problem) = problem {
            failed += 1;
            println!("{}: {}\n    {problem}", test.place, test.text);
        }
    }
    for (id, [wrong, correct]) in counts {
        println!("{id:<22} {wrong:>3} wrong, {correct:>3} correct");
    }
    println!("{} sentences, {failed} failed", tests.len());
    if failed == 0 {
        Ok(())
    } else {
        Err("some sentences failed".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_the_wrong_and_the_right_text() {
        let text = "[agreement-verb]\nThe pumps {is|are} hot.\nThe pump is hot.\n";
        let tests = read(Path::new("t"), text).unwrap();
        assert_eq!(tests[0].text, "The pumps is hot.");
        assert_eq!(tests[0].right.as_deref(), Some("The pumps are hot."));
        assert_eq!(tests[1].right, None);
    }

    #[test]
    fn the_suggestion_must_give_the_right_text() {
        let text = "[agreement-verb]\nThe pumps {is|are} hot.\n";
        let test = &read(Path::new("t"), text).unwrap()[0];
        let flag = |id: &str, suggestion: &str| Flag {
            span: 10..12,
            id: id.to_owned(),
            suggestions: vec![suggestion.to_owned()],
        };
        assert_eq!(problem(test, &[flag("agreement-verb", "are")]), None);
        assert!(problem(test, &[flag("agreement-verb", "were")]).is_some());
        assert!(problem(test, &[flag("word-twice", "are")]).is_some());
        assert!(problem(test, &[]).is_some());
    }
}
