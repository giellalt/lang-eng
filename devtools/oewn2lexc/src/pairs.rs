//! Finds words that are one word in two regional spellings: `colourless` and
//! `colorless`, `sulphate` and `sulfate`.
//!
//! Two entries are a pair if one turns into the other by the patterns below and
//! the data lists both as members of the same synset.

use std::collections::HashSet;

use crate::data::Lexicon;

/// Which of the two spellings is confined to its region.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Split {
    /// `colour` and `color`.
    Both,
    /// `artefact`; `artifact` is used everywhere.
    International,
    /// `ax`; `axe` is used everywhere.
    Us,
    /// Both are used everywhere: `aeon` and `eon`.
    Neither,
}

impl Split {
    pub fn confines_us(self) -> bool {
        matches!(self, Split::Both | Split::Us)
    }

    pub fn confines_international(self) -> bool {
        matches!(self, Split::Both | Split::International)
    }

    /// Of a pair that differs in two ways, such as `manoeuvre` and `maneuver`.
    fn and(self, other: Split) -> Split {
        match (
            self.confines_international() || other.confines_international(),
            self.confines_us() || other.confines_us(),
        ) {
            (true, true) => Split::Both,
            (true, false) => Split::International,
            (false, true) => Split::Us,
            (false, false) => Split::Neither,
        }
    }
}

struct Pattern {
    international: &'static str,
    us: &'static str,
    split: Split,
    /// What the word must have right before or after the pattern, if not empty.
    before: &'static [&'static str],
    after: &'static [&'static str],
    /// International spellings, or parts of them, that split differently.
    except: &'static [(&'static str, Split)],
}

const fn pattern(international: &'static str, us: &'static str, split: Split) -> Pattern {
    Pattern {
        international,
        us,
        split,
        before: &[],
        after: &[],
        except: &[],
    }
}

/// Endings before which British spelling doubles an `l` that American does not.
const AFTER_LL: &[&str] = &["ed", "ing", "er", "or", "ist", "ous", "en"];

