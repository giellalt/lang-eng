//! Regional spelling: `+Area/US` for American, `+Area/001` for the international
//! spelling used outside America, nothing for words both share.
//!
//! The data labels senses with the spelling they exemplify. It also labels
//! vocabulary (`British English`), which is not used here: `001` is not British
//! vocabulary.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::data::{Lexicon, Pos, Wordnet};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Area {
    Us,
    International,
}

impl Area {
    pub fn tag(self) -> &'static str {
        match self {
            Area::Us => "+Area/US",
            Area::International => "+Area/001",
        }
    }
}

/// `American spelling`.
pub const US_SPELLING: &str = "87027384-n";
/// `British spelling` (with Irish, New Zealand and Commonwealth), Australian and
/// Canadian. The last two never occur without the first.
pub const INTERNATIONAL_SPELLINGS: &[&str] = &["86712636-n", "84746436-n", "80475027-n"];

/// Labels that are wrong: the word is standard on both sides, or on the other side.
const CORRECTIONS: &[(&str, Pos, Option<Area>)] = &[
    ("advertise", Pos::Verb, None),
    ("aesthetics", Pos::Noun, None),
    ("annex", Pos::Noun, None),
    ("apprise", Pos::Verb, None),
    ("archaeology", Pos::Noun, None),
    ("axe", Pos::Noun, None),
    ("axe", Pos::Verb, None),
    ("burned", Pos::Adjective, None),
    ("charivari", Pos::Noun, None),
    ("cipher", Pos::Noun, None),
    ("cipher", Pos::Verb, None),
    ("coincidentally", Pos::Adverb, None),
    ("coordinate", Pos::Noun, None),
    ("demagogue", Pos::Noun, None),
    ("disc", Pos::Noun, None),
    ("disk", Pos::Noun, None),
    ("e-mail", Pos::Verb, None),
    ("email", Pos::Verb, None),
    ("encyclopedia", Pos::Noun, None),
    ("epilogue", Pos::Noun, None),
    ("fetus", Pos::Noun, None),
    ("fillet", Pos::Verb, None),
    ("glamour", Pos::Noun, None),
    ("guerilla", Pos::Noun, None),
    ("guerrilla", Pos::Noun, None),
    ("homeopathic", Pos::Adjective, None),
    ("homeopathy", Pos::Noun, None),
    ("hydraulically", Pos::Adverb, None),
    ("jail", Pos::Noun, None),
    ("jail", Pos::Verb, None),
    ("license", Pos::Verb, None),
    ("lighted", Pos::Adjective, None),
    ("lit", Pos::Adjective, None),
    ("lovable", Pos::Adjective, None),
    ("medieval", Pos::Adjective, None),
    ("oenology", Pos::Noun, None),
    ("pedagogue", Pos::Noun, None),
    ("practise", Pos::Verb, Some(Area::International)),
    ("program", Pos::Verb, None),
    ("satisfice", Pos::Verb, None),
    ("satisfise", Pos::Verb, None),
    ("spoiled", Pos::Adjective, None),
    ("spoilt", Pos::Adjective, Some(Area::International)),
    ("timbre", Pos::Noun, None),
    ("undecidable", Pos::Adjective, None),
    ("unusable", Pos::Adjective, None),
    ("usable", Pos::Adjective, None),
    ("useable", Pos::Adjective, None),
];

/// American and international spellings the data labels as vocabulary, or labels
/// on one side only.
const SPELLING_PAIRS: &[(&str, &str)] = &[
    ("airplane", "aeroplane"),
    ("aluminum", "aluminium"),
    ("anesthetist", "anaesthetist"),
    ("centerboard", "centreboard"),
    ("centerfold", "centrefold"),
    ("centerpiece", "centrepiece"),
    ("meterstick", "metrestick"),
    ("micromillimeter", "micromillimetre"),
];

/// Words in `-ise` that have no other spelling.
const ALWAYS_ISE: &[&str] = &["advertis", "appris", "improvis", "surpris"];

const ISE_ENDINGS: &[&str] = &[
    "e", "ed", "er", "ers", "es", "ing", "ingly", "able", "ably", "ability", "ation", "ations",
    "ational",
];

/// Rewrites every word in `from` + ending, such as `organisation` for `is`.
fn respell(lemma: &str, from: &str, to: &str) -> Option<String> {
    let mut changed = false;
    let respelled = lemma
        .split_inclusive([' ', '-'])
        .map(|part| {
            let word = part.trim_end_matches([' ', '-']);
            let ending = ISE_ENDINGS.iter().find(|e| {
                word.strip_suffix(**e)
                    .and_then(|w| w.strip_suffix(from))
                    .is_some_and(|stem| stem.len() >= 3)
            });
            let always = ALWAYS_ISE.iter().any(|a| word.starts_with(a));
            match ending {
                Some(e) if !always => {
                    changed = true;
                    let stem = &word[..word.len() - e.len() - from.len()];
                    format!("{stem}{to}{e}{}", &part[word.len()..])
                }
                _ => part.to_owned(),
            }
        })
        .collect();
    changed.then_some(respelled)
}

