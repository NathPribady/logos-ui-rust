//! One account and one "dukung" for every Logos ID site.
//!
//! Pustaka Langka keeps the accounts, the sign-in and the payments. The other sites hold none of that: they
//! send readers to Langka to sign in, get them back with a one-time ticket, and ask Langka who a reader is.
//!
//! ```text
//! site /masuk?next=/x ─→ langka /masuk/situs?situs=…&state=… ─→ site /masuk/selesai?tiket=…&state=… ─→ /x
//! ```
//!
//! The questions go over a private link between the Workers (a service binding) to the host [`INSIDE`], which no
//! address on the internet leads to. A site's session hangs on the Langka session it came from: signing out in
//! one place signs that browser out everywhere, and the limit of three devices counts for all sites together.
//!
//! This module holds what both ends share. With the feature `cf`, [`crate::cf`] does a site's half.

use crate::http::enc;
use serde_json::{json, Value};

/// Where accounts and payments live.
pub const LANGKA: &str = "https://langka.logosid.app";
/// The host of the private questions. Langka answers it only over the service binding.
pub const INSIDE: &str = "akun.internal";
/// A site's own session cookie, and the cookie that ties a sign-in to the browser that began it.
pub const COOKIE: &str = "__Host-ls";
pub const STATE_COOKIE: &str = "__Host-ls-m";
/// Tells the page's own script that this browser is signed in, so that a page kept for everybody can still show the right
/// button (`logos-reader.js`). It names nobody and opens nothing.
pub const MARK: &str = "ls-masuk";
/// How long a session lasts, in seconds (Langka decides when it really ends).
pub const SESSION_SECONDS: i64 = 30 * 86_400;
/// Different PDFs one account may open in a day, on all sites together: any signed-in reader, and a supporter.
pub const DAILY_FREE: i64 = 2;
pub const DAILY_SUPPORT: i64 = 20;
/// Different documents whose OCR text one account may open in a day; counted apart from the PDFs.
pub const TEXTS_FREE: i64 = 20;
pub const TEXTS_SUPPORT: i64 = 200;
/// Put before a document's id when it is its text that is opened: `cf::open(…, "teks:GA-00012")`.
pub const TEXT: &str = "teks:";
/// Why reading is limited, shown wherever a PDF is.
pub const NOTICE: &str = "Akses untuk membaca PDF dibatasi untuk semua pengguna karena banyaknya AI scraper menyerang website Logos yang mengakibatkan tagihan server membengkak.";
/// What the limit is, shown after [`NOTICE`].
pub const TERMS: &str = "Pengguna yang masuk bisa membaca 2 PDF dan 20 teks OCR per hari. Dengan dukungan mulai Rp15.000 per bulan, 20 PDF dan 200 teks OCR per hari. Berlaku untuk semua situs Logos ID bersama-sama.";
/// Addresses in this domain are admins, and nobody else is.
pub const STAFF_DOMAIN: &str = "@logosid.app";

/// The sites that sign in through Langka: the name each uses in questions, and its address.
pub const SISTERS: &[(&str, &str)] = &[
    ("perempuan", "https://perempuan.logosid.app"),
    ("pendidikan", "https://pendidikan.logosid.app"),
    ("gerwani", "https://gerwani.logosid.app"),
    ("papua", "https://papua.logosid.app"),
    ("mei98", "https://1998.logosid.app"),
    ("buku", "https://buku.logosid.app"),
    ("darurat", "https://darurat.logosid.app"),
];

/// The address of a sister site by its name.
pub fn origin_of(site: &str) -> Option<&'static str> {
    SISTERS.iter().find(|(k, _)| *k == site).map(|(_, o)| *o)
}

/// Whether a (verified) email address belongs to the team.
///
/// ```
/// use logosid_site::akun::is_staff;
/// assert!(is_staff("Nama@LogosID.app"));
/// assert!(!is_staff("nama@logosid.app.example.com"));
/// assert!(!is_staff("nama@fake-logosid.app"));
/// ```
pub fn is_staff(email: &str) -> bool {
    email.trim().to_ascii_lowercase().ends_with(STAFF_DOMAIN)
}

