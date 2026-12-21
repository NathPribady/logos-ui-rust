//! The document reader's frame: a toolbar and the pages, filled in by `logos-reader.js`.
//!
//! ```
//! use logosid_site::reader::Reader;
//! use logosid_ui::prelude::*;
//!
//! let html = Reader::door("/izin/GA-00012", "GA-00012").cover("/cover/GA-00012.jpg").render();
//! assert!(html.as_str().contains("data-src=\"/izin/GA-00012\""));
//! assert!(html.as_str().contains("Salin tautan"));
//! ```

use logosid_ui::prelude::*;

/// Where the reader gets the pages from.
#[derive(Clone, Debug)]
enum Source {
    /// A door on the site that answers with the document's signed address or its page images.
    Door(String),
    /// The PDF's own (signed) address.
    File(String),
    /// Scans: one image address per page.
    Images(Vec<String>),
}

/// The reader for one document.
#[derive(Clone, Debug)]
pub struct Reader {
    source: Source,
    doc: String,
    cover: Option<String>,
    header: Option<String>,
    note: Option<String>,
    link: bool,
    tall: bool,
}

impl Reader {
    /// A document reached through the site's door (`/izin/<id>`), the way every site should serve documents.
    pub fn door(src: impl Into<String>, doc: impl Into<String>) -> Self {
        Reader::new(Source::Door(src.into()), doc.into())
    }
    /// A PDF at its own signed address.
    pub fn file(src: impl Into<String>, doc: impl Into<String>) -> Self {
        Reader::new(Source::File(src.into()), doc.into())
    }
    /// Scans, one image per page.
    pub fn images(list: Vec<String>, doc: impl Into<String>) -> Self {
        Reader::new(Source::Images(list), doc.into())
    }
    fn new(source: Source, doc: String) -> Self {
        Reader { source, doc, cover: None, header: None, note: None, link: true, tall: false }
    }
    /// An image shown as page 1 at once, while the document loads.
    pub fn cover(mut self, src: impl Into<String>) -> Self {
        self.cover = Some(src.into());
        self
    }
    /// The header the site requires on document requests, when it is not `x-ls-reader`.
    pub fn header(mut self, name: impl Into<String>) -> Self {
        self.header = Some(name.into());
        self
    }
    /// The text shown before the pages load (or instead of them, when a script cannot run).
    pub fn note(mut self, text: impl Into<String>) -> Self {
        self.note = Some(text.into());
        self
    }
    /// Fills the window's height: for a page that is only the reader.
    pub fn tall(mut self) -> Self {
        self.tall = true;
        self
    }
    /// Without the "copy a link to this page" button.
    pub fn without_link(mut self) -> Self {
        self.link = false;
        self
    }
}

fn button(act: &str, label: &str, wide: impl Render, narrow: Option<&str>) -> El {
    let b = el("button").attr("type", "button").class("lg-btn").attr("data-variant", "outline").attr("data-size", "sm").attr("data-act", act).attr("aria-label", label);
    match narrow {
        Some(n) => b.child((el("span").class("ls-wide").child(wide), el("span").class("ls-narrow").attr("aria-hidden", "true").child(n.to_string()))),
        None => b.child(wide),
    }
}

impl Render for Reader {
    fn render_to(&self, out: &mut String) {
        let mut frame = el("section").class(if self.tall { "ls-pdf ls-pdf--tall" } else { "ls-pdf" }).attr("aria-label", "Pembaca dokumen").attr("data-doc", self.doc.as_str());
        frame = match &self.source {
            Source::Door(s) => frame.attr("data-src", s.as_str()),
            Source::File(s) => frame.attr("data-src", s.as_str()).attr("data-door", "false"),
            Source::Images(list) => {
                let json = format!("[{}]", list.iter().map(|u| format!("\"{}\"", u.replace('\\', "\\\\").replace('"', "\\\""))).collect::<Vec<_>>().join(","));
                frame.attr("data-images", json)
            }
        };
        if let Some(c) = &self.cover {
            frame = frame.attr("data-cover", c.as_str());
        }
        // A document counts against the reader's day, so it opens when asked for, not when its page is.
        if matches!(self.source, Source::Door(_)) {
            frame = frame.attr("data-ask", if self.tall { "false" } else { "true" });
        }
        if let Some(h) = &self.header {
            frame = frame.attr("data-header", h.as_str());
        }
        let bar = el("div").class("ls-pdf__bar").child((
            button("prev", "Halaman sebelumnya", "‹", None),
            el("span").class("ls-pdf__count").attr("aria-live", "polite").child("Memuat…"),
            button("next", "Halaman berikutnya", "›", None),
            el("span").class("ls-pdf__gap"),
            self.link.then(|| button("link", "Salin tautan ke halaman ini", "Salin tautan", Some("Tautan"))),
            button("out", "Perkecil", "−", None),
            button("in", "Perbesar", "+", None),
            button("full", "Baca dalam layar penuh", "Layar penuh", Some("Penuh")),
        ));
        // The cover is in the page itself, so it shows before any script runs.
        let first = match &self.cover {
            Some(c) => el("div").class("ls-pdf__page ls-pdf__cover").child(el("img").attr("src", c.as_str()).attr("alt", "").attr("fetchpriority", "high").attr("decoding", "async")).render(),
            None => el("p").class("ls-pdf__note").child(self.note.clone().unwrap_or_else(|| "Dokumen sedang dimuat.".into())).render(),
        };
        let pages = el("div").class("ls-pdf__pages").attr("tabindex", "0").attr("aria-label", "Halaman dokumen").child((first, raw("<noscript><p class=\"ls-pdf__note\">Aktifkan JavaScript untuk membaca dokumen ini.</p></noscript>")));
        let door = matches!(self.source, Source::Door(_));
        frame.child((bar, pages)).render_to(out);
        // Why reading is limited, below every document that is counted.
        if door {
            el("p").class("ls-why").child((crate::akun::NOTICE, " ", crate::akun::TERMS)).render_to(out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources() {
        let f = Reader::file("/f/x.pdf?t=1.ab", "TSE-1").render().into_string();
        assert!(f.contains("data-door=\"false\""));
        let i = Reader::images(vec!["/m/a.jpg".into(), "/m/b\".jpg".into()], "K-1").without_link().render().into_string();
        assert!(i.contains("data-images="));
        assert!(!i.contains("Salin tautan") && !i.contains("ls-why"));
        let d = Reader::door("/izin/GA-1", "GA-1").header("x-gw-reader").render().into_string();
        assert!(d.contains("data-header=\"x-gw-reader\""));
        assert!(d.contains("data-act=\"full\"") && d.contains("data-ask=\"true\"") && d.contains(crate::akun::NOTICE));
        let c = Reader::door("/izin/GA-1", "GA-1").cover("/c.jpg").tall().render().into_string();
        assert!(c.contains("ls-pdf--tall"));
        assert!(c.contains("ls-pdf__cover\"><img src=\"/c.jpg\""));
    }
}
