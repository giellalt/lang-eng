//! Puts one known mistake into a correct sentence.

use std::collections::HashMap;
use std::ops::Range;

use crate::corpus::hash;
use crate::stream::Word;

/// A correct sentence and its words.
pub struct Sentence {
    pub text: String,
    pub words: Vec<Word>,
}

/// A wrong text, the correct one, and the place of the mistake in the wrong one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mistake {
    pub wrong: String,
    pub right: String,
    pub span: Range<usize>,
}

impl Sentence {
    /// The sentence with other text in place of a part of it.
    fn with(&self, part: Range<usize>, text: &str) -> Mistake {
        let mut wrong = self.text.clone();
        wrong.replace_range(part.clone(), text);
        Mistake {
            wrong,
            right: self.text.clone(),
            span: part.start..part.start + text.len(),
        }
    }

    /// The sentence with a different word at this place.
    fn with_word(&self, index: usize, word: &str) -> Mistake {
        let old = &self.words[index];
        self.with(old.span.clone(), &like(&old.form, word))
    }

    fn word(&self, index: isize) -> Option<&Word> {
        self.words.get(usize::try_from(index).ok()?)
    }
}

/// The word with a capital if the other one has one.
fn like(model: &str, word: &str) -> String {
    let mut out = word.to_owned();
    if model.starts_with(char::is_uppercase)
        && model != "I"
        && let Some(first) = word.chars().next()
    {
        out.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
    }
    out
}

