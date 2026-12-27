//! The rules for opening a document, the same on every site.
//!
//! A PDF never leaves the server: readers get pictures of its pages, drawn there. The reader asks the site's door
//! (`/izin/<id>`), which answers only this site's reader and has the document counted against the reader's day
//! ([`crate::akun`], `cf::open_pages`). The answer is a ticket for this reading; with it the reader fetches one
//! picture after another (`/hal/<id>/<page>`, `cf::page`). Langka checks and notes every one of them.
//!
//! Photos, sound and film have signed addresses instead ([`crate::http::sign`], for the visitor's network).

use crate::akun::Opened;
use crate::http::{enc, net};
use serde_json::{json, Value};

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

/// Where a document's PDF lies, as the drawing service knows it: the name of the store and the file in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub store: String,
    pub key: String,
}

impl Place {
    pub fn new(store: impl Into<String>, key: impl Into<String>) -> Place {
        Place { store: store.into(), key: key.into() }
    }
}

/// The header that comes with every picture the reader asks for: its ticket, and how many it has asked for so far.
pub const STEP: &str = "x-ls-langkah";

/// The two parts of that header.
///
/// ```
/// use logosid_site::door::step;
/// assert_eq!(step("0123456789abcdef0123456789abcdef.12"), Some(("0123456789abcdef0123456789abcdef", 12)));
/// for bad in ["", "12", "0123456789abcdef0123456789abcdef", "0123456789abcdef0123456789abcdef.0", "xyz.1"] {
///     assert_eq!(step(bad), None);
/// }
/// ```
pub fn step(header: &str) -> Option<(&str, i64)> {
    let (ticket, n) = header.split_once('.')?;
    let n: i64 = n.parse().ok()?;
    (ticket.len() == 32 && ticket.bytes().all(|b| b.is_ascii_hexdigit()) && n > 0).then_some((ticket, n))
}

/// The page number of `/hal/<id>/<page>`.
pub fn page_number(s: &str) -> Option<u32> {
    s.parse().ok().filter(|n| (1..100_000).contains(n) && !s.starts_with(['0', '+']))
}

/// The door's answer to the reader (JSON): how many pages, where they are (`/hal/<doc>/`), and the ticket for this
/// reading, from what Langka said when the document was opened. `cf::open_pages` gives it.
///
/// ```
/// use logosid_site::{akun::Opened, door::answer};
/// use serde_json::json;
/// let o = Opened { ok: true, used: 1, limit: 2, active: false, text: false };
/// assert!(answer("GA-1", &o, &json!({ "halaman": 12, "tiket": "ab" })).contains("\"base\":\"/hal/GA-1/\""));
/// assert!(answer("GA-1", &o, &json!({ "halaman": 0 })).contains("error"));
/// ```
pub fn answer(doc: &str, o: &Opened, said: &Value) -> String {
    let pages = said.get("halaman").and_then(Value::as_i64).unwrap_or(0);
    if pages < 1 {
        return json!({ "error": "Dokumen ini belum bisa ditampilkan. Coba lagi sebentar lagi." }).to_string();
    }
    json!({ "pages": pages, "base": format!("/hal/{}/", enc(doc)), "b": said.get("tiket"), "jatah": o.to_json() }).to_string()
}

/// What every page picture is sent with: kept by nobody, and not to be mistaken for a picture.
pub const PICTURE_HEADERS: [(&str, &str); 3] = [("content-type", "application/octet-stream"), ("cache-control", "private, no-store"), ("x-robots-tag", "noindex, nofollow, noarchive")];

/// What is signed: the document and the visitor's network.
pub fn subject(doc: &str, ip: &str) -> String {
    format!("{doc}|{}", net(ip))
}

/// Shown when documents are opened too fast.
pub const TOO_FAST: &str = "Batas sementara tercapai: terlalu banyak dokumen dibuka. Coba lagi sebentar.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_the_network() {
        assert_eq!(subject("GA-1", "203.0.113.9"), "GA-1|203.0.113");
    }
}
