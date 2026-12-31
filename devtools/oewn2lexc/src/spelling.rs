//! Spelling facts shared by the inflection modules.

pub fn is_vowel(c: char) -> bool {
    matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')
}

/// Two vowels in a row that belong to different syllables: `giant`, `joyous`, `fluid`.
pub fn has_hiatus(word: &str) -> bool {
    let rest = word.get(1..).unwrap_or("");
    [
        "ia", "io", "iu", "oey", "oya", "uent", "uey", "uid", "uish", "ueish", "yey", "yi", "yo",
    ]
    .iter()
    .any(|v| rest.contains(v))
}

/// Vowel groups, not counting a silent final e.
pub fn syllables(word: &str) -> usize {
    let chars: Vec<char> = word.chars().collect();
    let vowel_at = |i: usize| is_vowel(chars[i]) || (matches!(chars[i], 'y' | 'Y') && i > 0);
    let mut groups = 0;
    let mut inside = false;
    for i in 0..chars.len() {
        let vowel = vowel_at(i);
        groups += usize::from(vowel && !inside);
        inside = vowel;
    }
    let n = chars.len();
    let silent_e = n > 2
        && chars[n - 1] == 'e'
        && !vowel_at(n - 2)
        && !(chars[n - 2] == 'l' && !vowel_at(n - 3));
    if silent_e && groups > 1 {
        groups - 1
    } else {
        groups
    }
}

/// `y` after a consonant, or in `-quy`.
pub fn ends_in_consonant_y(word: &str) -> bool {
    let Some(rest) = word.strip_suffix('y') else {
        return false;
    };
    rest.ends_with("qu")
        || rest
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphabetic() && !is_vowel(c))
}

/// One syllable ending in a single vowel and a consonant that doubles.
pub fn is_doubling_monosyllable(word: &str) -> bool {
    let chars: Vec<char> = word.chars().collect();
    let n = chars.len();
    n >= 3
        && syllables(word) == 1
        && matches!(
            chars[n - 1],
            'b' | 'd' | 'f' | 'g' | 'k' | 'l' | 'm' | 'n' | 'p' | 'r' | 't' | 'v' | 'z'
        )
        && (is_vowel(chars[n - 2]) || chars[n - 2] == 'y')
        && (!is_vowel(chars[n - 3]) || (n >= 4 && chars[n - 3] == 'u' && chars[n - 4] == 'q'))
}

pub fn last_char(word: &str) -> char {
    word.chars().next_back().unwrap_or(' ')
}

/// Splits off the part after the last space or hyphen.
pub fn split_last(word: &str) -> (&str, &str) {
    match word.rfind([' ', '-']) {
        Some(i) => word.split_at(i + 1),
        None => ("", word),
    }
}

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, ' ' | '%' | '0' | '!' | ';' | ':' | '<' | '>' | '#' | '"') {
            out.push('%');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_syllables() {
        for (word, n) in [
            ("big", 1),
            ("large", 1),
            ("simple", 2),
            ("happy", 2),
            ("free", 1),
            ("year", 1),
        ] {
            assert_eq!(syllables(word), n, "{word}");
        }
    }

    #[test]
    fn doubles() {
        for word in ["stop", "blog", "quit", "slim"] {
            assert!(is_doubling_monosyllable(word), "{word}");
        }
        for word in ["cook", "box", "open", "bake", "go", "up"] {
            assert!(!is_doubling_monosyllable(word), "{word}");
        }
    }

    #[test]
    fn escapes() {
        assert_eq!(escape("take off"), "take% off");
        assert_eq!(escape("10-k"), "1%0-k");
    }
}
