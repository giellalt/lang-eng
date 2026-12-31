//! Comparison of adjectives and adverbs. The data lists only the forms that
//! change the stem (`bigger`, `happier`, `best`), not which others take
//! `-er` and `-est`.

use crate::data::{Entry, Lexicon, push_new};
use crate::spelling::{
    ends_in_consonant_y, has_hiatus, is_doubling_monosyllable, last_char, syllables,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Long,
    Large,
    Happy,
    Big,
}

impl Class {
    pub fn suffix(self) -> &'static str {
        match self {
            Class::Long => "LONG",
            Class::Large => "LARGE",
            Class::Happy => "HAPPY",
            Class::Big => "BIG",
        }
    }
}

#[derive(Default, PartialEq, Eq, Debug)]
pub struct Comparison {
    pub class: Option<Class>,
    /// Forms the class does not give.
    pub comparative: Vec<String>,
    pub superlative: Vec<String>,
}

/// The listed forms are the only comparison.
const SUPPLETIVE: &[(&str, &str, &str)] = &[
    ("bad", "worse", "worst"),
    ("good", "better", "best"),
    ("well", "better", "best"),
];

const COMPARED_WITH_MORE_THAN_ONE_SYLLABLE: &[&str] = &[
    "able", "ample", "bitter", "clever", "feeble", "gentle", "handsome", "hollow", "humble",
    "idle", "mellow", "narrow", "nimble", "noble", "polite", "quiet", "remote", "severe",
    "shallow", "simple", "slender", "stupid", "subtle", "supple", "tender",
];

const NOT_COMPARED: &[&str] = &[
    "bass", "bats", "bush", "camp", "cod", "game", "inst", "key", "kin", "must", "nee", "net",
    "nett", "otc", "prox", "sign", "then", "through", "tod", "top", "ult", "world", "all", "both",
    "chief", "due", "each", "east", "else", "ex", "false", "fore", "gone", "half", "halt", "held",
    "here", "just", "last", "least", "left", "less", "live", "lone", "made", "main", "male",
    "mere", "more", "most", "much", "neat's", "next", "north", "null", "off", "on", "one", "ones",
    "only", "out", "own", "past", "plus", "prime", "quits", "said", "same", "self", "side", "size",
    "some", "south", "spare", "square", "such", "tops", "up", "very", "west", "whole", "worse",
    "worst", "worth", "wrong",
];

const COMPARED_ADVERBS: &[&str] = &[
    "close", "early", "fast", "hard", "high", "late", "long", "loud", "low", "near", "quick",
    "slow", "soon",
];

const SPELLED_LIKE_NUMBERS: &[&str] = &[
    "two", "three", "four", "five", "six", "eight", "nine", "ten", "twelve", "third", "fourth",
    "fifth", "sixth", "eighth", "ninth", "tenth", "twelfth", "twain", "teen", "nought",
];

pub fn class_of(word: &str) -> Class {
    if ends_in_consonant_y(word) {
        Class::Happy
    } else if word.ends_with('e') {
        Class::Large
    } else if is_doubling_monosyllable(word) {
        Class::Big
    } else {
        Class::Long
    }
}

fn stem(word: &str, class: Class) -> String {
    let c = last_char(word);
    let cut = &word[..word.len() - c.len_utf8()];
    match class {
        Class::Long => word.to_owned(),
        Class::Large => cut.to_owned(),
        Class::Happy => format!("{cut}i"),
        Class::Big => format!("{word}{c}"),
    }
}

fn from_listed(word: &str, entry: &Entry, compare_regularly: bool) -> Comparison {
    let class = class_of(word);
    let stem = stem(word, class);
    let (er, est) = (format!("{stem}er"), format!("{stem}est"));
    let mut out = Comparison::default();
    let mut regular = compare_regularly;
    for form in entry.forms.iter().filter(|f| *f != word) {
        if *form == er || *form == est {
            regular = true;
        } else if form.ends_with("st") {
            push_new(&mut out.superlative, form.clone());
        } else if form.ends_with('r') {
            push_new(&mut out.comparative, form.clone());
        }
    }
    out.class = regular.then_some(class);
    out
}

/// `participles` holds past and participle forms, which do not take `-er`.
pub fn compare(word: &str, entry: &Entry, participles: &dyn Fn(&str) -> bool) -> Comparison {
    if let Some((_, comparative, superlative)) = SUPPLETIVE.iter().find(|(w, ..)| *w == word) {
        return Comparison {
            class: None,
            comparative: vec![(*comparative).into()],
            superlative: vec![(*superlative).into()],
        };
    }
    if matches!(word, "off" | "liver" | "hind") {
        return Comparison::default();
    }
    if word == "far" {
        return Comparison {
            class: None,
            comparative: vec!["farther".into(), "further".into()],
            superlative: vec!["farthest".into(), "furthest".into()],
        };
    }
    let plain = word.chars().all(|c| c.is_ascii_lowercase());
    let roman = word
        .chars()
        .all(|c| matches!(c, 'i' | 'v' | 'x' | 'l' | 'c' | 'd' | 'm'));
    let relational = entry.lexfiles.iter().all(|f| f != "adj.all");
    let regular = plain
        && !roman
        && !relational
        && word.len() > 2
        && (COMPARED_WITH_MORE_THAN_ONE_SYLLABLE.contains(&word)
            || (syllables(word) == 1
                && !has_hiatus(word)
                && !NOT_COMPARED.contains(&word)
                && !SPELLED_LIKE_NUMBERS.contains(&word)
                && !word.ends_with("ed")
                && !word.ends_with("ing")
                && !participles(word)));
    from_listed(word, entry, regular)
}

pub fn compare_adverb(word: &str, entry: &Entry, adjectives: &Lexicon) -> Comparison {
    match word {
        "well" => Comparison {
            class: None,
            comparative: vec!["better".into()],
            superlative: vec!["best".into()],
        },
        "badly" | "ill" => Comparison {
            class: None,
            comparative: vec!["worse".into()],
            superlative: vec!["worst".into()],
        },
        "far" => compare("far", adjectives.get("far").unwrap_or(entry), &|_| false),
        "deeply" => Comparison::default(),
        _ => from_listed(word, entry, COMPARED_ADVERBS.contains(&word)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(forms: &[&str]) -> Entry {
        Entry {
            forms: forms.iter().map(|s| (*s).to_owned()).collect(),
            lexfiles: vec!["adj.all".into()],
            ..Entry::default()
        }
    }

    #[test]
    fn comparison() {
        let class =
            |word: &str, forms: &[&str]| compare(word, &entry(forms), &|w| w == "bent").class;
        assert_eq!(class("slow", &[]), Some(Class::Long));
        assert_eq!(class("large", &[]), Some(Class::Large));
        assert_eq!(class("happy", &["happier", "happiest"]), Some(Class::Happy));
        assert_eq!(class("big", &["bigger", "biggest"]), Some(Class::Big));
        assert_eq!(class("narrow", &[]), Some(Class::Long));
        assert_eq!(class("bent", &[]), None);
        assert_eq!(class("expensive", &[]), None);
        assert_eq!(class("xiv", &[]), None);
    }

    #[test]
    fn suppletive() {
        let good = compare("good", &entry(&["best", "better"]), &|_| false);
        assert_eq!(
            (good.class, good.comparative, good.superlative),
            (None, vec!["better".to_owned()], vec!["best".to_owned()])
        );
    }
}