/// The forms of the words in the corpus, from their analyses.
#[derive(Default)]
pub struct Forms(HashMap<(String, &'static str), String>);

/// The forms that a mistake can need, by their tags.
const KEYS: [(&str, &[&str]); 7] = [
    ("sg", &["N", "Sg", "Nom"]),
    ("pl", &["N", "Pl", "Nom"]),
    ("inf", &["V", "Inf"]),
    ("sg3", &["V", "Prs", "Sg3"]),
    ("prt", &["V", "Prt"]),
    ("prf", &["V", "PrfPrc"]),
    ("ing", &["V", "PrsPrc"]),
];

impl Forms {
    pub fn new(sentences: &[Sentence]) -> Self {
        let mut forms = HashMap::new();
        for word in sentences.iter().flat_map(|sentence| &sentence.words) {
            if !word.form.bytes().all(|b| b.is_ascii_lowercase()) {
                continue;
            }
            for reading in &word.readings {
                for (key, tags) in KEYS {
                    if reading.has(tags) && !reading.has(&["Prop"]) && !reading.has(&["ABBR"]) {
                        let name = (reading.lemma.clone(), key);
                        forms.entry(name).or_insert_with(|| word.form.clone());
                    }
                }
            }
        }
        // A base form is its lemma, so it need not be in the corpus.
        Self(forms)
    }

    /// Whether the verb has one form for two uses: put, read, cut.
    fn same(&self, word: &Word, one: &'static str, other: &'static str) -> bool {
        let form = |key| self.0.get(&(word.lemma().to_owned(), key));
        form(other).is_some()
            && form(other).is_some_and(|f| Some(f) == form(one) || f == word.lemma())
    }

    /// The form of the word, if it is not the form that it has now.
    fn other(&self, word: &Word, key: &'static str) -> Option<&str> {
        let lemma = word.lemma();
        let form = match self.0.get(&(lemma.to_owned(), key)) {
            Some(form) => form,
            None if key == "inf" || key == "sg" => {
                &self
                    .0
                    .get_key_value(&(lemma.to_owned(), "sg3"))
                    .or_else(|| self.0.get_key_value(&(lemma.to_owned(), "pl")))?
                    .0
                    .0
            }
            None => return None,
        };
        (!form.eq_ignore_ascii_case(&word.form)).then_some(form)
    }
}

type Make = fn(&Sentence, &Forms) -> Vec<Mistake>;

/// One kind of mistake, and the error that the checker must report for it.
pub struct Kind {
    pub name: &'static str,
    pub id: &'static str,
    pub make: Make,
}

pub const KINDS: &[Kind] = &[
    Kind {
        name: "were / where",
        id: "word-were-where",
        make: |s, _| swap(s, &[("were", "where"), ("where", "were")]),
    },
    Kind {
        name: "their / there / they're",
        id: "word-their-there",
        make: |s, _| {
            swap(
                s,
                &[
                    ("their", "there"),
                    ("their", "they're"),
                    ("there", "their"),
                    ("there", "they're"),
                    ("they're", "their"),
                    ("they're", "there"),
                ],
            )
        },
    },
    Kind {
        name: "your / you're",
        id: "word-your-youre",
        make: |s, _| swap(s, &[("your", "you're"), ("you're", "your")]),
    },
    Kind {
        name: "its / it's",
        id: "word-its-its",
        make: |s, _| swap(s, &[("its", "it's"), ("it's", "its")]),
    },
    Kind {
        name: "whose / who's",
        id: "word-whose-whos",
        make: |s, _| swap(s, &[("whose", "who's"), ("who's", "whose")]),
    },
    Kind {
        name: "who / whom",
        id: "word-who-whom",
        make: |s, _| swap(s, &[("who", "whom"), ("whom", "who")]),
    },
    Kind {
        name: "then / than",
        id: "word-then-than",
        make: |s, _| swap(s, &[("then", "than"), ("than", "then")]),
    },
    Kind {
        name: "to / too",
        id: "word-to-too",
        make: |s, _| swap(s, &[("to", "too"), ("too", "to")]),
    },
    Kind {
        name: "of / off",
        id: "word-of-off",
        make: |s, _| swap(s, &[("of", "off"), ("off", "of")]),
    },
    Kind {
        name: "lose / loose",
        id: "word-lose-loose",
        make: |s, _| swap(s, &[("lose", "loose"), ("loose", "lose")]),
    },
    Kind {
        name: "affect / effect",
        id: "word-affect-effect",
        make: |s, _| {
            swap(
                s,
                &[
                    ("affect", "effect"),
                    ("effect", "affect"),
                    ("affects", "effects"),
                    ("effects", "affects"),
                    ("affected", "effected"),
                ],
            )
        },
    },
    Kind {
        name: "accept / except",
        id: "word-accept-except",
        make: |s, _| {
            swap(
                s,
                &[
                    ("accept", "except"),
                    ("except", "accept"),
                    ("accepted", "excepted"),
                ],
            )
        },
    },
    Kind {
        name: "quiet / quite",
        id: "word-quiet-quite",
        make: |s, _| swap(s, &[("quiet", "quite"), ("quite", "quiet")]),
    },
    Kind {
        name: "passed / past",
        id: "word-passed-past",
        make: |s, _| swap(s, &[("passed", "past"), ("past", "passed")]),
    },
    Kind {
        name: "whether / weather",
        id: "word-whether-weather",
        make: |s, _| swap(s, &[("whether", "weather"), ("weather", "whether")]),
    },
    Kind {
        name: "lead / led",
        id: "word-lead-led",
        make: |s, _| swap(s, &[("led", "lead"), ("lead", "led")]),
    },
    Kind {
        name: "advice / advise",
        id: "word-advice-advise",
        make: |s, _| swap(s, &[("advice", "advise"), ("advise", "advice")]),
    },
    Kind {
        name: "could of",
        id: "word-could-of",
        make: could_of,
    },
    Kind {
        name: "be, have, do with the subject",
        id: "agreement-verb",
        make: |s, _| auxiliary(s),
    },
    Kind {
        name: "other verbs with the subject",
        id: "agreement-verb",
        make: main_verb,
    },
    Kind {
        name: "two subjects with and",
        id: "agreement-verb",
        make: |s, _| two_subjects(s),
    },
    Kind {
        name: "determiner with the noun",
        id: "agreement-noun",
        make: determiner,
    },
    Kind {
        name: "a, much, many with the noun",
        id: "mass-noun",
        make: mass_noun,
    },
    Kind {
        name: "a / an",
        id: "article-a-an",
        make: |s, _| swap(s, &[("a", "an"), ("an", "a")]),
    },
    Kind {
        name: "verb after can, must",
        id: "verb-after-modal",
        make: after_modal,
    },
    Kind {
        name: "verb after to",
        id: "verb-after-to",
        make: after_to,
    },
    Kind {
        name: "verb after have",
        id: "verb-after-have",
        make: after_have,
    },
    Kind {
        name: "verb after be",
        id: "verb-after-be",
        make: after_be,
    },
    Kind {
        name: "verb after do, did",
        id: "verb-after-do",
        make: after_do,
    },
    Kind {
        name: "I seen, he done",
        id: "verb-past",
        make: past,
    },
    Kind {
        name: "I knowed, she teached",
        id: "verb-past",
        make: |s, _| regular_past(s),
    },
    Kind {
        name: "informations, furnitures",
        id: "plural-of-mass-noun",
        make: |s, _| mass_plural(s),
    },
    Kind {
        name: "the same word twice",
        id: "word-twice",
        make: |s, _| twice(s),
    },
    Kind {
        name: "I / me, he / him",
        id: "pronoun-case",
        make: |s, _| pronoun_case(s),
    },
    Kind {
        name: "more better",
        id: "comparison-twice",
        make: |s, _| comparison(s),
    },
    Kind {
        name: "less / fewer",
        id: "less-fewer",
        make: |s, _| swap(s, &[("fewer", "less")]),
    },
    Kind {
        name: "dont, cant",
        id: "no-apostrophe",
        make: |s, _| no_apostrophe(s),
    },
    Kind {
        name: "space before a mark",
        id: "space-before-mark",
        make: |s, _| space_before(s),
    },
    Kind {
        name: "no space after a mark",
        id: "no-space-after-mark",
        make: |s, _| space_after(s),
    },
    Kind {
        name: "two spaces",
        id: "two-spaces",
        make: |s, _| two_spaces(s),
    },
    Kind {
        name: "small letter at the start",
        id: "capital-at-start",
        make: |s, _| small_start(s),
    },
    Kind {
        name: "do not as don't, it is as it's",
        id: "formal-contraction",
        make: |s, _| informal(s, &SHORT_FORMS),
    },
    Kind {
        name: "he has gone as he's gone",
        id: "formal-contraction",
        make: |s, _| short_have(s),
    },
    Kind {
        name: "gonna, gotta, ain't, 'cause",
        id: "formal-informal-form",
        make: |s, _| informal(s, &SPOKEN_FORMS),
    },
    Kind {
        name: "guys, cops, yeah, asap",
        id: "formal-word",
        make: |s, _| informal(s, &INFORMAL_WORDS),
    },
    Kind {
        name: "!!, ??, ?!",
        id: "formal-punctuation",
        make: |s, _| more_marks(s),
    },
];

/// One item of a list. The same item for the same sentence, each time.
fn pick<T>(sentence: &Sentence, items: Vec<T>) -> Vec<T> {
    let length = items.len().max(1) as u64;
    let index = (hash(&sentence.text) / 7 % length) as usize;
    items.into_iter().skip(index).take(1).collect()
}

fn swap(sentence: &Sentence, pairs: &[(&str, &str)]) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        for (from, to) in pairs {
            if word.is_form(&[from]) {
                out.push(sentence.with_word(index, to));
            }
        }
    }
    out
}

