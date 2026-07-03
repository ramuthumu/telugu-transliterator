use wasm_bindgen::prelude::*;

// Typing convention (ITRANS-style):
//  - Type mostly in lowercase.
//  - Double a vowel to make it long: a->aa, i->ii, u->uu (or use capital A/I/U/E/O as shorthand).
//  - Retroflex consonants use capitals: T, D, N, L  (dental: t, d, n, l)
//  - M = anusvara (ం), H = visarga (ః)
//  - R is treated the same as r (ర) — no separate vocalic-r support yet.

const CONSONANTS: &[(&str, &str)] = &[
    ("chh", "ఛ"),
    ("kh", "ఖ"),
    ("gh", "ఘ"),
    ("ch", "చ"),
    ("jh", "ఝ"),
    ("J", "ఞ"), // nya - explicit, since "ny" is usually meant as n+y (న్య)
    ("Th", "ఠ"),
    ("Dh", "ఢ"),
    ("th", "థ"),
    ("dh", "ధ"),
    ("ph", "ఫ"),
    ("bh", "భ"),
    ("Sh", "ష"),
    ("sh", "శ"),
    ("k", "క"),
    ("g", "గ"),
    ("T", "ట"),
    ("D", "డ"),
    ("N", "ణ"),
    ("t", "త"),
    ("d", "ద"),
    ("n", "న"),
    ("p", "ప"),
    ("b", "బ"),
    ("m", "మ"),
    ("y", "య"),
    ("r", "ర"),
    ("R", "ర"),
    ("l", "ల"),
    ("v", "వ"),
    ("w", "వ"),
    ("s", "స"),
    ("h", "హ"),
    ("L", "ళ"),
    ("j", "జ"),
    ("x", "క్స"),
    ("z", "జ"),
    ("f", "ఫ"),
];

const VOWEL_SIGNS: &[(&str, &str)] = &[
    ("aa", "ా"),
    ("ii", "ీ"),
    ("uu", "ూ"),
    ("ai", "ై"),
    ("au", "ౌ"),
    ("A", "ా"),
    ("I", "ీ"),
    ("U", "ూ"),
    ("E", "ే"),
    ("O", "ో"),
    ("e", "ె"),
    ("i", "ి"),
    ("u", "ు"),
    ("o", "ొ"),
    ("a", ""),
];

const INDEP_VOWELS: &[(&str, &str)] = &[
    ("aa", "ఆ"),
    ("ii", "ఈ"),
    ("uu", "ఊ"),
    ("ai", "ఐ"),
    ("au", "ఔ"),
    ("A", "ఆ"),
    ("I", "ఈ"),
    ("U", "ఊ"),
    ("E", "ఏ"),
    ("O", "ఓ"),
    ("e", "ఎ"),
    ("i", "ఇ"),
    ("u", "ఉ"),
    ("o", "ఒ"),
    ("a", "అ"),
];

fn match_longest<'a>(s: &str, table: &'a [(&str, &str)]) -> Option<(&'a str, &'a str)> {
    table
        .iter()
        .filter(|(pat, _)| s.starts_with(pat))
        .max_by_key(|(pat, _)| pat.len())
        .map(|(p, t)| (*p, *t))
}

#[wasm_bindgen]
pub fn transliterate(input: &str) -> String {
    let mut result = String::new();
    let mut rest = input;

    while !rest.is_empty() {
        if rest.starts_with('M') {
            result.push('ం');
            rest = &rest[1..];
            continue;
        }
        if rest.starts_with('H') {
            result.push('ః');
            rest = &rest[1..];
            continue;
        }

        if let Some((pat, tel)) = match_longest(rest, CONSONANTS) {
            rest = &rest[pat.len()..];
            if let Some((vpat, vtel)) = match_longest(rest, VOWEL_SIGNS) {
                rest = &rest[vpat.len()..];
                result.push_str(tel);
                result.push_str(vtel);
            } else {
                // No vowel follows: half-form consonant (either a conjunct
                // continues, or the word ends on a bare consonant).
                result.push_str(tel);
                result.push('\u{0C4D}'); // virama (్)
            }
            continue;
        }

        if let Some((pat, tel)) = match_longest(rest, INDEP_VOWELS) {
            rest = &rest[pat.len()..];
            result.push_str(tel);
            continue;
        }

        // Passthrough: spaces, punctuation, digits, or anything unrecognized.
        let ch = rest.chars().next().unwrap();
        result.push(ch);
        rest = &rest[ch.len_utf8()..];
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_words() {
        assert_eq!(transliterate("namaste"), "నమస్తె");
        assert_eq!(transliterate("namastE"), "నమస్తే");
        assert_eq!(transliterate("telugu"), "తెలుగు");
        assert_eq!(transliterate("kriShNa"), "క్రిష్ణ");
        assert_eq!(transliterate("amma"), "అమ్మ");
    }
}
