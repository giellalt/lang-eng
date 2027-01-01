//! Makes the list of typing slips: common words with one slip of a finger on a QWERTY keyboard.

use std::collections::HashSet;
use std::error::Error;
use std::path::Path;

use crate::speller::Speller;

/// The keys around each letter.
const NEIGHBOURS: [(char, &str); 26] = [
    ('a', "qwsz"),
    ('b', "vghn"),
    ('c', "xdfv"),
    ('d', "serfcx"),
    ('e', "wsdr"),
    ('f', "drtgvc"),
    ('g', "ftyhbv"),
    ('h', "gyujnb"),
    ('i', "ujko"),
    ('j', "huikmn"),
    ('k', "jiolm"),
    ('l', "kop"),
    ('m', "njk"),
    ('n', "bhjm"),
    ('o', "iklp"),
    ('p', "ol"),
    ('q', "wa"),
    ('r', "edft"),
    ('s', "awedxz"),
    ('t', "rfgy"),
    ('u', "yhji"),
    ('v', "cfgb"),
    ('w', "qase"),
    ('x', "zsdc"),
    ('y', "tghu"),
    ('z', "asx"),
];

/// The words that can have a slip, by their place in the list of all words by frequency. Half of
/// the slips are in common words, and half in the others.
const COMMON: usize = 2_000;
const MIDDLE: usize = 15_000;

const SEED: u64 = 20_270_101;

#[derive(Clone, Copy)]
enum Slip {
    Replaced,
    Added,
    LeftOut,
    Twice,
    Swapped,
}

impl Slip {
    const ALL: [Self; 5] = [
        Self::Replaced,
        Self::Added,
        Self::LeftOut,
        Self::Twice,
        Self::Swapped,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Replaced => "the key beside it",
            Self::Added => "a key beside it, too",
            Self::LeftOut => "left out",
            Self::Twice => "typed twice",
            Self::Swapped => "swapped",
        }
    }

    /// The word with this slip at a letter.
    fn make(self, word: &str, at: usize, random: &mut Random) -> Option<String> {
        let mut letters: Vec<char> = word.chars().collect();
        let (_, keys) = NEIGHBOURS.iter().find(|(key, _)| *key == letters[at])?;
        let key = keys.chars().nth(random.below(keys.len()))?;
        match self {
            Self::Replaced => letters[at] = key,
            Self::Added => letters.insert(at + random.below(2), key),
            Self::LeftOut => drop(letters.remove(at)),
            Self::Twice => letters.insert(at, letters[at]),
            Self::Swapped if at + 1 < letters.len() => letters.swap(at, at + 1),
            Self::Swapped => return None,
        }
        Some(letters.into_iter().collect())
    }
}

/// SplitMix64. The same seed always gives the same list.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % limit as u64) as usize
    }
}

/// The words of four letters or more in a file with a word and its counts on each line, the most
/// frequent first.
fn words(path: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut words = Vec::new();
    for line in text.lines() {
        let mut fields = line.split('\t');
        let word = fields.next().unwrap_or_default();
        let count: u64 = fields.map(str::parse::<u64>).sum::<Result<_, _>>()?;
        if word.len() >= 4 && word.bytes().all(|byte| byte.is_ascii_lowercase()) {
            words.push((count, word.to_owned()));
        }
    }
    words.sort_by(|a, b| b.cmp(a));
    Ok(words.into_iter().map(|(_, word)| word).collect())
}

/// Prints the list. All spellers must know the word, and none the slip.
pub fn print(count: usize, counts: &Path, spellers: &[Speller]) -> Result<(), Box<dyn Error>> {
    let words = words(counts)?;
    let mut random = Random(SEED);
    let mut candidates = Vec::new();
    let mut seen = HashSet::new();
    // Many slips are words, so there are more candidates than necessary.
    for number in 0..count * 2 {
        let slip = Slip::ALL[number % Slip::ALL.len()];
        let word = if (number / Slip::ALL.len()).is_multiple_of(2) {
            &words[random.below(COMMON)]
        } else {
            &words[COMMON + random.below(MIDDLE - COMMON)]
        };
        let at = random.below(word.len());
        if let Some(wrong) = slip.make(word, at, &mut random)
            && wrong != *word
            && seen.insert(wrong.clone())
        {
            candidates.push((slip, wrong, word));
        }
    }
    let mut usable = vec![true; candidates.len()];
    for speller in spellers {
        let wrong: Vec<&str> = candidates
            .iter()
            .map(|(_, wrong, _)| wrong.as_str())
            .collect();
        let right: Vec<&str> = candidates.iter().map(|(.., word)| word.as_str()).collect();
        let answers = speller.ask(&wrong)?.into_iter().zip(speller.ask(&right)?);
        for (usable, (wrong, right)) in usable.iter_mut().zip(answers) {
            *usable &= !wrong.is_correct && right.is_correct;
        }
    }
    let mut lines = Vec::new();
    for slip in Slip::ALL {
        let of_this = candidates
            .iter()
            .zip(&usable)
            .filter(|((kind, ..), usable)| **usable && kind.name() == slip.name())
            .take(count / Slip::ALL.len());
        lines.extend(
            of_this.map(|((_, wrong, word), _)| format!("{wrong}\t{word}\t{}", slip.name())),
        );
    }
    lines.sort();
    print!("{HEAD}");
    println!("{}", lines.join("\n"));
    Ok(())
}

const HEAD: &str = "\
# Slips of a finger on a QWERTY keyboard, as slip TAB word TAB what happened to one letter.
# devtools/speller-score made this list with --make-slips, from a fixed seed. It is not for
# tuning word by word. Every fifth line is held back, as in typos.tsv.
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_are_mutual() {
        for (key, around) in NEIGHBOURS {
            for other in around.chars() {
                let (_, back) = NEIGHBOURS.iter().find(|(k, _)| *k == other).unwrap();
                assert!(back.contains(key), "{key} {other}");
            }
        }
    }

    #[test]
    fn slips() {
        let random = &mut Random(SEED);
        let make = |slip: Slip, random: &mut Random| slip.make("pony", 1, random).unwrap();
        assert_eq!(make(Slip::LeftOut, random), "pny");
        assert_eq!(make(Slip::Twice, random), "poony");
        assert_eq!(make(Slip::Swapped, random), "pnoy");
        assert!(["piny", "pkny", "plny", "ppny"].contains(&make(Slip::Replaced, random).as_str()));
        assert_eq!(make(Slip::Added, random).len(), 5);
        assert_eq!(Slip::Swapped.make("pony", 3, random), None);
    }
}
