//! The home page, in the same order on every site, so that a reader who knows one knows them all:
//!
//! 1. `ls-hero`: the name, one sentence, and one thing to do (a search, a button);
//! 2. a [`part`] with three things to begin with, chosen by hand;
//! 3. what this site has that others do not: its map, its dates, its numbers. Two to four parts, each a picture of the
//!    whole that leads to a page of its own. [`figures`], [`columns`], [`dates`] and [`names`] draw the usual ones;
//! 4. [`doors`]: up to four ways further in;
//! 5. [`last_word`]: who makes this, and how to help.
//!
//! A home page answers "what is this?", "what is in it?" and "where do I begin?". Wide tables, complete lists and long
//! explanations have pages of their own.

use crate::pages::thousands;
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

/// A few large numbers in a row, each perhaps a link to what it counts: (number, what it counts, address or "").
///
/// ```
/// use logosid_site::home::figures;
/// let html = figures(&[("606".into(), "konflik lahan tercatat", "/tanah")]).into_string();
/// assert!(html.contains("<a href=\"/tanah\"><strong>606</strong> <span>konflik lahan tercatat</span></a>"));
/// ```
pub fn figures(list: &[(String, &str, &str)]) -> Markup {
    el("ul")
        .class("ls-figures")
        .attr("data-n", list.len())
        .children(list.iter().map(|(n, what, href)| {
            let said = (el("strong").child(n.as_str()), " ", el("span").child(*what));
            el("li").child(if href.is_empty() { el("div").child(said) } else { el("a").attr("href", *href).child(said) })
        }))
        .render()
}

/// How much there is of each period: upright columns side by side, rows on phones. `what` is the word for
/// the things counted ("dokumen"); each entry is (name, number, address or ""). The heights are true to the numbers.
///
/// ```
/// use logosid_site::home::columns;
/// let html = columns("dokumen", &[("1950-an".into(), 1200, "/a".into()), ("1960-an".into(), 300, "/b".into())]).into_string();
/// assert!(html.contains("--part:25%") && html.contains("1.200<span class=\"lg-sr-only\"> dokumen</span>"));
/// ```
pub fn columns(what: &str, list: &[(String, i64, String)]) -> Markup {
    let most = list.iter().map(|x| x.1).max().unwrap_or(0).max(1) as f64;
    el("ul")
        .class("ls-columns")
        .children(list.iter().map(|(name, n, href)| {
            let part = (*n as f64 * 1000.0 / most).round() / 10.0;
            let bar = (
                el("span").class("ls-columns__name").child(name.as_str()),
                el("i").attr("aria-hidden", "true").style("--part", format!("{part}%")),
                el("b").child((thousands((*n).max(0) as usize), el("span").class("lg-sr-only").child(format!(" {what}")))),
            );
            el("li").child(if href.is_empty() { el("div").child(bar) } else { el("a").attr("href", href.as_str()).child(bar) })
        }))
        .render()
}

/// Dates that carry a story, in order: (date as written, title, a sentence, address).
///
/// ```
/// use logosid_site::home::dates;
/// let html = dates(&[("14 Mei 1998".into(), "Puncak tragedi", "Glodok, Kota, Pluit.", "/linimasa".into())]).into_string();
/// assert!(html.starts_with("<ol class=\"ls-dates\"><li><a href=\"/linimasa\"><small>14 Mei 1998</small><strong>Puncak tragedi</strong>"));
/// ```
pub fn dates(list: &[(String, &str, &str, String)]) -> Markup {
    el("ol").class("ls-dates").children(list.iter().map(|(day, title, text, href)| el("li").child(el("a").attr("href", href.as_str()).child((el("small").child(day.as_str()), el("strong").child(*title), el("span").child(*text)))))).render()
}

/// Names with a number, in plain columns: (name, number, address).
pub fn names(list: &[(String, i64, String)]) -> Markup {
    el("ul").class("ls-names").children(list.iter().map(|(name, n, href)| el("li").child(el("a").attr("href", href.as_str()).child((name.as_str(), el("span").child(thousands((*n).max(0) as usize))))))).render()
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