fn could_of(sentence: &Sentence, _: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, pair) in sentence.words.windows(2).enumerate() {
        let [modal, have] = pair else { continue };
        if modal.is_form(&["could", "would", "should", "might", "must"])
            && have.is_form(&["have"])
            && sentence
                .words
                .get(index + 2)
                .is_some_and(|next| next.can_be(&["PrfPrc"]) || next.can_be(&["Adv"]))
        {
            out.push(sentence.with_word(index + 1, "of"));
        }
    }
    out
}

const NUMBER_PAIRS: [(&str, &str); 7] = [
    ("is", "are"),
    ("was", "were"),
    ("has", "have"),
    ("does", "do"),
    ("doesn't", "don't"),
    ("isn't", "aren't"),
    ("wasn't", "weren't"),
];

/// The subject can make the other form correct too: "if I were", "you", "the crew are".
fn has_sure_subject(sentence: &Sentence, index: usize) -> bool {
    let word = &sentence.words[index];
    !sentence.words[..index].iter().any(|w| {
        w.is_form(&[
            "if", "wish", "though", "you", "I", "or", "nor", "none", "either", "neither",
        ])
    }) && word.is(&["V", "Ind"])
}

fn auxiliary(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        if !has_sure_subject(sentence, index) {
            continue;
        }
        for (one, many) in NUMBER_PAIRS {
            if word.is_form(&[one]) {
                out.push(sentence.with_word(index, many));
            } else if word.is_form(&[many]) {
                out.push(sentence.with_word(index, one));
            }
        }
    }
    pick(sentence, out)
}

