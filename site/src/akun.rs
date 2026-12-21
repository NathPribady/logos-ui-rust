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
/// How long a session lasts, in seconds (Langka decides when it really ends).
pub const SESSION_SECONDS: i64 = 30 * 86_400;
/// Addresses in this domain are admins, and nobody else is.
pub const STAFF_DOMAIN: &str = "@logosid.app";

/// The sites that sign in through Langka: the name each uses in questions, and its address.
pub const SISTERS: &[(&str, &str)] =
    &[("perempuan", "https://perempuan.logosid.app"), ("pendidikan", "https://pendidikan.logosid.app"), ("gerwani", "https://gerwani.logosid.app"), ("papua", "https://papua.logosid.app")];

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
    /// Their "dukung" is running (or they are admins): documents are open to them.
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

/// Why a document stays closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// Nobody is signed in.
    SignIn,
    /// Signed in, without running support.
    Support,
}

/// Whether documents are closed to this reader. `None`: open.
pub fn lock(viewer: Option<&Viewer>) -> Option<Lock> {
    match viewer {
        None => Some(Lock::SignIn),
        Some(v) if v.active || v.admin => None,
        Some(_) => Some(Lock::Support),
    }
}

impl Lock {
    /// 401 or 402.
    pub fn status(self) -> u16 {
        match self {
            Lock::SignIn => 401,
            Lock::Support => 402,
        }
    }
    pub fn title(self) -> &'static str {
        "Dokumen ini terbuka untuk pendukung"
    }
    pub fn text(self) -> &'static str {
        match self {
            Lock::SignIn => "Masuk dan dukung mulai Rp15.000 per bulan. Satu dukungan membuka semua dokumen di Pustaka Langka, Ensiklopedia Perempuan, Pendidikan, dan Gerwani.",
            Lock::Support => "Anda sudah masuk. Dukung mulai Rp15.000 per bulan untuk membuka semua dokumen di Pustaka Langka, Ensiklopedia Perempuan, Pendidikan, dan Gerwani.",
        }
    }
    /// What the door answers; the reader shows it with the ways to sign in and to support.
    pub fn json(self) -> Value {
        json!({ "error": self.title(), "kunci": if self == Lock::SignIn { "masuk" } else { "dukung" }, "teks": self.text() })
    }
    /// The same panel written by the server, for text that is part of a page. `next` is that page.
    pub fn panel(self, next: &str) -> logosid_ui::Markup {
        use logosid_ui::prelude::*;
        let to = enc(local_path(next).unwrap_or("/"));
        el("div")
            .class("ls-lock")
            .child((
                el("p").class("ls-lock__title").child(self.title()),
                el("p").child(self.text()),
                el("p").class("ls-lock__do").child((
                    Button::new("Dukung").href(format!("/dukung?next={to}")),
                    (self == Lock::SignIn).then(|| Button::new("Masuk").href(format!("/masuk?next={to}")).variant(ButtonVariant::Outline)),
                )),
            ))
            .render()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_may_read() {
        assert_eq!(lock(None), Some(Lock::SignIn));
        let mut v = Viewer { id: 7, email: "a@b.id".into(), ..Default::default() };
        assert_eq!(lock(Some(&v)), Some(Lock::Support));
        v.active = true;
        assert_eq!(lock(Some(&v)), None);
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
        assert!(!Lock::Support.panel("/item/x").into_string().contains("/masuk?"));
    }
}