fn plain(s: &str) -> bool {
    s.len() < 600 && !s.contains('\\') && !s.chars().any(char::is_control)
}

/// A path on the same site, to send a reader back to; anything else is `None`.
///
/// ```
/// use logosid_site::akun::local_path;
/// assert_eq!(local_path("/baca/koran/5?hal=2"), Some("/baca/koran/5?hal=2"));
/// for bad in ["", "baca", "//evil.example", "/\\evil.example", "https://evil.example", "/a\nb"] {
///     assert_eq!(local_path(bad), None);
/// }
/// ```
pub fn local_path(next: &str) -> Option<&str> {
    let n = next.trim();
    (n.starts_with('/') && !n.starts_with("//") && plain(n) && !n.contains("://")).then_some(n)
}

/// A page of a sister site, by its full address; anything else is `None`.
///
/// ```
/// use logosid_site::akun::sister_address;
/// assert!(sister_address("https://gerwani.logosid.app/masuk?next=%2Fitem%2FGA-1").is_some());
/// for bad in ["https://gerwani.logosid.app.evil.example/", "https://gerwani.logosid.app@evil.example/", "http://gerwani.logosid.app/", "https://evil.example/https://gerwani.logosid.app/"] {
///     assert_eq!(sister_address(bad), None);
/// }
/// ```
pub fn sister_address(url: &str) -> Option<&str> {
    let u = url.trim();
    (plain(u) && SISTERS.iter().any(|(_, o)| u.strip_prefix(o).is_some_and(|rest| rest.starts_with('/')))).then_some(u)
}

/// Where a site sends a reader to sign in.
pub fn sign_in_address(site: &str, state: &str) -> String {
    format!("{LANGKA}/masuk/situs?situs={}&state={}", enc(site), enc(state))
}

/// Where Langka sends the reader back to, with the ticket.
pub fn return_address(site: &str, ticket: &str, state: &str) -> Option<String> {
    Some(format!("{}/masuk/selesai?tiket={}&state={}", origin_of(site)?, enc(ticket), enc(state)))
}

/// Where a reader supports the network; afterwards they come back to `next` on `site`, signed in.
pub fn support_address(site: &str, next: &str) -> String {
    match origin_of(site) {
        Some(o) => format!("{LANGKA}/dukung?next={}", enc(&format!("{o}/masuk?next={}", enc(local_path(next).unwrap_or("/"))))),
        None => format!("{LANGKA}/dukung"),
    }
}

/// A signed-in reader, as Langka describes them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Viewer {
    pub id: i64,
    pub email: String,
    pub name: String,
    /// The address is at [`STAFF_DOMAIN`].
    pub admin: bool,
    /// Their "dukung" is running (or they are admins).
    pub active: bool,
}

impl Viewer {
    /// A made-up reader for a site's local preview: "pendukung" (supporter), "admin", or any other word for
    /// a reader without support; nobody when empty.
    pub fn preview(kind: &str) -> Option<Viewer> {
        let admin = kind == "admin";
        (!kind.is_empty()).then(|| Viewer { id: 1, email: if admin { "admin@logosid.app" } else { "pembaca@example.com" }.into(), name: "Pratinjau".into(), admin, active: admin || kind == "pendukung" })
    }
    pub fn to_json(&self) -> Value {
        json!({ "id": self.id, "email": self.email, "name": self.name, "admin": self.admin, "active": self.active })
    }
    pub fn from_json(v: &Value) -> Option<Viewer> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let b = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
        let id = v.get("id").and_then(Value::as_i64).filter(|n| *n > 0)?;
        Some(Viewer { id, email: s("email"), name: s("name"), admin: b("admin"), active: b("active") })
    }
}

/// The day PDFs are counted by: it changes at midnight in Jakarta.
pub fn day(now_seconds: i64) -> i64 {
    (now_seconds + 7 * 3600).div_euclid(86_400)
}

/// Langka's answer when a reader opens a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opened {
    pub ok: bool,
    /// Different documents opened today, this one included when it opened.
    pub used: i64,
    /// How many a day; 0: no limit (admins).
    pub limit: i64,
    pub active: bool,
    /// It is the document's text, not its PDF.
    pub text: bool,
}