const AUXILIARIES: [&str; 3] = ["be", "have", "do"];

fn main_verb(sentence: &Sentence, forms: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        if !word.is(&["V", "Ind", "Prs"])
            || word.can_be(&["Mod"])
            || AUXILIARIES.contains(&word.lemma())
            || !has_sure_subject(sentence, index)
        {
            continue;
        }
        let key = if word.is(&["Sg3"]) { "inf" } else { "sg3" };
        // "He put it" is correct: the past has the form of the infinitive.
        let is_past = key == "inf" && forms.same(word, "inf", "prt");
        if let Some(form) = forms.other(word, key).filter(|_| !is_past) {
            out.push(sentence.with_word(index, form));
        }
    }
    pick(sentence, out)
}

fn determiner(sentence: &Sentence, forms: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        let is_one = word.is_form(&["a", "an", "this", "that", "each", "every", "another", "one"]);
        let is_many = word.is_form(&[
            "these", "those", "many", "several", "few", "both", "two", "three", "four",
        ]);
        if !(is_one || is_many) || !word.is(&["Det"]) && !word.is(&["Num"]) {
            continue;
        }
        // The noun is after the determiner and its adjectives.
        let mut at = index + 1;
        while sentence.words.get(at).is_some_and(|w| w.is(&["A"])) {
            at += 1;
        }
        let Some(noun) = sentence.words.get(at) else {
            continue;
        };
        let is_last = sentence
            .words
            .get(at + 1)
            .is_none_or(|next| !next.can_be(&["N"]) && !next.can_be(&["A"]));
        if !is_last {
            continue;
        }
        if is_one && noun.is(&["N", "Sg", "Nom"]) && !noun.can_be(&["Prop"]) {
            out.extend(
                forms
                    .other(noun, "pl")
                    .map(|form| sentence.with_word(at, form)),
            );
        }
        if is_many && noun.is(&["N", "Pl", "Nom"]) && !noun.can_be(&["Prop"]) {
            out.extend(
                forms
                    .other(noun, "sg")
                    .map(|form| sentence.with_word(at, form)),
            );
        }
        if noun.is(&["N"]) {
            for (one, many) in [("this", "these"), ("that", "those")] {
                if word.is_form(&[one]) {
                    out.push(sentence.with_word(index, many));
                } else if word.is_form(&[many]) {
                    out.push(sentence.with_word(index, one));
                }
            }
        }
    }
    pick(sentence, out)
}

const MASS_NOUNS: [&str; 16] = [
    "information",
    "advice",
    "equipment",
    "furniture",
    "luggage",
    "baggage",
    "homework",
    "knowledge",
    "software",
    "hardware",
    "traffic",
    "machinery",
    "progress",
    "evidence",
    "money",
    "research",
];

/// "Many information", "an information". Not the plural "informations": the speller has it.
fn mass_noun(sentence: &Sentence, _: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        if !word.is_form(&MASS_NOUNS) {
            continue;
        }
        let is_last = sentence
            .words
            .get(index + 1)
            .is_none_or(|next| !next.can_be(&["N"]));
        let Some(before) = sentence.word(index as isize - 1).filter(|_| is_last) else {
            continue;
        };
        if before.is_form(&["much"]) {
            out.push(sentence.with_word(index - 1, "many"));
        } else if before.is_form(&["some", "any", "more"]) {
            let vowel = word.form.starts_with(['i', 'a', 'e', 'o', 'u']);
            out.push(sentence.with_word(index - 1, if vowel { "an" } else { "a" }));
        } else if before.can_be(&["V"]) || before.is(&["Pr"]) {
            let vowel = word.form.starts_with(['i', 'a', 'e', 'o', 'u']);
            let article = if vowel { "an " } else { "a " };
            let mut mistake = sentence.with(word.span.start..word.span.start, article);
            mistake.span.end += word.form.len();
            out.push(mistake);
        }
    }
    pick(sentence, out)
}

