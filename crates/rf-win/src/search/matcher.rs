//! Name matching for the searches: case-folded substrings, `*`/`?` globs and `ext:` words. Plain Rust, so the Linux build
//! uses this very file for its own walk (crates/rf-linux/src/search.rs) and both find the same names.

/// Case-folded for matching, through the shared search folding: dotless ı counts as i, the other
/// Turkish letters as their plain ones ("sarki" finds "Şarkı"), and Arabic vocalization, Tatweel
/// and decomposed names fold the way the folder filter folds them, so a name found there is found
/// here too.
pub(crate) fn fold(s: &str) -> Vec<char> {
    // (the letters and the digits alone: a name's dot, dash and space, and a search's punctuation, are not part of the comparison,
    // so "report-2026", "report 2026" and "report_2026" are one text in every language)
    rf_core::entry::fold_letters(s)
}

pub enum Matcher {
    All,
    Substr {
        chars: Vec<char>,
        ascii: Option<Vec<u8>>,
    },
    Glob {
        chars: Vec<char>,
        ascii: Option<Vec<u8>>,
    },
    /// `ext:pdf` words in the text: the extension is one of those, and the name matches what the other words ask.
    Ext(Box<Matcher>, rf_core::namefilter::NameFilter),
    /// Several words: a name matches when it holds **any** one of them, so "ahmed adel" finds `ahmed.docx` and `adel.docx` as
    /// well as `ahmed adel.txt`. A "quoted phrase" is one word, and has to be there whole.
    Any(Vec<Matcher>),
}

impl Matcher {
    pub fn new(pattern: &str) -> Self {
        if rf_core::namefilter::has_ext_word(pattern) {
            let f = rf_core::namefilter::parse(pattern);
            return Matcher::Ext(Box::new(Matcher::new(&f.name)), f);
        }
        // (a word of punctuation only is no word at all)
        let words: Vec<String> = words_of(pattern).into_iter().filter(|w| !fold(w).is_empty()).collect();
        if words.len() > 1 {
            return Matcher::Any(words.iter().map(|w| Matcher::one(w)).collect());
        }
        Matcher::one(words.first().map(String::as_str).unwrap_or(""))
    }

    /// One word (or phrase) as a matcher: a substring, or a glob when it has `*` or `?` in it.
    fn one(word: &str) -> Self {
        let chars = fold(word.trim());
        if chars.is_empty() {
            Matcher::All
        } else {
            // Every ASCII char produced by `fold` is already lowercase, so an ASCII filename can
            // be matched directly against raw bytes without allocating a `Vec<char>`.
            let ascii = chars.iter().all(|c| c.is_ascii()).then(|| chars.iter().map(|&c| c as u8).collect());
            if chars.iter().any(|&c| c == '*' || c == '?') {
                Matcher::Glob { chars, ascii }
            } else {
                Matcher::Substr { chars, ascii }
            }
        }
    }

    pub fn is_match(&self, name: &str) -> bool {
        match self {
            // (several words: the name is folded once and every word is tried against it, not folded again for each)
            Matcher::Any(any) => {
                if name.is_ascii() {
                    any.iter().any(|m| m.is_match(name))
                } else {
                    let folded = fold(name);
                    any.iter().any(|m| m.is_match_folded(name, &folded))
                }
            }
            Matcher::All => true,
            Matcher::Substr { chars, ascii } => {
                if name.is_ascii() {
                    return match ascii {
                        Some(p) => contains_ascii_lower(&fold_ascii(name), p),
                        None => false,
                    };
                }
                let n = fold(name);
                n.len() >= chars.len() && n.windows(chars.len()).any(|w| w == chars.as_slice())
            }
            Matcher::Glob { chars, ascii } => {
                if name.is_ascii() {
                    return match ascii {
                        Some(p) => glob_match_ascii(p, &fold_ascii(name)),
                        None => false,
                    };
                }
                glob_match(chars, &fold(name))
            }
            Matcher::Ext(m, f) => f.ext_ok(name) && m.is_match(name),
        }
    }

    /// [`is_match`](Self::is_match) with the name already folded (the fold is the expensive part of a word that is not ASCII).
    fn is_match_folded(&self, name: &str, folded: &[char]) -> bool {
        match self {
            Matcher::All => true,
            Matcher::Substr { chars, ascii } => {
                if name.is_ascii() {
                    ascii.as_ref().is_some_and(|p| contains_ascii_lower(&fold_ascii(name), p))
                } else {
                    folded.len() >= chars.len() && folded.windows(chars.len()).any(|w| w == chars.as_slice())
                }
            }
            Matcher::Glob { chars, ascii } => {
                if name.is_ascii() {
                    ascii.as_ref().is_some_and(|p| glob_match_ascii(p, &fold_ascii(name)))
                } else {
                    glob_match(chars, folded)
                }
            }
            // (the `ext:` words are taken out of the text before the words are made, so none of these is one)
            Matcher::Ext(..) => false,
            Matcher::Any(any) => any.iter().any(|m| m.is_match_folded(name, folded)),
        }
    }
}