fn from_labels(lexicon: &Lexicon, lemma: &str, pos: Pos) -> Option<Area> {
    if let Some((.., area)) = CORRECTIONS
        .iter()
        .find(|(l, p, _)| *l == lemma && *p == pos)
    {
        return *area;
    }
    if pos == Pos::Noun {
        for (us, international) in SPELLING_PAIRS {
            if lemma == *us {
                return Some(Area::Us);
            }
            if lemma == *international {
                return Some(Area::International);
            }
        }
    }
    let entry = &lexicon[lemma];
    let exists = |other: &str| other != lemma && lexicon.contains_key(other);
    if entry.senses == entry.us_senses {
        // Oxford spelling: -ize is international too, unless the word also differs
        // in another way, as `colorize` does from `colourize`.
        let differs_elsewhere = exists(&lemma.replace("or", "our"));
        return (respell(lemma, "iz", "is").is_none() || differs_elsewhere).then_some(Area::Us);
    }
    if entry.senses == entry.international_senses {
        return Some(Area::International);
    }
    respell(lemma, "is", "iz")
        .filter(|ize| exists(ize))
        .map(|_| Area::International)
}

/// Fills in `Entry::area` for every entry.
pub fn assign(wordnet: &mut Wordnet) {
    for pos in Pos::ALL {
        let lexicon = wordnet.lexicon(pos);
        let areas: Vec<Option<Area>> = lexicon
            .keys()
            .map(|lemma| from_labels(lexicon, lemma, pos))
            .collect();
        for (entry, area) in wordnet.lexicon_mut(pos).values_mut().zip(areas) {
            entry.area = area;
        }
    }
    inherit_from_verb_forms(wordnet);
    inherit_from_parts(wordnet);
}

/// `traveled` as an adjective has the area it has as a form of `travel`.
fn inherit_from_verb_forms(wordnet: &mut Wordnet) {
    let mut areas: HashMap<String, HashSet<Option<Area>>> = HashMap::new();
    for (lemma, entry) in wordnet.verbs.iter().filter(|(l, _)| !l.contains(' ')) {
        let p = crate::verbs::paradigm(lemma, &wordnet.verbs);
        for form in p
            .past
            .iter()
            .chain(&p.participle)
            .chain(&p.ing)
            .filter(|f| f.text != *lemma)
        {
            areas
                .entry(form.text.clone())
                .or_default()
                .insert(entry.area.or(form.area));
        }
    }
    for pos in [Pos::Noun, Pos::Adjective] {
        for (lemma, entry) in wordnet.lexicon_mut(pos) {
            // `dove`, `smelt` and `spelt` are unrelated nouns.
            if pos == Pos::Noun && !lemma.ends_with("ing") {
                continue;
            }
            let labelled = entry.us_senses + entry.international_senses > 0
                || CORRECTIONS.iter().any(|(l, p, _)| l == lemma && *p == pos);
            if let (false, None, Some(areas)) = (labelled, entry.area, areas.get(lemma))
                && areas.len() == 1
            {
                entry.area = areas.iter().next().copied().flatten();
            }
        }
    }
}

/// A multi-word entry without a label of its own has the area of its words.
fn inherit_from_parts(wordnet: &mut Wordnet) {
    let mut words: BTreeMap<String, HashSet<Option<Area>>> = BTreeMap::new();
    for pos in Pos::ALL {
        for (lemma, entry) in wordnet.lexicon(pos) {
            if !lemma.contains([' ', '-']) {
                words.entry(lemma.clone()).or_default().insert(entry.area);
            }
        }
    }
    let area_of = |word: &str| {
        let areas = words
            .get(word)
            .or_else(|| words.get(word.strip_suffix('s')?))?;
        (areas.len() == 1)
            .then(|| areas.iter().next().copied().flatten())
            .flatten()
    };
    for pos in Pos::ALL {
        for (lemma, entry) in wordnet.lexicon_mut(pos) {
            if entry.area.is_some()
                || entry.us_senses + entry.international_senses > 0
                || !lemma.contains([' ', '-'])
            {
                continue;
            }
            let areas: HashSet<Area> = lemma.split([' ', '-']).filter_map(area_of).collect();
            match areas.len() {
                0 => {}
                1 => entry.area = areas.into_iter().next(),
                _ => panic!("{lemma}: mixes American and international spelling"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respells_whole_suffixes_only() {
        assert_eq!(
            respell("organisation", "is", "iz").as_deref(),
            Some("organization")
        );
        assert_eq!(
            respell("mineral fertiliser", "is", "iz").as_deref(),
            Some("mineral fertilizer")
        );
        assert_eq!(respell("advertiser", "is", "iz"), None);
        assert_eq!(respell("analyse", "is", "iz"), None);
        assert_eq!(respell("sise", "is", "iz"), None);
    }
}
