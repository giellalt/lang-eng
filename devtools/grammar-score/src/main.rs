//! Tests the English grammar checker, and counts what it finds.
//!
//! ```text
//! grammar-score --bundle bundle.drb tests FILE...
//! grammar-score --bundle bundle.drb score FILE...
//! grammar-score --bundle bundle.drb correct --wordnet DIRECTORY
//! grammar-score --bundle bundle.drb correct FILE...
//! grammar-score --bundle bundle.drb mistakes --wordnet DIRECTORY
//! grammar-score --bundle bundle.drb formal --wordnet DIRECTORY
//! ```
//!
//! - `tests` checks sentences that are written by hand. `make check` runs it.
//! - `score` counts the mistakes that it finds in such sentences, when they need not all pass.
//! - `correct` counts the flags on correct text: the examples of Open English Wordnet, or text
//!   and Markdown files. `--list ID` or `--list all` shows them.
//! - `mistakes` puts one mistake at a time into the examples of Wordnet and counts those that
//!   the checker finds. `--rule ID` takes one error only, `--limit 400` is the number of
//!   sentences for each kind of mistake, and `--list` shows those that are `missed` or `found`,
//!   those with other `suggestions`, or those with a `wrong` flag.
//! - `formal` counts the notes about style in formal text: the contractions in the examples of
//!   Wordnet that get one, and the genitives that get one by mistake. `--list` shows those that
//!   are `missed`, the `nouns`, or all notes with one ID. `--judge 100` shows a hundred
//!   suggestions, always the same ones, for a person to judge.
//!
//! `--sample 8000` takes only so many sentences, always the same ones, which is quicker.
//!
//! `--wordnet` is the directory `src/yaml` of `english-wordnet-2026-json.zip`, which README.md
//! says where to get. A fifth of the sentences is held back: `--held-out` uses that part, and the
//! other part is used without it. Do not write rules from what the held-out part shows.
//!
//! `--bundle` can also be a directory with a `pipeline.ts`, with `--pipeline` for the name of
//! the pipeline. `divvun-runtime` must be on the `PATH`, or `DIVVUN_RUNTIME` must say where it
//! is.

mod checker;
mod corpus;
mod formal;
mod mistakes;
mod report;
mod stream;
mod tests;

use std::path::PathBuf;

use checker::Checker;
use corpus::Part;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default)]
struct Options {
    command: String,
    bundle: PathBuf,
    pipeline: Option<String>,
    wordnet: Option<PathBuf>,
    held_out: bool,
    rule: Option<String>,
    list: Option<String>,
    limit: Option<usize>,
    judge: Option<usize>,
    sample: Option<usize>,
    files: Vec<PathBuf>,
}

fn options() -> Result<Options> {
    let mut found = Options {
        bundle: "bundle.drb".into(),
        ..Options::default()
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--bundle" => found.bundle = value()?.into(),
            "--pipeline" => found.pipeline = Some(value()?),
            "--wordnet" => found.wordnet = Some(value()?.into()),
            "--held-out" => found.held_out = true,
            "--rule" => found.rule = Some(value()?),
            "--list" => found.list = Some(value()?),
            "--limit" => found.limit = Some(value()?.parse()?),
            "--judge" => found.judge = Some(value()?.parse()?),
            "--sample" => found.sample = Some(value()?.parse()?),
            _ if arg.starts_with('-') => return Err(format!("unknown argument {arg}").into()),
            _ if found.command.is_empty() => found.command = arg,
            _ => found.files.push(arg.into()),
        }
    }
    Ok(found)
}

fn main() -> Result<()> {
    let options = options()?;
    let mut checker = Checker::new(options.bundle.clone(), options.pipeline.clone());
    let part = if options.held_out {
        Part::HeldOut
    } else {
        Part::Tuning
    };
    if options.held_out && options.list.is_some() {
        return Err("the held-out part is only for the numbers".into());
    }
    let wordnet = || -> Result<Vec<String>> {
        let directory = options.wordnet.as_ref().ok_or("--wordnet is required")?;
        let mut examples = corpus::wordnet(directory)?;
        examples.retain(|text| Part::of(text) == part);
        if let Some(sample) = options.sample {
            examples.sort_by_key(|text| corpus::hash(text) / 5);
            examples.truncate(sample);
        }
        Ok(examples)
    };
    let list = options.list.as_deref();
    match options.command.as_str() {
        "tests" => tests::check(&mut checker, &options.files),
        "score" => tests::score(&checker, &options.files),
        "correct" if options.files.is_empty() => {
            report::correct(&checker, &wordnet()?, part.name(), list)
        }
        "correct" => {
            let mut texts = Vec::new();
            for file in &options.files {
                texts.extend(corpus::paragraphs(file)?);
            }
            report::correct(&checker, &texts, "files", list)
        }
        "formal" => {
            let judge = options.judge.unwrap_or(0);
            formal::measure(&mut checker, &wordnet()?, part.name(), judge, list)
        }
        "mistakes" => {
            let limit = options.limit.unwrap_or(400);
            report::mistakes(
                &mut checker,
                wordnet()?,
                part,
                limit,
                options.rule.as_deref(),
                list,
            )
        }
        other => Err(format!(
            "unknown command “{other}”: tests, score, correct, mistakes or formal"
        )
        .into()),
    }
}
