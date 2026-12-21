//! The rules for opening a document, the same on every site.
//!
//! Pages never carry a document's address. The reader asks the site's door (`/izin/<id>`) for it, and the
//! door answers only this site's reader, counts the document against the visitor's daily limit, and signs the
//! address for the visitor's network ([`crate::http::sign`]). The file itself answers only the reader, with a
//! signature of the same network. Opened in a tab, saved from a link or asked for by a script, it is refused.
//!
//! The statements are SQLite (Cloudflare D1); the site runs them on its own connection. Days are days since
//! 1970 in UTC ([`day`]).

use crate::http::net;

/// Different documents one network may open in a day without an account.
pub const DAILY_VISITOR: i64 = 50;
/// Different documents one account may open in a day.
pub const DAILY_MEMBER: i64 = 300;

/// The table that counts documents opened.
pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS doc_opens (day INTEGER NOT NULL, who TEXT NOT NULL, doc TEXT NOT NULL, PRIMARY KEY (day, who, doc)) WITHOUT ROWID";
/// How many documents `who` (?2) opened on `day` (?1), and whether `doc` (?3) is one of them: columns `n`, `seen`.
pub const COUNT: &str = "SELECT COUNT(*) AS n, COALESCE(SUM(doc = ?3), 0) AS seen FROM doc_opens WHERE day = ?1 AND who = ?2";
/// Counts a document: day, who, doc.
pub const ADD: &str = "INSERT OR IGNORE INTO doc_opens (day, who, doc) VALUES (?1, ?2, ?3)";
/// Forgets the days before ?1.
pub const PRUNE: &str = "DELETE FROM doc_opens WHERE day < ?1";

/// The day of a time in milliseconds.
pub fn day(now_ms: i64) -> i64 {
    now_ms.div_euclid(86_400_000)
}

/// Who is counted: the account when there is one, else the visitor's network.
pub fn who(account: Option<i64>, ip: &str) -> String {
    match account {
        Some(id) => format!("user:{id}"),
        None => format!("net:{}", net(ip)),
    }
}

/// Whether another document may be opened: one already opened today always may.
pub fn may_open(opened: i64, seen: bool, limit: i64) -> bool {
    seen || opened < limit
}

/// Whether a request comes from the site's own reader: its header, from this site, and not a page load, a
/// frame or an embedded object. `site` and `dest` are the `Sec-Fetch-Site` and `Sec-Fetch-Dest` headers.
///
/// ```
/// use logosid_site::door::from_reader;
/// assert!(from_reader(true, "same-origin", "empty"));
/// assert!(!from_reader(false, "same-origin", "empty"));
/// assert!(!from_reader(true, "cross-site", "empty"));
/// assert!(!from_reader(true, "same-origin", "document"));
/// ```
pub fn from_reader(header: bool, site: &str, dest: &str) -> bool {
    header && matches!(site, "" | "same-origin") && matches!(dest, "" | "empty")
}

/// What is signed: the document and the visitor's network.
pub fn subject(doc: &str, ip: &str) -> String {
    format!("{doc}|{}", net(ip))
}

/// Shown by the reader when the day's limit is reached. The reader shows texts that begin with "Batas".
pub fn limit_message(limit: i64) -> String {
    format!("Batas harian tercapai: {limit} dokumen per hari. Coba lagi besok.")
}

/// Shown when documents are opened too fast.
pub const TOO_FAST: &str = "Batas sementara tercapai: terlalu banyak dokumen dibuka. Coba lagi sebentar.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits() {
        assert!(may_open(49, false, DAILY_VISITOR));
        assert!(!may_open(50, false, DAILY_VISITOR));
        assert!(may_open(50, true, DAILY_VISITOR));
        assert_eq!(who(None, "203.0.113.9"), "net:203.0.113");
        assert_eq!(who(Some(7), "203.0.113.9"), "user:7");
        assert_eq!(day(1_797_884_921_210), 20_808);
        assert_eq!(subject("GA-1", "203.0.113.9"), "GA-1|203.0.113");
    }
}
