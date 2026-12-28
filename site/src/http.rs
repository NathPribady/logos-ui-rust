//! Query strings, signed document addresses, security headers and reading the user agent.

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

// ── Query strings ───────────────────────────────────────────────────────────

/// `cache-control` of a page that everybody sees alike: browsers ask for it each time, so that a new version of a site
/// shows at once; the edge may keep it for five minutes. Pages that differ between readers are `private, no-store`.
pub const PUBLIC_PAGE: &str = "public, max-age=0, s-maxage=300";

/// Decodes `%XX` escapes and `+` (a space in a query). Bytes that are not UTF-8 become U+FFFD.
pub fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                let hex = |c: u8| (c as char).to_digit(16);
                match (hex(b[i + 1]), hex(b[i + 2])) {
                    (Some(h), Some(l)) => {
                        out.push((h * 16 + l) as u8);
                        i += 2;
                    }
                    _ => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Encodes a value for a query or a path segment: everything but `A–Z a–z 0–9 - _ . ~` is escaped.
pub fn enc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// `a=1&b=x%20y` → `[("a", "1"), ("b", "x y")]`.
pub fn parse_query(s: &str) -> Vec<(String, String)> {
    s.trim_start_matches('?')
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decode(k), decode(v))
        })
        .collect()
}

/// The reverse of [`parse_query`].
pub fn encode_query(pairs: &[(String, String)]) -> String {
    pairs.iter().map(|(k, v)| format!("{}={}", enc(k), enc(v))).collect::<Vec<_>>().join("&")
}

// ── Hashing and comparing ───────────────────────────────────────────────────

/// SHA-256 of a text, as lowercase hex.
pub fn sha256_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// Compares two secrets without stopping at the first difference.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

// ── Signed document addresses ───────────────────────────────────────────────
//
// A document is only served to the site's own reader: its address carries an expiry and a signature,
// made for the visitor's network, so a copied address works nowhere else and not for long.

/// How long a signed address stays valid, in seconds. Signatures are made per hour, so pages stay alike
/// within the hour and can be kept at the edge.
pub const VALID_FOR: i64 = 6 * 3600;

