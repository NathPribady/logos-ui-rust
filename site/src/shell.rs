//! The page around a body: head, header, phone menu and footer, the same on every Logos ID site.
//!
//! A site describes itself once in a [`Site`] (name, address, menu, footer column) and renders each page
//! with [`Site::render`] and a [`Page`] (title, description, canonical path, share image, …).
//!
//! ```
//! use logosid_site::{Link, Page, Site};
//! use logosid_ui::prelude::*;
//!
//! const SITE: Site = Site {
//!     name: "Ensiklopedia Contoh",
//!     origin: "https://contoh.logosid.app",
//!     home_title: "Ensiklopedia Contoh: arsip contoh",
//!     description: "Arsip contoh.",
//!     tagline: "Arsip contoh. Gratis untuk semua.",
//!     nav: &[Link::new("/arsip", "Arsip"), Link::new("/tentang", "Tentang")],
//!     ..Site::DEFAULT
//! };
//! let html = SITE.render(Page { title: "Arsip", path: "/arsip", active: "/arsip", ..Page::default() }, Container::new("…"));
//! assert!(html.contains("<title>Arsip · Ensiklopedia Contoh</title>"));
//! assert!(html.contains("Jaringan Logos ID"));
//! assert!(html.contains("https://contoh.logosid.app/arsip"));
//! ```

use crate::assets;
use crate::maze;
use crate::network;
use crate::text::{clip, esc};
use logosid_ui::locale;
use logosid_ui::prelude::*;

/// A link in a menu or the footer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub href: &'static str,
    pub label: &'static str,
}

impl Link {
    pub const fn new(href: &'static str, label: &'static str) -> Self {
        Link { href, label }
    }
}

/// What a site says about itself. Write it once as a `const`.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    /// The site's name, for example `Ensiklopedia Gerwani`. It stands beside the logo in the header.
    pub name: &'static str,
    /// Its address, for example `https://gerwani.logosid.app` (no trailing slash).
    pub origin: &'static str,
    /// The home page's title: what the site is, for search results and shared links.
    pub home_title: &'static str,
    /// The description of pages that have none of their own.
    pub description: &'static str,
    /// One line under the name in the footer.
    pub tagline: &'static str,
    /// The header menu.
    pub nav: &'static [Link],
    /// More links under "Lainnya" in the header. Empty: no such menu.
    pub more: &'static [Link],
    /// The footer's first column: its title and links. Empty links: the header menu is used.
    pub explore_title: &'static str,
    pub explore: &'static [Link],
    /// Links in the footer's "Tentang" column, before "Dukung kami" and the contact address.
    pub about: &'static [Link],
    /// Where readers support the site: the network's donation page, or the site's own page (a path).
    pub donate: &'static str,
    /// The support link's name in the phone menu.
    pub donate_label: &'static str,
    /// A line at the bottom of the footer, before the copyright. Empty: none.
    pub footer_note: &'static str,
    /// The share image of pages that have none of their own: address and size.
    pub share_image: &'static str,
    pub share_size: (u32, u32),
}

impl Site {
    /// Defaults for every field; a site overrides what is its own.
    pub const DEFAULT: Site = Site {
        name: "",
        origin: "",
        home_title: "",
        description: "",
        tagline: "",
        nav: &[],
        more: &[],
        explore_title: "Jelajahi",
        explore: &[],
        about: &[Link::new("/tentang", "Tentang kami")],
        donate: network::DONATE,
        donate_label: "Dukung Logos ID",
        footer_note: "",
        share_image: "",
        share_size: (1200, 630),
    };

    /// `target` and `rel` of the support links: a page elsewhere opens in a new tab, the site's own in the same.
    fn donate_target(&self) -> (Option<&'static str>, Option<&'static str>) {
        if self.donate.starts_with('/') {
            (None, None)
        } else {
            (Some("_blank"), Some("noopener"))
        }
    }

    /// The full address of a path on this site.
    pub fn url(&self, path: &str) -> String {
        if path.starts_with("http://") || path.starts_with("https://") {
            path.to_string()
        } else {
            format!("{}{}", self.origin, path)
        }
    }
}