/// The word after this one, if there is no more than an adverb between them.
fn next_verb(sentence: &Sentence, index: usize) -> Option<usize> {
    let mut at = index + 1;
    while sentence
        .words
        .get(at)
        .is_some_and(|w| w.is_form(&["not", "never", "also", "always", "only"]))
    {
        at += 1;
    }
    (at < sentence.words.len()).then_some(at)
}

fn wrong_forms(
    sentence: &Sentence,
    forms: &Forms,
    at: usize,
    keys: &[&'static str],
) -> Vec<Mistake> {
    let word = &sentence.words[at];
    let other = keys.iter().filter_map(|key| forms.other(word, key));
    // A form that is also the correct one is no mistake.
    other.map(|form| sentence.with_word(at, form)).collect()
}

fn after_modal(sentence: &Sentence, forms: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        if !word.is(&["Mod"])
            || word.lemma().contains(' ')
            || word.is_form(&["need", "dare", "ought", "used", "has", "have", "had"])
        {
            continue;
        }
        if let Some(at) =
            next_verb(sentence, index).filter(|&at| sentence.words[at].is(&["V", "Inf"]))
        {
            out.extend(wrong_forms(sentence, forms, at, &["sg3", "prt"]));
            let mut mistake = sentence.with(
                sentence.words[at].span.start..sentence.words[at].span.start,
                "to ",
            );
            mistake.span.end += sentence.words[at].form.len();
            out.push(mistake);
        }
    }
    pick(sentence, out)
}

fn after_to(sentence: &Sentence, forms: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        if word.is(&["IM"])
            && sentence
                .words
                .get(index + 1)
                .is_some_and(|w| w.is(&["V", "Inf"]))
        {
            out.extend(wrong_forms(sentence, forms, index + 1, &["sg3", "prt"]));
        }
    }
    pick(sentence, out)
}

fn after_have(sentence: &Sentence, forms: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        if word.lemma() != "have" || !word.is(&["Aux"]) {
            continue;
        }
        if let Some(at) =
            next_verb(sentence, index).filter(|&at| sentence.words[at].is(&["V", "PrfPrc"]))
        {
            out.extend(wrong_forms(sentence, forms, at, &["prt", "inf"]));
        }
    }
    pick(sentence, out)
}

fn after_be(sentence: &Sentence, forms: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        if word.lemma() != "be" || !word.is(&["Aux"]) {
            continue;
        }
        let Some(at) = next_verb(sentence, index) else {
            continue;
        };
        if sentence.words[at].is(&["V", "PrsPrc"]) || sentence.words[at].is(&["V", "PrfPrc"]) {
            let mut wrong = wrong_forms(sentence, forms, at, &["prt", "inf"]);
            // "Is moved" for "is moving" is correct.
            wrong.retain(|mistake| {
                let form = mistake.wrong[mistake.span.clone()].to_lowercase();
                forms.0.get(&(sentence.words[at].lemma().to_owned(), "prf")) != Some(&form)
            });
            out.extend(wrong);
        }
    }
    pick(sentence, out)
}

fn after_do(sentence: &Sentence, forms: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        if word.lemma() != "do" || !word.is(&["Aux"]) {
            continue;
        }
        let mut at = next_verb(sentence, index);
        if let Some(subject) = at.filter(|&at| sentence.words[at].is(&["Pron", "Pers"])) {
            at = Some(subject + 1).filter(|&at| at < sentence.words.len());
        }
        if let Some(at) = at.filter(|&at| sentence.words[at].is(&["V", "Inf"])) {
            out.extend(wrong_forms(sentence, forms, at, &["prt", "sg3"]));
        }
    }
    pick(sentence, out)
}

fn twice(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for pair in sentence.words.windows(2) {
        let [word, next] = pair else { continue };
        if word.form.bytes().all(|b| b.is_ascii_alphabetic())
            && !next.form.eq_ignore_ascii_case(&word.form)
        {
            let twice = format!("{} {}", word.form, word.form.to_lowercase());
            out.push(sentence.with(
                word.span.clone(),
                if word.form == "I" { "I I" } else { &twice },
            ));
        }
    }
    pick(sentence, out)
}

