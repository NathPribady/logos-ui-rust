//! The files every site serves from one directory: the brand stylesheet, the reader, fonts, the logo and icons.
//!
//! Serve them at `/site/<VERSION>/<name>` (see [`dir`]) with a long cache: [`VERSION`] changes whenever any
//! of them does. The library's own files (`logos-ui.css`, `logos-ui.js`) come from [`logosid_ui::assets`].
//!
//! ```
//! let css = logosid_site::assets::find("logos-site.css").unwrap();
//! assert!(css.content_type.starts_with("text/css"));
//! assert!(logosid_site::assets::find("../secret").is_none());
//! ```

/// One embedded file.
#[derive(Clone, Copy, Debug)]
pub struct Asset {
    /// Path inside the directory, for example `fonts/inter-latin-wght-normal.woff2`.
    pub name: &'static str,
    /// Value for the `Content-Type` header.
    pub content_type: &'static str,
    /// The file's bytes.
    pub body: &'static [u8],
}

/// The brand stylesheet: tokens, header, footer, home, document page and reader.
pub const CSS: &str = include_str!("../assets/logos-site.css");
/// The document reader, an ES module.
pub const READER_JS: &str = include_str!("../assets/logos-reader.js");

/// Reading statistics, an ES module.
pub const TRACK_JS: &str = include_str!("../assets/logos-track.js");

/// Compares a live site with what all sites share, an ES module. No page loads it; see the README, "After every change".
pub const CHECK_JS: &str = include_str!("../assets/logos-periksa.js");

const FONT: &str = "font/woff2";
const PNG: &str = "image/png";
const SVG: &str = "image/svg+xml";

/// Every embedded file.
pub const ALL: &[Asset] = &[
    Asset { name: "logos-site.css", content_type: "text/css; charset=utf-8", body: CSS.as_bytes() },
    Asset { name: "logos-reader.js", content_type: "text/javascript; charset=utf-8", body: READER_JS.as_bytes() },
    Asset { name: "logos-track.js", content_type: "text/javascript; charset=utf-8", body: TRACK_JS.as_bytes() },
    Asset { name: "logos-periksa.js", content_type: "text/javascript; charset=utf-8", body: CHECK_JS.as_bytes() },
    Asset { name: "fonts/inter-latin-wght-normal.woff2", content_type: FONT, body: include_bytes!("../assets/fonts/inter-latin-wght-normal.woff2") },
    Asset { name: "fonts/newsreader-latin-wght-normal.woff2", content_type: FONT, body: include_bytes!("../assets/fonts/newsreader-latin-wght-normal.woff2") },
    Asset { name: "brand/favicon.ico", content_type: "image/x-icon", body: include_bytes!("../assets/brand/favicon.ico") },
    Asset { name: "brand/icon-32.png", content_type: PNG, body: include_bytes!("../assets/brand/icon-32.png") },
    Asset { name: "brand/icon-180.png", content_type: PNG, body: include_bytes!("../assets/brand/icon-180.png") },
    Asset { name: "brand/icon-512.png", content_type: PNG, body: include_bytes!("../assets/brand/icon-512.png") },
    Asset { name: "brand/logos.svg", content_type: SVG, body: include_bytes!("../assets/brand/logos.svg") },
];

/// The embedded file with this name, if there is one.
pub fn find(name: &str) -> Option<&'static Asset> {
    ALL.iter().find(|a| a.name == name)
}

/// The site favicon, for `/favicon.ico`. Pages ask for it with [`icon_version`], so a new one shows at once.
pub fn favicon() -> &'static Asset {
    find("brand/favicon.ico").expect("embedded")
}

/// The Apple touch icon, for `/apple-touch-icon.png`.
pub fn touch_icon() -> &'static Asset {
    find("brand/icon-180.png").expect("embedded")
}

const fn fnv(bytes: &[u8], mut h: u64) -> u64 {
    let mut i = 0;
    while i < bytes.len() {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x100000001b3);
        i += 1;
    }
    h
}

const fn hash_icons() -> u64 {
    let mut h = 0xcbf29ce484222325;
    h = fnv(include_bytes!("../assets/brand/favicon.ico"), h);
    fnv(include_bytes!("../assets/brand/icon-180.png"), h)
}

/// The version of the icons, for the end of their addresses (`/favicon.ico?v=…`). Browsers keep an icon for days, and
/// one that kept its address would stay the old one on the screens of everybody who has been here before.
pub fn icon_version() -> String {
    format!("{:08x}", hash_icons() as u32)
}

const fn hash_all() -> u64 {
    let mut h = 0xcbf29ce484222325;
    let mut i = 0;
    while i < ALL.len() {
        h = fnv(ALL[i].name.as_bytes(), h);
        h = fnv(ALL[i].body, h);
        i += 1;
    }
    h
}

/// A fingerprint of every file here, combined with the library's version.
pub const HASH: u64 = hash_all();

/// The directory's name for this build: eight hex digits that change whenever a file here does.
pub fn version() -> String {
    format!("{:08x}", HASH as u32)
}

