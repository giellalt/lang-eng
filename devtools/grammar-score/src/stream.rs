//! The part of the CG-3 stream format that the tool needs.

use std::ops::Range;

/// A word of the text, with its analyses.
#[derive(Debug, Clone)]
pub struct Word {
    pub span: Range<usize>,
    pub form: String,
    pub readings: Vec<Reading>,
}

#[derive(Debug, Clone)]
pub struct Reading {
    pub lemma: String,
    pub tags: Vec<String>,
}

impl Reading {
    pub fn has(&self, tags: &[&str]) -> bool {
        tags.iter()
            .all(|tag| self.tags.iter().any(|own| own == tag))
    }
}

impl Word {
    /// Whether every reading has these tags.
    pub fn is(&self, tags: &[&str]) -> bool {
        !self.readings.is_empty() && self.readings.iter().all(|reading| reading.has(tags))
    }

    /// Whether some reading has these tags.
    pub fn can_be(&self, tags: &[&str]) -> bool {
        self.readings.iter().any(|reading| reading.has(tags))
    }

    pub fn lemma(&self) -> &str {
        self.readings.first().map_or("", |reading| &reading.lemma)
    }

    pub fn is_form(&self, forms: &[&str]) -> bool {
        forms
            .iter()
            .any(|form| self.form.eq_ignore_ascii_case(form))
    }
}

/// The words of a stream that comes from this text, each with its place.
pub fn words(stream: &str, text: &str) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut place = 0;
    for line in stream.lines() {
        if let Some(form) = line.strip_prefix("\"<").and_then(|l| l.strip_suffix(">\"")) {
            let form = form.trim();
            let Some(skipped) = text[place..].find(form) else {
                continue;
            };
            let start = place + skipped;
            place = start + form.len();
            words.push(Word {
                span: start..place,
                form: form.to_owned(),
                readings: Vec::new(),
            });
        } else if let Some(reading) = line.strip_prefix("\t\"")
            && let Some((lemma, tags)) = reading.split_once("\" ")
            && let Some(word) = words.last_mut()
        {
            word.readings.push(Reading {
                lemma: lemma.to_owned(),
                tags: tags.split_whitespace().map(str::to_owned).collect(),
            });
        }
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_have_their_place_in_the_text() {
        let stream = "\"<The>\"\n\t\"the\" Det Art\n: \n\"<pump>\"\n\t\"pump\" N Sg Nom\n\t\"pump\" V Inf\n:\\n\n\"<¶>\"\n\t\"¶\" CLB\n";
        let words = words(stream, "The pump\n¶\n");
        assert_eq!(words[1].span, 4..8);
        assert_eq!(words[2].span, 9..11);
        assert!(words[1].can_be(&["N", "Sg"]));
        assert!(!words[1].is(&["N"]));
        assert_eq!(words[1].lemma(), "pump");
    }
}