const CASES: [(&str, &str); 5] = [
    ("I", "me"),
    ("he", "him"),
    ("she", "her"),
    ("we", "us"),
    ("they", "them"),
];

fn pronoun_case(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        let before = sentence.word(index as isize - 1);
        for (subject, object) in CASES {
            let is_first = index == 0 && word.form.starts_with(char::is_uppercase);
            if is_first
                && word.is_form(&[subject])
                && sentence.words.get(1).is_some_and(|w| w.is(&["V", "Ind"]))
            {
                out.push(sentence.with(word.span.clone(), &like("He", object)));
            }
            if word.is_form(&[object])
                && word.is(&["Pron", "Acc"])
                && before.is_some_and(|w| w.is(&["Pr"]))
            {
                out.push(sentence.with_word(index, subject));
            }
        }
    }
    pick(sentence, out)
}

fn comparison(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for word in &sentence.words {
        for (tag, extra) in [("Comp", "more "), ("Superl", "most ")] {
            if word.is(&["A", tag])
                && word
                    .form
                    .ends_with(if tag == "Comp" { "er" } else { "est" })
            {
                let mut mistake = sentence.with(word.span.start..word.span.start, extra);
                mistake.span.end += word.form.len();
                out.push(mistake);
            }
        }
    }
    pick(sentence, out)
}

fn no_apostrophe(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        let is_not = word.form.ends_with("n't") || word.form.ends_with("n’t");
        let is_other = word.is_form(&[
            "I'm", "I've", "you've", "they've", "we've", "that's", "there's", "what's",
        ]);
        // "Wont" and "cant" are words too, but nobody writes them any more.
        if is_not || is_other {
            out.push(sentence.with_word(index, &word.form.replace(['\'', '’'], "")));
        }
    }
    pick(sentence, out)
}

fn space_before(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate().skip(1) {
        let is_joined = sentence.words[index - 1].span.end == word.span.start;
        if is_joined && [",", ".", "?", "!", ";", ":"].contains(&word.form.as_str()) {
            out.push(sentence.with(word.span.clone(), &format!(" {}", word.form)));
        }
    }
    pick(sentence, out)
}

fn space_after(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for pair in sentence.words.windows(2) {
        let [mark, next] = pair else { continue };
        let is_apart = next.span.start == mark.span.end + 1;
        if is_apart && [",", ";", ":"].contains(&mark.form.as_str()) {
            let mut mistake = sentence.with(mark.span.end..next.span.start, "");
            mistake.span = mark.span.start..mark.span.end + next.form.len();
            out.push(mistake);
        }
    }
    pick(sentence, out)
}

fn two_spaces(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for pair in sentence.words.windows(2) {
        let [word, next] = pair else { continue };
        if next.span.start == word.span.end + 1 {
            out.push(sentence.with(word.span.end..next.span.start, "  "));
        }
    }
    pick(sentence, out)
}

/// A sentence with a small letter after a different sentence, in the same paragraph.
fn small_start(sentence: &Sentence) -> Vec<Mistake> {
    let Some(first) = sentence.words.first() else {
        return Vec::new();
    };
    let is_word = first.form.is_ascii()
        && first.form.len() > 1
        && first.form[1..].bytes().all(|b| b.is_ascii_lowercase());
    if !is_word || first.can_be(&["Prop"]) {
        return Vec::new();
    }
    let before = "We did not know that. ";
    let right = format!("{before}{}", sentence.text);
    let place = before.len()..before.len() + 1;
    let mut wrong = right.clone();
    wrong.replace_range(place.clone(), &right[place.clone()].to_lowercase());
    let span = place.start..place.start + first.form.len();
    vec![Mistake { wrong, right, span }]
}

