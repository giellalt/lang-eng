//! Scores the English disambiguator against a dictionary in JSON whose example
//! sentences each show a word with a known part of speech.
//!
//! Every fifth entry, by its position in the file, is held out. Its scores are
//! printed apart and its failures are never listed, so that rules cannot be
//! written to fit it.
//!
//! ```text
//! cg-pos-score --key ste100.json --tokeniser tokeniser-disamb-gt-desc.pmhfst \
//!     --mwe mwe-dis.cg3 --grammar disambiguator.cg3 [--failures]
//! ```
//!
//! `hfst-tokenise`, `vislcg3` and `cg-mwesplit` must be on the `PATH`.

mod key;
mod score;
mod stream;

use std::error::Error;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

/// The paths and switches of one run.
struct Options {
    key: String,
    tokeniser: String,
    mwe: String,
    grammar: String,
    failures: bool,
}

fn options() -> Result<Options, String> {
    let mut found = Options {
        key: String::new(),
        tokeniser: String::new(),
        mwe: String::new(),
        grammar: String::new(),
        failures: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--key" => found.key = value()?,
            "--tokeniser" => found.tokeniser = value()?,
            "--mwe" => found.mwe = value()?,
            "--grammar" => found.grammar = value()?,
            "--failures" => found.failures = true,
            _ => return Err(format!("unknown argument {arg}")),
        }
    }
    let required = [&found.key, &found.tokeniser, &found.mwe, &found.grammar];
    if required.iter().any(|path| path.is_empty()) {
        return Err("--key, --tokeniser, --mwe and --grammar are required".into());
    }
    Ok(found)
}

/// Runs a program over `input` and gives what it prints.
fn pipe(program: &str, args: &[&str], input: String) -> Result<String, Box<dyn Error>> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("no standard input")?;
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child.wait_with_output()?;
    writer.join().map_err(|_| "the writer stopped")??;
    if !output.status.success() {
        return Err(format!("{program} {args:?} failed: {}", output.status).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let options = options()?;
    let examples = key::examples(&fs::read_to_string(&options.key)?)?;
    let text: String = examples
        .iter()
        .map(|example| format!("{}\n{}\n", example.text, stream::SEPARATOR))
        .collect();
    let tokens = pipe("hfst-tokenise", &["--giella-cg", &options.tokeniser], text)?;
    let chosen = pipe("vislcg3", &["-g", &options.mwe], tokens)?;
    let before = pipe("cg-mwesplit", &[], chosen)?;
    let after = pipe("vislcg3", &["-g", &options.grammar], before.clone())?;

    let before = stream::windows(&before);
    let after = stream::windows(&after);
    if before.len() != examples.len() || after.len() != examples.len() {
        return Err(format!(
            "{} examples, but {} and {} windows",
            examples.len(),
            before.len(),
            after.len()
        )
        .into());
    }
    let report = score::score(&examples, &before, &after);
    print!("{report}");
    if options.failures {
        report.print_failures();
    }
    Ok(())
}
