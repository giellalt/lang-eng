//! Compares the readings before and after disambiguation with the key.

use std::collections::BTreeMap;
use std::fmt;

use crate::key::{Class, Example, Target};
use crate::stream::{Cohort, Reading};

/// Whether `reading`, of a word written `form`, has the part of speech that
/// `target` has in the key.
fn right(reading: &Reading, form: &str, target: &Target) -> bool {
    let has = |tag| reading.has(tag);
    match target.class {
        // The key calls numbers technical nouns.
        Class::Noun => has("N") || has("Num"),
        Class::Verb => has("V"),
        // The key calls determiners, numbers and participles adjectives.
        Class::Adjective => {
            has("A")
                || has("Det")
                || has("Num")
                || ((has("PrfPrc") || has("PrsPrc")) && form.to_lowercase() == target.lemma)
        }
        Class::Adverb => has("Adv"),
        Class::Preposition => has("Pr"),
        Class::Conjunction => has("CS") || has("CC"),
        Class::Pronoun => has("Pron"),
        Class::Article => has("Det"),
    }
}

/// Whether the word at `cohort` can be the one that `target` names.
fn shows(cohort: &Cohort, target: &Target) -> bool {
    let form = cohort.form.to_lowercase();
    let longer = format!("{} ", target.lemma);
    form == target.lemma
        || target.forms.contains(&form)
        || cohort.readings.iter().any(|reading| {
            let lemma = reading.lemma.to_lowercase();
            lemma == target.lemma || (reading.has("V") && lemma.starts_with(&longer))
        })
}

#[derive(Default)]
struct Tally {
    targets: usize,
    survived: usize,
    alone_before: usize,
    alone: usize,
}

#[derive(Default)]
struct Set {
    texts: usize,
    absent: usize,
    without_class: usize,
    classes: BTreeMap<Class, Tally>,
    words: usize,
    readings_before: usize,
    readings_after: usize,
    one_reading: usize,
}

#[derive(Default)]
pub struct Report {
    open: Set,
    held_out: Set,
    failures: Vec<String>,
}

pub fn score(examples: &[Example], before: &[Vec<Cohort>], after: &[Vec<Cohort>]) -> Report {
    let mut report = Report::default();
    for ((example, before), after) in examples.iter().zip(before).zip(after) {
        assert_eq!(before.len(), after.len(), "the grammar changed the tokens");
        let set = if example.held_out {
            &mut report.held_out
        } else {
            &mut report.open
        };
        set.texts += 1;
        for (old, new) in before.iter().zip(after).filter(|(old, _)| old.is_word()) {
            set.words += 1;
            set.readings_before += old.readings.len();
            set.readings_after += new.readings.len();
            set.one_reading += usize::from(new.readings.len() == 1);
        }
        for target in &example.targets {
            let places: Vec<usize> = (0..before.len())
                .filter(|&i| shows(&before[i], target))
                .collect();
            if places.is_empty() {
                set.absent += 1;
                continue;
            }
            let any = |cohorts: &[Cohort]| {
                places.iter().any(|&i| {
                    let cohort = &cohorts[i];
                    cohort
                        .readings
                        .iter()
                        .any(|r| right(r, &cohort.form, target))
                })
            };
            let alone = |cohorts: &[Cohort]| {
                places.iter().any(|&i| {
                    let cohort = &cohorts[i];
                    cohort
                        .readings
                        .iter()
                        .all(|r| right(r, &cohort.form, target))
                })
            };
            if !any(before) {
                set.without_class += 1;
                if !example.held_out {
                    report
                        .failures
                        .push(line("LEXICON", example, target, before, &places));
                }
                continue;
            }
            let tally = set.classes.entry(target.class).or_default();
            tally.targets += 1;
            tally.alone_before += usize::from(alone(before));
            tally.survived += usize::from(any(after));
            tally.alone += usize::from(alone(after));
            if !example.held_out && !alone(after) {
                let kind = if any(after) { "AMBIGUOUS" } else { "WRONG" };
                report
                    .failures
                    .push(line(kind, example, target, after, &places));
            }
        }
    }
    report
}

fn line(
    kind: &str,
    example: &Example,
    target: &Target,
    cohorts: &[Cohort],
    places: &[usize],
) -> String {
    let left: Vec<String> = places
        .iter()
        .map(|&i| {
            let readings: Vec<String> = (cohorts[i].readings.iter())
                .map(|r| {
                    let tags = r
                        .tags
                        .iter()
                        .filter(|t| !t.starts_with("Sem/") && !t.starts_with('<'));
                    tags.cloned().collect::<Vec<_>>().join(".")
                })
                .collect();
            format!("{}={}", cohorts[i].form, readings.join("|"))
        })
        .collect();
    let text = example.text.replace('\n', " / ");
    format!(
        "{kind}\t{:?}\t{}\t{}\t{text}",
        target.class,
        target.lemma,
        left.join(" ")
    )
}

fn percent(part: usize, whole: usize) -> f64 {
    100.0 * part as f64 / whole.max(1) as f64
}

impl fmt::Display for Set {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "  {:<12} {:>7} {:>10} {:>12} {:>12}",
            "", "words", "survives", "alone before", "alone after"
        )?;
        let mut all = Tally::default();
        let row = |f: &mut fmt::Formatter<'_>, name: &str, tally: &Tally| {
            writeln!(
                f,
                "  {name:<12} {:>7} {:>9.1}% {:>11.1}% {:>11.1}%",
                tally.targets,
                percent(tally.survived, tally.targets),
                percent(tally.alone_before, tally.targets),
                percent(tally.alone, tally.targets),
            )
        };
        for (class, tally) in &self.classes {
            row(f, &format!("{class:?}"), tally)?;
            all.targets += tally.targets;
            all.survived += tally.survived;
            all.alone_before += tally.alone_before;
            all.alone += tally.alone;
        }
        row(f, "All", &all)?;
        writeln!(
            f,
            "  readings per word: {:.2} before, {:.2} after; {:.1}% of words have one reading",
            self.readings_before as f64 / self.words.max(1) as f64,
            self.readings_after as f64 / self.words.max(1) as f64,
            percent(self.one_reading, self.words),
        )?;
        writeln!(
            f,
            "  not scored: {} words not found in their example, {} without the part of speech in the lexicon",
            self.absent, self.without_class,
        )
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Open set, {} texts\n{}\nHeld-out set, {} texts\n{}",
            self.open.texts, self.open, self.held_out.texts, self.held_out
        )
    }
}

impl Report {
    /// Lists the failures of the open set. Those of the held-out set are not
    /// kept.
    pub fn print_failures(&self) {
        println!();
        for failure in &self.failures {
            println!("{failure}");
        }
    }
}
