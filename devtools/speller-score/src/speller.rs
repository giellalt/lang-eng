//! Asks `divvunspell` about words.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;

/// How many suggestions to ask for.
pub const SUGGESTIONS: usize = 10;

/// A speller archive, and the program that reads it.
pub struct Speller {
    pub name: String,
    archive: PathBuf,
    program: String,
}

/// What a speller says about one word.
#[derive(Deserialize)]
pub struct Answer {
    pub is_correct: bool,
    pub suggestions: Vec<Suggestion>,
}

#[derive(Deserialize)]
pub struct Suggestion {
    pub value: String,
}

#[derive(Deserialize)]
struct Output {
    #[serde(default)]
    suggest: Vec<Answer>,
}

impl Speller {
    pub fn new(archive: &Path) -> Result<Self, String> {
        let name = archive
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or(format!("{} has no name", archive.display()))?;
        if !archive.is_file() {
            return Err(format!("{} is not a file", archive.display()));
        }
        Ok(Self {
            name: name.into(),
            archive: archive.into(),
            program: std::env::var("DIVVUNSPELL").unwrap_or("divvunspell".into()),
        })
    }

    /// What the speller says about each word, in the same order.
    pub fn ask(&self, words: &[&str]) -> Result<Vec<Answer>, Box<dyn Error>> {
        let output = Command::new(&self.program)
            .args(["suggest", "--json", "--nbest", &SUGGESTIONS.to_string()])
            .arg("--archive")
            .arg(&self.archive)
            .arg("--")
            .args(words)
            .stderr(Stdio::inherit())
            .output()
            .map_err(|e| format!("{}: {e}", self.program))?;
        if !output.status.success() {
            return Err(format!("{} failed: {}", self.program, output.status).into());
        }
        let answers = serde_json::from_slice::<Output>(&output.stdout)?.suggest;
        if answers.len() != words.len() {
            return Err(format!("{} words, but {} answers", words.len(), answers.len()).into());
        }
        Ok(answers)
    }
}
