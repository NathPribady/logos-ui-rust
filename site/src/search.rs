//! What a reader types into a search box, made fit for the database.
//!
//! One slow question holds up every other in D1, so a site asks its index only for what [`words`] and [`begins`] let
//! through. D1 also takes less than SQLite does: no pattern for LIKE above 50 bytes ([`like`]), no more than 5 queries
//! joined by UNION, 100 bound values, and 100 levels in an expression.
//!
//! For the passages of the pages shown, ask a full-text table for `… MATCH ? AND +rowid IN (…)`. Without the plus sign the
//! index is searched once for every page, which takes some twenty times as long.

/// Words an index is asked for at most.
pub const WORDS: usize = 10;

/// The longest pattern D1 takes for LIKE, in bytes.
const PATTERN: usize = 50;

/// The words of a search: letters and digits, in lower case, each once, at most [`WORDS`]. Single letters count only when
/// nothing else was typed: they are on every page, and nothing takes longer to look up.
pub fn words(typed: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in typed.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase) {
        if !out.contains(&w) {
            out.push(w);
        }
    }
    let mut long: Vec<String> = out.iter().filter(|w| !single(w)).cloned().collect();
    if long.is_empty() {
        out.truncate(1);
        return out;
    }
    long.truncate(WORDS);
    long
}

/// A letter or digit on its own. A Chinese or Japanese sign is a word.
pub fn single(word: &str) -> bool {
    let mut c = word.chars();
    matches!((c.next(), c.next()), (Some(only), None) if only < '\u{2e80}')
}

/// Whether a word may also stand for the longer words that begin with it (`"kartin"*`). One or two letters may not: a good
/// part of all words begins with them.
pub fn begins(word: &str) -> bool {
    word.chars().count() >= 3 || word.chars().next().is_some_and(|c| c >= '\u{2e80}')
}

/// What was typed as a pattern for LIKE, to be found anywhere in a text; cut to what D1 takes.
pub fn like(typed: &str) -> String {
    let typed = typed.trim().replace('%', "");
    let mut end = typed.len().min(PATTERN - 2);
    while !typed.is_char_boundary(end) {
        end -= 1;
    }
    format!("%{}%", &typed[..end])
}

/// Whether an address asks for a search page (`?q=` with something in it), for a limit of its own. The suggestions shown
/// while typing (`….json`) are not.
pub fn asked(path: &str, query: &str) -> bool {
    !path.ends_with(".json") && query.split('&').any(|p| p.strip_prefix("q=").is_some_and(|v| !v.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_is_a_few_words() {
        assert_eq!(words("  Gerwani, dan GERAKAN-perempuan! gerwani "), ["gerwani", "dan", "gerakan", "perempuan"]);
        assert_eq!(words("a b c rapat d e f"), ["rapat"]);
        assert_eq!(words("a b c d"), ["a"]);
        assert_eq!(words("史 明"), ["史", "明"]);
        assert_eq!(words(&(0..40).map(|i| format!("kata{i} ")).collect::<String>()).len(), WORDS);
        assert!(words(" \"*( ").is_empty());
    }

    #[test]
    fn short_words_do_not_stand_for_longer_ones() {
        assert!(begins("pki") && begins("kartin") && begins("史"));
        assert!(!begins("a") && !begins("di") && !begins(""));
    }

    #[test]
    fn patterns_fit_the_database() {
        assert_eq!(like(" 100% Papua_1 "), "%100 Papua_1%");
        let long = like("pembunuhan warga sipil di kabupaten pegunungan bintang papua");
        assert!(long.len() == PATTERN && long.starts_with("%pembunuhan warga") && long.ends_with('%'));
        assert!(like(&"é".repeat(80)).len() <= PATTERN);
    }

    #[test]
    fn search_pages() {
        assert!(asked("/cari", "q=wamena") && asked("/arsip", "hal=2&q=x"));
        assert!(!asked("/cari", "q=") && !asked("/cari.json", "q=wamena") && !asked("/arsip", "urut=tahun") && !asked("/", ""));
    }
}
