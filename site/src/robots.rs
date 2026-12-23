//! Who may read the sites: search engines and link previews, and people in browsers.
//!
//! The rule is an allow-list. Search engines and link previews are named; every other client is refused
//! when it does not present itself as a browser, or names itself an automated client. `robots.txt` lets
//! the same search engines and previews in and asks every other crawler to stay out. A script that borrows a
//! browser's name is told apart by the headers such a browser always sends ([`Visit`]).

/// Search engines, which may index the public pages.
pub const SEARCH_ENGINES: &[&str] = &["Googlebot", "Bingbot", "Applebot", "DuckDuckBot"];

/// Link previews in chat and social apps, which may read a page's title and share image.
pub const PREVIEWS: &[&str] = &["facebookexternalhit", "Facebot", "Twitterbot", "LinkedInBot", "WhatsApp", "TelegramBot", "Slackbot", "Discordbot"];

/// Words that only automated clients put in their user agent.
const AUTOMATED: &[&str] = &[
    "bot",
    "crawl",
    "spider",
    "scrap",
    "slurp",
    "fetch",
    "agent",
    "-user",
    "-web/",
    "headless",
    "python",
    "curl",
    "wget",
    "httpclient",
    "httpx",
    "java/",
    "go-http",
    "okhttp",
    "axios",
    "node-",
    "libwww",
    "phantom",
    "selenium",
    "puppeteer",
    "playwright",
];

fn allowed_by_name(lower: &str) -> bool {
    let extra = ["google-inspectiontool", "applebot/"];
    !lower.contains("-extended") && (SEARCH_ENGINES.iter().chain(PREVIEWS).any(|a| lower.contains(&a.to_ascii_lowercase())) || extra.iter().any(|a| lower.contains(a)))
}

/// A search engine or a link preview.
pub fn is_welcome_crawler(user_agent: &str) -> bool {
    allowed_by_name(&user_agent.to_ascii_lowercase())
}

/// Whether to refuse a request (403): not a browser, not a search engine and not a link preview.
///
/// ```
/// use logosid_site::robots::refused;
/// let browser = "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";
/// assert!(!refused(browser));
/// assert!(!refused("Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)"));
/// assert!(!refused("WhatsApp/2.23.20.0"));
/// assert!(refused("python-requests/2.31"));
/// assert!(refused("Mozilla/5.0 (compatible; SomeCrawler/1.0)"));
/// assert!(refused(""));
/// ```
pub fn refused(user_agent: &str) -> bool {
    let u = user_agent.trim().to_ascii_lowercase();
    if allowed_by_name(&u) {
        return false;
    }
    !u.starts_with("mozilla/") || AUTOMATED.iter().any(|w| u.contains(w))
}

/// The major version after `name/` in a user agent.
fn version(lower: &str, name: &str) -> Option<u32> {
    let rest = &lower[lower.find(name)? + name.len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// A client that calls itself a recent browser but leaves out `Sec-Fetch-Site`, which those browsers send with
/// every request to a secure site: a script wearing a browser's name. Only versions that surely send it are
/// judged (Chrome and its family from 80, Firefox from 90, Safari from 17), so older browsers and the views
/// inside other apps are let through.
pub fn pretends(user_agent: &str, sec_fetch_site: &str) -> bool {
    if !sec_fetch_site.is_empty() {
        return false;
    }
    let u = user_agent.to_ascii_lowercase();
    if allowed_by_name(&u) {
        return false;
    }
    version(&u, "chrome/").is_some_and(|v| v >= 80) || version(&u, "firefox/").is_some_and(|v| v >= 90) || (u.contains("safari/") && version(&u, "version/").is_some_and(|v| v >= 17))
}

/// Networks of the large cloud providers, by number (ASN): servers, not readers. Search engines and link previews
/// that run there are let in by their name. Networks that also carry VPN readers are left out on purpose.
const CLOUDS: &[u32] = &[
    16509, 14618, 8987, // Amazon
    396982, 43515, 19527, // Google Cloud
    8075,  // Microsoft
    31898, // Oracle
    14061, // DigitalOcean
    16276, // OVH
    24940, 213230, // Hetzner
    63949,  // Linode
    20473,  // Vultr
    12876,  // Scaleway
    51167, 40021, // Contabo
    45102, 37963, // Alibaba
    132203, 45090, // Tencent
    136907, 55990, // Huawei
    396986, 138699, 150436, // ByteDance
    207990, 203020, 204287, // HostRoyale
    400463, 397731, // sellers of rented addresses
    48090, 208137, 216014, 199457, 197170, 47890, 202412, 215540, // where break-in attempts came from
];

/// Whether a request from network `asn` comes from a cloud provider's server without being a search engine or a
/// link preview. Part of [`Visit::refused`].
///
/// ```
/// use logosid_site::robots::refused_network;
/// let chrome = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
/// assert!(refused_network(16509, chrome));
/// assert!(!refused_network(7713, chrome));
/// assert!(!refused_network(8075, "Mozilla/5.0 (compatible; bingbot/2.0; +http://www.bing.com/bingbot.htm)"));
/// ```
pub fn refused_network(asn: u32, user_agent: &str) -> bool {
    CLOUDS.contains(&asn) && !is_welcome_crawler(user_agent)
}

/// What a request says about whoever sends it; a header that did not come is "".
#[derive(Clone, Copy, Debug, Default)]
pub struct Visit<'a> {
    pub user_agent: &'a str,
    pub sec_fetch_site: &'a str,
    pub accept: &'a str,
    pub accept_language: &'a str,
    /// The number of the network it comes from, 0 when that is not known.
    pub asn: u32,
}

impl Visit<'_> {
    /// The whole rule: whether to answer 403. On Cloudflare, `cf::refused` asks this of a request.
    ///
    /// ```
    /// use logosid_site::robots::Visit;
    /// let reader = Visit {
    ///     user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Safari/537.36",
    ///     sec_fetch_site: "none",
    ///     accept: "text/html,application/xhtml+xml",
    ///     accept_language: "id-ID,id;q=0.9",
    ///     asn: 7713,
    /// };
    /// assert!(!reader.refused());
    /// assert!(Visit { sec_fetch_site: "", ..reader }.refused(), "a browser says where a request comes from");
    /// assert!(Visit { accept_language: "", ..reader }.refused(), "and which languages its reader knows");
    /// assert!(Visit { accept: "text/markdown, text/html;q=0.9", ..reader }.refused(), "and never asks for Markdown");
    /// assert!(Visit { asn: 16509, ..reader }.refused());
    /// ```
    pub fn refused(&self) -> bool {
        if is_welcome_crawler(self.user_agent) {
            return false;
        }
        refused(self.user_agent) || pretends(self.user_agent, self.sec_fetch_site) || self.accept_language.trim().is_empty() || self.accept.to_ascii_lowercase().contains("markdown") || refused_network(self.asn, self.user_agent)
    }
}