/// One page's own details. Every field has a default; see [`Page::default`].
#[derive(Clone, Debug, Default)]
pub struct Page<'a> {
    /// The page's title, before " · <site name>". Empty: the site's home title.
    pub title: &'a str,
    /// For search results and link previews. Empty: the site's description.
    pub description: &'a str,
    /// The header link to mark as the current section (its `href`).
    pub active: &'a str,
    /// The canonical path, for example `/teks/3`. Empty: no canonical address.
    pub path: &'a str,
    /// Kept out of search engines (searches, accounts, reading views).
    pub noindex: bool,
    /// The page is in English (the team's own pages); all others are in Indonesian.
    pub english: bool,
    /// The share image: a path or an address, with its size and description. None: the site's image.
    pub image: Option<(String, u32, u32)>,
    pub image_alt: &'a str,
    /// `og:type`, `website` unless set.
    pub og_type: &'a str,
    /// Structured data for search engines (JSON-LD), already serialised.
    pub json_ld: Option<String>,
    /// The account link at the end of the header: its address and its name (sign in, or the reader's name). The bar
    /// shows a person; the name is for screen readers, the tooltip and the menu on phones. None: no accounts.
    pub account: Option<(String, String)>,
    /// The page has the document reader: its script is fetched early.
    pub reader: bool,
    /// The site's own stylesheets and module scripts.
    pub stylesheets: Vec<String>,
    pub scripts: Vec<String>,
    /// Extra elements for `<head>`, already escaped.
    pub head: String,
    /// Class of `<main>`. Empty: `ls-main`.
    pub main_class: &'a str,
    /// No footer (a full-screen reading view).
    pub bare: bool,
}

impl Site {
    /// The `<title>` of a page.
    pub fn title(&self, page_title: &str) -> String {
        if page_title.is_empty() || page_title == self.name {
            if self.home_title.is_empty() {
                self.name.to_string()
            } else {
                self.home_title.to_string()
            }
        } else {
            format!("{page_title} · {}", self.name)
        }
    }

    /// The header: the Logos logo and the site's name, the menu, the network, the account and Dukung.
    pub fn header(&self, active: &str, account: Option<&(String, String)>) -> Markup {
        let dir = assets::dir();
        let mut items: Vec<Markup> = self.nav.iter().map(|l| NavLink::new(l.href, l.label).active(active == l.href).render()).collect();
        if !self.more.is_empty() {
            items.push(NavDropdown::new("Lainnya", fragment(self.more.iter().map(|l| NavDropdownLink::new(l.href, l.label)))).active(self.more.iter().any(|l| l.href == active)).render());
        }
        items.push(NavDropdown::new("Jaringan", fragment(network::others(self.origin).map(|m| NavDropdownLink::new(m.url, m.name).attr("target", "_blank").attr("rel", "noopener")))).class("ls-network").render());
        // On phones the account and Dukung move from the bar into the menu.
        if let Some((href, label)) = account {
            items.push(NavLink::new(href.clone(), label.as_str()).class("ls-phone").render());
        }
        let (target, rel) = self.donate_target();
        items.push(NavLink::new(self.donate, self.donate_label).class("ls-phone ls-nav-dukung").attr("target", target).attr("rel", rel).render());

        let end = (
            account.map(|(href, label)| Button::new(raw(PERSON)).href(href.as_str()).variant(ButtonVariant::Ghost).size(ButtonSize::Icon).class("ls-desk ls-account").aria_label(label.as_str()).attr("title", label.as_str())),
            Button::new("Dukung").href(self.donate).size(ButtonSize::Sm).class("ls-desk").attr("target", target).attr("rel", rel),
        );
        Navbar::new(fragment(items))
            .brand(
                el("a")
                    .attr("href", "/")
                    .class("ls-mast")
                    .attr("aria-label", format!("{}, Logos ID, beranda", self.name))
                    .child((el("img").attr("src", format!("{dir}/brand/logos.svg")).attr("alt", "").attr("width", "73").attr("height", "32"), el("b").child(self.name))),
            )
            .end(end)
            .label("Utama")
            .render()
    }

