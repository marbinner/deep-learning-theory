//! Words: how a text is cut into them, and how closely a word that was typed matches a word
//! that was written.

/// A letter in lower case and without its accent, as one or two letters: what two spellings
/// of a name have in common.
fn fold(c: char, out: &mut String) {
    let plain = match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'ç' | 'ć' | 'č' => "c",
        'ď' | 'đ' => "d",
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => "e",
        'ğ' => "g",
        'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ı' => "i",
        'ł' => "l",
        'ñ' | 'ń' | 'ň' => "n",
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => "o",
        'ř' => "r",
        'ś' | 'š' | 'ş' => "s",
        'ť' | 'ţ' => "t",
        'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => "u",
        'ý' | 'ÿ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        'ß' => "ss",
        'æ' => "ae",
        'œ' => "oe",
        _ => {
            out.push(c);
            return;
        }
    };
    out.push_str(plain);
}

/// A word of a text: where it stands, in bytes, and how it is compared.
#[derive(Debug, PartialEq)]
pub struct Word {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

/// The words of a text, in lower case and without accents. A word is a run of letters and
/// digits. An apostrophe inside a word is passed over, so that `Barron's` is one word. A
/// letter on its own says nothing and is left out; a digit on its own is kept.
pub fn words(text: &str) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let mut current: Option<Word> = None;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let inside = c.is_alphanumeric()
            || (matches!(c, '\'' | '’') && current.is_some() && chars.peek().is_some_and(|&(_, next)| next.is_alphanumeric()));
        if inside {
            let word = current.get_or_insert_with(|| Word {
                start: at,
                end: at,
                text: String::new(),
            });
            word.end = at + c.len_utf8();
            if c.is_alphanumeric() {
                for lower in c.to_lowercase() {
                    fold(lower, &mut word.text);
                }
            }
        } else if let Some(word) = current.take() {
            out.push(word);
        }
    }
    out.extend(current);
    out.retain(|word| word.text.len() > 1 || word.text.chars().all(|c| c.is_ascii_digit()));
    out
}

/// The words of a text as they are indexed: each word, and for words joined by a hyphen
/// the whole as one word too, so that `over-parameterized` is found as `overparameterized`.
pub fn terms(text: &str) -> Vec<String> {
    let found = words(text);
    let mut out = Vec::with_capacity(found.len());
    let mut joined: Option<(usize, String)> = None;
    for word in &found {
        match &mut joined {
            Some((end, whole)) if text.get(*end..word.start).is_some_and(|between| matches!(between, "-" | "‑" | "–")) => {
                whole.push_str(&word.text);
                *end = word.end;
            }
            _ => {
                if let Some((_, whole)) = joined.take().filter(|(_, whole)| found.iter().all(|word| word.text != *whole)) {
                    out.push(whole);
                }
                joined = Some((word.end, word.text.clone()));
            }
        }
        out.push(word.text.clone());
    }
    if let Some((_, whole)) = joined.filter(|(_, whole)| found.iter().all(|word| word.text != *whole)) {
        out.push(whole);
    }
    out
}

/// Words that end in `s` without being a plural.
const NOT_PLURAL: [&str; 8] = ["bias", "always", "perhaps", "whereas", "lens", "across", "gas", "chaos"];

/// What the forms of a word have in common: `generalizes`, `generalized` and `generalization`
/// all give `general`, and `kernels` gives `kernel`. It cuts endings off and knows no
/// grammar, so two words with one stem are likely, not certain, to be forms of one word.
pub fn stem(word: &str) -> String {
    if !word.is_ascii() || word.len() < 4 {
        return word.to_string();
    }
    let mut stem = word.to_string();
    // The plural.
    if !NOT_PLURAL.contains(&word) {
        if stem.ends_with("sses") || stem.ends_with("xes") || stem.ends_with("ches") || stem.ends_with("shes") {
            stem.truncate(stem.len() - 2);
        } else if stem.ends_with("ies") && stem.len() > 4 {
            stem.truncate(stem.len() - 3);
            stem.push('y');
        } else if stem.ends_with('s') && !stem.ends_with("ss") && !stem.ends_with("us") && !stem.ends_with("is") {
            stem.pop();
        }
    }
    // One ending of a verb or of the noun made from it, the longest that fits.
    const ENDINGS: [&str; 12] = [
        "ization", "isation", "izing", "ising", "ation", "ized", "ised", "ize", "ise", "ing", "ed", "ly",
    ];
    if let Some(ending) = ENDINGS
        .iter()
        .find(|ending| stem.len() >= ending.len() + 3 && stem.ends_with(**ending))
    {
        stem.truncate(stem.len() - ending.len());
    }
    // A doubled consonant before the ending, as in `fitting`, and a silent `e`.
    let bytes = stem.as_bytes();
    let last = bytes[bytes.len() - 1];
    let doubled = stem.len() >= 4 && last == bytes[bytes.len() - 2] && !b"aeiouls".contains(&last);
    if doubled || (stem.len() > 4 && last == b'e') {
        stem.pop();
    }
    stem
}