const PATTERNS: &[Pattern] = &[
    Pattern {
        except: &[
            // British spelling has -or- before these Latin suffixes too.
            ("colouration", Split::International),
            ("deodour", Split::International),
            ("dolourous", Split::International),
            ("glamourous", Split::International),
            ("glamouri", Split::International),
            ("humouris", Split::International),
            ("humourous", Split::International),
            ("odouris", Split::International),
            ("odourous", Split::International),
            ("rigourous", Split::International),
            ("vapouri", Split::International),
            ("gourmand", Split::Neither),
        ],
        ..pattern("our", "or", Split::Both)
    },
    Pattern {
        before: &["b", "c", "d", "h", "k", "l", "m", "n", "p", "t", "v"],
        except: &[
            ("accoutrement", Split::Us),
            ("timbre", Split::Neither),
            ("tussore", Split::Neither),
        ],
        ..pattern("re", "er", Split::Both)
    },
    Pattern {
        except: &[
            ("naesthet", Split::Both),
            ("raesthet", Split::Both),
            // American English writes these with ae too.
            ("aesthet", Split::Us),
            ("aestiv", Split::Us),
            ("althaea", Split::Us),
            ("archae", Split::Us),
            ("caesar", Split::Us),
            ("polychaete", Split::Us),
            ("praetor", Split::Us),
            ("spiraea", Split::Us),
            // The rest of the world writes these with e too.
            ("chamaeleon", Split::International),
            ("chimaera", Split::International),
            ("cyclopaed", Split::International),
            ("daemon", Split::Neither),
            ("hyaena", Split::International),
            ("mediaeval", Split::International),
            ("praesidium", Split::International),
            ("primaeval", Split::International),
            ("spelaeolog", Split::International),
            // Names, and words whose spelling does not depend on the region.
            ("aegis", Split::Neither),
            ("aeoli", Split::Neither),
            ("aphaere", Split::Neither),
            ("aramaea", Split::Neither),
            ("chaldaea", Split::Neither),
            ("galilaea", Split::Neither),
            ("linnaea", Split::Neither),
            ("mandaea", Split::Neither),
            ("manichaea", Split::Neither),
            ("taenia", Split::Neither),
            ("aeon", Split::Neither),
            ("aether", Split::Neither),
            ("athenaeum", Split::Neither),
            ("graeco", Split::Neither),
            ("paean", Split::Neither),
            ("palaestra", Split::Neither),
        ],
        ..pattern("ae", "e", Split::Both)
    },
    Pattern {
        except: &[
            ("amoeb", Split::Us),
            ("asafoetida", Split::Us),
            ("coelom", Split::Us),
            ("monoecious", Split::Us),
            ("oenolog", Split::Us),
            ("oenophile", Split::Us),
            ("coenobi", Split::International),
            ("foet", Split::International),
            ("homoeo", Split::International),
            ("oecumen", Split::International),
            ("poenology", Split::International),
            ("boehmen", Split::Neither),
            ("coele", Split::Neither),
            ("hypoesthesia", Split::Neither),
            ("encephalon", Split::Neither),
            ("chloroethylene", Split::Neither),
        ],
        ..pattern("oe", "e", Split::Both)
    },
    pattern("sulph", "sulf", Split::Both),
    Pattern {
        after: AFTER_LL,
        except: &[
            ("caroller", Split::Both),
            ("camellia", Split::Neither),
            ("gospeller", Split::Both),
            ("tranquillity", Split::Us),
        ],
        ..pattern("ll", "l", Split::Both)
    },
    Pattern {
        before: &["defe", "offe", "prete", "lice"],
        except: &[("licenced", Split::International)],
        ..pattern("nce", "nse", Split::Both)
    },
    Pattern {
        before: &[
            "anal", "catal", "paral", "breathal", "hydrol", "electrol", "dial",
        ],
        after: &["e", "ing", "able"],
        ..pattern("ys", "yz", Split::Both)
    },
    Pattern {
        before: &["gra"],
        ..pattern("mme", "m", Split::International)
    },
    Pattern {
        before: &["m", "sm", "c"],
        after: &["d", "t"],
        ..pattern("oul", "ol", Split::Both)
    },
    pattern("plough", "plow", Split::Both),
    Pattern {
        except: &[("greylag", Split::Us)],
        ..pattern("grey", "gray", Split::Both)
    },
    pattern("sceptic", "skeptic", Split::Both),
    pattern("meagre", "meager", Split::Both),
    pattern("mollusc", "mollusk", Split::Both),
    Pattern {
        before: &["", " ", "-"],
        after: &["y", "ily", "iness"],
        ..pattern("cos", "coz", Split::Both)
    },
    Pattern {
        after: &["", "-", " "],
        except: &[("deluxe", Split::Neither)],
        ..pattern("axe", "ax", Split::Us)
    },
    pattern("kidnapp", "kidnap", Split::Us),
    pattern("worshipp", "worship", Split::Us),
    pattern("clarinett", "clarinet", Split::Both),
    pattern("carburett", "carburet", Split::Both),
    pattern("garrott", "garrot", Split::Both),
    pattern("focuss", "focus", Split::International),
    pattern("biass", "bias", Split::International),
    pattern("waggon", "wagon", Split::International),
    Pattern {
        before: &["conne", "defle", "infle", "refle"],
        ..pattern("xion", "ction", Split::International)
    },
    // American English doubles these, against the usual direction.
    pattern("appal", "appall", Split::Both),
    pattern("distil", "distill", Split::Both),
    pattern("enrol", "enroll", Split::Both),
    pattern("enthral", "enthrall", Split::Both),
    pattern("fulfil", "fulfill", Split::Both),
    pattern("instalment", "installment", Split::Both),
    pattern("instil", "instill", Split::Both),
    pattern("skilful", "skillful", Split::Both),
    pattern("thraldom", "thralldom", Split::Both),
    pattern("wilful", "willful", Split::Both),
    // Irregular pairs.
    pattern("aerofoil", "airfoil", Split::Both),
    pattern("aeroplane", "airplane", Split::Both),
    // American English has both `catalog` and `catalogue`.
    pattern("ogue", "og", Split::Us),
    pattern("ageing", "aging", Split::Both),
    pattern("aluminium", "aluminum", Split::Both),
    pattern("artefact", "artifact", Split::International),
    pattern("callipe", "calipe", Split::Both),
    pattern("callisthenic", "calisthenic", Split::Both),
    pattern("cataloguer", "cataloger", Split::Us),
    pattern("centred", "centered", Split::Both),
    pattern("centring", "centering", Split::Both),
    pattern("chequebook", "checkbook", Split::Both),
    pattern("chequer", "checker", Split::Both),
    pattern("chilli", "chili", Split::Both),
    pattern("crenell", "crenel", Split::Us),
    pattern("cypher", "cipher", Split::International),
    pattern("draughtsm", "draftsm", Split::International),
    pattern("draughtswom", "draftswom", Split::International),
    pattern("draught", "draft", Split::Both),
    pattern("enquir", "inquir", Split::International),
    pattern("furore", "furor", Split::Both),
    pattern("instal", "install", Split::International),
    pattern("jewellery", "jewelry", Split::Both),
    pattern("kerb", "curb", Split::International),
    pattern("mitred", "mitered", Split::Both),
    pattern("metalli", "metali", Split::Us),
    pattern("moustache", "mustache", Split::Us),
    pattern("omelette", "omelet", Split::Us),
    pattern("pedlar", "peddler", Split::International),
    pattern("phoney", "phony", Split::International),
    pattern("pyjama", "pajama", Split::Both),
    pattern("sceptred", "sceptered", Split::Both),
    pattern("storey", "story", Split::Both),
    pattern("syphon", "siphon", Split::International),
    pattern("titbit", "tidbit", Split::International),
    pattern("tyre", "tire", Split::Both),
    pattern("woolly", "wooly", Split::Us),
    pattern("yoghurt", "yogurt", Split::International),
];