    /// The footer: the site, its sections, the network and the contact address.
    pub fn footer(&self) -> Markup {
        let dir = assets::dir();
        let (target, rel) = self.donate_target();
        let explore = if self.explore.is_empty() { self.nav } else { self.explore };
        Footer::new((
            FooterColumn::new(self.explore_title, fragment(explore.iter().map(|l| FooterLink::new(l.href, l.label)))),
            FooterColumn::new("Jaringan Logos ID", fragment(network::others(self.origin).map(|m| FooterLink::new(m.url, m.name)))),
            FooterColumn::new("Tentang", (fragment(self.about.iter().map(|l| FooterLink::new(l.href, l.label))), FooterLink::new(self.donate, "Dukung kami"), FooterLink::new(format!("mailto:{}", network::EMAIL), network::EMAIL))),
        ))
        .brand((
            el("p").class("ls-foot-name").child((el("img").attr("src", format!("{dir}/brand/icon-180.png")).attr("alt", "Logos ID").attr("width", "36").attr("height", "36"), self.name)),
            Text::new(self.tagline).size(TextSize::Sm).tone(TextTone::Muted),
            Button::new("Dukung").href(self.donate).size(ButtonSize::Sm).attr("target", target).attr("rel", rel),
        ))
        .bottom(el("span").child(if self.footer_note.is_empty() { format!("© {} Logos ID", network::year()) } else { format!("{} © {} Logos ID", self.footer_note, network::year()) }))
        .render()
    }

    /// The `<head>` additions: fonts, icons, canonical address, share card, structured data.
    pub fn head(&self, p: &Page, title: &str, description: &str) -> String {
        let dir = assets::dir();
        let mut h = String::new();
        for f in ["inter-latin-wght-normal", "newsreader-latin-wght-normal"] {
            h.push_str(&format!("<link rel=\"preload\" href=\"{dir}/fonts/{f}.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>"));
        }
        let icons = assets::icon_version();
        h.push_str(&format!("<link rel=\"icon\" href=\"/favicon.ico?v={icons}\" sizes=\"any\">"));
        h.push_str(&format!("<link rel=\"icon\" type=\"image/png\" sizes=\"32x32\" href=\"{dir}/brand/icon-32.png\">"));
        h.push_str(&format!("<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png?v={icons}\">"));
        h.push_str("<meta name=\"theme-color\" content=\"#ed166b\"><meta name=\"author\" content=\"Logos ID\">");
        if !p.path.is_empty() {
            let c = esc(&self.url(p.path));
            h.push_str(&format!("<link rel=\"canonical\" href=\"{c}\"><meta property=\"og:url\" content=\"{c}\"><link rel=\"alternate\" hreflang=\"id\" href=\"{c}\">"));
        }
        if p.noindex {
            h.push_str("<meta name=\"robots\" content=\"noindex\">");
        }
        let (image, w, ht) = match &p.image {
            Some((src, w, ht)) => (self.url(src), *w, *ht),
            None => (self.url(self.share_image), self.share_size.0, self.share_size.1),
        };
        let og_type = if p.og_type.is_empty() { "website" } else { p.og_type };
        let share_desc = clip(description, 200);
        for (k, v) in [("og:title", title), ("og:description", share_desc.as_str()), ("og:site_name", self.name), ("og:type", og_type), ("og:locale", "id_ID")] {
            h.push_str(&format!("<meta property=\"{k}\" content=\"{}\">", esc(v)));
        }
        let alt = if p.image_alt.is_empty() { title } else { p.image_alt };
        if !self.share_image.is_empty() || p.image.is_some() {
            h.push_str(&format!(
                "<meta property=\"og:image\" content=\"{i}\"><meta property=\"og:image:width\" content=\"{w}\"><meta property=\"og:image:height\" content=\"{ht}\"><meta property=\"og:image:alt\" content=\"{a}\"><meta name=\"twitter:image\" content=\"{i}\">",
                i = esc(&image),
                a = esc(alt)
            ));
        }
        h.push_str(&format!("<meta name=\"twitter:card\" content=\"summary_large_image\"><meta name=\"twitter:title\" content=\"{}\"><meta name=\"twitter:description\" content=\"{}\">", esc(title), esc(&share_desc)));
        if p.reader {
            h.push_str(&format!("<link rel=\"modulepreload\" href=\"{dir}/logos-reader.js\">"));
        }
        if let Some(ld) = &p.json_ld {
            h.push_str(&format!("<script type=\"application/ld+json\">{}</script>", ld.replace("</", "<\\/")));
        }
        h.push_str(&p.head);
        h
    }