impl Opened {
    pub fn to_json(&self) -> Value {
        json!({ "ok": self.ok, "used": self.used, "limit": self.limit, "active": self.active, "teks": self.text })
    }
    pub fn from_json(v: &Value) -> Option<Opened> {
        let n = |k: &str| v.get(k).and_then(Value::as_i64);
        let b = |k: &str| v.get(k).and_then(Value::as_bool);
        Some(Opened { ok: b("ok")?, used: n("used")?, limit: n("limit")?, active: b("active")?, text: b("teks").unwrap_or(false) })
    }
    /// Why the document stays closed, if it does.
    pub fn lock(&self) -> Option<Lock> {
        match (self.ok, self.active, self.text) {
            (true, ..) => None,
            (_, false, false) => Some(Lock::Free),
            (_, true, false) => Some(Lock::Support),
            (_, false, true) => Some(Lock::TextFree),
            (_, true, true) => Some(Lock::TextSupport),
        }
    }
}

/// Stands in the page of a text where [`with_count`] writes how many of the day's texts are open.
pub const COUNT: &str = "<!--jatah-->";

/// The page of a text with how much of the day is used, in the place of [`COUNT`]. Admins have no limit: nothing is said.
///
/// ```
/// use logosid_site::akun::{with_count, Opened, COUNT};
/// let page = format!("<h1>Teks</h1>{COUNT}");
/// let o = Opened { ok: true, used: 3, limit: 20, active: false, text: true };
/// assert!(with_count(&page, &o).contains("3 dari 20 teks OCR"));
/// assert_eq!(with_count(&page, &Opened { limit: 0, ..o }), "<h1>Teks</h1>");
/// ```
pub fn with_count(page: &str, opened: &Opened) -> String {
    let said = if opened.limit > 0 { format!("<p class=\"ls-note\">Hari ini Anda sudah membuka {} dari {} {}.</p>", opened.used, opened.limit, if opened.text { "teks OCR" } else { "PDF" }) } else { String::new() };
    page.replacen(COUNT, &said, 1)
}

/// Why a document stays closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// Nobody is signed in.
    SignIn,
    /// The day's documents without support are used up.
    Free,
    /// The day's documents of a supporter are used up.
    Support,
    /// The same three for a document's OCR text.
    TextSignIn,
    TextFree,
    TextSupport,
}

