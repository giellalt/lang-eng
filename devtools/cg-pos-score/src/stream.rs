//! The part of the CG-3 stream format that the scorer needs.

/// The line put between two examples. The lexicon has it as punctuation, and
/// the grammars end a window at it.
pub const SEPARATOR: &str = "¶";

pub struct Reading {
    pub lemma: String,
    pub tags: Vec<String>,
}

impl Reading {
    pub fn has(&self, tag: &str) -> bool {
        self.tags.iter().any(|have| have == tag)
    }
}

pub struct Cohort {
    pub form: String,
    pub readings: Vec<Reading>,
}

impl Cohort {
    /// Whether this is a word, not a number or a mark.
    pub fn is_word(&self) -> bool {
        self.form.chars().any(char::is_alphabetic)
            && !self.readings.iter().any(|r| r.has("CLB") || r.has("PUNCT"))
    }
}

/// The cohorts of `stream`, one list for each example.
pub fn windows(stream: &str) -> Vec<Vec<Cohort>> {
    let mut windows = Vec::new();
    let mut window: Vec<Cohort> = Vec::new();
    for line in stream.lines() {
        if let Some(form) = line.strip_prefix("\"<") {
            let form = form.trim_end().trim_end_matches(">\"").trim();
            if form == SEPARATOR {
                windows.push(std::mem::take(&mut window));
            } else {
                window.push(Cohort {
                    form: form.into(),
                    readings: Vec::new(),
                });
            }
        } else if let Some(reading) = line.strip_prefix("\t\"")
            && let Some(cohort) = window.last_mut()
            && let Some((lemma, tags)) = reading.rsplit_once('"')
        {
            cohort.readings.push(Reading {
                lemma: lemma.into(),
                tags: tags.split_whitespace().map(str::to_owned).collect(),
            });
        }
    }
    windows
}
