//! The home page, in the same order on every site, so that a reader who knows one knows them all:
//!
//! 1. `ls-hero`: the name, one sentence, and one thing to do (a search, a button);
//! 2. a [`part`] with three things to begin with, chosen by hand;
//! 3. [`doors`]: up to four ways further in; everything else stands on the pages behind them;
//! 4. [`last_word`]: who makes this, and how to help.
//!
//! A home page answers "what is this?" and "where do I begin?". Tables, complete lists and explanations have pages of
//! their own.

use logosid_ui::prelude::*;

/// One way further into a site.
pub struct Door<'a> {
    pub href: &'a str,
    pub title: &'a str,
    /// What is behind it, in one short sentence.
    pub text: &'a str,
}

impl<'a> Door<'a> {
    pub const fn new(href: &'a str, title: &'a str, text: &'a str) -> Self {
        Door { href, title, text }
    }
}

/// The ways further in, side by side; a list on phones. Four at most: more is a menu, not an invitation.
///
/// ```
/// use logosid_site::home::{doors, Door};
/// let html = doors("Jelajahi", &[Door::new("/linimasa", "Linimasa", "Dari penembakan Trisakti sampai sekarang.")]).into_string();
/// assert!(html.contains("<a href=\"/linimasa\"><strong>Linimasa</strong><span>Dari penembakan Trisakti sampai sekarang.</span></a>"));
/// ```
pub fn doors(title: &str, ways: &[Door]) -> Markup {
    debug_assert!(ways.len() <= 4, "a home page has four doors at most");
    let list = el("ul").class("ls-doors").attr("data-n", ways.len()).children(ways.iter().map(|d| el("li").child(el("a").attr("href", d.href).child((el("strong").child(d.title), el("span").child(d.text))))));
    part(title, None, list)
}

/// A part of a home page: a heading, perhaps a link to everything of its kind, and the content.
pub fn part(title: &str, all: Option<(&str, &str)>, content: impl Render) -> Markup {
    let id = title.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase();
    el("section")
        .class("ls-part")
        .attr("aria-labelledby", id.as_str())
        .child((el("header").class("ls-part__head").child((el("h2").attr("id", id.as_str()).child(title), all.map(|(href, label)| el("a").attr("href", href).child(label)))), content))
        .render()
}

/// The end of a home page: one short text and at most two ways on.
pub fn last_word(title: &str, text: impl Render, ways: impl Render) -> Markup {
    el("section").class("ls-last").child((el("h2").child(title), el("p").child(text), el("p").class("ls-last__do").child(ways))).render()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_named_by_its_heading() {
        let html = part("Mulai dari sini", Some(("/teks", "Semua teks")), "isi").into_string();
        assert!(html.starts_with("<section class=\"ls-part\" aria-labelledby=\"mulaidarisini\"><header class=\"ls-part__head\"><h2 id=\"mulaidarisini\">Mulai dari sini</h2><a href=\"/teks\">Semua teks</a></header>isi"), "{html}");
        assert!(!part("Isi", None, "").into_string().contains("<a"));
    }

    #[test]
    fn the_last_word() {
        let html = last_word("Tentang", "Kalimat.", Button::new("Dukung").href("/dukung")).into_string();
        assert!(html.contains("<h2>Tentang</h2><p>Kalimat.</p><p class=\"ls-last__do\"><a class=\"lg-btn\" href=\"/dukung\""));
    }
}
