//! Proper names from the "plus" edition.
//!
//! That edition is the standard one with the scientific names of living things and
//! with individuals: `London` is linked to `city` by `instance_hypernym`. Only the
//! individuals are used. Their tags and their number come from the classes above them.

use std::collections::{BTreeMap, HashSet};

use crate::data::{Pos, Synset, Wordnet, push_new};
use crate::nouns::Plurals;

/// Tags for the members of some classes, by a word for the class and its lexicographer
/// file, which is not always that of the individual: Lake Mead is an artifact and a body
/// of water. The first class that fits decides.
const CLASS_TAGS: &[(&str, &str, &str)] = &[
    ("university", "noun.artifact", "+Sem/Org"),
    ("college", "noun.artifact", "+Sem/Org"),
    ("library", "noun.artifact", "+Sem/Org"),
    ("mint", "noun.artifact", "+Sem/Org"),
    ("stock exchange", "noun.artifact", "+Sem/Org"),
    ("structure", "noun.artifact", "+Sem/Plc"),
    ("way", "noun.artifact", "+Sem/Plc"),
    ("facility", "noun.artifact", "+Sem/Plc"),
    ("region", "noun.location", "+Sem/Plc"),
    ("geographic point", "noun.location", "+Sem/Plc"),
    ("body of water", "noun.object", "+Sem/Plc"),
    ("organization", "noun.group", "+Sem/Org"),
    ("terrorist organization", "noun.group", "+Sem/Org"),
    ("court", "noun.group", "+Sem/Org"),
    ("community", "noun.group", "+Sem/Hum"),
    ("time period", "noun.time", "+Sem/Time"),
    ("software", "noun.communication", "+Sem/Obj"),
    ("writing", "noun.communication", "+Sem/Txt"),
    ("narrative", "noun.communication", "+Sem/Txt"),
];

/// Rivers, mountains and planets are places, as in the other GiellaLT languages.
/// Battles, wars and crusades are events.
fn tag(
    synset: &Synset,
    classes: &[&Synset],
    semantic_tag: fn(&str) -> Option<&'static str>,
) -> Option<&'static str> {
    match synset.lexfile.as_str() {
        "noun.object" => Some("+Sem/Plc"),
        "noun.act" => Some("+Sem/Event"),
        "noun.person" => Some("+Sem/Hum"),
        lexfile => CLASS_TAGS
            .iter()
            .find(|(class, file, _)| is_a(classes, class, file))
            .map(|(.., tag)| *tag)
            .or_else(|| semantic_tag(lexfile)),
    }
}

/// Words that are not capitalised inside a name: `University of Texas at Austin`,
/// `Newcastle upon Tyne`, `Frankfurt on the Main`.
const SMALL_WORDS: &[&str] = &[
    "a", "against", "and", "at", "between", "for", "in", "of", "on", "over", "the", "to", "upon",
    "v.", "with",
];

/// The same in names from other languages: `Leonardo da Vinci`, `van der Waals`.
/// A name can also start with one of these.
const PARTICLES: &[&str] = &[
    "ad", "ail", "al", "ap", "bi", "bin", "ben", "d", "da", "de", "de'", "degli", "dei", "del",
    "della", "der", "di", "do", "dos", "du", "e", "el", "es", "et", "i", "ibn", "l", "la", "le",
    "los", "mac", "na", "ta", "u", "ud", "ul", "und", "ut", "at", "van", "von", "y",
];

fn is_capitalised(word: &str) -> bool {
    word.starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit())
}

/// `al-Qaeda`, `d'Holbach`, `deVries`: a particle written together with the name.
fn has_joined_particle(word: &str) -> bool {
    word.find(char::is_uppercase)
        .is_some_and(|at| PARTICLES.contains(&word[..at].trim_end_matches(['-', '\''])))
}

/// `Battle of Hastings`, not `battle of Hastings`, `Irish capital` or `Hippocratic oath`:
/// those are common words with a name among them.
fn is_name(lemma: &str) -> bool {
    let mut words = lemma.split(' ');
    let first = words.next().unwrap_or_default();
    lemma.contains(char::is_uppercase)
        && (is_capitalised(first)
            || has_joined_particle(first)
            || (PARTICLES.contains(&first) && first != "at"))
        && words.all(|word| {
            is_capitalised(word)
                || has_joined_particle(word)
                || SMALL_WORDS.contains(&word)
                || PARTICLES.contains(&word)
        })
}

