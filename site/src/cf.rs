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
use crate::http::security_headers;
use crate::maze;
use serde_json::{json, Value};
use worker::{console_error, wasm_bindgen::JsValue, Delay, Env, Headers, Method, Request, RequestInit, Response, Result};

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

/// Asks Langka; `None` when it does not answer 200.
async fn ask(env: &Env, what: &str, body: Value) -> Result<Option<Value>> {
    let h = Headers::new();
    h.set("content-type", "application/json")?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post).with_headers(h).with_body(Some(JsValue::from_str(&body.to_string())));
    let mut r = env.service("AKUN")?.fetch(format!("https://{}/{what}", akun::INSIDE), Some(init)).await?;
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

/// Opens a document for the signed-in reader: Langka counts it against the day's limit, which holds for all
/// sites together. Ask only when everything else about the answer is right, for this uses up a document.
/// A document opened before on the same day does not count again. Without an answer the document stays closed.
pub async fn open(req: &Request, env: &Env, site: &str, doc: &str) -> std::result::Result<Opened, Lock> {
    let Some(token) = session(req) else { return Err(Lock::SignIn) };
    match ask(env, "buka", json!({ "token": token, "situs": site, "doc": doc })).await {
        Ok(Some(v)) => {
            let o = Opened::from_json(&v).ok_or(Lock::SignIn)?;
            o.lock().map_or(Ok(o), Err)
        }
        Ok(None) => Err(Lock::SignIn),
        Err(e) => {
            console_error!("opening a document: {e}");
            Err(Lock::SignIn)
        }
    }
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

/// The addresses every site has: the decoy pages ([`crate::maze`]), and for its readers' accounts `/masuk`, `/daftar`, `/masuk/selesai`, `/keluar`,
/// `/dukung`, and `/akun` unless the site has an account page of its own (`own_account_page`).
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
                return go(&next(), &[]).map(Some);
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
                Some(t) => go(back, &[set(akun::COOKIE, t, akun::SESSION_SECONDS), set(akun::STATE_COOKIE, "", 0)])?,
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
        (false, "/keluar") => {
            if header(req, "sec-fetch-site") != "same-origin" && header(req, "origin") != url.origin().ascii_serialization() {
                return Response::error("Ditolak.", 403).map(Some);
            }
            if let Some(t) = session(req) {
                ask(env, "keluar", json!({ "token": t, "situs": site })).await?;
            }
            go("/", &[set(akun::COOKIE, "", 0)])?
        }
        (true, "/dukung") => go(&akun::support_address(site, &next()), &[])?,
        // First a session here, so that the account page and this site agree on who is signed in.
        (true, "/akun") if !own_account_page && session(req).is_none() => go("/masuk?next=/akun", &[])?,
        (true, "/akun") if !own_account_page => go(&format!("{}/akun", akun::LANGKA), &[])?,
        _ => return Ok(None),
    }))
}
