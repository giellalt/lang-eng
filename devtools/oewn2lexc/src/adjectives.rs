//! Comparison of adjectives and adverbs. The data lists only the forms that
//! change the stem (`bigger`, `happier`, `best`), not which others take
//! `-er` and `-est`.

use std::collections::HashSet;

use crate::data::{Entry, Wordnet, push_new};
use crate::spelling::{
    ends_in_consonant_y, has_hiatus, is_doubling_monosyllable, is_vowel, last_char, syllables,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Long,
    Large,
    Happy,
    Big,
    Cruel,
    Loyal,
}

impl Class {
    pub fn suffix(self) -> &'static str {
        match self {
            Class::Long => "LONG",
            Class::Large => "LARGE",
            Class::Happy => "HAPPY",
            Class::Big => "BIG",
            Class::Cruel => "CRUEL",
            Class::Loyal => "LOYAL",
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

/// Words of one or two syllables that have no degrees.
const NOT_COMPARED: &[&str] = &[
    "after",
    "alate",
    "alight",
    "all",
    "another",
    "bass",
    "bats",
    "both",
    "bush",
    "camp",
    "chief",
    "cod",
    "daily",
    "due",
    "each",
    "earlier",
    "east",
    "elder",
    "else",
    "ex",
    "farther",
    "fewer",
    "finer",
    "fitter",
    "former",
    "fore",
    "further",
    "game",
    "gone",
    "greater",
    "half",
    "halt",
    "healthier",
    "held",
    "here",
    "hourly",
    "higher",
    "hinder",
    "inner",
    "inst",
    "key",
    "kin",
    "larger",
    "last",
    "later",
    "latter",
    "least",
    "left",
    "less",
    "lesser",
    "live",
    "liver",
    "lone",
    "lower",
    "made",
    "main",
    "major",
    "male",
    "many",
    "mere",
    "mid",
    "monthly",
    "minor",
    "more",
    "most",
    "much",
    "must",
    "neat's",
    "nee",
    "neither",
    "net",
    "nett",
    "next",
    "nightly",
    "nonstop",
    "north",
    "null",
    "off",
    "offside",
    "on",
    "one",
    "ones",
    "only",
    "onside",
    "other",
    "otc",
    "out",
    "outer",
    "over",
    "own",
    "past",
    "plus",
    "prime",
    "prox",
    "quits",
    "said",
    "same",
    "self",
    "side",
    "sign",
    "size",
    "slipshod",
    "smaller",
    "some",
    "south",
    "spare",
    "such",
    "then",
    "through",
    "tod",
    "together",
    "top",
    "tops",
    "ult",
    "under",
    "up",
    "upper",
    "utmost",
    "very",
    "weekly",
    "west",
    "whatever",
    "whole",
    "world",
    "worse",
    "worst",
    "worth",
    "yearly",
    "yonder",
    "younger",
];

/// Forms that the rules for words of one and two syllables do not give. Google Books has each of
/// them more than 250 times.
const IN_BOOKS: &[(&str, &[&str])] = &[
    ("awful", &["awfuller", "awfullest", "awfulest"]),
    (
        "beautiful",
        &["beautifuller", "beautifullest", "beautifulest"],
    ),
    ("blessed", &["blessedest"]),
    ("boring", &["boringest"]),
    ("careful", &["carefullest"]),
    ("charming", &["charmingest"]),
    ("cheerful", &["cheerfuller", "cheerfullest", "cheerfulest"]),
    ("chief", &["chiefest"]),
    ("comfortable", &["comfortablest"]),
    ("contrary", &["contrarier"]),
    ("crooked", &["crookeder", "crookedest"]),
    ("cunning", &["cunninger", "cunningest"]),
    ("curious", &["curiouser", "curiousest"]),
    ("cussed", &["cussedest"]),
    ("damned", &["damnedest"]),
    ("darling", &["darlingest"]),
    ("darned", &["darnedest"]),
    ("delicate", &["delicatest"]),
    ("difficult", &["difficulter", "difficultest"]),
    ("doleful", &["dolefullest"]),
    ("drunk", &["drunker", "drunkest"]),
    ("excellent", &["excellentest"]),
    ("faithful", &["faithfuller", "faithfullest", "faithfulest"]),
    ("famous", &["famousest"]),
    ("favorite", &["favoritest"]),
    ("fearful", &["fearfullest"]),
    ("fell", &["fellest"]),
    ("fighting", &["fightingest"]),
    ("flowery", &["floweriest"]),
    ("frightful", &["frightfullest"]),
    ("fruitful", &["fruitfullest"]),
    ("game", &["gamest"]),
    ("goddamned", &["goddamnedest"]),
    ("graceful", &["gracefullest"]),
    ("heavenly", &["heavenlier", "heavenliest"]),
    ("honourable", &["honourablest"]),
    ("horrible", &["horriblest"]),
    ("ignoble", &["ignobler"]),
    ("innocent", &["innocentest"]),
    ("joyful", &["joyfullest"]),
    ("knowing", &["knowingest"]),
    ("learned", &["learnedest"]),
    ("live", &["livest"]),
    ("loving", &["lovingest"]),
    ("maidenly", &["maidenliest"]),
    ("mere", &["merest"]),
    ("miserable", &["miserablest"]),
    ("most", &["mostest"]),
    ("naked", &["nakeder", "nakedest"]),
    ("notable", &["notablest"]),
    ("only", &["onliest"]),
    ("ornery", &["ornerier", "orneriest"]),
    ("painful", &["painfullest"]),
    ("peaceful", &["peacefullest"]),
    ("pitiful", &["pitifullest", "pitifulest"]),
    ("powerful", &["powerfullest", "powerfulest"]),
    ("prime", &["primest"]),
    ("ragged", &["raggedest"]),
    ("remarkable", &["remarkablest"]),
    ("rugged", &["ruggedest"]),
    ("sacred", &["sacredest"]),
    ("scared", &["scareder", "scaredest"]),
    ("shadowy", &["shadowier", "shadowiest"]),
    ("skilful", &["skilfullest"]),
    ("slippery", &["slipperier", "slipperiest"]),
    ("spare", &["sparest"]),
    ("swinging", &["swingingest"]),
    ("terrible", &["terribler", "terriblest"]),
    ("tired", &["tireder", "tiredest"]),
    ("useful", &["usefullest"]),
    ("valiant", &["valiantest"]),
    ("very", &["verier", "veriest"]),
    ("virtuous", &["virtuousest"]),
    ("wicked", &["wickeder", "wickedest"]),
    ("willing", &["willinger", "willingest"]),
    ("winning", &["winningest"]),
    ("woeful", &["woefullest"]),
    ("wonderful", &["wonderfullest", "wonderfulest"]),
    ("worse", &["worser"]),
    ("wretched", &["wretcheder", "wretchedest"]),
];

/// They only look like `newborn` and `outbound`.
const NO_PARTICIPLE_AT_THE_END: &[&str] = &["profound", "stubborn"];

/// Words whose forms are also a noun, such as `commoner`, or like a noun, such as `modernest`
/// and `modernist`. Others, such as `foreigner`, are only the noun.
const LIKE_A_NOUN: &[&str] = &[
    "common", "direct", "humane", "idle", "little", "loyal", "modern",
];

const COMPARED_ADVERBS: &[&str] = &[
    "bright", "cheap", "clear", "close", "deep", "early", "easy", "fast", "hard", "high", "late",
    "long", "loud", "low", "near", "often", "sharp", "straight", "tight", "wide", "quick",
    "seldom", "slow", "soon",
];

/// Adverbs that Wordnet has besides the adverb that they compare.
pub const COMPARATIVES_OF_ADVERBS: &[&str] = &["oftener"];

const SPELLED_LIKE_NUMBERS: &[&str] = &[
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "twenty",
    "thirty",
    "forty",
    "fifty",
    "sixty",
    "seventy",
    "eighty",
    "ninety",
    "hundred",
    "thousand",
    "million",
    "billion",
    "trillion",
    "zillion",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
    "hundredth",
    "thousandth",
    "millionth",
    "billionth",
    "trillionth",
    "twain",
    "teen",
    "nought",
    "zero",
];

/// `loyaller`, `civiller`. British books have these forms, but all of them have `loyaler` and
/// `civiler` more often.
fn can_double_l(word: &str) -> bool {
    let chars: Vec<char> = word.chars().collect();
    syllables(word) + usize::from(has_hiatus(word)) > 1
        && matches!(chars[..], [.., before, vowel, 'l']
            if is_vowel(vowel) && (!is_vowel(before) || word.ends_with("qual")))
}

pub fn class_of(word: &str) -> Class {
    if word == "cruel" {
        Class::Cruel
    } else if can_double_l(word) {
        Class::Loyal
    } else if ends_in_consonant_y(word) {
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
        Class::Long | Class::Cruel | Class::Loyal => word.to_owned(),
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

/// What the comparison of an adjective depends on, besides its own entry.
pub struct Words<'a> {
    pub wordnet: &'a Wordnet,
    /// Past and participle forms, which do not take `-er`.
    pub participles: &'a HashSet<String>,
}

impl Words<'_> {
    fn is_participle(&self, word: &str) -> bool {
        self.participles.contains(word)
    }

    /// `handmade`, `heartbroken`, but not `stubborn`.
    fn ends_in_participle(&self, word: &str) -> bool {
        if NO_PARTICIPLE_AT_THE_END.contains(&word) {
            return false;
        }
        self.is_participle(word)
            || word.char_indices().skip(3).any(|(i, _)| {
                let (first, last) = word.split_at(i);
                last.len() > 2
                    && self.is_participle(last)
                    && (self.wordnet.nouns.contains_key(first)
                        || self.wordnet.adjectives.contains_key(first))
            })
    }

    fn has_degrees(&self, word: &str, entry: &Entry) -> bool {
        word.len() > 2
            && word.chars().all(|c| c.is_ascii_lowercase())
            && word.contains(|c| is_vowel(c) || c == 'y')
            && !word.ends_with(['a', 'i', 'o', 'u'])
            && !is_roman_numeral(word)
            && entry.lexfiles.iter().any(|f| f == "adj.all")
            && !NOT_COMPARED.contains(&word)
            && !SPELLED_LIKE_NUMBERS.contains(&word)
    }

    /// `big`, `narrow`, `unlucky`.
    fn compares_by_rule(&self, word: &str, entry: &Entry) -> bool {
        if !self.has_degrees(word, entry) {
            return false;
        }
        // The base decides for a word in un-.
        if let Some(base) = word.strip_prefix("un")
            && let Some(entry) = self.wordnet.adjectives.get(base)
        {
            return self.compares_by_rule(base, entry);
        }
        is_short(word)
            && !LONGER_ONLY.iter().any(|ending| word.ends_with(ending))
            && !self.ends_in_participle(word)
            && !self.ends_in_participle(word.strip_prefix("un").unwrap_or(word))
    }
}

/// Endings of words that compare with *more*, however short they are. `IN_BOOKS` has the
/// exceptions.
const LONGER_ONLY: &[&str] = &["ed", "ful", "ing", "less", "most", "ous", "teen", "teenth"];

/// One or two syllables.
fn is_short(word: &str) -> bool {
    // `likely`, `lonesome`
    let silent_e = ["ely", "esome"].iter().any(|ending| {
        word.strip_suffix(ending)
            .is_some_and(|stem| stem.contains(is_vowel) && !stem.ends_with(is_vowel))
    });
    // `playable`, but not `stable`
    let able = ["able", "ible"].iter().any(|ending| {
        word.strip_suffix(ending)
            .is_some_and(|stem| stem.contains(is_vowel))
    });
    // Two vowels of one syllable: `special`, `brilliant`, `liquid`, `squishy`.
    let hiatus = has_hiatus(word)
        && !["cia", "tia", "lliant", "quid", "guid", "quish"]
            .iter()
            .any(|group| word.contains(group));
    syllables(word) + usize::from(hiatus) - usize::from(silent_e) <= 2 && !able
}

/// Wordnet also has unusual ones, such as `ilx` and `ixc`.
fn is_roman_numeral(word: &str) -> bool {
    !matches!(word, "ill" | "civil")
        && word
            .chars()
            .all(|c| matches!(c, 'i' | 'v' | 'x' | 'l' | 'c'))
}

pub fn compare(word: &str, entry: &Entry, words: &Words) -> Comparison {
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
    let mut out = from_listed(word, entry, words.compares_by_rule(word, entry));
    // `foreigner` is a noun, and `selecter` and `socialest` are mistakes for a noun.
    if let Some(class) = out.class
        && syllables(word) > 1
        && !LIKE_A_NOUN.contains(&word)
        && !entry.forms.iter().any(|f| f.ends_with("er"))
    {
        let stem = stem(word, class);
        let is_noun = |ending: &str| words.wordnet.nouns.contains_key(&format!("{stem}{ending}"));
        let comparative = !is_noun("er") && !is_noun("or");
        let superlative = !is_noun("ist");
        if !(comparative && superlative) {
            out.class = None;
            if comparative {
                push_new(&mut out.comparative, format!("{stem}er"));
            }
            if superlative {
                push_new(&mut out.superlative, format!("{stem}est"));
            }
        }
    }
    // `dopey`, `dopier`
    if out.class.is_some()
        && syllables(word) > 1
        && let Some(stem) = word.strip_suffix("ey")
    {
        out.class = None;
        push_new(&mut out.comparative, format!("{stem}ier"));
        push_new(&mut out.superlative, format!("{stem}iest"));
    }
    let in_books = IN_BOOKS.iter().filter(|(w, _)| *w == word);
    for form in in_books.flat_map(|(_, forms)| *forms) {
        if form.ends_with("est") {
            push_new(&mut out.superlative, (*form).to_owned());
        } else {
            push_new(&mut out.comparative, (*form).to_owned());
        }
    }
    out
}

pub fn compare_adverb(word: &str, entry: &Entry, words: &Words) -> Comparison {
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
        "far" => compare("far", entry, words),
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

    fn comparison_of(word: &str, forms: &[&str]) -> Comparison {
        let mut wordnet = Wordnet::default();
        for noun in ["foreigner", "commoner", "selector", "socialist", "hand"] {
            wordnet.nouns.insert(noun.into(), Entry::default());
        }
        for adjective in ["lucky", "careful", "due"] {
            wordnet.adjectives.insert(adjective.into(), entry(&[]));
        }
        let participles = ["bent", "made", "born"].map(String::from).into();
        let words = Words {
            wordnet: &wordnet,
            participles: &participles,
        };
        compare(word, &entry(forms), &words)
    }

    #[test]
    fn comparison() {
        let class = |word: &str, forms: &[&str]| comparison_of(word, forms).class;
        assert_eq!(class("slow", &[]), Some(Class::Long));
        assert_eq!(class("large", &[]), Some(Class::Large));
        assert_eq!(class("happy", &["happier", "happiest"]), Some(Class::Happy));
        assert_eq!(class("big", &["bigger", "biggest"]), Some(Class::Big));
        for word in [
            "narrow", "sincere", "obscure", "solid", "stubborn", "wrong", "ill", "likely",
            "lonesome", "stable", "squishy",
        ] {
            assert!(class(word, &[]).is_some(), "{word}");
        }
        for word in [
            "bent",
            "handmade",
            "expensive",
            "careful",
            "tired",
            "willing",
            "playable",
            "sixteen",
            "xiv",
        ] {
            assert_eq!(class(word, &[]), None, "{word}");
        }
        let forms = |word: &str| {
            let found = comparison_of(word, &[]);
            [found.comparative, found.superlative].concat()
        };
        assert_eq!(forms("dopey"), ["dopier", "dopiest"]);
        assert_eq!(forms("winning"), ["winningest"]);
        assert_eq!(forms("tired"), ["tireder", "tiredest"]);
    }

    #[test]
    fn comparison_with_un() {
        assert_eq!(comparison_of("unlucky", &[]).class, Some(Class::Happy));
        assert_eq!(comparison_of("uncareful", &[]).class, None);
        assert_eq!(comparison_of("undue", &[]).class, None);
    }

    #[test]
    fn comparison_of_words_in_l() {
        assert_eq!(comparison_of("cruel", &[]).class, Some(Class::Cruel));
        assert_eq!(comparison_of("equal", &[]).class, Some(Class::Loyal));
        assert_eq!(comparison_of("loyal", &[]).class, Some(Class::Loyal));
        assert_eq!(comparison_of("frail", &[]).class, Some(Class::Long));
    }

    #[test]
    fn a_noun_is_not_a_comparative() {
        let foreign = comparison_of("foreign", &[]);
        assert_eq!(
            (foreign.class, foreign.superlative),
            (None, vec!["foreignest".to_owned()])
        );
        assert_eq!(comparison_of("select", &[]).comparative, [""; 0]);
        assert_eq!(comparison_of("social", &[]).superlative, [""; 0]);
        assert_eq!(comparison_of("common", &[]).class, Some(Class::Long));
    }

    #[test]
    fn roman_numerals() {
        for word in ["iii", "xiv", "lxxxviii", "ixc"] {
            assert!(is_roman_numeral(word), "{word}");
        }
        for word in ["ill", "mild", "civil", "vivid"] {
            assert!(!is_roman_numeral(word), "{word}");
        }
    }

    #[test]
    fn suppletive() {
        let good = comparison_of("good", &["best", "better"]);
        assert_eq!(
            (good.class, good.comparative, good.superlative),
            (None, vec!["better".to_owned()], vec!["best".to_owned()])
        );
    }
}
