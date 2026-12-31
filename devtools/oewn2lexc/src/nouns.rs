//! English noun inflection. The data lists irregular plurals but gives no sign
//! for `-man` to `-men`, for nouns with one form for both numbers, or for nouns
//! used only in the plural.

use std::collections::HashSet;

use crate::data::{Lexicon, push_new};
use crate::spelling::{ends_in_consonant_y, last_char, split_last};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Dog,
    Bus,
    City,
}

impl Class {
    pub fn lexicon(self) -> &'static str {
        match self {
            Class::Dog => "N_DOG",
            Class::Bus => "N_BUS",
            Class::City => "N_CITY",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Number {
    /// Plurals other than the regular one, and whether the regular one exists too.
    Count {
        regular: bool,
        irregular: Vec<String>,
    },
    SingularOnly,
    PluralOnly,
    SameForm {
        regular: bool,
    },
}

const NOT_MEN: &[&str] = &[
    "alabaman",
    "ataman",
    "brahman",
    "burman",
    "caiman",
    "cayman",
    "ceriman",
    "dolman",
    "dragoman",
    "german",
    "hanuman",
    "hetman",
    "hooman",
    "human",
    "norman",
    "oklahoman",
    "ottoman",
    "pullman",
    "roman",
    "saman",
    "shaman",
    "soman",
    "stayman",
    "talisman",
    "turcoman",
    "turkoman",
    "walkman",
    "yuman",
    "zaman",
];

const HARD_CH: &[&str] = &[
    "cromlech",
    "czech",
    "diptych",
    "epoch",
    "ethnarch",
    "eunuch",
    "exarch",
    "heresiarch",
    "hierarch",
    "loch",
    "matriarch",
    "monarch",
    "oligarch",
    "patriarch",
    "pibroch",
    "polyptych",
    "stomach",
    "tech",
    "tetrarch",
    "triptych",
];

const SAME_FORM: &[&str] = &[
    "aircraft",
    "barracks",
    "biceps",
    "bison",
    "chassis",
    "corps",
    "crossroads",
    "deer",
    "forceps",
    "gallows",
    "grouse",
    "headquarters",
    "hertz",
    "hovercraft",
    "means",
    "moose",
    "offspring",
    "quadriceps",
    "reindeer",
    "series",
    "sheep",
    "spacecraft",
    "species",
    "swine",
    "triceps",
    "watercraft",
];

const SAME_FORM_OR_REGULAR: &[&str] =
    &["cod", "elk", "quail", "salmon", "shrimp", "squid", "trout"];

const SINGULAR_ONLY: &[&str] = &[
    "hi",
    "billiards",
    "diabetes",
    "herpes",
    "measles",
    "molasses",
    "mumps",
    "news",
    "rabies",
    "rickets",
    "scabies",
    "shingles",
];

const PLURAL_ONLY: &[&str] = &[
    "basics",
    "Olympics",
    "Paralympics",
    "semitropics",
    "subtropics",
    "alms",
    "amends",
    "clothes",
    "pliers",
    "scissors",
    "shears",
    "smithereens",
    "thanks",
    "tongs",
    "trousers",
    "tweezers",
];

/// End in s but are ordinary singulars.
const REGULAR_IN_S: &[&str] = &["lens", "summons"];

/// Irregular plurals that leave no room for a regular one, by the end of the lemma.
const REPLACES_REGULAR: &[&str] = &[
    "bacterium",
    "child",
    "criterion",
    "datum",
    "echo",
    "embargo",
    "foot",
    "goose",
    "hero",
    "louse",
    "man",
    "manservant",
    "milieu",
    "mouse",
    "phenomenon",
    "potato",
    "sis",
    "stratum",
    "tomato",
    "tooth",
    "torpedo",
    "veto",
];

const F_WITH_REGULAR_TOO: &[&str] = &[
    "beef",
    "dwarf",
    "hoof",
    "quarterstaff",
    "flagstaff",
    "scarf",
    "turf",
    "wharf",
];

/// Misspellings in the data and forms that belong to another spelling of the lemma.
const IGNORED_FORMS: &[&str] = &[
    "andtheridia",
    "araglis",
    "bicennaries",
    "carides",
    "cercariiae",
    "cryings",
    "crying",
    "diaerses",
    "gemboks",
    "gembucks",
    "glochidcia",
    "gynoecea",
    "madornos",
    "muskallunge",
    "oedemata",
    "oesophagi",
    "startsy",
    "stotkini",
    "therses",
    "tyros",
];

const PREPOSITIONS: &[&str] = &[
    "against", "at", "by", "de", "du", "for", "from", "in", "of", "on", "over", "to", "under",
    "with", "without",
];

/// The noun comes first and the adjective after it.
const NOUN_FIRST: &[&str] = &[
    "attorney general",
    "body politic",
    "consul general",
    "court martial",
    "governor general",
    "heir apparent",
    "heir presumptive",
    "notary public",
    "postmaster general",
    "secretary general",
    "solicitor general",
    "surgeon general",
];

pub fn class_of(lemma: &str) -> Class {
    let (_, last) = split_last(lemma);
    let capital = last.chars().next().is_some_and(char::is_uppercase);
    if ends_in_consonant_y(last) && !capital {
        Class::City
    } else if ["s", "x", "z", "sh"].iter().any(|e| last.ends_with(e))
        || (last.ends_with("ch") && !HARD_CH.iter().any(|h| last.ends_with(h)))
    {
        Class::Bus
    } else {
        Class::Dog
    }
}

pub fn regular_plural(lemma: &str) -> String {
    match class_of(lemma) {
        Class::Dog => format!("{lemma}s"),
        Class::Bus => format!("{lemma}es"),
        Class::City => format!("{}ies", &lemma[..lemma.len() - 1]),
    }
}

pub struct Plurals<'a> {
    nouns: &'a Lexicon,
    /// Plurals of the lower-case one-word nouns, to recognise lemmas that are already plural.
    known: HashSet<String>,
}

impl<'a> Plurals<'a> {
    pub fn new(nouns: &'a Lexicon) -> Self {
        let mut known = HashSet::new();
        for (lemma, entry) in nouns {
            if lemma.len() >= 3 && lemma.chars().all(|c| c.is_lowercase()) && !lemma.ends_with('s')
            {
                known.insert(regular_plural(lemma));
                known.extend(entry.forms.iter().filter(|f| *f != lemma).cloned());
            } else if lemma.len() >= 4 && lemma.ends_with("ss") {
                known.insert(regular_plural(lemma));
            }
        }
        Plurals { nouns, known }
    }