/// The number of letters to add, take out, replace or swap with a neighbour to make one
/// word of the other, if it is at most `most`.
pub fn distance(a: &[u8], b: &[u8], most: usize) -> Option<usize> {
    if a.len().abs_diff(b.len()) > most {
        return None;
    }
    let table = table(a, b);
    Some(table[a.len()][b.len()]).filter(|&d| d <= most)
}

/// The same between the word `a` and the start of `b` that is nearest to it: what `a` is to
/// `b` if `a` is a word that somebody has not finished typing.
pub fn distance_to_start(a: &[u8], b: &[u8], most: usize) -> Option<usize> {
    let b = &b[..b.len().min(a.len() + most)];
    let table = table(a, b);
    (a.len().saturating_sub(most)..=b.len())
        .map(|length| table[a.len()][length])
        .min()
        .filter(|&d| d <= most)
}

/// `table[i][j]` is the distance between the first `i` letters of `a` and the first `j` of `b`.
fn table(a: &[u8], b: &[u8]) -> Vec<Vec<usize>> {
    let mut table = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in table.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in table[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let replace = table[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut best = replace.min(table[i - 1][j] + 1).min(table[i][j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(table[i - 2][j - 2] + 1);
            }
            table[i][j] = best;
        }
    }
    table
}

/// How a word that was typed matches a word that was written.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Match {
    /// It is somewhere inside the word.
    Inside,
    /// It is the start of the word but for a typing error.
    NearStart,
    /// It is the word but for one or two typing errors.
    Near,
    /// It is the start of the word.
    Start,
    /// It is another form of the word.
    Form,
    /// It is the word.
    Same,
}

/// The number of typing errors that a word of this length is forgiven.
pub fn forgiven(length: usize) -> usize {
    match length {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    }
}

/// How well `typed` matches `written`, from 0 for not at all to 1 for the same word, and in
/// what way. Both are words as [`words`] gives them.
pub fn closeness(typed: &str, written: &str) -> Option<(f32, Match)> {
    close(typed, &stem(typed), written, &stem(written))
}