    /// The whole page around a body.
    pub fn render(&self, p: Page, body: impl Render) -> String {
        let title = self.title(p.title);
        let description = if p.description.is_empty() { self.description } else { p.description };
        let meta_desc = clip(description, 160);
        let head = self.head(&p, &title, description);
        let dir = assets::dir();
        let seed = if p.path.is_empty() { title.as_str() } else { p.path };
        let words = if p.english { &locale::EN } else { &locale::ID };
        let main_class = if p.main_class.is_empty() { "ls-main" } else { p.main_class };
        let mut doc = Document::new(title.as_str()).description(meta_desc).theme(Theme::Light).fixed_theme(true).lang(if p.english { "en" } else { "id" }).assets(assets::ui_dir()).stylesheet(format!("{dir}/logos-site.css"));
        for s in &p.stylesheets {
            doc = doc.stylesheet(s);
        }
        for s in &p.scripts {
            doc = doc.module(s);
        }
        if p.reader {
            doc = doc.module(format!("{dir}/logos-reader.js"));
        }
        let doc = doc.head(raw(head)).body((SkipLink::new(), self.header(p.active, p.account.as_ref()), el("main").attr("id", "main").class(main_class).child((body, maze::entrance(self.origin, seed))), (!p.bare).then(|| self.footer())));
        locale::with(words, || doc.render().into_string())
    }
}

impl Site {
    /// The page for somebody who asks for more pages than a person reads: answer 429 with it, and `retry-after`.
    pub fn busy(&self) -> String {
        let head = el("header").class("ls-pagehead").child((el("h1").child("Sebentar, ya"), el("p").child("Terlalu banyak halaman dibuka sekaligus dari jaringan ini. Tunggu satu menit, lalu muat ulang halaman ini.")));
        self.render(Page { title: "Terlalu banyak permintaan", noindex: true, ..Page::default() }, Container::new(head))
    }
}

/// What the page of an address that does not exist says, in the same words on every site: the head, the site's search
/// box (`search` is its address and the hint in it) and a few ways on. Put it into the site's container and answer 404.
pub fn lost(search: Option<(&str, &str)>, ways: &[Link]) -> Markup {
    let head = el("header").class("ls-pagehead").child((el("h1").child("Halaman tidak ditemukan"), el("p").child("Alamatnya mungkin salah ketik, atau halamannya sudah dipindahkan.")));
    let form = search.map(|(action, hint)| {
        el("form")
            .class("ls-search")
            .attr("role", "search")
            .attr("action", action)
            .attr("method", "get")
            .child((SearchInput::new().name("q").placeholder(hint).aria_label(hint).size(ControlSize::Lg), Button::new("Cari").kind(ButtonType::Submit).size(ButtonSize::Lg)))
    });
    let ways = (!ways.is_empty()).then(|| el("p").class("ls-hero__links").child(fragment(ways.iter().map(|l| el("a").attr("href", l.href).child(l.label)))));
    (head, form, ways).render()
}

/// A person, for the link to the reader's account.
const PERSON: &str = "<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><circle cx=\"12\" cy=\"8\" r=\"3.8\"/><path d=\"M4.5 20c.9-3.8 3.9-5.8 7.5-5.8s6.6 2 7.5 5.8\"/></svg>";

#[cfg(test)]
mod tests {
    use super::*;

    const S: Site = Site {
        name: "Ensiklopedia Gerwani",
        origin: "https://gerwani.logosid.app",
        home_title: "",
        description: "Arsip Gerwani.",
        tagline: "Sebuah proyek Logos ID.",
        nav: &[Link::new("/arsip", "Arsip"), Link::new("/teks", "Teks")],
        more: &[Link::new("/peta", "Peta")],
        share_image: "/static/opengraph.jpg",
        ..Site::DEFAULT
    };