    pub fn number(&self, lemma: &str) -> Number {
        let entry = self.nouns.get(lemma);
        let forms: Vec<String> = entry
            .map(|e| {
                e.forms
                    .iter()
                    .filter(|f| *f != lemma && !IGNORED_FORMS.contains(&f.as_str()))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();

        if !forms.is_empty() && lemma.contains('-') && forms.iter().all(|f| !f.starts_with(lemma)) {
            return Number::Count {
                regular: false,
                irregular: forms,
            };
        }
        if forms.is_empty()
            && let Some(plurals) = self.head_first(lemma)
        {
            return Number::Count {
                regular: false,
                irregular: plurals,
            };
        }

        let (prefix, last) = split_last(lemma);
        if entry.is_some_and(|e| e.plural_only) && last.ends_with('s') {
            return Number::PluralOnly;
        }
        if forms.is_empty() && !prefix.is_empty() {
            return match self.one_word(last) {
                Number::Count { regular, irregular } => Number::Count {
                    regular,
                    irregular: irregular.iter().map(|f| format!("{prefix}{f}")).collect(),
                },
                other => other,
            };
        }
        self.one_word_with(lemma, forms)
    }

    fn one_word(&self, word: &str) -> Number {
        let forms = self
            .nouns
            .get(word)
            .map(|e| e.forms.clone())
            .unwrap_or_default();
        self.one_word_with(
            word,
            forms
                .into_iter()
                .filter(|f| f != word && !IGNORED_FORMS.contains(&f.as_str()))
                .collect(),
        )
    }

    fn one_word_with(&self, word: &str, forms: Vec<String>) -> Number {
        let listed = |list: &[&str]| list.contains(&word);
        if listed(SAME_FORM) || word.ends_with("works") {
            return Number::SameForm { regular: false };
        }
        if listed(SAME_FORM_OR_REGULAR) || word.ends_with("fish") {
            return Number::SameForm { regular: true };
        }
        if listed(PLURAL_ONLY) {
            return Number::PluralOnly;
        }
        if word.chars().count() == 1
            || listed(SINGULAR_ONLY)
            || (word.len() > 5 && word.ends_with("ics"))
        {
            return Number::SingularOnly;
        }
        let lower = word.to_lowercase();
        if forms.is_empty() && lower.ends_with("man") && !NOT_MEN.contains(&lower.as_str()) {
            return Number::Count {
                regular: false,
                irregular: vec![format!("{}en", &word[..word.len() - 2])],
            };
        }
        if forms.is_empty()
            && word.ends_with('s')
            && !["ss", "us", "is", "as", "os"]
                .iter()
                .any(|e| word.ends_with(e))
            && !word
                .strip_suffix("ys")
                .is_some_and(|w| !w.ends_with(crate::spelling::is_vowel))
            && !listed(REGULAR_IN_S)
            && word.len() > 3
        {
            return if self.known.contains(word) {
                Number::PluralOnly
            } else {
                Number::SameForm { regular: false }
            };
        }

        let regular_form = regular_plural(word);
        let mut irregular = Vec::new();
        let mut regular = forms.is_empty();
        for form in forms {
            if form == regular_form {
                regular = true;
            } else {
                push_new(&mut irregular, form);
            }
        }
        let f_to_ves =
            (word.ends_with('f') || word.ends_with("fe")) && !F_WITH_REGULAR_TOO.contains(&word);
        let replaced = f_to_ves
            || matches!(word, "ox" | "go" | "no")
            || REPLACES_REGULAR.iter().any(|e| word.ends_with(e));
        Number::Count {
            regular: regular || !replaced,
            irregular,
        }
    }

    /// `coat of arms`, `lily-of-the-valley`, `looker-on`, `attorney general`.
    fn head_first(&self, lemma: &str) -> Option<Vec<String>> {
        let separator = if lemma.contains(' ') { ' ' } else { '-' };
        let words: Vec<&str> = lemma.split(separator).collect();
        let agent_and_particle = separator == '-'
            && words.len() == 2
            && words[0].ends_with("er")
            && matches!(words[1], "on" | "by" | "up" | "in");
        let head = if NOUN_FIRST.contains(&lemma) || agent_and_particle {
            0
        } else {
            let at =
                (1..words.len().saturating_sub(1)).find(|&i| PREPOSITIONS.contains(&words[i]))?;
            at - 1
        };
        if !self.nouns.contains_key(words[head]) {
            return None;
        }
        let mut plurals = Vec::new();
        if let Number::Count { regular, irregular } = self.one_word(words[head]) {
            if regular {
                plurals.push(regular_plural(words[head]));
            }
            plurals.extend(irregular);
        } else {
            return None;
        }
        Some(
            plurals
                .into_iter()
                .map(|plural| {
                    let mut all = words.clone();
                    all[head] = &plural;
                    all.join(&separator.to_string())
                })
                .collect(),
        )
    }
}

pub fn plural_takes_bare_apostrophe(plural: &str) -> bool {
    last_char(plural) == 's'
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Entry;

    fn lexicon() -> Lexicon {
        [
            ("glass", vec![]),
            ("glasses", vec![]),
            ("child", vec!["children"]),
            ("coat", vec![]),
            ("wolf", vec!["wolves"]),
            ("index", vec!["indices"]),
            ("brother-in-law", vec!["brothers-in-law"]),
            ("breaker", vec![]),
            ("man", vec!["men"]),
            ("mouse", vec!["mice"]),
            ("looker", vec![]),
        ]
        .into_iter()
        .map(|(lemma, forms)| {
            let forms = forms.into_iter().map(str::to_owned).collect();
            (
                lemma.to_owned(),
                Entry {
                    forms,
                    ..Entry::default()
                },
            )
        })
        .collect()
    }

    #[test]
    fn regular_plurals() {
        for (word, plural) in [
            ("city", "cities"),
            ("day", "days"),
            ("bus", "buses"),
            ("church", "churches"),
            ("stomach", "stomachs"),
            ("soliloquy", "soliloquies"),
            ("photo", "photos"),
        ] {
            assert_eq!(regular_plural(word), plural);
        }
    }

    #[test]
    fn numbers() {
        let nouns = lexicon();
        let plurals = Plurals::new(&nouns);
        let count = |regular, irregular: &[&str]| Number::Count {
            regular,
            irregular: irregular.iter().map(|s| (*s).to_owned()).collect(),
        };
        for (lemma, number) in [
            ("glasses", Number::PluralOnly),
            ("dark glasses", Number::PluralOnly),
            ("child", count(false, &["children"])),
            ("problem child", count(false, &["problem children"])),
            ("wolf", count(false, &["wolves"])),
            ("index", count(true, &["indices"])),
            ("brother-in-law", count(false, &["brothers-in-law"])),
            ("coat of arms", count(false, &["coats of arms"])),
            ("looker-on", count(false, &["lookers-on"])),
            ("fireman", count(false, &["firemen"])),
            ("human", count(true, &[])),
            ("circuit breaker", count(true, &[])),
            ("scissors", Number::PluralOnly),
            ("series", Number::SameForm { regular: false }),
            ("mathematics", Number::SingularOnly),
        ] {
            assert_eq!(plurals.number(lemma), number, "{lemma}");
        }
    }
}