/// "The pump and the valve is": the verb of two subjects, in the form for one.
fn two_subjects(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        if !word.is(&["V", "Ind"]) || index < 3 {
            continue;
        }
        let before = &sentence.words[..index];
        let is_noun = |w: &Word| w.is(&["N", "Nom"]);
        let is_in_phrase =
            |w: &&Word| w.is(&["N"]) || w.is(&["A"]) || w.is(&["Det"]) || w.is_form(&["and"]);
        let phrase = before.iter().rev().take_while(is_in_phrase).count();
        let phrase = &before[index - phrase..];
        let Some(and) = phrase.iter().rposition(|w| w.is_form(&["and"])) else {
            continue;
        };
        let has_nouns = and > 0 && is_noun(&phrase[and - 1]) && phrase.last().is_some_and(is_noun);
        if !has_nouns || phrase.len() != index {
            continue;
        }
        for (one, many) in NUMBER_PAIRS {
            if word.is_form(&[many]) {
                out.push(sentence.with_word(index, one));
            }
        }
    }
    pick(sentence, out)
}

/// "He seen it", "they been there": the participle for the past.
fn past(sentence: &Sentence, forms: &Forms) -> Vec<Mistake> {
    let mut out = Vec::new();
    for pair in sentence.words.windows(2).enumerate() {
        let (index, [subject, verb]) = pair else {
            continue;
        };
        let is_start = index == 0 || !sentence.words[index - 1].can_be(&["V"]);
        if !is_start || !subject.is(&["Pron", "Pers", "Nom"]) || !verb.is(&["V", "Ind", "Prt"]) {
            continue;
        }
        if let Some(form) = forms.other(verb, "prf").filter(|_| !verb.can_be(&["Mod"])) {
            out.push(sentence.with_word(index + 1, form));
        }
    }
    pick(sentence, out)
}

const REGULAR: [(&str, &str); 24] = [
    ("knew", "knowed"),
    ("threw", "throwed"),
    ("grew", "growed"),
    ("blew", "blowed"),
    ("drew", "drawed"),
    ("caught", "catched"),
    ("taught", "teached"),
    ("bought", "buyed"),
    ("brought", "bringed"),
    ("went", "goed"),
    ("ran", "runned"),
    ("came", "comed"),
    ("took", "taked"),
    ("gave", "gived"),
    ("ate", "eated"),
    ("wrote", "writed"),
    ("broke", "breaked"),
    ("chose", "choosed"),
    ("fell", "falled"),
    ("felt", "feeled"),
    ("found", "finded"),
    ("made", "maked"),
    ("said", "sayed"),
    ("thought", "thinked"),
];

fn regular_past(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        for (right, wrong) in REGULAR {
            if word.is_form(&[right]) && word.is(&["V"]) {
                out.push(sentence.with_word(index, wrong));
            }
        }
    }
    pick(sentence, out)
}

const NO_PLURAL: [(&str, &str); 10] = [
    ("information", "informations"),
    ("equipment", "equipments"),
    ("furniture", "furnitures"),
    ("advice", "advices"),
    ("software", "softwares"),
    ("feedback", "feedbacks"),
    ("luggage", "luggages"),
    ("homework", "homeworks"),
    ("traffic", "traffics"),
    ("knowledge", "knowledges"),
];

fn mass_plural(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, word) in sentence.words.iter().enumerate() {
        // In "software company" the plural is a different mistake.
        let is_last = sentence
            .words
            .get(index + 1)
            .is_none_or(|next| !next.can_be(&["N"]));
        for (right, wrong) in NO_PLURAL {
            if is_last && word.is_form(&[right]) {
                out.push(sentence.with_word(index, wrong));
            }
        }
    }
    pick(sentence, out)
}

/// Formal words, and the short form for them that formal text does not have.
const SHORT_FORMS: [(&str, &str); 34] = [
    ("do not", "don't"),
    ("does not", "doesn't"),
    ("did not", "didn't"),
    ("is not", "isn't"),
    ("are not", "aren't"),
    ("was not", "wasn't"),
    ("were not", "weren't"),
    ("has not", "hasn't"),
    ("have not", "haven't"),
    ("had not", "hadn't"),
    ("cannot", "can't"),
    ("could not", "couldn't"),
    ("will not", "won't"),
    ("would not", "wouldn't"),
    ("should not", "shouldn't"),
    ("must not", "mustn't"),
    ("I am", "I'm"),
    ("you are", "you're"),
    ("we are", "we're"),
    ("they are", "they're"),
    ("he is", "he's"),
    ("she is", "she's"),
    ("it is", "it's"),
    ("there is", "there's"),
    ("that is", "that's"),
    ("I will", "I'll"),
    ("he will", "he'll"),
    ("they will", "they'll"),
    ("I would", "I'd"),
    ("he would", "he'd"),
    ("she would", "she'd"),
    ("they would", "they'd"),
    ("could have", "could've"),
    ("let us", "let's"),
];