const MONTHS: &[&str] = &[
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
    "Sep",
    "Sept.",
];

/// `6 June 1944`: a date like any other, whatever happened then.
fn is_date(lemma: &str) -> bool {
    lemma.contains(' ')
        && lemma
            .split(' ')
            .all(|word| MONTHS.contains(&word) || word.chars().all(|c| c.is_ascii_digit()))
}

/// Postal codes that are spelled like a function word, which is what they nearly always
/// are in a text in capitals.
const FUNCTION_WORDS: &[&str] = &["AS", "IN", "ME", "OR"];

/// `Mass.`, `Ill.`: at the end of a sentence this is most likely the word and a full stop.
fn is_word_with_full_stop(lemma: &str, standard: &Wordnet) -> bool {
    lemma.strip_suffix('.').is_some_and(|word| {
        FUNCTION_WORDS.contains(&word.to_uppercase().as_str())
            || Pos::ALL
                .iter()
                .any(|&pos| standard.lexicon(pos).contains_key(&word.to_lowercase()))
    })
}

const PLACE: &str = "+Sem/Plc";

/// Classes whose members are countries, states and continents.
const COUNTRIES: &[(&str, &str)] = &[
    ("continent", "noun.object"),
    ("country", "noun.location"),
    ("state", "noun.location"),
];

fn is_country(lemma: &str, synset: &Synset, classes: &[&Synset]) -> bool {
    // `Kazakh` is another name for Kazakhstan, but mostly a people and a language.
    let is_people = synset.members.iter().any(|member| {
        member
            .strip_prefix(lemma)
            .is_some_and(|rest| rest.ends_with("stan"))
    });
    COUNTRIES
        .iter()
        .any(|(class, lexfile)| is_a(classes, class, lexfile))
        && !is_a(classes, "city", "noun.location")
        && !is_a(classes, "capital", "noun.location")
        && !is_people
}

/// Which forms a name has.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Number {
    pub singular: bool,
    pub plural: bool,
}

const SINGULAR: Number = Number {
    singular: true,
    plural: false,
};
const PLURAL: Number = Number {
    singular: false,
    plural: true,
};
const BOTH: Number = Number {
    singular: true,
    plural: true,
};

pub struct Name {
    pub tags: Vec<&'static str>,
    pub number: Number,
}

/// The names of the plus edition.
pub struct Names {
    /// Those that the standard edition does not have as names.
    pub names: BTreeMap<String, Name>,
    /// Members of an individual's synset that are not names: `capital of Ireland`.
    pub common: Vec<String>,
    pub dates: Vec<String>,
    /// Those in both editions, with the tags from the plus edition.
    pub known: Vec<(String, Vec<&'static str>)>,
    /// Countries, states and continents. They are places before they are anything else, and
    /// some analysers show only the first semantic tag.
    pub countries: HashSet<String>,
}

impl Names {
    /// Adds the missing tags to the names in both editions. `Kansas` is a people and a
    /// language in the standard edition, and also a state in the plus edition, which lists
    /// that sense last. An ordinary noun that is spelled like a name is not in `known`.
    pub fn complete(&self, standard: &mut Wordnet) {
        for (lemma, tags) in &self.known {
            let entry = standard.nouns.get_mut(lemma).expect("a name in both");
            let known = entry.name.as_mut().expect("a name in both");
            for tag in tags {
                push_new(known, *tag);
            }
            if self.countries.contains(lemma) {
                put_place_first(known);
            }
        }
    }
}

fn put_place_first(tags: &mut [&'static str]) {
    if let Some(at) = tags.iter().position(|tag| *tag == PLACE) {
        tags[..=at].rotate_right(1);
    }
}

/// All classes above an individual.
fn classes<'a>(plus: &'a Wordnet, synset: &Synset) -> Vec<&'a Synset> {
    let mut seen = HashSet::new();
    let mut open = synset.instance_of.clone();
    let mut out = Vec::new();
    while let Some(id) = open.pop() {
        if seen.insert(id.clone())
            && let Some(class) = plus.synsets.get(&id)
        {
            out.push(class);
            open.extend(class.hypernyms.iter().chain(&class.instance_of).cloned());
        }
    }
    out
}

fn is_a(classes: &[&Synset], class: &str, lexfile: &str) -> bool {
    classes
        .iter()
        .any(|s| s.lexfile == lexfile && s.members.iter().any(|m| m == class))
}

