//! Asks an analyser which words it knows.

use std::collections::HashSet;
use std::error::Error;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::process::{Command, Stdio};

/// The words that an analyser in the optimised lookup format accepts.
pub fn accepted<'a>(
    analyser: &str,
    words: impl Iterator<Item = &'a str> + Send,
) -> Result<HashSet<String>, Box<dyn Error>> {
    let mut child = Command::new("hfst-lookup")
        .args(["--quiet", analyser])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("hfst-lookup: {e}"))?;
    let stdin = child.stdin.take().ok_or("no standard input")?;
    let stdout = child.stdout.take().ok_or("no standard output")?;
    let mut accepted = HashSet::new();
    std::thread::scope(|scope| -> Result<(), Box<dyn Error>> {
        let writer = scope.spawn(move || -> std::io::Result<()> {
            let mut stdin = BufWriter::new(stdin);
            for word in words {
                writeln!(stdin, "{word}")?;
            }
            stdin.flush()
        });
        for line in BufReader::new(stdout).lines() {
            let line = line?;
            let mut fields = line.split('\t');
            if let (Some(word), Some(analysis)) = (fields.next(), fields.next())
                && !analysis.ends_with("+?")
            {
                accepted.insert(word.into());
            }
        }
        Ok(writer.join().map_err(|_| "the writer stopped")??)
    })?;
    let status = child.wait()?;
    if status.success() {
        Ok(accepted)
    } else {
        Err(format!("hfst-lookup failed: {status}").into())
    }
}
