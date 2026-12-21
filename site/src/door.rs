//! The rules for opening a document, the same on every site.
//!
//! Pages never carry a document's address. The reader asks the site's door (`/izin/<id>`) for it, and the
//! door answers only this site's reader, has the document counted against the reader's day
//! ([`crate::akun`], `cf::open`), and signs the address for the visitor's network ([`crate::http::sign`]). The file itself answers only the reader, with a
//! signature of the same network. Opened in a tab, saved from a link or asked for by a script, it is refused.

use crate::http::net;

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