/// The word that has the number of a name: `Wars` in `Wars of the Roses`.
fn head(lemma: &str) -> &str {
    let words: Vec<&str> = lemma.split(' ').collect();
    let end = (1..words.len())
        .find(|&i| SMALL_WORDS.contains(&words[i]) && words[i] != "and")
        .unwrap_or(words.len());
    words[end - 1]
}

/// `Alps`, `Marx Brothers`. The data does not say which names are plural. Here they are
/// those of a mountain range or a group of islands that end in s, and those of several
/// words that end in a plural noun. But a town is one town: `Grand Rapids`.
fn number(lemma: &str, synset: &Synset, classes: &[&Synset], plurals: &Plurals) -> Number {
    let is = |class| {
        classes
            .iter()
            .any(|s| s.members.iter().any(|member| member == class))
    };
    let head = head(lemma);
    let lower = head.to_lowercase();
    let ends_in = |endings: &[&str]| endings.iter().any(|e| head.ends_with(e));
    let is_plural = lower.ends_with("lands")
        || (plurals.is_plural(&lower) && lemma.contains(' ') && head != "Wales");
    let is_one = [
        "municipality",
        "town",
        "village",
        "borough",
        "national capital",
        "river",
        "book",
        "opinion",
    ];
    let is_several = ["range", "hill", "swamp", "archipelago"];
    let definition = synset
        .definition
        .strip_prefix("a ")
        .unwrap_or(&synset.definition);
    let described_as_several = ["group of ", "chain of ", "range of ", "islands "]
        .iter()
        .any(|start| definition.starts_with(start));
    match synset.lexfile.as_str() {
        _ if is_one.into_iter().any(is) => SINGULAR,
        "noun.location" | "noun.object" => {
            let several = is_several.into_iter().any(is) || described_as_several;
            if !(is_plural || (several && ends_in(&["s"]) && !ends_in(&["us", "is", "ss"]))) {
                SINGULAR
            } else if is("country") || is("possession") {
                BOTH
            } else {
                PLURAL
            }
        }
        "noun.group"
            if plurals.is_plural(&lower)
                || (ends_in(&["s"]) && !ends_in(&["ss", "us", "is", "as", "os", "'s"])) =>
        {
            BOTH
        }
        "noun.time" if is_plural => PLURAL,
        "noun.communication" | "noun.artifact" | "noun.act" if is_plural => BOTH,
        _ => SINGULAR,
    }
}

