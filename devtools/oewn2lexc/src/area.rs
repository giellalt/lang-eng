//! Regional spelling: `+Area/US` for American, `+Area/001` for the international
//! spelling used outside America, nothing for words both share.
//!
//! The data labels senses with the spelling they exemplify. It also labels
//! vocabulary (`British English`), which is not used here: `001` is not British
//! vocabulary.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::data::{Entry, Lexicon, Pos, Wordnet};
use crate::pairs::{self, Split};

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
    ("balk", Pos::Verb, None),
    ("burned", Pos::Adjective, None),
    ("burnt", Pos::Adjective, None),
    ("charivari", Pos::Noun, None),
    ("cipher", Pos::Noun, None),
    ("cipher", Pos::Verb, None),
    ("coincidentally", Pos::Adverb, None),
    ("coincidently", Pos::Adverb, None),
    ("coordinate", Pos::Noun, None),
    ("demagogue", Pos::Noun, None),
    ("disc", Pos::Noun, None),
    ("disk", Pos::Noun, None),
    ("e-mail", Pos::Verb, None),
    ("email", Pos::Verb, None),
    ("encyclopedia", Pos::Noun, None),
    ("epilogue", Pos::Noun, None),
    ("fetus", Pos::Noun, None),
    ("filet", Pos::Noun, None),
    ("fillet", Pos::Verb, None),
    ("glamour", Pos::Noun, None),
    ("glycerin", Pos::Noun, None),
    ("glycerine", Pos::Noun, None),
    ("guerilla", Pos::Noun, None),
    ("guerrilla", Pos::Noun, None),
    ("homeopathic", Pos::Adjective, None),
    ("homeopathy", Pos::Noun, None),
    ("hydraulically", Pos::Adverb, None),
    ("jail", Pos::Noun, None),
    ("jail", Pos::Verb, None),
    // American dictionaries list both spellings.
    ("judgement", Pos::Noun, None),
    ("judgment", Pos::Noun, None),
    ("leucaemia", Pos::Noun, Some(Area::International)),
    ("license", Pos::Verb, None),
    ("lighted", Pos::Adjective, None),
    ("lit", Pos::Adjective, None),
    ("lovable", Pos::Adjective, None),
    ("medieval", Pos::Adjective, None),
    ("oenology", Pos::Noun, None),
    ("pedagogue", Pos::Noun, None),
    ("practise", Pos::Verb, Some(Area::International)),
    ("program", Pos::Verb, None),
    ("publically", Pos::Adverb, None),
    ("satisfice", Pos::Verb, None),
    ("satisfise", Pos::Verb, None),
    ("snicker", Pos::Noun, None),
    ("snicker", Pos::Verb, None),
    ("snigger", Pos::Noun, None),
    ("snigger", Pos::Verb, None),
    ("specialty", Pos::Noun, None),
    ("spoiled", Pos::Adjective, None),
    ("spoilt", Pos::Adjective, Some(Area::International)),
    ("timbre", Pos::Noun, None),
    ("undecidable", Pos::Adjective, None),
    ("unusable", Pos::Adjective, None),
    ("usable", Pos::Adjective, None),
    ("useable", Pos::Adjective, None),
];

/// Adjectives written with `-able` and `-eable` on both sides: `sizable`, `sizeable`.
const EITHER_ABLE: &[&str] = &[
    "blam", "dat", "fin", "immov", "lik", "liv", "lov", "mov", "rat", "sal", "shak", "siz", "tam",
    "unlik", "unliv", "unsal",
];

fn is_either_able(lemma: &str) -> bool {
    lemma
        .strip_suffix("able")
        .is_some_and(|stem| EITHER_ABLE.contains(&stem.strip_suffix('e').unwrap_or(stem)))
}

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

/// American spellings that everyone uses in another meaning: an `arbor` turns in a
/// lathe, `gray` is a unit, `savory` a herb.
const HAS_OTHER_MEANINGS: &[(&str, Pos)] = &[
    ("arbor", Pos::Noun),
    ("check", Pos::Noun),
    ("checker", Pos::Noun),
    ("draft", Pos::Noun),
    ("draft", Pos::Verb),
    ("gray", Pos::Noun),
    ("license", Pos::Noun),
    ("meter", Pos::Noun),
    ("micrometer", Pos::Noun),
    ("program", Pos::Noun),
    ("savory", Pos::Noun),
    ("story", Pos::Noun),
    ("summer savory", Pos::Noun),
    ("winter savory", Pos::Noun),
];

