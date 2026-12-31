//! Reads the unpacked Open English Wordnet JSON release.

use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::area::{Area, INTERNATIONAL_SPELLINGS, US_SPELLING};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Pos {
    Noun,
    Verb,
    Adjective,
    Adverb,
}

impl Pos {
    pub const ALL: [Pos; 4] = [Pos::Noun, Pos::Verb, Pos::Adjective, Pos::Adverb];

    /// Keys are `n`, `v`, `a`, `r`, with `-1`, `-2` appended to homographs.
    fn from_key(key: &str) -> Option<Pos> {
        match key.split('-').next()? {
            "n" => Some(Pos::Noun),
            "v" => Some(Pos::Verb),
            "a" | "s" => Some(Pos::Adjective),
            "r" => Some(Pos::Adverb),
            _ => None,
        }
    }
}

/// `trade name` and `trademark`.
const BRANDS: &[&str] = &["06858649-n", "06864792-n"];

#[derive(Deserialize)]
struct RawEntry {
    #[serde(default)]
    form: Vec<String>,
    sense: Vec<RawSense>,
}

#[derive(Deserialize)]
struct RawSense {
    synset: String,
    #[serde(default)]
    subcat: Vec<String>,
    #[serde(default)]
    exemplifies: Vec<String>,
}

#[derive(Deserialize)]
struct RawSynset {
    #[serde(default)]
    definition: Vec<String>,
    #[serde(default)]
    hypernym: Vec<String>,
    #[serde(default)]
    instance_hypernym: Vec<String>,
    members: Vec<String>,
}

#[derive(Default)]
pub struct Synset {
    pub lexfile: String,
    pub definition: String,
    pub members: Vec<String>,
    pub hypernyms: Vec<String>,
    /// The classes of an individual: `city` for `London`. Only the plus edition has these.
    pub instance_of: Vec<String>,
    pub used_in_plural: bool,
}

/// One lemma in one part of speech, with all its homographs and senses merged.
#[derive(Clone, Default, Debug)]
pub struct Entry {
    pub forms: Vec<String>,
    /// Lexicographer files of the senses, in sense order.
    pub lexfiles: Vec<String>,
    pub transitive: bool,
    pub intransitive: bool,
    /// Every sense is defined as "(plural) ..." or "(used in the plural) ...".
    pub plural_only: bool,
    pub senses: usize,
    pub us_senses: usize,
    pub international_senses: usize,
    /// Synsets of the senses, in sense order.
    pub synsets: Vec<String>,
    pub area: Option<Area>,
    /// The area comes from a rule or a table, so nothing else may change it.
    pub area_is_decided: bool,
    /// A sense is labelled as the name of a product or a trademark.
    pub is_brand: bool,
    /// The word is a name, with its semantic tags.
    pub name: Option<Vec<&'static str>>,
}

pub type Lexicon = BTreeMap<String, Entry>;

#[derive(Default)]
pub struct Wordnet {
    pub nouns: Lexicon,
    pub verbs: Lexicon,
    pub adjectives: Lexicon,
    pub adverbs: Lexicon,
    pub synsets: HashMap<String, Synset>,
}

impl Wordnet {
    pub fn lexicon(&self, pos: Pos) -> &Lexicon {
        match pos {
            Pos::Noun => &self.nouns,
            Pos::Verb => &self.verbs,
            Pos::Adjective => &self.adjectives,
            Pos::Adverb => &self.adverbs,
        }
    }

    pub fn lexicon_mut(&mut self, pos: Pos) -> &mut Lexicon {
        match pos {
            Pos::Noun => &mut self.nouns,
            Pos::Verb => &mut self.verbs,
            Pos::Adjective => &mut self.adjectives,
            Pos::Adverb => &mut self.adverbs,
        }
    }

    pub fn load(dir: &Path) -> Result<Wordnet, Box<dyn Error>> {
        let mut entry_files = Vec::new();
        let mut synsets: HashMap<String, Synset> = HashMap::new();
        let mut paths: Vec<_> = fs::read_dir(dir)?
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<_, _>>()?;
        paths.sort();
        for path in paths {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some(stem) = name.strip_suffix(".json") else {
                continue;
            };
            if stem.starts_with("entries-") {
                entry_files.push(path);
            } else if stem != "frames" {
                let raw: HashMap<String, RawSynset> = serde_json::from_slice(&fs::read(&path)?)?;
                synsets.extend(raw.into_iter().map(|(id, s)| {
                    let definition = s.definition.into_iter().next().unwrap_or_default();
                    let used_in_plural = definition.starts_with("(plural)")
                        || definition.starts_with("(used in the plural)");
                    (
                        id,
                        Synset {
                            lexfile: stem.to_owned(),
                            definition,
                            members: s.members,
                            hypernyms: s.hypernym,
                            instance_of: s.instance_hypernym,
                            used_in_plural,
                        },
                    )
                }));
            }
        }
        if entry_files.is_empty() {
            return Err(format!("no entries-*.json in {}", dir.display()).into());
        }

        let mut wordnet = Wordnet::default();
        for path in entry_files {
            let raw: BTreeMap<String, BTreeMap<String, RawEntry>> =
                serde_json::from_slice(&fs::read(&path)?)?;
            for (lemma, by_pos) in raw {
                for (key, raw) in by_pos {
                    let pos = Pos::from_key(&key)
                        .ok_or_else(|| format!("{lemma}: unknown part of speech {key}"))?;
                    let lexicon = wordnet.lexicon_mut(pos);
                    let first = !lexicon.contains_key(&lemma);
                    let entry = lexicon.entry(lemma.clone()).or_default();
                    let mut plural_only = true;
                    for form in raw.form {
                        push_new(&mut entry.forms, form);
                    }
                    for sense in raw.sense {
                        let synset = synsets
                            .get(&sense.synset)
                            .ok_or_else(|| format!("{lemma}: no synset {}", sense.synset))?;
                        push_new(&mut entry.lexfiles, synset.lexfile.clone());
                        push_new(&mut entry.synsets, sense.synset.clone());
                        plural_only &= synset.used_in_plural;
                        entry.senses += 1;
                        let labelled = |label: &str| sense.exemplifies.iter().any(|e| e == label);
                        entry.is_brand |= BRANDS.iter().any(|l| labelled(l));
                        entry.us_senses += usize::from(labelled(US_SPELLING));
                        entry.international_senses +=
                            usize::from(INTERNATIONAL_SPELLINGS.iter().any(|l| labelled(l)));
                        for frame in &sense.subcat {
                            if frame.starts_with("vt") || frame == "ditransitive" {
                                entry.transitive = true;
                            } else {
                                entry.intransitive = true;
                            }
                        }
                    }
                    entry.plural_only = plural_only && (first || entry.plural_only);
                }
            }
        }
        wordnet.synsets = synsets;
        Ok(wordnet)
    }
}

pub fn push_new<T: PartialEq>(list: &mut Vec<T>, item: T) {
    if !list.contains(&item) {
        list.push(item);
    }
}
