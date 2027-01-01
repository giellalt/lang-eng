//! Correct English: the example sentences of Open English Wordnet, or plain text files.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use crate::Result;

/// The rules can be written to fit the tuning part. The other part shows how well they do on
/// text that nobody looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Tuning,
    HeldOut,
}

impl Part {
    /// A fifth of the sentences is held back. The same sentence is always in the same part.
    ///
    /// The first rules were written without the fifth with the remainder 0. It was read at the
    /// end, so the next rules were written without the fifth with the remainder 1.
    pub fn of(text: &str) -> Self {
        if hash(text) % 5 == 1 {
            Self::HeldOut
        } else {
            Self::Tuning
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Tuning => "tuning",
            Self::HeldOut => "held out",
        }
    }
}

/// FNV-1a. The order it gives does not change with the version of Rust.
pub fn hash(text: &str) -> u64 {
    let step = |hash: u64, byte: u8| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    text.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

/// The examples in the directory with the JSON files of Wordnet, without doubles.
///
/// Most of them have no capital and no full stop. They get both, because most text has them.
pub fn wordnet(directory: &Path) -> Result<Vec<String>> {
    let mut found = BTreeSet::new();
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if !name.ends_with(".json") || name.starts_with("entries") {
            continue;
        }
        let synsets: Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
        for synset in synsets.as_object().into_iter().flat_map(|all| all.values()) {
            for example in synset["example"].as_array().into_iter().flatten() {
                // A quotation is an object that also has its source.
                if let Some(text) = example.as_str().or_else(|| example["text"].as_str()) {
                    found.insert(as_sentence(text));
                }
            }
        }
    }
    Ok(found.into_iter().collect())
}

fn as_sentence(text: &str) -> String {
    let mut out: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(first) = out.chars().next().filter(|c| c.is_lowercase()) {
        out.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
    }
    if !out.ends_with(['.', '!', '?', '…', ':', ';', '"', '”', '’', '\'', ')']) {
        out.push('.');
    }
    out
}

/// The paragraphs of a text file. In Markdown, code, tables and links have no English to check,
/// so blocks with them are left out.
pub fn paragraphs(path: &Path) -> Result<Vec<String>> {
    let text = std::fs::read_to_string(path)?;
    let mut out = Vec::new();
    let mut paragraph = String::new();
    let mut in_code = false;
    for line in text.lines().chain([""]) {
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            in_code = !in_code;
            continue;
        }
        let item = line
            .trim_start()
            .trim_start_matches(['-', '*', '+', '>', '#', ' ']);
        let is_start = item.len() < line.trim_start().len();
        if in_code || line.trim().is_empty() || is_start {
            let done = std::mem::take(&mut paragraph);
            if is_prose(&done) {
                out.push(done);
            }
        }
        if !in_code && !line.starts_with("    ") && !line.trim().is_empty() {
            if !paragraph.is_empty() {
                paragraph.push(' ');
            }
            paragraph.push_str(item.trim_end());
        }
    }
    Ok(out)
}

/// Three words or more, and no code, link, table or tag.
fn is_prose(text: &str) -> bool {
    text.split_whitespace().count() > 2
        && !text.contains([
            '`', '|', '<', '>', '{', '}', '[', ']', '=', '\\', '_', '*', '$',
        ])
        && !text.contains("http")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_example_becomes_a_sentence() {
        assert_eq!(as_sentence("he  ran away"), "He ran away.");
        assert_eq!(as_sentence("How are you?"), "How are you?");
    }
}
