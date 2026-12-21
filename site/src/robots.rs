//! Who may read the sites: search engines and link previews, and people in browsers.
//!
//! The rule is an allow-list. Search engines and link previews are named; every other client is refused
//! when it does not present itself as a browser, or names itself an automated client. `robots.txt` lets
//! the same search engines and previews in and asks every other crawler to stay out.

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

/// `robots.txt`: the search engines and previews may read everything but `disallow`; everyone else nothing.
/// `origin` is the site's address, for the sitemap line.
pub fn robots_txt(origin: &str, disallow: &[&str]) -> String {
    let mut s = String::new();
    for name in SEARCH_ENGINES.iter().chain(PREVIEWS) {
        s.push_str("User-agent: ");
        s.push_str(name);
        s.push('\n');
    }
    s.push_str("Allow: /\n");
    for d in disallow {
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
    fn robots_file() {
        let r = robots_txt("https://example.logosid.app/", &["/admin"]);
        assert!(r.contains("User-agent: Googlebot\n"));
        assert!(r.contains("Disallow: /admin\n"));
        assert!(r.contains("User-agent: *\nDisallow: /\n"));
        assert!(r.ends_with("Sitemap: https://example.logosid.app/sitemap.xml\n"));
    }
}