/// Phrases from other languages, which no region respells.
const FOREIGN: &[&str] = &["coup de theatre", "rigor mortis"];

/// Latin words in the names of species: `Viola tricolor`.
const LATIN: &[&str] = &["bicolor", "discolor", "melaena", "tricolor"];

fn is_foreign(lemma: &str, entry: &Entry) -> bool {
    let is_species = lemma.starts_with(char::is_uppercase)
        && entry
            .lexfiles
            .iter()
            .all(|f| f == "noun.plant" || f == "noun.animal");
    FOREIGN.contains(&lemma) || (is_species && lemma.split(' ').any(|w| LATIN.contains(&w)))
}

/// What the spelling pairs of a part of speech say about each word.
#[derive(Default)]
struct FromPairs {
    areas: HashMap<String, Option<Area>>,
    /// American and international spelling of the same word.
    twins: Vec<(String, String)>,
}

fn from_pairs(lexicon: &Lexicon, pos: Pos) -> FromPairs {
    let mut out = FromPairs::default();
    for pair in pairs::find(lexicon) {
        let mut set = |word: &str, confined: bool, area: Area| {
            let confined = confined && !HAS_OTHER_MEANINGS.contains(&(word, pos));
            // A word can be in several pairs. If it is regional in one, it is regional.
            let known = out.areas.entry(word.to_owned()).or_default();
            *known = known.or(confined.then_some(area));
        };
        set(&pair.us, pair.split.confines_us(), Area::Us);
        set(
            &pair.international,
            pair.split.confines_international(),
            Area::International,
        );
        if pair.split == Split::Both {
            out.twins.push((pair.us, pair.international));
        }
    }
    out
}

/// The area of a word, and whether a rule or a table decided it.
fn area_of(lexicon: &Lexicon, lemma: &str, pos: Pos, pairs: &FromPairs) -> (Option<Area>, bool) {
    if let Some((.., area)) = CORRECTIONS
        .iter()
        .find(|(l, p, _)| *l == lemma && *p == pos)
    {
        return (*area, true);
    }
    if pos == Pos::Adjective && is_either_able(lemma) {
        return (None, true);
    }
    // `Department of Defense` keeps its spelling everywhere.
    if lexicon[lemma].name.is_some() || is_foreign(lemma, &lexicon[lemma]) {
        return (None, true);
    }
    let exists = |other: &str| other != lemma && lexicon.contains_key(other);
    if respell(lemma, "is", "iz").is_some_and(|ize| exists(&ize)) {
        return (Some(Area::International), true);
    }
    if let Some(area) = pairs.areas.get(lemma) {
        return (*area, true);
    }
    let entry = &lexicon[lemma];
    if entry.senses == entry.us_senses {
        // Oxford spelling: -ize is international too.
        let oxford = respell(lemma, "iz", "is").is_some();
        return ((!oxford).then_some(Area::Us), true);
    }
    if entry.senses == entry.international_senses {
        return (Some(Area::International), true);
    }
    let labelled = entry.us_senses + entry.international_senses > 0;
    (None, labelled)
}

/// What `assign` did, for the report.
#[derive(Default)]
pub struct Report {
    /// Words whose area is not what the labels in the data say.
    pub against_labels: Vec<(Pos, String, Option<Area>)>,
    /// Regional only because the data labels them, for want of a pair.
    pub label_only: Vec<(Pos, String, Option<Area>)>,
    /// Regional spellings added because the data has only the other region's.
    pub added: Vec<(Pos, String, Option<Area>)>,
}