const SPOKEN_FORMS: [(&str, &str); 16] = [
    ("going to", "gonna"),
    ("want to", "wanna"),
    ("wants to", "wanna"),
    ("have to", "gotta"),
    ("has to", "gotta"),
    ("could have", "coulda"),
    ("should have", "shoulda"),
    ("would have", "woulda"),
    ("kind of", "kinda"),
    ("sort of", "sorta"),
    ("am not", "ain't"),
    ("is not", "ain't"),
    ("are not", "ain't"),
    ("has not", "ain't"),
    ("because", "'cause"),
    ("until", "'til"),
];

const INFORMAL_WORDS: [(&str, &str); 10] = [
    ("people", "guys"),
    ("police officer", "cop"),
    ("police officers", "cops"),
    ("yes", "yeah"),
    ("as soon as possible", "asap"),
    ("by the way", "btw"),
    ("please", "pls"),
    ("alcohol", "booze"),
    ("anyway", "anyways"),
    ("through", "thru"),
];

/// The words of a text in place of other ones, where no letter is before or after them.
fn informal(sentence: &Sentence, pairs: &[(&str, &str)]) -> Vec<Mistake> {
    let lower = sentence.text.to_lowercase();
    if lower.len() != sentence.text.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (formal, form) in pairs {
        for (at, _) in lower.match_indices(&formal.to_lowercase()) {
            let end = at + formal.len();
            let is_letter = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-');
            let has_letters = is_letter(lower[..at].chars().next_back())
                || is_letter(lower[end..].chars().next());
            // "People" before a noun, and "going to London", are different things.
            let next = sentence.words.iter().find(|word| word.span.start >= end);
            let fits = match *form {
                "gonna" | "wanna" | "gotta" => next.is_some_and(|word| word.is(&["V", "Inf"])),
                "ain't" => next.is_some_and(|word| !word.can_be(&["V"]) || *formal == "has not"),
                "she's" | "he's" | "it's" | "I'd" | "he'd" | "she'd" | "they'd" => next.is_some(),
                _ => true,
            };
            // "People's" has no informal form, and 'cause does not show a capital.
            let is_odd = lower[end..].starts_with(['\'', '’']) || at == 0 && form.starts_with('\'');
            if !has_letters && !is_odd && fits {
                out.push(sentence.with(at..end, &like(&sentence.text[at..end], form)));
            }
        }
    }
    pick(sentence, out)
}

/// "He has gone" as "he's gone", and "he had gone" as "he'd gone": "have" must be the auxiliary.
fn short_have(sentence: &Sentence) -> Vec<Mistake> {
    let mut out = Vec::new();
    for (index, pair) in sentence.words.windows(2).enumerate() {
        let [subject, have] = pair else { continue };
        let end = match have.form.as_str() {
            "has" => "'s",
            "had" => "'d",
            "have" => "'ve",
            _ => continue,
        };
        let is_before_verb = sentence
            .words
            .get(index + 2)
            .is_some_and(|next| next.is(&["V", "PrfPrc"]));
        if is_before_verb && subject.is(&["Pron", "Pers", "Nom"]) {
            let short = format!("{}{end}", subject.form);
            out.push(sentence.with(subject.span.start..have.span.end, &short));
        }
    }
    pick(sentence, out)
}

fn more_marks(sentence: &Sentence) -> Vec<Mistake> {
    let Some(last) = sentence
        .words
        .last()
        .filter(|word| word.is_form(&["!", "?"]))
    else {
        return Vec::new();
    };
    let marks = match (last.form.as_str(), hash(&sentence.text) % 3) {
        ("!", 0) => "!!!",
        ("!", _) => "!!",
        (_, 0) => "??",
        (_, 1) => "?!",
        _ => "???",
    };
    vec![sentence.with(last.span.clone(), marks)]
}
