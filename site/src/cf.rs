//! A site's half of the shared sign-in, on Cloudflare (feature `cf`). See [`crate::akun`].
//!
//! The site's `wrangler.toml` binds Langka's Worker:
//!
//! ```toml
//! [[services]]
//! binding = "AKUN"
//! service = "langka"
//! ```
//!
//! In the fetch handler, `cf::refused(...)` first (403). After it and the rate limits: `if let Some(r) = cf::route(...).await? { return
//! Ok(r) }`, and `cf::viewer(...)` where a page or a document depends on who is reading.

use crate::akun::{self, Lock, Opened, Viewer};
use crate::door::{self, Place};
use crate::http::security_headers;
use crate::maze;
use serde_json::{json, Value};
use worker::{console_error, wasm_bindgen::JsValue, Context, Delay, Env, Headers, Method, Request, RequestInit, Response, Result};

fn header(req: &Request, name: &str) -> String {
    req.headers().get(name).ok().flatten().unwrap_or_default()
}

/// Whether to answer 403: the client is neither a reader's browser nor a search engine or link preview
/// ([`crate::robots::Visit`]). Ask it of everything but `robots.txt`.
pub fn refused(req: &Request) -> bool {
    let h = |name| header(req, name);
    crate::robots::Visit { user_agent: &h("user-agent"), sec_fetch_site: &h("sec-fetch-site"), accept: &h("accept"), accept_language: &h("accept-language"), asn: req.cf().and_then(|c| c.asn()).unwrap_or(0) }.refused()
}

fn cookie(req: &Request, name: &str) -> Option<String> {
    header(req, "cookie").split(';').map(str::trim).find_map(|c| c.strip_prefix(name)?.strip_prefix('=').map(str::to_string)).filter(|v| !v.is_empty())
}

/// The session token this browser sent, if it looks like one.
pub fn session(req: &Request) -> Option<String> {
    cookie(req, akun::COOKIE).filter(|t| t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()))
}

async fn put(env: &Env, what: &str, body: Value) -> Result<Response> {
    let h = Headers::new();
    h.set("content-type", "application/json")?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post).with_headers(h).with_body(Some(JsValue::from_str(&body.to_string())));
    env.service("AKUN")?.fetch(format!("https://{}/{what}", akun::INSIDE), Some(init)).await
}

/// Asks Langka; `None` when it does not answer 200.
async fn ask(env: &Env, what: &str, body: Value) -> Result<Option<Value>> {
    let mut r = put(env, what, body).await?;
    if r.status_code() != 200 {
        return Ok(None);
    }
    Ok(Some(r.json::<Value>().await?))
}

/// Who is reading. Without a session cookie nothing is asked; when Langka cannot answer, nobody is signed in.
pub async fn viewer(req: &Request, env: &Env, site: &str) -> Option<Viewer> {
    let token = session(req)?;
    match ask(env, "sesi", json!({ "token": token, "situs": site })).await {
        Ok(v) => v.as_ref().and_then(Viewer::from_json),
        Err(e) => {
            console_error!("account question failed: {e}");
            None
        }
    }
}

/// Where a visitor comes from, for Langka's notes.
fn from(req: &Request) -> Value {
    let cf = req.cf();
    json!({
        "ip": header(req, "cf-connecting-ip"),
        "asn": cf.and_then(|c| c.asn()).unwrap_or(0),
        "jaringan": cf.and_then(|c| c.as_organization()).unwrap_or_default(),
        "negara": cf.and_then(|c| c.country()).unwrap_or_default(),
        "agen": header(req, "user-agent"),
    })
}

async fn opening(req: &Request, env: &Env, site: &str, doc: &str, place: Option<&Place>) -> std::result::Result<(Opened, Value), Lock> {
    let shut = || Lock::sign_in(doc);
    let Some(token) = session(req) else { return Err(shut()) };
    let mut q = json!({ "token": token, "situs": site, "doc": doc, "dari": from(req) });
    if let Some(p) = place {
        q["toko"] = json!(p.store);
        q["berkas"] = json!(p.key);
    }
    match ask(env, "buka", q).await {
        Ok(Some(v)) => {
            let o = Opened::from_json(&v).ok_or_else(shut)?;
            o.lock().map_or(Ok((o, v)), Err)
        }
        Ok(None) => Err(shut()),
        Err(e) => {
            console_error!("opening a document: {e}");
            Err(shut())
        }
    }
}