/// Fills in `Entry::area` for every entry.
pub fn assign(wordnet: &mut Wordnet) -> Report {
    let mut report = Report::default();
    let mut twins = Twins::default();
    for pos in Pos::ALL {
        let lexicon = wordnet.lexicon(pos);
        let pairs = from_pairs(lexicon, pos);
        let areas: Vec<_> = lexicon
            .keys()
            .map(|lemma| area_of(lexicon, lemma, pos, &pairs))
            .collect();
        for ((lemma, entry), (area, decided)) in wordnet.lexicon_mut(pos).iter_mut().zip(areas) {
            entry.area = area;
            entry.area_is_decided = decided;
            let label = if entry.senses == entry.us_senses {
                Some(Area::Us)
            } else {
                (entry.senses == entry.international_senses).then_some(Area::International)
            };
            let oxford = area.is_none() && respell(lemma, "iz", "is").is_some();
            if label.is_some() && label == area && !pairs.areas.contains_key(lemma) {
                report.label_only.push((pos, lemma.clone(), area));
            }
            if label.is_some() && label != area && !oxford {
                report.against_labels.push((pos, lemma.clone(), area));
            }
        }
        twins.extend(&pairs.twins);
    }
    inherit_from_verb_forms(wordnet);
    inherit_from_stems(wordnet, &mut report);
    inherit_from_parts(wordnet);
    add_twins(wordnet, &twins, &mut report);
    report
}

/// The same word in American and international spelling, both ways.
#[derive(Default)]
struct Twins {
    to_international: HashMap<String, String>,
    to_us: HashMap<String, String>,
}

impl Twins {
    fn extend(&mut self, pairs: &[(String, String)]) {
        for (us, international) in pairs {
            if !us.contains([' ', '-']) {
                self.to_international
                    .insert(us.clone(), international.clone());
                self.to_us.insert(international.clone(), us.clone());
            }
        }
    }

    /// Rewrites every word that has a twin in the other region.
    fn translate(&self, lemma: &str, from: Area) -> Option<String> {
        let map = match from {
            Area::Us => &self.to_international,
            Area::International => &self.to_us,
        };
        let translated: String = lemma
            .split_inclusive([' ', '-'])
            .map(|part| {
                let word = part.trim_end_matches([' ', '-']);
                let end = &part[word.len()..];
                let singular = word.strip_suffix('s').unwrap_or(word);
                match (map.get(word), map.get(singular)) {
                    (Some(twin), _) => format!("{twin}{end}"),
                    (None, Some(twin)) => format!("{twin}s{end}"),
                    (None, None) => part.to_owned(),
                }
            })
            .collect();
        (translated != lemma).then_some(translated)
    }
}

/// Parts of American words whose other spelling the data does not have, with the
/// international spelling. `$` is the end of the word and `^` its start.
const US_STEMS: &[(&str, &str)] = &[
    ("-center$", "-centre"),
    ("-colored$", "-coloured"),
    ("-flavored$", "-flavoured"),
    ("-traveled$", "-travelled"),
    ("analyzable$", "analysable"),
    ("analyzed$", "analysed"),
    ("anesthesiolog", "anaesthesiolog"),
    ("armor-bearer", "armour-bearer"),
    ("barycenter", "barycentre"),
    ("centerfield", "centrefield"),
    ("centering$", "centring"),
    ("centerline", "centreline"),
    ("centered", "centred"),
    ("colorcast", "colourcast"),
    ("colorfast", "colourfast"),
    ("^colorist$", "colourist"),
    ("^discolorize$", "discolourize"),
    ("^dishonored$", "dishonoured"),
    ("downdraft", "downdraught"),
    ("^edematous$", "oedematous"),
    ("^esophageal$", "oesophageal"),
    ("^estrogenic$", "oestrogenic"),
    ("^estrous$", "oestrous"),
    ("favored-nation", "favoured-nation"),
    ("fiberscope", "fibrescope"),
    ("^gynec", "gynaec"),
    ("hematoma$", "haematoma"),
    ("hemophilia$", "haemophilia"),
    ("hydrolyzable$", "hydrolysable"),
    ("lusterware", "lustreware"),
    ("lymphedema", "lymphoedema"),
    ("^miter$", "mitre"),
    ("moldable$", "mouldable"),
    ("^molded$", "moulded"),
    ("^moldiness$", "mouldiness"),
    ("neobehavior", "neobehaviour"),
    ("paleo", "palaeo"),
    ("papilledema", "papilloedema"),
    ("paralyzed$", "paralysed"),
    ("^parti-color$", "parti-colour"),
    ("^plower$", "plougher"),
    ("pnea$", "pnoea"),
    ("rrhea$", "rrhoea"),
    ("sabertooth", "sabretooth"),
    ("savoriness$", "savouriness"),
    ("skillful", "skilful"),
    ("sulfate$", "sulphate"),
    ("^sulfurized$", "sulphurized"),
    ("^travelable$", "travellable"),
    ("^tricolor$", "tricolour"),
    ("unneighbor", "unneighbour"),
    ("updraft", "updraught"),
    // Blood conditions, not `academia` or `bohemia`:
    ("cemia$", "caemia"),
    ("hemia$", "haemia"),
    ("lemia$", "laemia"),
    ("nemia$", "naemia"),
    ("remia$", "raemia"),
    ("semia$", "saemia"),
    ("temia$", "taemia"),
    ("xemia$", "xaemia"),
];