/// The same for two words whose stems are known already.
pub fn close(typed: &str, typed_stem: &str, written: &str, written_stem: &str) -> Option<(f32, Match)> {
    if typed == written {
        return Some((1.0, Match::Same));
    }
    if written.starts_with(typed) {
        // The more of the word is typed, the surer the match.
        let part = typed.len() as f32 / written.len() as f32;
        return Some((0.6 + 0.3 * part, Match::Start));
    }
    if typed.len() >= 4 && written.len() >= 4 && typed_stem == written_stem {
        return Some((0.88, Match::Form));
    }
    // A number is not mistyped into another one: 2017 is not near 2019.
    if typed.bytes().any(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let (a, b) = (typed.as_bytes(), written.as_bytes());
    // A typing error is rarely in the first letter, and without this every short word would
    // be near to many others.
    if a.len() >= 4 && a[0] == b[0] {
        if let Some(errors) = distance(a, b, forgiven(a.len())) {
            return Some((0.84 - 0.12 * errors as f32, Match::Near));
        }
        if a.len() >= 5 && b.len() > a.len() && distance_to_start(a, b, 1).is_some() {
            return Some((0.45, Match::NearStart));
        }
    }
    if typed.len() >= 4 && written.contains(typed) {
        return Some((0.4, Match::Inside));
    }
    None
}

/// Words that say too little to be looked for in the running text of a page. In a title
/// they count like any other word.
const SMALL: [&str; 62] = [
    "a", "about", "all", "also", "an", "and", "any", "are", "as", "at", "be", "been", "but", "by", "can", "do", "does", "each", "for",
    "from", "has", "have", "how", "if", "in", "into", "is", "it", "its", "more", "no", "not", "of", "on", "one", "or", "other", "so",
    "such", "than", "that", "the", "their", "then", "there", "these", "they", "this", "to", "two", "was", "we", "what", "when", "where",
    "which", "while", "who", "why", "will", "with", "would",
];

pub fn is_small(word: &str) -> bool {
    SMALL.binary_search(&word).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(text: &str) -> Vec<String> {
        words(text).into_iter().map(|word| word.text).collect()
    }

    #[test]
    fn a_text_is_cut_into_words_in_lower_case_and_without_accents() {
        assert_eq!(
            texts("Double descent, Montúfar & Hölder"),
            ["double", "descent", "montufar", "holder"]
        );
        assert_eq!(
            texts("Barron's theorem: a 2-layer ℓ2 bound"),
            ["barrons", "theorem", "2", "layer", "ℓ2", "bound"]
        );
        assert_eq!(texts("  --  "), Vec::<String>::new());
        let found = words("the Öl");
        assert_eq!((found[1].start, found[1].end, found[1].text.as_str()), (4, 7, "ol"));
    }

    #[test]
    fn words_joined_by_a_hyphen_are_indexed_as_one_word_too() {
        assert_eq!(
            terms("Over-parameterized networks"),
            ["over", "parameterized", "overparameterized", "networks"]
        );
        assert_eq!(terms("mean-field limit"), ["mean", "field", "meanfield", "limit"]);
        assert_eq!(terms("double descent"), ["double", "descent"]);
        assert_eq!(terms("one - two"), ["one", "two"]);
    }

    #[test]
    fn the_forms_of_a_word_have_one_stem() {
        for forms in [
            &[
                "generalize",
                "generalizes",
                "generalized",
                "generalizing",
                "generalization",
                "generalisation",
            ][..],
            &["kernel", "kernels"],
            &["feature", "features"],
            &["fit", "fits", "fitting", "fitted"],
            &["bias", "biases"],
            &["learn", "learns", "learning", "learned"],
            &["regularize", "regularization", "regularised"],
            &["theory", "theories"],
            &["loss", "losses"],
        ] {
            let stems: Vec<String> = forms.iter().map(|form| stem(form)).collect();
            assert!(stems.iter().all(|other| *other == stems[0]), "{forms:?} give {stems:?}");
        }
        assert_ne!(stem("descent"), stem("decent"));
        assert_eq!(stem("analysis"), "analysis");
        assert_eq!(stem("über"), "über");
    }

    #[test]
    fn the_distance_counts_typing_errors() {
        let d = |a: &str, b: &str, most| distance(a.as_bytes(), b.as_bytes(), most);
        assert_eq!(d("benign", "benign", 1), Some(0));
        assert_eq!(d("bening", "benign", 1), Some(1), "two letters swapped are one error");
        assert_eq!(d("overfiting", "overfitting", 2), Some(1));
        assert_eq!(d("kolmogrov", "kolmogorov", 2), Some(1));
        assert_eq!(d("descent", "decent", 1), Some(1));
        assert_eq!(d("kernel", "colonel", 2), None);
        let start = |a: &str, b: &str| distance_to_start(a.as_bytes(), b.as_bytes(), 1);
        assert_eq!(start("genralis", "generalisation"), Some(1));
        assert_eq!(start("genralis", "generalization"), None, "which would be two errors");
        assert_eq!(start("gener", "generalization"), Some(0));
        assert_eq!(start("kernel", "generalization"), None);
    }

    #[test]
    fn the_small_words_are_in_order_so_that_they_are_found() {
        assert!(
            SMALL.windows(2).all(|pair| pair[0] < pair[1]) || {
                let mut sorted = SMALL;
                sorted.sort_unstable();
                panic!("sorted: {sorted:?}")
            }
        );
        assert!(is_small("of") && is_small("the") && !is_small("descent"));
    }

    #[test]
    fn a_closer_match_scores_higher() {
        let score = |typed, written| closeness(typed, written).map(|(score, _)| score).unwrap_or(0.0);
        assert_eq!(closeness("descent", "descent"), Some((1.0, Match::Same)));
        assert_eq!(closeness("kernels", "kernel").map(|(_, how)| how), Some(Match::Form));
        assert_eq!(closeness("desc", "descent").map(|(_, how)| how), Some(Match::Start));
        assert_eq!(closeness("bening", "benign").map(|(_, how)| how), Some(Match::Near));
        assert_eq!(closeness("overfi", "overfitting").map(|(_, how)| how), Some(Match::Start));
        assert_eq!(closeness("ovrefit", "overfitting").map(|(_, how)| how), Some(Match::NearStart));
        assert_eq!(closeness("fitting", "overfitting").map(|(_, how)| how), Some(Match::Inside));
        assert_eq!(closeness("ntk", "nngp"), None, "a short word is not forgiven anything");
        assert_eq!(closeness("flat", "blat"), None, "nor is a first letter");
        assert!(score("descent", "descent") > score("descents", "descent"));
        assert!(score("descents", "descent") > score("decsent", "descent"));
        assert!(score("descen", "descent") > score("de", "descent"));
        assert!(score("decsent", "descent") > score("scent", "descent"));
    }
}