/// Opens a document for the signed-in reader: Langka counts it against the day's limit, which holds for all
/// sites together. Ask only when everything else about the answer is right, for this uses up a document.
/// A document opened before on the same day does not count again. Without an answer the document stays closed.
///
/// For a document's OCR text, put [`akun::TEXT`] before its id: texts have a limit of their own.
pub async fn open(req: &Request, env: &Env, site: &str, doc: &str) -> std::result::Result<Opened, Lock> {
    opening(req, env, site, doc, None).await.map(|(o, _)| o)
}

/// Opens a PDF for reading as pictures of its pages, counted like [`open`]. What comes back is the door's answer to
/// the reader (JSON): how many pages, where they are (`/hal/<doc>/`), and a ticket for this reading.
pub async fn open_pages(req: &Request, env: &Env, site: &str, doc: &str, place: &Place) -> std::result::Result<String, Lock> {
    let (o, v) = opening(req, env, site, doc, Some(place)).await?;
    Ok(door::answer(doc, &o, &v))
}

/// The picture of one page, for the site's reader. Langka looks at who is asking, notes the page and has it drawn.
/// `doc` is the document as [`open_pages`] was given it.
pub async fn page(req: &Request, env: &Env, site: &str, doc: &str, place: &Place, n: u32) -> Result<Response> {
    let reader = door::from_reader(header(req, "x-ls-reader") == "1", &header(req, "sec-fetch-site"), &header(req, "sec-fetch-dest"));
    let q = json!({
        "token": session(req).unwrap_or_default(), "situs": site, "doc": doc, "toko": place.store, "berkas": place.key,
        "n": n, "langkah": header(req, door::STEP), "pembaca": reader, "dari": from(req),
    });
    let r = put(env, "halaman", q).await?;
    let h = Headers::new();
    for (k, v) in security_headers(false) {
        h.set(k, v)?;
    }
    for (k, v) in door::PICTURE_HEADERS {
        h.set(k, v)?;
    }
    if let Ok(Some(after)) = r.headers().get("retry-after") {
        h.set("retry-after", &after)?;
    }
    Ok(r.with_headers(h))
}

/// Tells Langka that a signed-in reader asked for a PDF itself, which no page of a site does: for the security page.
/// Goes out after the answer. (Who is not signed in gets nothing anyway.)
pub fn file_wanted(ctx: &Context, req: &Request, env: &Env, site: &str, doc: &str) {
    let Some(token) = session(req) else { return };
    let q = json!({ "token": token, "situs": site, "doc": doc, "rentang": header(req, "range"), "dari": from(req) });
    let env = env.clone();
    ctx.wait_until(async move {
        if let Err(e) = ask(&env, "aneh", q).await {
            console_error!("noting who asked for a PDF: {e}");
        }
    });
}

/// The most a report of the reader may be, in bytes.
const REPORT: usize = 8192;

/// The reader reports which pages were on screen, and what was tried with them (`POST /lihat`).
async fn looked(req: &Request, env: &Env, site: &str) -> Result<Response> {
    let same = matches!(header(req, "sec-fetch-site").as_str(), "" | "same-origin");
    if let (true, Some(token)) = (same, session(req)) {
        let text = req.clone()?.text().await.unwrap_or_default();
        if text.len() <= REPORT {
            if let Ok(said @ Value::Object(_)) = serde_json::from_str::<Value>(&text) {
                ask(env, "lihat", json!({ "token": token, "situs": site, "laporan": said, "dari": from(req) })).await?;
            }
        }
    }
    let h = Headers::new();
    h.set("cache-control", "no-store")?;
    Ok(Response::empty()?.with_status(204).with_headers(h))
}

fn go(to: &str, cookies: &[String]) -> Result<Response> {
    let h = Headers::new();
    for (n, v) in security_headers(false) {
        h.set(n, v)?;
    }
    h.set("location", to)?;
    h.set("cache-control", "no-store")?;
    for c in cookies {
        h.append("set-cookie", c)?;
    }
    Ok(Response::empty()?.with_status(303).with_headers(h))
}

fn set(name: &str, value: &str, seconds: i64) -> String {
    format!("{name}={value}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age={seconds}")
}

/// The mark beside the session, which the page's script may read.
fn mark(on: bool) -> String {
    format!("{}={}; Path=/; Secure; SameSite=Lax; Max-Age={}", akun::MARK, u8::from(on), if on { akun::SESSION_SECONDS } else { 0 })
}