fn respell_stem(word: &str) -> Option<String> {
    if word.ends_with("bohemia") {
        return None;
    }
    US_STEMS.iter().find_map(|(us, international)| {
        let bare = us.trim_start_matches('^').trim_end_matches('$');
        let fits = (!us.starts_with('^') || word.starts_with(bare))
            && (!us.ends_with('$') || word.ends_with(bare));
        let at = if us.ends_with('$') {
            word.rfind(bare)?
        } else {
            word.find(bare)?
        };
        fits.then(|| format!("{}{international}{}", &word[..at], &word[at + bare.len()..]))
    })
}

/// Words the data has in American spelling only become American, and get a twin.
fn inherit_from_stems(wordnet: &mut Wordnet, report: &mut Report) {
    for pos in Pos::ALL {
        let lexicon = wordnet.lexicon_mut(pos);
        let mut twins = Vec::new();
        for (lemma, entry) in &*lexicon {
            let open = !entry.area_is_decided && entry.area.is_none();
            if lemma.contains(' ') || !(open || entry.area == Some(Area::Us)) {
                continue;
            }
            if let Some(twin) = respell_stem(lemma)
                && !lexicon.contains_key(&twin)
            {
                twins.push((lemma.clone(), twin));
            }
        }
        for (us, international) in twins {
            let entry = lexicon.get_mut(&us).expect("lemma from this lexicon");
            entry.area = Some(Area::Us);
            entry.area_is_decided = true;
            let twin = twin_of(entry, Some(Area::International));
            report.added.push((pos, international.clone(), twin.area));
            lexicon.insert(international, twin);
        }
    }
}

/// The irregular forms are those of the other spelling, so they are left out.
fn twin_of(entry: &Entry, area: Option<Area>) -> Entry {
    Entry {
        forms: Vec::new(),
        area,
        area_is_decided: true,
        ..entry.clone()
    }
}

/// `acrylic fiber` without `acrylic fibre` would leave en-001 without the word.
fn add_twins(wordnet: &mut Wordnet, twins: &Twins, report: &mut Report) {
    for pos in Pos::ALL {
        let lexicon = wordnet.lexicon_mut(pos);
        let mut new = Vec::new();
        for (lemma, entry) in &*lexicon {
            let Some(area) = entry.area else { continue };
            if !lemma.contains([' ', '-']) {
                continue;
            }
            let other = match area {
                Area::Us => Area::International,
                Area::International => Area::Us,
            };
            let twin = match (twins.translate(lemma, area), respell(lemma, "is", "iz")) {
                (Some(twin), _) => (twin, Some(other)),
                (None, Some(oxford)) if area == Area::International => (oxford, None),
                _ => continue,
            };
            if !lexicon.contains_key(&twin.0) {
                new.push((twin.0, twin_of(entry, twin.1)));
            }
        }
        for (lemma, entry) in new {
            report.added.push((pos, lemma.clone(), entry.area));
            lexicon.entry(lemma).or_insert(entry);
        }
    }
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
            if let (false, None, Some(areas)) =
                (entry.area_is_decided, entry.area, areas.get(lemma))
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
            if entry.area.is_some() || entry.area_is_decided || !lemma.contains([' ', '-']) {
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
