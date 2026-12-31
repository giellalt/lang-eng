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

/// A token that holds a word of the key together with other words.
struct Longer {
    cohort: usize,
    /// Whether the word is the first, or the last, in the token.
    first: bool,
    last: bool,
}

impl Longer {
    /// Whether `reading`, of the whole token, leaves the word the part of
    /// speech that the key gives it. An adjective can be in a noun ("medical
    /// aid") and an adverb in a verb ("come off"), but a verb that is the end
    /// of a noun ("door latches") is lost.
    fn agrees(&self, reading: &Reading, form: &str, target: &Target) -> bool {
        right(reading, form, target)
            || (target.class == Class::Adjective && reading.has("N") && !self.last)
            || (target.class == Class::Adverb && reading.has("V") && !self.first)
    }
}

/// Whether `word` can be a form of `lemma`. A fixed phrase keeps its forms in
/// its lemma ("no longer", "as follows"), so the lexicon cannot tell.
fn is_form(word: &str, lemma: &str) -> bool {
    let endings = ["s", "es", "d", "ed", "ing", "er", "est"];
    (word.strip_prefix(lemma))
        .is_some_and(|end| end.is_empty() || (lemma.len() > 2 && endings.contains(&end)))
}

/// The longer tokens that hold the word that `target` names, one list for each
/// place in the text where the word is. The list is empty where the words of a
/// `target` of several words are tokens of their own.
fn longer(cohorts: &[Cohort], target: &Target) -> Vec<Vec<Longer>> {
    // Every word of the text, as written and as in the lemmas of its token.
    let mut words: Vec<(usize, Vec<String>)> = Vec::new();
    for (index, cohort) in cohorts.iter().enumerate() {
        let form = cohort.form.to_lowercase();
        let count = form.split_whitespace().count();
        let mut token: Vec<_> = (form.split_whitespace())
            .map(|word| (index, vec![word.to_owned()]))
            .collect();
        for reading in &cohort.readings {
            let lemma = reading.lemma.to_lowercase();
            if lemma.split_whitespace().count() == count {
                for ((_, names), word) in token.iter_mut().zip(lemma.split_whitespace()) {
                    names.push(word.to_owned());
                }
            }
        }
        words.append(&mut token);
    }
    let mut found = Vec::new();
    for name in target.forms.iter().chain([&target.lemma]) {
        let name: Vec<String> = name.split_whitespace().map(str::to_owned).collect();
        for start in 0..(words.len() + 1).saturating_sub(name.len()) {
            let end = start + name.len();
            let here = &words[start..end];
            if name.is_empty()
                || !here
                    .iter()
                    .zip(&name)
                    .all(|((_, have), n)| have.iter().any(|word| is_form(word, n)))
            {
                continue;
            }
            let within = |at: usize| words.get(at).map(|(index, _)| *index);
            let (head, tail) = (here[0].0, here[here.len() - 1].0);
            let before = start > 0 && within(start - 1) == Some(head);
            let after = within(end) == Some(tail);
            let mut tokens = Vec::new();
            if before || (after && head == tail) {
                tokens.push(Longer {
                    cohort: head,
                    first: !before,
                    last: head != tail || !after,
                });
            }
            if after && head != tail {
                tokens.push(Longer {
                    cohort: tail,
                    first: true,
                    last: false,
                });
            }
            if !tokens.is_empty() || name.len() > 1 {
                found.push(tokens);
            }
        }
    }
    found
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
    split: usize,
    inside: usize,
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
                let (kind, places) = hidden(set, target, before, after);
                if !example.held_out {
                    (report.failures).push(line(kind, example, target, after, &places));
                }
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

/// Counts a word that has no token of its own. It is a miss if a longer token
/// holds it with a different part of speech. If the longer token agrees with
/// the key, if the words of an entry are separate tokens, or if the word is not
/// in the text at all, it is not scored.
fn hidden(
    set: &mut Set,
    target: &Target,
    before: &[Cohort],
    after: &[Cohort],
) -> (&'static str, Vec<usize>) {
    let mut found = longer(before, target);
    if found.is_empty() {
        set.absent += 1;
        return ("ABSENT", Vec::new());
    }
    found.retain(|tokens| !tokens.is_empty());
    let Some(first) = found.first() else {
        set.split += 1;
        return ("SPLIT", Vec::new());
    };
    let agree = |cohorts: &[Cohort], all: bool| {
        found.iter().any(|tokens| {
            tokens.iter().all(|token| {
                let Cohort { form, readings } = &cohorts[token.cohort];
                let mut agrees = readings.iter().map(|r| token.agrees(r, form, target));
                if all {
                    agrees.all(|yes| yes)
                } else {
                    agrees.any(|yes| yes)
                }
            })
        })
    };
    let places = first.iter().map(|token| token.cohort).collect();
    if agree(after, true) {
        set.inside += 1;
        return ("INSIDE", places);
    }
    let survived = agree(after, false);
    let tally = set.classes.entry(target.class).or_default();
    tally.targets += 1;
    tally.alone_before += usize::from(agree(before, true));
    tally.survived += usize::from(survived);
    (if survived { "AMBIGUOUS" } else { "MERGED" }, places)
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
            "  not scored: {} words not found in their example, {} in several tokens, {} in a longer token that agrees, {} without the part of speech in the lexicon",
            self.absent, self.split, self.inside, self.without_class,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stream::windows;

    /// The label of the first word that `text`, in the CG-3 format, gives for
    /// `word`, and how many words then count.
    fn hide(text: &str, word: &str, class: Class) -> (&'static str, usize) {
        let cohorts = &windows(&format!("{text}\"<¶>\"\n"))[0];
        let target = Target {
            lemma: word.into(),
            forms: Vec::new(),
            class,
        };
        let mut set = Set::default();
        let (kind, _) = hidden(&mut set, &target, cohorts, cohorts);
        (kind, set.classes.values().map(|tally| tally.targets).sum())
    }

    #[test]
    fn a_verb_in_a_noun_is_a_miss() {
        let text = "\"<The>\"\n\t\"the\" Det\n\"<gate locks>\"\n\t\"gate lock\" N Pl\n";
        assert_eq!(hide(text, "lock", Class::Verb), ("MERGED", 1));
        assert_eq!(hide(text, "lock", Class::Noun), ("INSIDE", 0));
        assert_eq!(hide(text, "key", Class::Noun), ("ABSENT", 0));
    }

    #[test]
    fn only_the_end_of_a_noun_must_be_a_noun() {
        let text = "\"<spare part>\"\n\t\"spare part\" N Sg\n";
        assert_eq!(hide(text, "spare", Class::Adjective), ("INSIDE", 0));
        assert_eq!(hide(text, "part", Class::Adjective), ("MERGED", 1));
    }

    #[test]
    fn a_particle_agrees_with_its_verb_but_a_preposition_does_not() {
        let text = "\"<ran out>\"\n\t\"run out\" V Prt\n\"<of>\"\n\t\"of\" Pr\n";
        assert_eq!(hide(text, "out", Class::Adverb), ("INSIDE", 0));
        assert_eq!(hide(text, "out of", Class::Preposition), ("MERGED", 1));
    }

    #[test]
    fn an_entry_in_several_tokens_is_not_scored() {
        let text = "\"<next>\"\n\t\"next\" A\n\"<to>\"\n\t\"to\" Pr\n";
        assert_eq!(hide(text, "next to", Class::Preposition), ("SPLIT", 0));
    }

    #[test]
    fn a_token_with_two_readings_is_not_settled() {
        let text = "\"<a bit>\"\n\t\"a bit\" Adv\n\t\"a bit\" Det\n";
        assert_eq!(hide(text, "bit", Class::Adverb), ("AMBIGUOUS", 1));
    }

    #[test]
    fn a_fixed_phrase_can_hold_a_form() {
        let text = "\"<no sooner>\"\n\t\"no sooner\" Adv\n";
        assert_eq!(hide(text, "soon", Class::Adverb), ("INSIDE", 0));
        assert_eq!(hide(text, "so", Class::Adverb), ("ABSENT", 0));
    }
}
