//! Words of Wordnet that are only a misspelling of another word with the same sense.
//!
//! Wordnet also lists real variants, such as `advertize` and `connexion`, and regional
//! spellings. Those stay. The words here are in no dictionary, or only as a mistake, and Google
//! Books has them far less often than the right word.

use crate::data::{Pos, Wordnet};

pub const MISSPELLINGS: &[(&str, &str)] = &[
    ("cannister", "canister"),
    ("cetchup", "ketchup"),
    ("collapsable", "collapsible"),
    ("comeupance", "comeuppance"),
    ("corundom", "corundum"),
    ("curvey", "curvy"),
    ("deodourant", "deodorant"),
    ("dependance", "dependence"),
    ("disfunction", "dysfunction"),
    ("dolourous", "dolorous"),
    ("glamourous", "glamorous"),
    ("hinderance", "hindrance"),
    ("humourous", "humorous"),
    ("hydraulicly", "hydraulically"),
    ("improvize", "improvise"),
    ("incontestible", "incontestable"),
    ("informercial", "infomercial"),
    ("irridentism", "irredentism"),
    ("irridentist", "irredentist"),
    ("lense", "lens"),
    ("licenced", "licensed"),
    ("malodourous", "malodorous"),
    ("manoeuver", "manoeuvre"),
    ("mocassin", "moccasin"),
    ("negociate", "negotiate"),
    ("pallette", "palette"),
    ("pollenate", "pollinate"),
    ("pollenation", "pollination"),
    ("publically", "publicly"),
    ("rachet", "ratchet"),
    ("renegociate", "renegotiate"),
    ("sanatarium", "sanatorium"),
    ("spoilation", "spoliation"),
    ("undecideable", "undecidable"),
    ("unglamourous", "unglamorous"),
    ("unlicenced", "unlicensed"),
    ("vapourous", "vaporous"),
];

fn is_misspelled(pos: Pos, lemma: &str) -> bool {
    // The noun is right, but the verb is *license* everywhere.
    (pos == Pos::Verb && lemma == "licence")
        || lemma
            .split([' ', '-'])
            .any(|word| MISSPELLINGS.iter().any(|(wrong, _)| *wrong == word))
}

/// Takes the entries out and returns them.
pub fn remove(wordnet: &mut Wordnet) -> Vec<String> {
    let mut removed = Vec::new();
    for pos in Pos::ALL {
        wordnet.lexicon_mut(pos).retain(|lemma, _| {
            let keep = !is_misspelled(pos, lemma);
            if !keep {
                removed.push(lemma.clone());
            }
            keep
        });
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn misspelled_words_and_phrases() {
        for lemma in ["publically", "ratchet and rachet", "zoom-lense"] {
            assert!(is_misspelled(Pos::Noun, lemma), "{lemma}");
        }
        for lemma in ["publicly", "advertize", "lens"] {
            assert!(!is_misspelled(Pos::Noun, lemma), "{lemma}");
        }
    }
}