/// `robots.txt`: the search engines and previews may read everything but `disallow` and the decoy pages
/// ([`crate::maze`]); everyone else nothing.
/// `origin` is the site's address, for the sitemap line.
pub fn robots_txt(origin: &str, disallow: &[&str]) -> String {
    let mut s = String::new();
    for name in SEARCH_ENGINES.iter().chain(PREVIEWS) {
        s.push_str("User-agent: ");
        s.push_str(name);
        s.push('\n');
    }
    s.push_str("Allow: /\n");
    for d in disallow.iter().chain([&crate::maze::PREFIX]) {
        s.push_str("Disallow: ");
        s.push_str(d);
        s.push('\n');
    }
    s.push_str("\nUser-agent: *\nDisallow: /\n\n");
    s.push_str(&format!("Sitemap: {}/sitemap.xml\n", origin.trim_end_matches('/')));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clients() {
        let chrome = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";
        let firefox = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0";
        let edge = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0";
        for b in [chrome, firefox, edge] {
            assert!(!refused(b), "{b}");
        }
        assert!(!refused("Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; bingbot/2.0; +http://www.bing.com/bingbot.htm) Chrome/116.0.1938.76 Safari/537.36"));
        assert!(!refused("facebookexternalhit/1.1 (+http://www.facebook.com/externalhit_uatext.php)"));
        assert!(refused("Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; ExampleBot/1.2)"));
        assert!(refused("Mozilla/5.0 (compatible; Example-User/1.0)"));
        assert!(refused("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) HeadlessChrome/120.0 Safari/537.36"));
        assert!(refused("curl/8.4.0"));
        assert!(refused("Googlebot-Extended"));
    }

    #[test]
    fn scripts_in_browser_clothes() {
        let visit = |user_agent: &'static str, sec_fetch_site: &'static str| Visit { user_agent, sec_fetch_site, accept: "text/html", accept_language: "id", asn: 7713 }.refused();
        let chrome = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";
        let borrowed = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/86.0.4240.75 Safari/537.36";
        let safari = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15";
        let old_safari = "Mozilla/5.0 (iPhone; CPU iPhone OS 15_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/15.6 Mobile/15E148 Safari/604.1";
        let in_app = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 Instagram 309.0";
        let old_chrome = "Mozilla/5.0 (Linux; Android 7.0; SM-G930) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/75.0.3770.101 Mobile Safari/537.36";
        for b in [chrome, borrowed, safari] {
            assert!(visit(b, ""), "{b}");
            assert!(!visit(b, "none") && !visit(b, "cross-site"), "{b}");
        }
        for b in [old_safari, in_app, old_chrome] {
            assert!(!visit(b, ""), "{b}");
        }
        // Search engines and previews that carry a browser's name are known by their own; they send few headers.
        for b in [
            "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; Googlebot/2.1; +http://www.google.com/bot.html) Chrome/131.0.0.0 Safari/537.36",
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_11_1) AppleWebKit/601.2.4 (KHTML, like Gecko) Version/9.0.1 Safari/601.2.4 facebookexternalhit/1.1 Facebot Twitterbot/1.0",
        ] {
            assert!(!Visit { user_agent: b, asn: 15169, ..Visit::default() }.refused(), "{b}");
        }
        assert!(Visit::default().refused());
    }

    #[test]
    fn robots_file() {
        let r = robots_txt("https://example.logosid.app/", &["/admin"]);
        assert!(r.contains("User-agent: Googlebot\n"));
        assert!(r.contains("Disallow: /admin\nDisallow: /rak/\n"));
        assert!(r.contains("User-agent: *\nDisallow: /\n"));
        assert!(r.ends_with("Sitemap: https://example.logosid.app/sitemap.xml\n"));
    }
}