impl Lock {
    /// What to say when nobody is signed in, for a document as [`crate::cf`] names it (see [`TEXT`]).
    pub fn sign_in(doc: &str) -> Lock {
        if doc.starts_with(TEXT) {
            Lock::TextSignIn
        } else {
            Lock::SignIn
        }
    }
    /// 401 or 429.
    pub fn status(self) -> u16 {
        match self {
            Lock::SignIn | Lock::TextSignIn => 401,
            _ => 429,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Lock::SignIn => "Masuk untuk membaca PDF ini",
            Lock::Free => "2 PDF Anda hari ini sudah terpakai",
            Lock::Support => "20 PDF Anda hari ini sudah terpakai",
            Lock::TextSignIn => "Masuk untuk membaca teks ini",
            Lock::TextFree => "20 teks OCR Anda hari ini sudah terpakai",
            Lock::TextSupport => "200 teks OCR Anda hari ini sudah terpakai",
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Lock::SignIn | Lock::TextSignIn => "Akun gratis dan dibuat dengan email.",
            Lock::Free => "Dukung mulai Rp15.000 per bulan untuk membaca 20 PDF per hari, atau kembali lagi besok. PDF yang sudah dibuka hari ini tetap bisa dibaca.",
            Lock::Support => "Terima kasih sudah mendukung. Jatah baru mulai besok pukul 00.00 WIB. PDF yang sudah dibuka hari ini tetap bisa dibaca.",
            Lock::TextFree => "Dukung mulai Rp15.000 per bulan untuk membaca 200 teks OCR per hari, atau kembali lagi besok. Teks yang sudah dibuka hari ini tetap bisa dibaca.",
            Lock::TextSupport => "Terima kasih sudah mendukung. Jatah baru mulai besok pukul 00.00 WIB. Teks yang sudah dibuka hari ini tetap bisa dibaca.",
        }
    }
    /// The word the reader's script and the statistics know it by.
    pub fn need(self) -> &'static str {
        match self {
            Lock::SignIn | Lock::TextSignIn => "masuk",
            Lock::Free | Lock::TextFree => "dukung",
            Lock::Support | Lock::TextSupport => "besok",
        }
    }
    /// What the door answers; the reader shows it with the ways to sign in and to support.
    pub fn json(self) -> Value {
        json!({ "error": self.title(), "kunci": self.need(), "teks": self.text() })
    }
    /// The same panel written by the server, for text that is part of a page. `next` is that page.
    pub fn panel(self, next: &str) -> logosid_ui::Markup {
        use logosid_ui::prelude::*;
        let to = enc(local_path(next).unwrap_or("/"));
        let support = || Button::new("Dukung").href(format!("/dukung?next={to}"));
        el("div")
            .class("ls-lock")
            .child((
                el("p").class("ls-lock__title").child(self.title()),
                el("p").child(self.text()),
                match self {
                    Lock::SignIn | Lock::TextSignIn => Some(el("p").class("ls-lock__do").child((Button::new("Masuk").href(format!("/masuk?next={to}")), support().variant(ButtonVariant::Outline)))),
                    Lock::Free | Lock::TextFree => Some(el("p").class("ls-lock__do").child(support())),
                    Lock::Support | Lock::TextSupport => None,
                },
                el("p").class("ls-lock__why").child(NOTICE),
            ))
            .render()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_may_read() {
        let mut v = Viewer { id: 7, email: "a@b.id".into(), ..Default::default() };
        v.active = true;
        assert_eq!(Viewer::from_json(&v.to_json()), Some(v));
        assert_eq!(Viewer::from_json(&json!({ "error": "x" })), None);
    }

    #[test]
    fn there_and_back() {
        let s = support_address("gerwani", "/item/GA-1");
        let next = crate::http::parse_query(s.split_once('?').unwrap().1).remove(0).1;
        assert_eq!(next, "https://gerwani.logosid.app/masuk?next=%2Fitem%2FGA-1");
        assert!(sister_address(&next).is_some());
        assert!(support_address("gerwani", "https://evil.example").contains("next%3D%252F"));
        assert_eq!(return_address("nobody", "t", "s"), None);
        assert!(Lock::SignIn.panel("/item/x").into_string().contains("/masuk?next=%2Fitem%2Fx"));
        assert!(!Lock::Free.panel("/item/x").into_string().contains("/masuk?"));
    }

    #[test]
    fn a_day_of_reading() {
        let o = Opened { ok: false, used: 2, limit: DAILY_FREE, active: false, text: false };
        assert_eq!(o.lock(), Some(Lock::Free));
        assert_eq!(Opened { active: true, ..o }.lock(), Some(Lock::Support));
        assert_eq!(Opened { ok: true, ..o }.lock(), None);
        assert_eq!(Opened { text: true, ..o }.lock(), Some(Lock::TextFree));
        assert_eq!(Lock::sign_in("teks:GA-1"), Lock::TextSignIn);
        assert!(Lock::TextFree.title().contains(&TEXTS_FREE.to_string()) && Lock::TextSupport.title().contains(&TEXTS_SUPPORT.to_string()) && TERMS.contains(&TEXTS_SUPPORT.to_string()));
        assert_eq!(Opened::from_json(&o.to_json()), Some(o));
        assert_eq!(Opened::from_json(&json!({})), None);
        // 16:59 and 17:00 UTC: midnight in Jakarta lies between them.
        assert_eq!(day(1_797_872_399) + 1, day(1_797_872_400));
        assert!(Lock::Free.title().contains(&DAILY_FREE.to_string()) && Lock::Support.title().contains(&DAILY_SUPPORT.to_string()) && TERMS.contains(&DAILY_SUPPORT.to_string()));
    }
}