/// The ways to turn international spelling into American at one place.
fn respellings(word: &str) -> Vec<(String, Split)> {
    let lower = word.to_lowercase();
    if lower.len() != word.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for p in PATTERNS {
        for (at, found) in lower.match_indices(p.international) {
            let (before, after) = (&lower[..at], &lower[at + found.len()..]);
            let fits = |options: &[&str], test: &dyn Fn(&str) -> bool| {
                options.is_empty() || options.iter().any(|o| test(o))
            };
            if !fits(p.before, &|o| {
                if o.is_empty() {
                    before.is_empty()
                } else {
                    before.ends_with(o)
                }
            }) || !fits(p.after, &|o| {
                if o.is_empty() {
                    after.is_empty()
                } else {
                    after.starts_with(o)
                }
            }) {
                continue;
            }
            let split = p
                .except
                .iter()
                .find(|(part, _)| lower.contains(part))
                .map_or(p.split, |(_, split)| *split);
            let rest = &word[at + found.len()..];
            let capital = word[at..].starts_with(char::is_uppercase);
            let us = if capital {
                let mut letters = p.us.chars();
                letters
                    .next()
                    .map(|c| c.to_ascii_uppercase())
                    .into_iter()
                    .chain(letters)
                    .collect()
            } else {
                p.us.to_owned()
            };
            out.push((format!("{}{us}{rest}", &word[..at]), split));
        }
    }
    out
}

pub struct Pair {
    pub international: String,
    pub us: String,
    pub split: Split,
}

/// All pairs in one part of speech. Words may differ at up to three places.
pub fn find(lexicon: &Lexicon) -> Vec<Pair> {
    let mut pairs = Vec::new();
    for (lemma, entry) in lexicon {
        let mut seen = HashSet::from([lemma.clone()]);
        let mut frontier = vec![(lemma.clone(), Split::Neither)];
        for _ in 0..3 {
            let mut next = Vec::new();
            for (word, so_far) in frontier {
                for (us, split) in respellings(&word) {
                    if !seen.insert(us.clone()) {
                        continue;
                    }
                    let split = so_far.and(split);
                    if let Some(other) = lexicon.get(&us)
                        && other.synsets.iter().any(|s| entry.synsets.contains(s))
                    {
                        pairs.push(Pair {
                            international: lemma.clone(),
                            us: us.clone(),
                            split,
                        });
                    }
                    next.push((us, split));
                }
            }
            frontier = next;
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(international: &str, us: &str) -> Option<Split> {
        respellings(international)
            .into_iter()
            .find(|(w, _)| w == us)
            .map(|(_, s)| s)
    }

    #[test]
    fn respells() {
        assert_eq!(split("colourless", "colorless"), Some(Split::Both));
        assert_eq!(split("humourous", "humorous"), Some(Split::International));
        assert_eq!(split("fibreglass", "fiberglass"), Some(Split::Both));
        assert_eq!(split("traveller", "traveler"), Some(Split::Both));
        assert_eq!(split("Labour", "Labor"), Some(Split::Both));
        assert_eq!(split("battle-axe", "battle-ax"), Some(Split::Us));
        assert_eq!(split("Oedipal", "Edipal"), Some(Split::Both));
        assert_eq!(split("premiere", "premieer"), None);
        assert_eq!(split("chlorophyll", "chlorophyl"), None);
        assert_eq!(split("ecosystem", "ecozystem"), None);
    }
}