fn mac(key: &str, subject: &str, exp: i64) -> String {
    let mut m = <Hmac<Sha256> as Mac>::new_from_slice(key.as_bytes()).expect("any key length");
    m.update(format!("{subject}|{exp}").as_bytes());
    m.finalize().into_bytes().iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// The visitor's network: the first three parts of an IPv4 address, the first three groups of an IPv6 one.
pub fn net(ip: &str) -> String {
    if ip.contains(':') {
        ip.split(':').take(3).collect::<Vec<_>>().join(":")
    } else {
        ip.rsplit_once('.').map_or(ip, |(n, _)| n).to_string()
    }
}

/// `exp.signature` for a subject (for example `GA-00012|203.0.113`), valid for at least five hours.
pub fn sign(key: &str, subject: &str, now_ms: i64) -> String {
    let hour = now_ms / 1000 / 3600 * 3600;
    let exp = hour + VALID_FOR;
    format!("{exp}.{}", mac(key, subject, exp))
}

/// Whether `token` is a valid, unexpired signature of `subject`. An empty key verifies nothing.
pub fn verify(key: &str, subject: &str, token: &str, now_ms: i64) -> bool {
    let Some((exp, sig)) = token.split_once('.') else { return false };
    let Ok(exp) = exp.parse::<i64>() else { return false };
    if key.is_empty() || exp < now_ms / 1000 || exp > now_ms / 1000 + VALID_FOR + 3600 {
        return false;
    }
    same(&mac(key, subject, exp), sig)
}

// ── User agents ─────────────────────────────────────────────────────────────

/// Automated clients, which are not counted in analytics.
pub fn is_bot(ua: &str) -> bool {
    let u = ua.to_ascii_lowercase();
    !u.starts_with("mozilla/") || ["bot", "crawl", "spider", "slurp", "headless", "scrapy", "preview", "fetch"].iter().any(|w| u.contains(w))
}

/// Browser, operating system and kind of device (`phone`, `tablet`, `desktop`), read from the user agent.
pub fn device(ua: &str) -> (&'static str, &'static str, &'static str) {
    let browser = if ua.contains("Edg/") {
        "Microsoft Edge"
    } else if ua.contains("OPR/") || ua.contains("Opera") {
        "Opera"
    } else if ua.contains("SamsungBrowser") {
        "Samsung Internet"
    } else if ua.contains("Firefox/") || ua.contains("FxiOS") {
        "Firefox"
    } else if ua.contains("Chrome/") || ua.contains("CriOS") {
        "Chrome"
    } else if ua.contains("Safari/") {
        "Safari"
    } else {
        "Other"
    };
    let os = if ua.contains("Android") {
        "Android"
    } else if ua.contains("iPhone") || ua.contains("iPad") || ua.contains("iPod") {
        "iOS"
    } else if ua.contains("Windows") {
        "Windows"
    } else if ua.contains("Mac OS X") || ua.contains("Macintosh") {
        "Mac OS X"
    } else if ua.contains("CrOS") {
        "Chrome OS"
    } else if ua.contains("Linux") {
        "Linux"
    } else {
        "Other"
    };
    let kind = if ua.contains("iPad") || (ua.contains("Android") && !ua.contains("Mobile")) || ua.contains("Tablet") {
        "tablet"
    } else if ua.contains("Mobi") || ua.contains("iPhone") {
        "phone"
    } else {
        "desktop"
    };
    (browser, os, kind)
}

// ── Security headers ────────────────────────────────────────────────────────

/// The content policy of every page: the site's own scripts, styles, images and requests only.
/// Inline `style` attributes are allowed because the reader sizes pages with them.
pub const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'self' blob:; frame-src 'self'; manifest-src 'self'; form-action 'self' https://langka.logosid.app; frame-ancestors 'self'; base-uri 'none'; object-src 'none'; upgrade-insecure-requests";

/// A looser policy for a self-contained page with inline scripts and map tiles (a museum, a map).
pub const STANDALONE_CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob: https://tile.openstreetmap.org https://*.tile.openstreetmap.org; media-src 'self'; font-src 'self' data:; connect-src 'self'; frame-ancestors 'self'; base-uri 'none'; object-src 'none'; form-action 'none'";

/// Headers for every answer. Pages (`is_html`) also get the content policy [`CSP`].
pub fn security_headers(is_html: bool) -> Vec<(&'static str, &'static str)> {
    let mut h = vec![
        ("strict-transport-security", "max-age=63072000; includeSubDomains"),
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "SAMEORIGIN"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        ("cross-origin-opener-policy", "same-origin"),
        ("cross-origin-resource-policy", "same-origin"),
        ("permissions-policy", "accelerometer=(), autoplay=(), camera=(), display-capture=(), geolocation=(), gyroscope=(), magnetometer=(), microphone=(), payment=(), usb=(), interest-cohort=(), browsing-topics=()"),
    ];
    if is_html {
        h.push(("content-security-policy", CSP));
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries() {
        let q = parse_query("?q=Api+Kartini&tahun=1959&x=%E2%80%93&bad=%zz&empty");
        assert_eq!(q[0], ("q".into(), "Api Kartini".into()));
        assert_eq!(q[2].1, "–");
        assert_eq!(q[3].1, "%zz");
        assert_eq!(q[4], ("empty".into(), "".into()));
        assert_eq!(decode("100%"), "100%");
        assert_eq!(enc("a b/–"), "a%20b%2F%E2%80%93");
        assert_eq!(parse_query(&encode_query(&q)), q);
    }

    #[test]
    fn signing() {
        let now = 1_797_790_000_000;
        let t = sign("k3y", "GA-00012", now);
        assert!(verify("k3y", "GA-00012", &t, now));
        assert!(verify("k3y", "GA-00012", &t, now + 4 * 3600 * 1000));
        assert!(!verify("k3y", "GA-00013", &t, now));
        assert!(!verify("other", "GA-00012", &t, now));
        assert!(!verify("k3y", "GA-00012", &t, now + 8 * 3600 * 1000));
        assert!(!verify("", "GA-00012", &t, now));
        assert!(!verify("k3y", "GA-00012", "garbage", now));
    }

    #[test]
    fn networks() {
        assert_eq!(net("203.0.113.45"), "203.0.113");
        assert_eq!(net("2001:db8:85a3:8d3:1319:8a2e:370:7348"), "2001:db8:85a3");
        assert_eq!(net(""), "");
    }

    #[test]
    fn agents() {
        let iphone = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1";
        assert_eq!(device(iphone), ("Safari", "iOS", "phone"));
        assert!(!is_bot(iphone));
        assert!(is_bot("Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)"));
        assert!(is_bot("curl/8.0"));
        assert!(is_bot(""));
    }
}
