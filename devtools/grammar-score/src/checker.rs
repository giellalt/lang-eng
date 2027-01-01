//! Runs texts through the grammar checker, with `divvun-runtime`.

use std::io::Write as _;
use std::ops::Range;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::Deserialize;

use crate::Result;
use crate::stream::{self, Word};

/// A line between two texts. The tokeniser has it as punctuation, and every grammar ends
/// a window at it.
const SEPARATOR: &str = "\n¶\n";
/// How many texts go to one process, at most.
const CHUNK: usize = 400;

/// A mistake that the checker reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag {
    pub span: Range<usize>,
    pub id: String,
    pub suggestions: Vec<String>,
}

impl Flag {
    /// The text after each suggestion.
    pub fn corrected(&self, text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for suggestion in &self.suggestions {
            let mut corrected = text.to_owned();
            corrected.replace_range(self.span.clone(), suggestion);
            out.push(corrected);
        }
        out
    }
}

/// The part of the report of `divvun.suggest` that counts here.
#[derive(Deserialize)]
struct Report {
    errors: Vec<Err>,
}

#[derive(Deserialize)]
struct Err {
    start: usize,
    end: usize,
    error_id: String,
    suggestions: Vec<String>,
}

pub struct Checker {
    runtime: PathBuf,
    /// A bundle, or a directory with a `pipeline.ts`.
    pub bundle: PathBuf,
    pub pipeline: Option<String>,
    /// Whether the notes about style are on.
    pub formal: bool,
}

impl Checker {
    pub fn new(bundle: PathBuf, pipeline: Option<String>) -> Self {
        let runtime = std::env::var_os("DIVVUN_RUNTIME");
        Self {
            runtime: runtime.map_or_else(|| "divvun-runtime".into(), PathBuf::from),
            bundle,
            pipeline,
            formal: false,
        }
    }

    /// The flags on each text.
    pub fn flags(&self, texts: &[&str]) -> Result<Vec<Vec<Flag>>> {
        self.in_chunks(texts, |chunk| {
            let (text, spans) = join(chunk);
            let answer = self.run(&text, &[])?;
            let report: Report = serde_json::from_str(&answer)
                .map_err(|e| format!("not a report: {e}: {}", head(&answer)))?;
            let mut flags = vec![Vec::new(); chunk.len()];
            for err in report.errors {
                let index = spans.partition_point(|span| span.end <= err.start);
                let Some(span) = spans.get(index).filter(|span| span.start <= err.start) else {
                    continue;
                };
                flags[index].push(Flag {
                    span: err.start - span.start..err.end - span.start,
                    id: err.error_id,
                    suggestions: err.suggestions,
                });
            }
            Ok(flags)
        })
    }

    /// The words of each text, with the readings that the disambiguator leaves.
    pub fn words(&self, texts: &[&str]) -> Result<Vec<Vec<Word>>> {
        self.in_chunks(texts, |chunk| {
            let (text, spans) = join(chunk);
            let answer = self.run(&text, &["--break-after", "disamb"])?;
            let mut words = vec![Vec::new(); chunk.len()];
            for mut word in stream::words(&answer, &text) {
                let index = spans.partition_point(|span| span.end <= word.span.start);
                let Some(span) = spans.get(index).filter(|s| s.start <= word.span.start) else {
                    continue;
                };
                word.span = word.span.start - span.start..word.span.end - span.start;
                words[index].push(word);
            }
            Ok(words)
        })
    }

    /// Divides the texts between some processes, and puts the answers in order.
    fn in_chunks<T: Send>(
        &self,
        texts: &[&str],
        check: impl Fn(&[&str]) -> Result<Vec<T>> + Sync,
    ) -> Result<Vec<T>> {
        let threads = std::thread::available_parallelism()?.get();
        let chunks: Vec<&[&str]> = texts
            .chunks((texts.len() / threads + 1).min(CHUNK))
            .collect();
        let mut out = Vec::with_capacity(texts.len());
        for group in chunks.chunks(threads) {
            let answers: Vec<_> = std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for &chunk in group {
                    let check = &check;
                    handles.push(scope.spawn(move || check(chunk).map_err(|e| e.to_string())));
                }
                let join = |handle: std::thread::ScopedJoinHandle<'_, _>| {
                    handle
                        .join()
                        .unwrap_or_else(|_| Err("a thread stopped".into()))
                };
                handles.into_iter().map(join).collect()
            });
            for answer in answers {
                out.extend(answer?);
            }
        }
        Ok(out)
    }

    fn run(&self, text: &str, extra: &[&str]) -> Result<String> {
        let mut command = Command::new(&self.runtime);
        command.args(["run", "--path"]).arg(&self.bundle);
        if let Some(pipeline) = &self.pipeline {
            command.args(["--skip-check", "--pipeline", pipeline]);
        }
        if self.formal {
            command.args(["--config", "style=\"style=formal\""]);
        }
        let mut child = command
            .args(extra)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("{}: {e}", self.runtime.display()))?;
        let mut stdin = child.stdin.take().ok_or("no standard input")?;
        let text = text.to_owned();
        let writer = std::thread::spawn(move || stdin.write_all(text.as_bytes()));
        let output = child.wait_with_output()?;
        writer.join().map_err(|_| "the writer stopped")??;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into());
        }
        Ok(String::from_utf8(output.stdout)?)
    }
}

/// One text from many, and where each of them is in it.
fn join(texts: &[&str]) -> (String, Vec<Range<usize>>) {
    let mut out = String::new();
    let mut spans = Vec::new();
    for text in texts {
        let start = out.len();
        out.push_str(text);
        spans.push(start..out.len());
        out.push_str(SEPARATOR);
    }
    (out, spans)
}

fn head(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}