/// Collects the names. `standard` must have been through `names::assign`.
pub fn names(
    standard: &Wordnet,
    plus: &Wordnet,
    semantic_tag: fn(&str) -> Option<&'static str>,
) -> Names {
    let plurals = Plurals::new(&standard.nouns);
    let mut out = Names {
        names: BTreeMap::new(),
        common: Vec::new(),
        dates: Vec::new(),
        known: Vec::new(),
        countries: HashSet::new(),
    };
    for (lemma, entry) in &plus.nouns {
        let senses: Vec<&Synset> = entry
            .synsets
            .iter()
            .map(|id| &plus.synsets[id])
            .filter(|s| !s.instance_of.is_empty())
            .collect();
        if senses.is_empty() {
            continue;
        }
        // `Pentagon` is enough for `The Pentagon`, because an article is a word of its own.
        let without_article = lemma.strip_prefix("The ");
        if !is_name(lemma)
            || FUNCTION_WORDS.contains(&lemma.as_str())
            || is_word_with_full_stop(lemma, standard)
            || without_article.is_some_and(|rest| plus.nouns.contains_key(rest))
        {
            out.common.push(lemma.clone());
            continue;
        }
        if is_date(lemma) {
            out.dates.push(lemma.clone());
            continue;
        }
        let mut tags = Vec::new();
        let mut found = Number::default();
        for synset in senses {
            let classes = classes(plus, synset);
            if is_country(lemma, synset, &classes) {
                out.countries.insert(lemma.clone());
            }
            if let Some(tag) = tag(synset, &classes, semantic_tag) {
                push_new(&mut tags, tag);
            }
            let number = number(lemma, synset, &classes, &plurals);
            found.singular |= number.singular;
            found.plural |= number.plural;
        }
        if out.countries.contains(lemma) {
            put_place_first(&mut tags);
        }
        if standard
            .nouns
            .get(lemma)
            .is_some_and(|known| known.name.is_some())
        {
            out.known.push((lemma.clone(), tags));
        } else {
            let name = Name {
                tags,
                number: found,
            };
            out.names.insert(lemma.clone(), name);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Entry;

    #[test]
    fn names_and_common_words() {
        for name in [
            "London",
            "New York",
            "al-Qaeda",
            "van der Waals",
            "Leonardo da Vinci",
            "Battle of Hastings",
            "Cote d'Ivoire",
            "Hugo deVries",
            "15 May Organization",
        ] {
            assert!(is_name(name), "{name}");
        }
        for other in [
            "battle of Hastings",
            "capital of Ireland",
            "Irish capital",
            "off-Broadway",
            "trans-Alaska pipeline",
            "a Kempis",
            "9/11",
            "moon",
            "e. e. cummings",
        ] {
            assert!(!is_name(other), "{other}");
        }
    }

    #[test]
    fn numbers() {
        let synset = |lexfile: &str, members: &[&str], definition: &str| Synset {
            lexfile: lexfile.to_owned(),
            definition: definition.to_owned(),
            members: members.iter().map(|m| (*m).to_owned()).collect(),
            ..Synset::default()
        };
        let nouns = ["mountain", "rapid", "war", "state"]
            .into_iter()
            .map(|lemma| (lemma.to_owned(), Entry::default()))
            .collect();
        let plurals = Plurals::new(&nouns);
        for (lemma, lexfile, class, definition, expected) in [
            ("Alps", "noun.object", "range", "", PLURAL),
            ("Rocky Mountains", "noun.object", "range", "", PLURAL),
            ("Caucasus", "noun.object", "range", "", SINGULAR),
            (
                "Grand Rapids",
                "noun.location",
                "municipality",
                "",
                SINGULAR,
            ),
            ("Azores", "noun.location", "island", "islands in", PLURAL),
            ("Netherlands", "noun.location", "country", "", BOTH),
            ("Laos", "noun.location", "country", "", SINGULAR),
            ("Wars of the Roses", "noun.act", "war", "", BOTH),
            ("War between the States", "noun.act", "war", "", SINGULAR),
            ("James", "noun.person", "king", "", SINGULAR),
        ] {
            let individual = synset(lexfile, &[lemma], definition);
            let class = synset(lexfile, &[class], "");
            assert_eq!(
                number(lemma, &individual, &[&class], &plurals),
                expected,
                "{lemma}"
            );
        }
    }

    #[test]
    fn completes_names_but_not_nouns() {
        let entry = |lemma: &str, name: Option<Vec<&'static str>>| {
            let entry = Entry {
                name,
                ..Entry::default()
            };
            (lemma.to_owned(), entry)
        };
        let synset = |member: &str, class: &str| Synset {
            lexfile: "noun.location".to_owned(),
            members: vec![member.to_owned()],
            instance_of: vec![class.to_owned()],
            ..Synset::default()
        };
        let mut standard = Wordnet::default();
        standard.nouns.extend([
            entry("Kansas", Some(vec!["+Sem/Hum", "+Sem/Lang"])),
            entry("Lincoln", None),
        ]);
        let mut plus = Wordnet::default();
        for lemma in ["Kansas", "Lincoln"] {
            plus.synsets.insert(lemma.to_owned(), synset(lemma, "city"));
            let (lemma, mut entry) = entry(lemma, None);
            entry.synsets.push(lemma.clone());
            plus.nouns.insert(lemma, entry);
        }
        let found = names(&standard, &plus, |_| Some("+Sem/Plc"));
        found.complete(&mut standard);
        assert_eq!(
            standard.nouns["Kansas"].name,
            Some(vec!["+Sem/Hum", "+Sem/Lang", "+Sem/Plc"])
        );
        assert_eq!(standard.nouns["Lincoln"].name, None);
        assert_eq!(found.names["Lincoln"].tags, ["+Sem/Plc"]);
        assert!(!found.names.contains_key("Kansas"));
    }

    #[test]
    fn a_country_is_a_place_first() {
        let mut tags = ["+Sem/Hum", "+Sem/Lang", "+Sem/Plc", "+Sem/Org"];
        put_place_first(&mut tags);
        assert_eq!(tags, ["+Sem/Plc", "+Sem/Hum", "+Sem/Lang", "+Sem/Org"]);
        let mut tags = ["+Sem/Hum"];
        put_place_first(&mut tags);
        assert_eq!(tags, ["+Sem/Hum"]);
    }

    #[test]
    fn dates() {
        assert!(is_date("6 June 1944"));
        assert!(is_date("Sept. 11"));
        assert!(!is_date("May"));
        assert!(!is_date("August Wilhelm von Hoffmann"));
    }
}
