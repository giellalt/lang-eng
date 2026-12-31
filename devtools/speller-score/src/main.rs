//! Scores spellers on a list of misspellings with their corrections.
//!
//! ```text
//! speller-score --typos typos.tsv en.zhfst en-US.zhfst     the scores of each speller
//! speller-score --typos typos.tsv --guard scores.json ...  stops if a score is worse
//! speller-score --typos typos.tsv --record scores.json ... writes the scores
//! speller-score --typos typos.tsv --list wrong en.zhfst    pairs with their suggestions
//! ```
//!
//! `--list` takes `wrong` (the correction is not the first suggestion), `accepted` (the
//! misspelling is in the lexicon) or `missing` (the correction is not).
//!
//! Every fifth misspelling is held back. Its scores are printed apart and `--list` never
//! shows it, so that nobody can fit the error model to it. A misspelling that is in the list
//! more than once is in one part only.
//!
//! `divvunspell` must be on the `PATH`, or `DIVVUNSPELL` must say where it is.

mod guard;
mod score;
mod speller;
mod typos;

use std::error::Error;
use std::path::PathBuf;

use score::{Part, Score};
use speller::Speller;

/// The paths and switches of one run.
#[derive(Default)]
struct Options {
    typos: PathBuf,
    spellers: Vec<PathBuf>,
    guard: Option<PathBuf>,
    record: Option<PathBuf>,
    list: Option<String>,
}

fn options() -> Result<Options, String> {
    let mut found = Options::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--typos" => found.typos = value()?.into(),
            "--guard" => found.guard = Some(value()?.into()),
            "--record" => found.record = Some(value()?.into()),
            "--list" => found.list = Some(value()?),
            _ if arg.starts_with('-') => return Err(format!("unknown argument {arg}")),
            _ => found.spellers.push(arg.into()),
        }
    }
    if found.typos.as_os_str().is_empty() || found.spellers.is_empty() {
        return Err("--typos and one speller or more are required".into());
    }
    Ok(found)
}

fn main() -> Result<(), Box<dyn Error>> {
    let options = options()?;
    let pairs = typos::read(&options.typos)?;
    let mut scores = guard::Scores::new();
    println!("{}", score::HEADER);
    for path in &options.spellers {
        let speller = Speller::new(path)?;
        let results = score::judge(&speller, &pairs)?;
        for part in [Part::Tuning, Part::HeldOut] {
            let score = Score::of(&results, part);
            println!("{:<10} {:<9} {score}", speller.name, part.name());
            scores
                .entry(speller.name.clone())
                .or_default()
                .insert(part.name().into(), score);
        }
        println!("{:<10} {}", speller.name, results.time);
        if let Some(list) = &options.list {
            score::list(&results, list)?;
        }
    }
    if let Some(path) = &options.record {
        guard::record(path, &scores)?;
    }
    if let Some(path) = &options.guard {
        guard::check(path, &scores)?;
    }
    Ok(())
}
