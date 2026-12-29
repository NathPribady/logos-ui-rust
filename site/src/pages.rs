//! Long lists come in pages, with numbers: a reader sees how much there is, can go back to where they were, and reaches
//! the foot of the page. No list loads itself while somebody scrolls.
//!
//! How many on a page: 20 rows with a summary, 24 covers or cards, 60 bare names.

use logosid_ui::prelude::*;
use std::ops::Range;

/// One page of a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pages {
    /// The page shown, from 1.
    pub page: usize,
    /// The last page; 1 for an empty list.
    pub last: usize,
    pub total: usize,
    pub per: usize,
}

impl Pages {
    /// `asked` is what the address says (`?hal=3`); anything odd is the first page, too much is the last one.
    ///
    /// ```
    /// let p = logosid_site::pages::Pages::new(Some("3"), 197, 24);
    /// assert_eq!((p.page, p.last, p.range()), (3, 9, 48..72));
    /// ```
    pub fn new(asked: Option<&str>, total: usize, per: usize) -> Self {
        let per = per.max(1);
        let last = total.div_ceil(per).max(1);
        Pages { page: asked.and_then(|n| n.trim().parse().ok()).unwrap_or(1).clamp(1, last), last, total, per }
    }

    /// Which entries stand on this page.
    pub fn range(&self) -> Range<usize> {
        let from = (self.page - 1) * self.per;
        from.min(self.total)..(from + self.per).min(self.total)
    }

    /// The links under the list, with which entries are shown. `href` has `{page}` where the number goes. Nothing for a
    /// list of one page.
    pub fn nav(&self, href: impl Into<String>) -> Option<El> {
        let r = self.range();
        (self.last > 1).then(|| {
            el("div").class("ls-pages").child((Pagination::new(self.page as u32, self.last as u32).href(href).label("Halaman"), el("p").child(format!("{}–{} dari {}", thousands(r.start + 1), thousands(r.end), thousands(self.total)))))
        })
    }
}

pub(crate) fn thousands(n: usize) -> String {
    let digits = n.to_string().into_bytes();
    let groups: Vec<String> = digits.rchunks(3).rev().map(|g| String::from_utf8_lossy(g).into_owned()).collect();
    groups.join(".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_addresses_lead_to_a_page() {
        for (asked, page) in [(None, 1), (Some(""), 1), (Some("x"), 1), (Some("0"), 1), (Some("-2"), 1), (Some("2"), 2), (Some("99"), 3)] {
            assert_eq!(Pages::new(asked, 50, 20).page, page, "{asked:?}");
        }
        assert_eq!((Pages::new(None, 0, 20).last, Pages::new(None, 0, 20).range()), (1, 0..0));
        assert_eq!(Pages::new(Some("3"), 50, 20).range(), 40..50);
    }

    #[test]
    fn links_say_what_is_shown() {
        assert!(Pages::new(None, 20, 20).nav("/x?hal={page}").is_none());
        let h = Pages::new(Some("2"), 2_345, 60).nav("/x?hal={page}").unwrap().render();
        assert!(h.as_str().contains("61–120 dari 2.345") && h.as_str().contains("href=\"/x?hal=3\""));
    }
}