/// The words a search text is taken apart into: whitespace-separated, and a "quoted phrase" kept whole (its quotes dropped).
/// Nothing when the text is only spaces and quotes.
fn words_of(pattern: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in pattern.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The letters and digits of an ASCII name, lowercased: what a folded pattern is compared against (a name's dot, dash, space and
/// the rest are dropped, exactly as the pattern's are).
fn fold_ascii(name: &str) -> Vec<u8> {
    name.bytes().filter(|b| b.is_ascii_alphanumeric()).map(|b| b.to_ascii_lowercase()).collect()
}

/// Case-insensitive substring check for an ASCII `haystack` against a lowercase ASCII `needle`.
fn contains_ascii_lower(haystack: &[u8], needle: &[u8]) -> bool {
    let Some((&first, rest)) = needle.split_first() else {
        return true;
    };
    if haystack.len() < needle.len() {
        return false;
    }
    let first_upper = first.to_ascii_uppercase();
    let end = haystack.len() - rest.len();
    for i in 0..end {
        let b = haystack[i];
        if (b == first || b == first_upper) && haystack[i + 1..i + 1 + rest.len()].eq_ignore_ascii_case(rest) {
            return true;
        }
    }
    false
}

/// `*` = any run (including empty), `?` = exactly one byte. Case-insensitive for an ASCII `n`
/// against a lowercase ASCII `p`.
fn glob_match_ascii(p: &[u8], n: &[u8]) -> bool {
    let (mut pi, mut ni) = (0, 0);
    let (mut star, mut mark) = (usize::MAX, 0);
    while ni < n.len() {
        if pi < p.len() && p[pi] == b'*' {
            star = pi;
            mark = ni;
            pi += 1;
        } else if pi < p.len() && (p[pi] == b'?' || p[pi] == n[ni].to_ascii_lowercase()) {
            pi += 1;
            ni += 1;
        } else if star != usize::MAX {
            pi = star + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

/// `*` = any run (including empty), `?` = exactly one char. Iterative with backtracking.
pub(crate) fn glob_match(p: &[char], n: &[char]) -> bool {
    let (mut pi, mut ni) = (0, 0);
    let (mut star, mut mark) = (usize::MAX, 0);
    while ni < n.len() {
        if pi < p.len() && p[pi] == '*' {
            star = pi;
            mark = ni;
            pi += 1;
        } else if pi < p.len() && (p[pi] == '?' || p[pi] == n[ni]) {
            pi += 1;
            ni += 1;
        } else if star != usize::MAX {
            pi = star + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pre-change reference matcher (always allocates `Vec<char>` via `fold`).
    fn reference_is_match(pattern: &str, name: &str) -> bool {
        if rf_core::namefilter::has_ext_word(pattern) {
            let f = rf_core::namefilter::parse(pattern);
            return f.ext_ok(name) && reference_is_match(&f.name, name);
        }
        let words: Vec<String> = words_of(pattern).into_iter().filter(|w| !fold(w).is_empty()).collect();
        if words.len() > 1 {
            return words.iter().any(|w| reference_one(w, name));
        }
        reference_one(words.first().map(String::as_str).unwrap_or(""), name)
    }

    /// One word, as the matcher takes it.
    fn reference_one(word: &str, name: &str) -> bool {
        let p = fold(word.trim());
        if p.is_empty() {
            return true;
        }
        let n = fold(name);
        if p.iter().any(|&c| c == '*' || c == '?') {
            glob_match(&p, &n)
        } else {
            n.len() >= p.len() && n.windows(p.len()).any(|w| w == p.as_slice())
        }
    }

    /// A text of several words finds a name with any one of them: the search box does not ask for the words side by side.
    #[test]
    fn any_of_the_words_is_enough() {
        let m = Matcher::new("ahmed adel");
        assert!(m.is_match("ahmed.docx"));
        assert!(m.is_match("adel.docx"));
        assert!(m.is_match("ahmed adel.txt"));
        assert!(m.is_match("ADEL-report.pdf"));
        assert!(!m.is_match("sara.docx"));
        // Arabic: the folded letters, and the words apart
        let m = Matcher::new("أحمد عادل");
        assert!(m.is_match("احمد.docx"), "the hamza is left out as people type it");
        assert!(m.is_match("عادل.docx"));
        assert!(!m.is_match("سارة.docx"));
        // a quoted phrase has to be there whole
        let m = Matcher::new("\"ahmed adel\" sara");
        assert!(m.is_match("ahmed adel.txt"));
        assert!(m.is_match("sara.docx"));
        assert!(!m.is_match("ahmed.docx"));
        // one word is what it was: a substring, a glob with its stars
        assert!(Matcher::new("report").is_match("quarterly-report.pdf"));
        assert!(Matcher::new("report").is_match("report.pdf"));
        assert!(!Matcher::new("report").is_match("quarterly.pdf"));
        assert!(Matcher::new("*.pdf notes").is_match("notes.txt"));
        assert!(Matcher::new("*.pdf notes").is_match("a.pdf"));
        assert!(!Matcher::new("*.pdf notes").is_match("a.txt"));
        // (the words and an extension word together)
        assert!(Matcher::new("ahmed adel ext:pdf").is_match("adel.pdf"));
        assert!(!Matcher::new("ahmed adel ext:pdf").is_match("adel.txt"));
    }

    /// Punctuation, spaces and the marks between letters are not part of the comparison, in any language.
    #[test]
    fn punctuation_and_spaces_are_folded_away() {
        assert!(Matcher::new("report 2026").is_match("report-2026.pdf"));
        assert!(Matcher::new("report-2026").is_match("Report_2026 final.pdf"));
        assert!(Matcher::new("الدرس الاول").is_match("الدرس-الأول.txt"));
        assert!(Matcher::new("مدرسه").is_match("مدرسة.txt"));
        // (a text of punctuation alone asks for nothing in particular: everything, as an empty text does)
        assert!(Matcher::new("!!!").is_match("anything.txt"));
    }

    /// A typo is still the word, and the names are ranked by how well each answers the words.
    #[test]
    fn a_letter_or_two_wrong_is_still_the_word() {
        use rf_core::entry::{near, score_name};
        assert!(near("madrasa", "madrsa"));
        assert!(near("computer", "compter"));
        assert!(near("report", "reprot"));
        assert!(near("الدرس", "الدرص"));
        assert!(!near("cat", "dog"));
        let words = rf_core::entry::fold_words("ahmed report");
        assert!(score_name("ahmed.docx", &words) > score_name("old-ahmed-notes-2019.txt", &words));
        assert_eq!(score_name("sara.txt", &words), 0);
    }

    #[test]
    fn fast_ascii_path_matches_unicode_reference_across_all_scripts() {
        let patterns = [
            "",
            "   ",
            "\u{200C}",
            "r",
            "report",
            "REPORT",
            "quarterly-report-0999",
            "[draft]",
            "*.txt",
            "*report*.pdf",
            "report?.txt",
            "a*b*c",
            "*",
            "?",
            "???",
            "istanbul",
            "İSTANBUL",
            "sarki",
            "ÖĞRENCİ",
            "*cocuk*",
            "IŞIK",
            "ılık",
            "احمد",
            "أحمد",
            "تقرير 2026",
            "اح*.txt",
            "الكتاب",
            "مومن",
            "فاتوره",
            "میخواهم",
            "می\u{200C}خواهم",
            "می*م.txt",
            "کتابها",
            "report 2026",
            "cafe",
            "café",
            "ext:pdf",
            "-ext:lnk",
            "report ext:pdf,docx",
            "*.pdf ext:pdf",
            "sarki ext:mp3",
            "میخواهم ext:txt",
            "احمد ext:pdf,txt",
        ];
        let names = [
            "",
            "x",
            "abc",
            "aXXbYYc",
            "aXXbYY",
            "Report.TXT",
            "report2.txt",
            "invoice-quarterly-report-099900.pdf",
            "[DRAFT]_notes.docx",
            "{draft}_notes.docx",
            "Chrome.LNK",
            "İstanbul.txt",
            "Şarkı listesi.mp3",
            "ogrenci.xlsx",
            "Çocuk.jpg",
            "saray.txt",
            "isik.txt",
            "IŞIK.txt",
            "ILIK.txt",
            "أحمد.txt",
            "احمد.pdf",
            "تقرير ٢٠٢٦.txt",
            "ٱلْكِتَاب.pdf",
            "مؤمن.pdf",
            "فاتورة.pdf",
            "می\u{200C}خواهم.txt",
            "میخواهم.txt",
            "کتاب\u{200C}ها",
            "\u{200F}report\u{200E} 2026.pdf",
            "cafe\u{0301}.pdf",
        ];
        for pat in patterns {
            let m = Matcher::new(pat);
            for name in names {
                assert_eq!(
                    m.is_match(name),
                    reference_is_match(pat, name),
                    "mismatch for pattern={pat:?} name={name:?}",
                );
            }
        }
    }
}