fn token() -> String {
    let mut b = [0u8; 16];
    getrandom::getrandom(&mut b).expect("random bytes");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A page of the maze, after a while: a robot that waits here takes nothing elsewhere.
async fn decoy(url: &worker::Url) -> Result<Response> {
    Delay::from(std::time::Duration::from_millis(maze::pause(url.path()))).await;
    let h = Headers::new();
    for (n, v) in security_headers(true) {
        h.set(n, v)?;
    }
    h.set("content-type", "text/html; charset=utf-8")?;
    h.set("cache-control", "no-store")?;
    h.set("x-robots-tag", "noindex, nofollow")?;
    let origin = url.origin().ascii_serialization();
    Ok(Response::from_bytes(maze::page(&origin, url.path()).into_bytes())?.with_headers(h))
}

/// The addresses every site has: the decoy pages ([`crate::maze`]), the reader's reports (`/lihat`), and for its readers' accounts
/// `/masuk`, `/daftar`, `/masuk/selesai`, `/keluar`, `/dukung`, and `/akun` unless the site has an account page of its own (`own_account_page`).
/// `None`: the address is not one of them.
pub async fn route(req: &Request, env: &Env, site: &str, own_account_page: bool) -> Result<Option<Response>> {
    let url = req.url()?;
    let q = |name: &str| url.query_pairs().find(|(k, _)| k == name).map(|(_, v)| v.into_owned()).unwrap_or_default();
    let next = || {
        let n = if q("next").is_empty() { q("lanjut") } else { q("next") };
        akun::local_path(&n).unwrap_or("/").to_string()
    };
    let get = matches!(req.method(), Method::Get | Method::Head);
    if get && url.path().starts_with(maze::PREFIX) {
        return decoy(&url).await.map(Some);
    }
    Ok(Some(match (get, url.path().trim_end_matches('/')) {
        (true, "/masuk" | "/daftar") => {
            if viewer(req, env, site).await.is_some() {
                return go(&next(), &[mark(true)]).map(Some);
            }
            // The browser that comes back with the ticket must be the one that left.
            let state = token();
            go(&akun::sign_in_address(site, &state), &[set(akun::STATE_COOKIE, &format!("{state}.{}", crate::http::enc(&next())), 1800)])?
        }
        (true, "/masuk/selesai") => {
            let kept = cookie(req, akun::STATE_COOKIE).unwrap_or_default();
            let (state, back) = kept.split_once('.').unwrap_or(("", ""));
            let back = crate::http::parse_query(&format!("n={back}")).into_iter().next().map(|(_, v)| v).unwrap_or_default();
            let back = akun::local_path(&back).unwrap_or("/");
            let known = state.len() == 32 && crate::http::same(state, &q("state"));
            let answer = if known { ask(env, "tiket", json!({ "tiket": q("tiket"), "situs": site })).await? } else { None };
            match answer.as_ref().and_then(|a| a.get("token")).and_then(Value::as_str) {
                Some(t) => go(back, &[set(akun::COOKIE, t, akun::SESSION_SECONDS), mark(true), set(akun::STATE_COOKIE, "", 0)])?,
                None => {
                    let h = Headers::new();
                    for (n, v) in security_headers(true) {
                        h.set(n, v)?;
                    }
                    h.set("content-type", "text/html; charset=utf-8")?;
                    h.set("cache-control", "no-store")?;
                    let page = "<!doctype html><html lang=\"id\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><meta name=\"robots\" content=\"noindex\"><title>Masuk</title><p>Tautan masuk ini sudah tidak berlaku. <a href=\"/masuk\">Masuk lagi</a> atau <a href=\"/\">kembali ke beranda</a>.</p></html>";
                    Response::from_bytes(page.as_bytes().to_vec())?.with_status(400).with_headers(h)
                }
            }
        }
        (false, "/lihat") => looked(req, env, site).await?,
        (false, "/keluar") => {
            if header(req, "sec-fetch-site") != "same-origin" && header(req, "origin") != url.origin().ascii_serialization() {
                return Response::error("Ditolak.", 403).map(Some);
            }
            if let Some(t) = session(req) {
                ask(env, "keluar", json!({ "token": t, "situs": site })).await?;
            }
            go("/", &[set(akun::COOKIE, "", 0), mark(false)])?
        }
        (true, "/dukung") => go(&akun::support_address(site, &next()), &[])?,
        // First a session here, so that the account page and this site agree on who is signed in.
        (true, "/akun") if !own_account_page && session(req).is_none() => go("/masuk?next=/akun", &[])?,
        (true, "/akun") if !own_account_page => go(&format!("{}/akun", akun::LANGKA), &[])?,
        _ => return Ok(None),
    }))
}