/// Where the files are served: `/site/<version>`, without a trailing slash.
pub fn dir() -> String {
    format!("/site/{}", version())
}

const fn hash_ui() -> u64 {
    let all = logosid_ui::assets::ALL;
    let mut h = 0xcbf29ce484222325;
    let mut i = 0;
    while i < all.len() {
        h = fnv(all[i].name.as_bytes(), h);
        h = fnv(all[i].body.as_bytes(), h);
        i += 1;
    }
    h
}

/// A fingerprint of the library's stylesheet and script.
pub const UI_HASH: u64 = hash_ui();

/// The library's directory: `/assets/<logosid-ui version>-<fingerprint>`. The fingerprint changes with the files,
/// so a site that takes a newer commit of the library never meets a copy of the old files kept by a browser.
pub fn ui_dir() -> String {
    format!("/assets/{}-{:08x}", logosid_ui::assets::VERSION, UI_HASH as u32)
}

/// Answers a request path under `/site/` or `/assets/`: `(content type, bytes)`.
/// Any version is accepted, so a page cached before a deploy still finds its files.
pub fn serve(path: &str) -> Option<(&'static str, &'static [u8])> {
    let rest = path.strip_prefix("/site/").map(|r| ("site", r)).or_else(|| path.strip_prefix("/assets/").map(|r| ("ui", r)))?;
    let (kind, rest) = rest;
    let (_version, name) = rest.split_once('/')?;
    if kind == "site" {
        find(name).map(|a| (a.content_type, a.body))
    } else {
        logosid_ui::assets::find(name).map(|a| (a.content_type, a.body.as_bytes()))
    }
}

/// Cache header for these files: kept for good, the address changes with them.
pub const CACHE_FOREVER: &str = "public, max-age=31536000, immutable";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_on_disk_is_embedded() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");
        let mut on_disk = Vec::new();
        for dir in ["", "fonts", "brand"] {
            for e in std::fs::read_dir(format!("{root}/{dir}")).unwrap() {
                let e = e.unwrap();
                if e.file_type().unwrap().is_file() {
                    let name = e.file_name().into_string().unwrap();
                    on_disk.push(if dir.is_empty() { name } else { format!("{dir}/{name}") });
                }
            }
        }
        on_disk.sort();
        let mut embedded: Vec<&str> = ALL.iter().map(|a| a.name).collect();
        embedded.sort();
        assert_eq!(on_disk, embedded);
    }

    /// The visual guideline knows two typefaces, both upright. Emphasis is weight, or colour in a heading.
    #[test]
    fn two_typefaces_and_no_italics() {
        assert!(!CSS.contains("italic;") && !CSS.contains("oblique"));
        assert_eq!(CSS.matches("@font-face").count(), 2);
        for value in CSS.split("font-family: ").skip(1).map(|v| v.split([';', '}']).next().unwrap().trim()) {
            assert!(["\"Newsreader\"", "\"Inter\"", "var(--ls-serif)", "var(--lg-font-sans)"].contains(&value), "{value}");
        }
        assert!(CSS.contains(".ls-hero h1 span { color: var(--ls-spot); }"));
    }

    /// White space comes from the scale too: below the header no margin, padding or gap of 4 pixels or more is a number.
    #[test]
    fn white_space_comes_from_the_scale() {
        let below = CSS.split_once("Titles and text").unwrap().1;
        for declaration in below.split([';', '{', '}']).map(str::trim) {
            let Some((name, value)) = declaration.split_once(": ") else { continue };
            if !["margin", "padding", "gap"].iter().any(|n| name.starts_with(n) || name.ends_with(n)) {
                continue;
            }
            for number in value.split([' ', '(']).filter_map(|w| w.strip_suffix("px")).filter_map(|n| n.parse::<f32>().ok()) {
                assert!(number.abs() < 4.0, "{declaration}");
            }
        }
    }

    /// Sizes and corners come from the shared scale, so the sites cannot drift apart. The header and the name on a
    /// home page have sizes of their own.
    #[test]
    fn sizes_and_corners_come_from_the_scale() {
        for rule in CSS.split('{').filter_map(|part| part.split_once('}')).map(|(body, _)| body) {
            for (what, scale) in [("font-size: ", "var(--l"), ("border-radius: ", "var(--l")] {
                for value in rule.split(what).skip(1).map(|v| v.split([';', '}']).next().unwrap().trim()) {
                    let own = ["1.2rem", "1.05rem", "1rem", "0"].contains(&value) || value.contains("5.2rem");
                    assert!(value.starts_with(scale) || own, "{what}{value}");
                }
            }
        }
    }

    #[test]
    fn serving() {
        assert!(serve(&format!("{}/logos-site.css", dir())).is_some());
        assert!(serve("/site/00000000/fonts/inter-latin-wght-normal.woff2").is_some());
        assert!(serve(&format!("{}/logos-ui.css", ui_dir())).is_some());
        assert!(serve("/site/x/../../etc").is_none());
        assert!(serve("/other/x/logos-site.css").is_none());
        assert_eq!(version().len(), 8);
    }
}
