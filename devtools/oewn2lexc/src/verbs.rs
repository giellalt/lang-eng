//! English verb inflection. The data lists irregular forms without saying which
//! is the past tense and which the participle, and lists nothing when the past
//! equals the base form (`cost`), so both are decided here.

use crate::area::Area;
use crate::data::{Entry, Lexicon, push_new};
use crate::spelling::{
    ends_in_consonant_y, has_hiatus, is_doubling_monosyllable, last_char, split_last, syllables,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Walk,
    Pass,
    Bake,
    Agree,
    Carry,
    Stop,
    Whiz,
}

impl Class {
    pub fn lexicon(self) -> &'static str {
        match self {
            Class::Walk => "V_WALK",
            Class::Pass => "V_PASS",
            Class::Bake => "V_BAKE",
            Class::Agree => "V_AGREE",
            Class::Carry => "V_CARRY",
            Class::Stop => "V_STOP",
            Class::Whiz => "V_WHIZ",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Form {
    pub text: String,
    pub area: Option<Area>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Paradigm<T = Form> {
    pub sg3: Vec<T>,
    pub past: Vec<T>,
    pub participle: Vec<T>,
    pub ing: Vec<T>,
}

pub struct Regular {
    pub class: Class,
    pub sg3: String,
    pub past: String,
    pub ing: String,
}

/// Past and participle equal the base form.
const INVARIANT: &[&str] = &[
    "beset",
    "burst",
    "cast",
    "clear-cut",
    "crosscut",
    "cut",
    "hit",
    "hurt",
    "inset",
    "let",
    "miscast",
    "misread",
    "offset",
    "overcast",
    "overspread",
    "proofread",
    "put",
    "read",
    "recast",
    "reset",
    "roughcast",
    "sandcast",
    "set",
    "shed",
    "shut",
    "sight-read",
    "sightread",
    "slit",
    "split",
    "spread",
    "sublet",
    "thrust",
    "typecast",
    "typeset",
    "undercut",
    "underbid",
    "upset",
];

/// Past and participle equal the base form, or take `-ed`.
const INVARIANT_OR_REGULAR: &[&str] = &[
    "bet",
    "broadcast",
    "bust",
    "cost",
    "fit",
    "forecast",
    "input",
    "knit",
    "output",
    "podcast",
    "quit",
    "rebroadcast",
    "refit",
    "rid",
    "simulcast",
    "sweat",
    "telecast",
    "wed",
    "wet",
];

/// The listed form is one of two current forms; the regular one is the other. Some have
/// one form for each meaning: a rope is `wound`, a runner `winded`.
const REGULAR_TOO: &[&str] = &[
    "abide",
    "honey",
    "plead",
    "talc",
    "beseech",
    "bless",
    "burn",
    "clothe",
    "creep",
    "dream",
    "dwell",
    "floodlight",
    "geld",
    "gild",
    "gird",
    "hang",
    "heave",
    "kneel",
    "lean",
    "leap",
    "learn",
    "light",
    "misspell",
    "outshine",
    "reave",
    "reeve",
    "shine",
    "shoe",
    "slink",
    "smell",
    "sneak",
    "speed",
    "spell",
    "spill",
    "spoil",
    "spotlight",
    "stave",
    "unclothe",
    "undergird",
    "unlearn",
    "upheave",
    "wind",
    "work",
];

/// Regular past; the listed form is a second participle.
const PARTICIPLE_ONLY: &[&str] = &[
    "bestrew",
    "foreshow",
    "gnaw",
    "grave",
    "hew",
    "lade",
    "mow",
    "oversew",
    "prove",
    "resew",
    "rive",
    "rough-hew",
    "saw",
    "sew",
    "shave",
    "shew",
    "show",
    "sow",
    "strew",
    "swell",
    "whipsaw",
];

/// Regular participle; the listed form is a second past.
const PAST_ONLY: &[&str] = &["dive", "skydive"];

/// The listed form is the past; the participle equals the base form.
const PARTICIPLE_IS_BASE: &[&str] = &[
    "become", "come", "outrun", "overcome", "overrun", "rerun", "run",
];

/// Lemma, past forms, participle forms. Verbs that are regular in one of their meanings
/// have both sets: people `lied`, the parts `lay` on the bench.
const DECIDED: &[(&str, &[&str], &[&str])] = &[
    ("bear", &["bore"], &["borne", "born"]),
    ("beat", &["beat"], &["beaten"]),
    ("bed", &["bedded"], &["bedded"]),
    ("beget", &["begot", "begat"], &["begotten"]),
    ("behold", &["beheld"], &["beheld", "beholden"]),
    ("bestride", &["bestrode"], &["bestridden", "bestrid"]),
    ("bid", &["bid", "bade"], &["bid", "bidden"]),
    ("browbeat", &["browbeat"], &["browbeaten"]),
    ("chide", &["chided", "chid"], &["chided", "chidden"]),
    (
        "cleave",
        &["cleaved", "cleft", "clove"],
        &["cleaved", "cleft", "cloven"],
    ),
    ("fly", &["flew", "flied"], &["flown", "flied"]),
    ("forbid", &["forbade", "forbad"], &["forbidden"]),
    ("get", &["got"], &["gotten", "got"]),
    ("lie", &["lay", "lied"], &["lain", "lied"]),
    ("gin", &["ginned"], &["ginned"]),
    ("grip", &["gripped"], &["gripped"]),
    ("overflow", &["overflowed"], &["overflowed"]),
    ("outbid", &["outbid"], &["outbid", "outbidden"]),
    ("overbid", &["overbid"], &["overbid", "overbidden"]),
    ("pen", &["penned"], &["penned"]),
    (
        "retread",
        &["retreaded", "retrod"],
        &["retreaded", "retrodden"],
    ),
    ("ring", &["rang", "ringed"], &["rung", "ringed"]),
    ("shear", &["sheared"], &["sheared", "shorn"]),
    ("shit", &["shat", "shit"], &["shat", "shit"]),
    ("shrive", &["shrived", "shrove"], &["shriven", "shrived"]),
    ("shrink", &["shrank", "shrunk"], &["shrunk", "shrunken"]),
    ("sink", &["sank", "sunk"], &["sunk", "sunken"]),
    ("sled", &["sledded"], &["sledded"]),
    ("slide", &["slid"], &["slid", "slidden"]),
    ("smite", &["smote"], &["smitten"]),
    (
        "spit",
        &["spat", "spit", "spitted"],
        &["spat", "spit", "spitted"],
    ),
    ("strive", &["strove", "strived"], &["striven", "strived"]),
    ("tear", &["tore", "teared"], &["torn", "teared"]),
    ("thrive", &["thrived", "throve"], &["thrived", "thriven"]),
    (
        "tread",
        &["trod", "treaded"],
        &["trodden", "trod", "treaded"],
    ),
    ("unweave", &["unwove"], &["unwoven"]),
    ("weave", &["wove", "weaved"], &["woven", "weaved"]),
];

/// Listed forms that belong to another spelling of the lemma, are archaic, or are wrong.
const IGNORED_FORMS: &[&str] = &[
    "abye",
    "addrest",
    "arcked",
    "arcking",
    "bypast",
    "chevied",
    "chevies",
    "chivvied",
    "chivvies",
    "chivvying",
    "co-ordinate",
    "co-ordinated",
    "co-ordinates",
    "curst",
    "molten",
    "programmes",
    "ski'd",
    "squilgee",
    "swopped",
    "swops",
    "swopping",
    "trameled",
    "tramelled",
    "tramelling",
    "tramels",
    "tranship",
    "transfixt",
    "transhipping",
    "wrought",
];

/// Verbs without listed forms that inflect like the irregular verb they end in.
const LIKE: &[(&str, &str)] = &[
    ("babysit", "sit"),
    ("bobsled", "sled"),
    ("breastfeed", "feed"),
    ("counterstrike", "strike"),
    ("dogsled", "sled"),
    ("finedraw", "draw"),
    ("fingerspell", "spell"),
    ("foreswear", "swear"),
    ("greenlight", "light"),
    ("handbuild", "build"),
    ("handwrite", "write"),
    ("housebreak", "break"),
    ("housekeep", "keep"),
    ("jacklight", "light"),
    ("joyride", "ride"),
    ("misspeak", "speak"),
    ("overeat", "eat"),
    ("overthink", "think"),
    ("rebind", "bind"),
    ("regrow", "grow"),
    ("relearn", "learn"),
    ("resell", "sell"),
    ("reshoot", "shoot"),
    ("sharpshoot", "shoot"),
    ("sightsing", "sing"),
    ("sunburn", "burn"),
    ("troubleshoot", "shoot"),
    ("undergrow", "grow"),
    ("underrun", "run"),
    ("underspend", "spend"),
    ("unlade", "lade"),
    ("unsee", "see"),
];

/// Final stress, so the l doubles in American spelling too.
const FINAL_STRESS_L: &[&str] = &[
    "annul",
    "appal",
    "compel",
    "control",
    "corral",
    "decontrol",
    "dispel",
    "distil",
    "enrol",
    "enthral",
    "excel",
    "expel",
    "extol",
    "fulfil",
    "impel",
    "instal",
    "instil",
    "patrol",
    "propel",
    "rappel",
    "rebel",
    "repel",
];

/// Other verbs where American spelling keeps one consonant beside the listed double.
const SINGLE_CONSONANT_TOO: &[&str] = &[
    "bayonet", "benefit", "bias", "carburet", "combat", "hiccup", "kidnap", "ricochet", "worship",
];

/// Among those, the ones where only America uses the single consonant.
const SINGLE_IS_AMERICAN: &[&str] = &["kidnap", "worship"];

/// America uses the regular form.
const INTERNATIONAL_PASTS: &[&str] = &[
    "burnt", "leant", "learnt", "misspelt", "smelt", "spelt", "spilt", "spoilt", "unlearnt",
];

const ENDS_IN_IE_LIKE_DIE: &[&str] = &[
    "belie", "die", "lie", "overlie", "outvie", "retie", "tie", "underlie", "untie", "vie",
];

pub fn regular(lemma: &str) -> Regular {
    let (_, last) = split_last(lemma);
    let class = if ends_in_consonant_y(lemma) {
        Class::Carry
    } else if is_doubling_monosyllable(last) {
        if last.ends_with('z') {
            Class::Whiz
        } else {
            Class::Stop
        }
    } else {
        regular_undoubled(lemma)
    };
    with_class(lemma, class)
}

fn regular_undoubled(lemma: &str) -> Class {
    if lemma.ends_with("ee")
        || lemma.ends_with("oe")
        || lemma.ends_with("ye")
        || lemma.ends_with("ie")
    {
        Class::Agree
    } else if lemma.ends_with('e') {
        Class::Bake
    } else if ["s", "x", "z", "ch", "sh"]
        .iter()
        .any(|e| lemma.ends_with(e))
        || (lemma.ends_with('o') && !lemma.ends_with("oo") && !lemma.ends_with("io"))
    {
        Class::Pass
    } else {
        Class::Walk
    }
}

fn with_class(lemma: &str, class: Class) -> Regular {
    let cut = &lemma[..lemma.len() - last_char(lemma).len_utf8()];
    let c = last_char(lemma);
    let (sg3, past, ing) = match class {
        Class::Walk => (
            format!("{lemma}s"),
            format!("{lemma}ed"),
            format!("{lemma}ing"),
        ),
        Class::Pass => (
            format!("{lemma}es"),
            format!("{lemma}ed"),
            format!("{lemma}ing"),
        ),
        Class::Bake => (
            format!("{lemma}s"),
            format!("{lemma}d"),
            format!("{cut}ing"),
        ),
        Class::Agree => (
            format!("{lemma}s"),
            format!("{lemma}d"),
            format!("{lemma}ing"),
        ),
        Class::Carry => (
            format!("{cut}ies"),
            format!("{cut}ied"),
            format!("{lemma}ing"),
        ),
        Class::Stop => (
            format!("{lemma}s"),
            format!("{lemma}{c}ed"),
            format!("{lemma}{c}ing"),
        ),
        Class::Whiz => (
            format!("{lemma}{c}es"),
            format!("{lemma}{c}ed"),
            format!("{lemma}{c}ing"),
        ),
    };
    Regular {
        class,
        sg3,
        past,
        ing,
    }
}

/// The class whose forms the entry uses, taking doubling from the listed forms.
pub fn class_of(lemma: &str, verbs: &Lexicon) -> Regular {
    let own = regular(lemma);
    let Some(entry) = verbs.get(lemma) else {
        return own;
    };
    if !matches!(own.class, Class::Walk | Class::Pass) || keeps_single_consonant(lemma, entry) {
        return own;
    }
    let doubled = with_class(lemma, Class::Stop);
    if entry.forms.contains(&doubled.past) || entry.forms.contains(&doubled.ing) {
        if lemma.ends_with(['s', 'z']) && entry.forms.contains(&with_class(lemma, Class::Whiz).sg3)
        {
            return with_class(lemma, Class::Whiz);
        }
        if own.class == Class::Walk {
            return doubled;
        }
    }
    own
}

fn doubling_listed(lemma: &str, entry: &Entry) -> bool {
    let doubled = with_class(lemma, Class::Stop);
    entry.forms.contains(&doubled.past) || entry.forms.contains(&doubled.ing)
}

fn keeps_single_consonant(lemma: &str, entry: &Entry) -> bool {
    doubling_listed(lemma, entry)
        && (SINGLE_CONSONANT_TOO.contains(&lemma) || doubles_l_outside_america(lemma))
}

/// `traveled`, `travelled`.
fn doubles_l_outside_america(lemma: &str) -> bool {
    let two_syllables =
        syllables(lemma) > 1 || has_hiatus(lemma) || matches!(lemma, "duel" | "fuel" | "refuel");
    lemma.ends_with('l') && two_syllables && !FINAL_STRESS_L.contains(&lemma)
}

/// Forms with a doubled consonant that the data does not list. They show the class.
const MISSING_FORMS: &[(&str, &[&str])] = &[
    ("input", &["inputted", "inputting"]),
    ("readmit", &["readmitted", "readmitting"]),
    ("remodel", &["remodelled", "remodelling"]),
    ("resubmit", &["resubmitted", "resubmitting"]),
];

pub fn add_missing_forms(verbs: &mut Lexicon) {
    for (lemma, forms) in MISSING_FORMS {
        if let Some(entry) = verbs.get_mut(*lemma) {
            for form in *forms {
                push_new(&mut entry.forms, (*form).to_owned());
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    Present,
    Past,
    Participle,
}

/// The area of a form of a verb that itself belongs to both.
fn form_area(lemma: &str, form: &str, slot: Slot, doubling_listed: bool) -> Option<Area> {
    if doubling_listed && (doubles_l_outside_america(lemma) || SINGLE_IS_AMERICAN.contains(&lemma))
    {
        let single = with_class(lemma, Class::Walk);
        let doubled = with_class(lemma, Class::Stop);
        if form == single.past || form == single.ing {
            return (lemma != "parallel").then_some(Area::Us);
        }
        if form == doubled.past || form == doubled.ing {
            return doubles_l_outside_america(lemma).then_some(Area::International);
        }
    }
    if INTERNATIONAL_PASTS.contains(&form) {
        return Some(Area::International);
    }
    let american = match slot {
        Slot::Present => false,
        Slot::Past => matches!(
            (lemma, form),
            ("dive" | "skydive", "dove" | "skydove") | ("fit", "fit") | ("spit", "spit")
        ),
        Slot::Participle => matches!(
            (lemma, form),
            ("get", "gotten") | ("fit", "fit") | ("spit", "spit")
        ),
    };
    american.then_some(Area::Us)
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

/// `sang`/`sung`, `began`/`begun`.
fn is_a_u_pair(past: &str, participle: &str) -> bool {
    past.contains('a') && past.replacen('a', "u", 1) == participle
}

fn looks_like_participle(form: &str) -> bool {
    form.ends_with('n') || form.ends_with("ne")
}

/// The regular past of a verb whose paradigm does not have it, with the forms it has
/// instead. `gived` is rightly missing, but `lied` was once lost the same way.
pub fn dropped_regular_past(lemma: &str, verbs: &Lexicon) -> Option<(String, Vec<String>)> {
    let regular = class_of(lemma, verbs).past;
    let p = paradigm(lemma, verbs);
    let kept: Vec<String> = p
        .past
        .into_iter()
        .chain(p.participle)
        .map(|f| f.text)
        .collect();
    (!kept.contains(&regular)).then_some((regular, kept))
}

/// Every form of a verb, except the person forms of `be`.
pub fn paradigm(lemma: &str, verbs: &Lexicon) -> Paradigm {
    let empty = Entry::default();
    let entry = verbs.get(lemma).unwrap_or(&empty);

    if entry.forms.is_empty()
        && !INVARIANT.contains(&lemma)
        && !INVARIANT_OR_REGULAR.contains(&lemma)
    {
        let like = LIKE
            .iter()
            .find(|(l, _)| *l == lemma)
            .map(|(_, base)| *base)
            .or_else(|| {
                let (prefix, last) = split_last(lemma);
                (!prefix.is_empty() && verbs.contains_key(last)).then_some(last)
            });
        if let Some(base) = like {
            let prefix = &lemma[..lemma.len() - base.len()];
            let p = paradigm(base, verbs);
            let add = |forms: Vec<Form>| {
                forms
                    .into_iter()
                    .map(|f| Form {
                        text: format!("{prefix}{}", f.text),
                        area: f.area,
                    })
                    .collect()
            };
            return Paradigm {
                sg3: add(p.sg3),
                past: add(p.past),
                participle: add(p.participle),
                ing: add(p.ing),
            };
        }
    }

    let doubling = doubling_listed(lemma, entry);
    let own = own_forms(lemma, entry, verbs);
    let mark = |forms: Vec<String>, slot: Slot| {
        forms
            .into_iter()
            .map(|text| Form {
                area: form_area(lemma, &text, slot, doubling),
                text,
            })
            .collect()
    };
    Paradigm {
        sg3: mark(own.sg3, Slot::Present),
        past: mark(own.past, Slot::Past),
        participle: mark(own.participle, Slot::Participle),
        ing: mark(own.ing, Slot::Present),
    }
}

fn own_forms(lemma: &str, entry: &Entry, verbs: &Lexicon) -> Paradigm<String> {
    let reg = class_of(lemma, verbs);

    match lemma {
        "be" => {
            return Paradigm {
                sg3: strings(&["is"]),
                past: strings(&["was", "were"]),
                participle: strings(&["been"]),
                ing: strings(&["being"]),
            };
        }
        "have" => {
            return Paradigm {
                sg3: strings(&["has"]),
                past: strings(&["had"]),
                participle: strings(&["had"]),
                ing: strings(&["having"]),
            };
        }
        "do" => {
            return Paradigm {
                sg3: strings(&["does"]),
                past: strings(&["did"]),
                participle: strings(&["done"]),
                ing: strings(&["doing"]),
            };
        }
        _ => {}
    }

    let mut sg3 = vec![reg.sg3.clone()];
    let mut ing = Vec::new();
    let mut pasts: Vec<String> = Vec::new();
    let mut listed_regular_past = false;
    for form in &entry.forms {
        if IGNORED_FORMS.contains(&form.as_str()) || form == lemma {
            continue;
        }
        if form.ends_with("ing") {
            if !form.starts_with(&lemma[..lemma.len().saturating_sub(2)]) {
                continue;
            }
            push_new(&mut ing, form.clone());
        } else if form.ends_with('s') {
            push_new(&mut sg3, form.clone());
        } else {
            listed_regular_past |= *form == reg.past;
            push_new(&mut pasts, form.clone());
        }
    }
    if ENDS_IN_IE_LIKE_DIE.contains(&lemma) {
        ing = vec![format!("{}ying", &lemma[..lemma.len() - 2])];
    } else if lemma == "singe" {
        ing = strings(&["singeing"]);
    } else if ing.is_empty()
        || keeps_single_consonant(lemma, entry)
        || lemma == "taxi"
        || lemma == "stymie"
    {
        ing.retain(|f| *f != reg.ing);
        ing.insert(0, reg.ing.clone());
    }

    let regular_past = vec![reg.past.clone()];
    let both = |forms: Vec<String>| (forms.clone(), forms);
    let with_regular = |forms: &[String]| {
        let mut all = regular_past.clone();
        for f in forms {
            push_new(&mut all, f.clone());
        }
        all
    };
    let (past, participle) =
        if let Some((_, past, participle)) = DECIDED.iter().find(|(l, ..)| *l == lemma) {
            (strings(past), strings(participle))
        } else if INVARIANT.contains(&lemma) {
            both(vec![lemma.to_owned()])
        } else if INVARIANT_OR_REGULAR.contains(&lemma) {
            both(vec![
                lemma.to_owned(),
                pasts.first().cloned().unwrap_or(reg.past.clone()),
            ])
        } else if PARTICIPLE_ONLY.contains(&lemma) {
            (regular_past.clone(), with_regular(&pasts))
        } else if PAST_ONLY.contains(&lemma) {
            (with_regular(&pasts), regular_past.clone())
        } else if PARTICIPLE_IS_BASE.contains(&lemma) {
            (pasts, vec![lemma.to_owned()])
        } else if REGULAR_TOO.contains(&lemma) || keeps_single_consonant(lemma, entry) {
            both(with_regular(&pasts))
        } else {
            match pasts.as_slice() {
                [] => both(regular_past),
                [one] => both(vec![one.clone()]),
                [a, b] if is_a_u_pair(a, b) => (vec![a.clone()], vec![b.clone()]),
                [a, b] if looks_like_participle(b) && !looks_like_participle(a) => {
                    (vec![a.clone()], vec![b.clone()])
                }
                [a, b] if looks_like_participle(a) && !looks_like_participle(b) => {
                    (vec![b.clone()], vec![a.clone()])
                }
                _ if listed_regular_past => both(regular_past),
                _ => panic!(
                    "{lemma}: cannot tell past from participle in {pasts:?}; add it to DECIDED"
                ),
            }
        };
    Paradigm {
        sg3,
        past,
        participle,
        ing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(lemma: &str, forms: &[&str], expected: [&[&str]; 4]) {
        let mut verbs = Lexicon::new();
        for base in ["sit", "rot"] {
            let forms = if base == "sit" {
                vec!["sat", "sitting"]
            } else {
                vec!["rotted", "rotting"]
            };
            verbs.insert(
                base.into(),
                Entry {
                    forms: strings(&forms),
                    ..Entry::default()
                },
            );
        }
        verbs.insert(
            lemma.into(),
            Entry {
                forms: strings(forms),
                ..Entry::default()
            },
        );
        let p = paradigm(lemma, &verbs);
        let text = |forms: Vec<Form>| forms.into_iter().map(|f| f.text).collect::<Vec<_>>();
        assert_eq!(
            [text(p.sg3), text(p.past), text(p.participle), text(p.ing)],
            expected.map(strings),
            "{lemma}"
        );
    }

    #[test]
    fn regular_verbs() {
        check(
            "walk",
            &[],
            [&["walks"], &["walked"], &["walked"], &["walking"]],
        );
        check(
            "flush",
            &[],
            [&["flushes"], &["flushed"], &["flushed"], &["flushing"]],
        );
        check(
            "bake",
            &[],
            [&["bakes"], &["baked"], &["baked"], &["baking"]],
        );
        check(
            "carry",
            &["carried"],
            [&["carries"], &["carried"], &["carried"], &["carrying"]],
        );
        check(
            "blog",
            &[],
            [&["blogs"], &["blogged"], &["blogged"], &["blogging"]],
        );
        check(
            "veto",
            &[],
            [&["vetoes"], &["vetoed"], &["vetoed"], &["vetoing"]],
        );
        check(
            "agree",
            &[],
            [&["agrees"], &["agreed"], &["agreed"], &["agreeing"]],
        );
    }

    #[test]
    fn areas_of_forms() {
        let us = Some(Area::Us);
        let international = Some(Area::International);
        for (lemma, form, slot, doubling, area) in [
            ("travel", "traveled", Slot::Past, true, us),
            ("travel", "travelling", Slot::Present, true, international),
            ("worship", "worshiped", Slot::Past, true, us),
            ("worship", "worshipped", Slot::Past, true, None),
            ("control", "controlled", Slot::Past, true, None),
            ("retell", "retold", Slot::Past, false, None),
            ("learn", "learnt", Slot::Past, false, international),
            ("learn", "learned", Slot::Past, false, None),
            ("get", "gotten", Slot::Participle, false, us),
        ] {
            assert_eq!(form_area(lemma, form, slot, doubling), area, "{form}");
        }
    }

    #[test]
    fn irregular_verbs() {
        check(
            "give",
            &["gave", "given"],
            [&["gives"], &["gave"], &["given"], &["giving"]],
        );
        check(
            "take",
            &["taken", "took"],
            [&["takes"], &["took"], &["taken"], &["taking"]],
        );
        check(
            "begin",
            &["began", "beginning", "begun"],
            [&["begins"], &["began"], &["begun"], &["beginning"]],
        );
        check(
            "make",
            &["made"],
            [&["makes"], &["made"], &["made"], &["making"]],
        );
        check(
            "occur",
            &["occurred", "occurring"],
            [&["occurs"], &["occurred"], &["occurred"], &["occurring"]],
        );
        check(
            "set",
            &["setting"],
            [&["sets"], &["set"], &["set"], &["setting"]],
        );
        check(
            "cost",
            &[],
            [
                &["costs"],
                &["cost", "costed"],
                &["cost", "costed"],
                &["costing"],
            ],
        );
        check(
            "cut",
            &["cutting"],
            [&["cuts"], &["cut"], &["cut"], &["cutting"]],
        );
        check(
            "wind",
            &["wound"],
            [
                &["winds"],
                &["winded", "wound"],
                &["winded", "wound"],
                &["winding"],
            ],
        );
        check(
            "retread",
            &[],
            [
                &["retreads"],
                &["retreaded", "retrod"],
                &["retreaded", "retrodden"],
                &["retreading"],
            ],
        );
        check(
            "run",
            &["ran", "running"],
            [&["runs"], &["ran"], &["run"], &["running"]],
        );
        check(
            "lie",
            &["lain", "lay", "lying"],
            [&["lies"], &["lay", "lied"], &["lain", "lied"], &["lying"]],
        );
        check(
            "quiz",
            &["quizzed", "quizzes", "quizzing"],
            [&["quizzes"], &["quizzed"], &["quizzed"], &["quizzing"]],
        );
        check(
            "travel",
            &["travelled", "travelling"],
            [
                &["travels"],
                &["traveled", "travelled"],
                &["traveled", "travelled"],
                &["traveling", "travelling"],
            ],
        );
        check(
            "babysit",
            &[],
            [&["babysits"], &["babysat"], &["babysat"], &["babysitting"]],
        );
        check(
            "dry-rot",
            &[],
            [
                &["dry-rots"],
                &["dry-rotted"],
                &["dry-rotted"],
                &["dry-rotting"],
            ],
        );
    }
}