    #[test]
    fn page() {
        let html = S.render(Page { title: "Arsip", path: "/arsip", active: "/arsip", account: Some(("/masuk".into(), "Masuk".into())), reader: true, json_ld: Some("{\"a\":\"</script>\"}".into()), ..Page::default() }, el("p").child("isi"));
        assert!(html.contains("<title>Arsip · Ensiklopedia Gerwani</title>"));
        assert!(html.contains("rel=\"canonical\" href=\"https://gerwani.logosid.app/arsip\""));
        assert!(html.contains("og:image\" content=\"https://gerwani.logosid.app/static/opengraph.jpg\""));
        assert!(html.contains("Lainnya"));
        assert!(html.contains("Jaringan Logos ID"));
        assert!(html.contains("https://pendidikan.logosid.app"));
        assert!(!html.contains("href=\"https://gerwani.logosid.app\" target"), "the site leaves itself out of the network");
        assert!(html.contains("logos-reader.js"));
        assert!(html.contains("<\\/script>"));
        assert!(html.contains("class=\"ls-main\""));
        assert!(html.contains("langka@logosid.app"));
        assert!(html.contains("class=\"lg-btn ls-desk ls-account\"") && html.contains("aria-label=\"Masuk\"") && html.contains("title=\"Masuk\""), "the bar shows a person with a name");
        assert!(html.contains(">Masuk</a>"), "the phone menu says it in words");
        assert_eq!(html.matches("href=\"/rak/").count(), 1, "one door to the decoy pages");
    }

    #[test]
    fn the_header_is_the_logo_and_the_name() {
        let html = S.render(Page::default(), "");
        let header = &html[html.find("<header").unwrap()..html.find("</header>").unwrap()];
        let dir = assets::dir();
        assert!(header.contains(&format!("src=\"{dir}/brand/logos.svg\"")));
        assert!(header.contains("<b>Ensiklopedia Gerwani</b>"));
        assert!(header.contains("aria-label=\"Ensiklopedia Gerwani, Logos ID, beranda\""));
        assert!(!header.contains("<small>") && !header.contains("Jaringan Logos ID"), "the logo says whose site it is");
        assert!(assets::find("brand/logos.svg").unwrap().body.starts_with(b"<svg "));
        assert!(html.contains(&format!("src=\"{dir}/brand/icon-180.png\" alt=\"Logos ID\"")), "the footer has the icon with the word");
        // The icons of the browser tab and the home screen are the square ones.
        // Their addresses change with them: a browser that keeps the old one asks for the new one at the next page.
        let icons = assets::icon_version();
        assert!(html.contains(&format!("<link rel=\"icon\" href=\"/favicon.ico?v={icons}\" sizes=\"any\">")));
        assert!(html.contains(&format!("sizes=\"32x32\" href=\"{dir}/brand/icon-32.png\"")));
        assert!(html.contains(&format!("<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png?v={icons}\">")));
    }

    #[test]
    fn an_address_that_does_not_exist() {
        let html = lost(Some(("/cari", "Cari judul")), &[Link::new("/", "Beranda"), Link::new("/teks", "Teks")]).into_string();
        assert!(html.contains("<header class=\"ls-pagehead\"><h1>Halaman tidak ditemukan</h1>"));
        assert!(html.contains("action=\"/cari\"") && html.contains("placeholder=\"Cari judul\""));
        assert!(html.contains("<p class=\"ls-hero__links\"><a href=\"/\">Beranda</a><a href=\"/teks\">Teks</a></p>"));
        let bare = lost(None, &[]).into_string();
        assert!(!bare.contains("<form") && !bare.contains("ls-hero__links"));
    }

    #[test]
    fn too_many_pages_at_once() {
        let html = S.busy();
        assert!(html.contains("<h1>Sebentar, ya</h1>") && html.contains("noindex") && html.contains("</html>"));
    }

    #[test]
    fn own_support_page() {
        let html = Site { donate: "/dukung", donate_label: "Dukung Pustaka", ..S }.render(Page::default(), "");
        assert!(html.contains("Dukung Pustaka"));
        assert!(html.contains("href=\"/dukung\""));
        assert!(!html.contains("target=\"_blank\" href=\"/dukung\"") && !html.contains("href=\"/dukung\" target"));
        let network = S.render(Page::default(), "");
        assert!(network.contains("target=\"_blank\""));
        assert!(network.contains("Dukung Logos ID"));
    }

    #[test]
    fn languages() {
        assert!(S.render(Page::default(), "").contains("<html lang=\"id\""));
        assert!(S.render(Page { english: true, ..Page::default() }, "").contains("<html lang=\"en\""));
    }

    #[test]
    fn titles() {
        assert_eq!(S.title(""), "Ensiklopedia Gerwani");
        assert_eq!(Site { home_title: "Rumah", ..S }.title(""), "Rumah");
        assert_eq!(S.title("Teks"), "Teks · Ensiklopedia Gerwani");
    }
}
