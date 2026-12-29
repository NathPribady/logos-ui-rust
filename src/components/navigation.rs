use crate::html::{el, El, Markup, Render};
use crate::icons::Icon;
use crate::locale::{fill_n, t};
use crate::macros::component;

/// One step of a [`Breadcrumb`].
#[derive(Clone, Debug, Default)]
pub struct BreadcrumbItem {
    pub(crate) label: Markup,
    pub(crate) href: Option<String>,
}

impl BreadcrumbItem {
    /// A step that links to a page.
    pub fn new(label: impl Render, href: impl Into<String>) -> Self {
        BreadcrumbItem { label: label.render(), href: Some(href.into()) }
    }
    /// The current page: a step without a link.
    pub fn current(label: impl Render) -> Self {
        BreadcrumbItem { label: label.render(), href: None }
    }
}

component! {
    /// Shows where the page sits in the site and links back up.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let trail = Breadcrumb::new([BreadcrumbItem::new("Home", "/"), BreadcrumbItem::new("Archive", "/archive"), BreadcrumbItem::current("Harbour census")]);
    /// assert!(trail.render().as_str().contains("aria-current=\"page\""));
    /// ```
    pub struct Breadcrumb() {
        /// The trail, from the home page to the current page. The last item is the current page.
        items: Vec<BreadcrumbItem>,
        /// The mark between items. A slash unless set.
        separator: Markup,
        /// Accessible name of the navigation. "Breadcrumb" unless set.
        label: Option<String>,
    }
}

impl Breadcrumb {
    /// A trail of the given steps.
    pub fn new(items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        Breadcrumb::default().items(items)
    }
}

impl Render for Breadcrumb {
    fn render_to(&self, out: &mut String) {
        let last = self.items.len().saturating_sub(1);
        el("nav")
            .attr("aria-label", self.label.as_deref().unwrap_or(t().breadcrumb))
            .class("lg-breadcrumb")
            .attrs(&self.attrs)
            .child(el("ol").children(self.items.iter().enumerate().map(|(i, it)| {
                let is_last = i == last;
                let link = match it.href.as_deref() {
                    Some(href) if !is_last => el("a").attr("href", href).child(&it.label),
                    _ => el("span").attr("aria-current", is_last.then_some("page")).child(&it.label),
                };
                let sep = (!is_last).then(|| {
                    let s = el("span").class("lg-breadcrumb__sep").attr("aria-hidden", "true");
                    if self.separator.is_empty() {
                        s.child("/")
                    } else {
                        s.child(&self.separator)
                    }
                });
                el("li").child(link).child(sep)
            })))
            .render_to(out);
    }
}

component! {
    /// Page-by-page navigation through a long list.
    ///
    /// With [`href`](Pagination::href) every page is a real link: crawlable, and it works
    /// without the script. Without it the pages are buttons that send an `lg:page` event.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let pages = Pagination::new(3, 12).href("/records?page={page}");
    /// assert!(pages.render().as_str().contains("href=\"/records?page=4\""));
    /// ```
    pub struct Pagination() {
        /// Current page, starting at 1.
        page: u32 = 1,
        /// Number of pages.
        page_count: u32 = 1,
        /// The address of a page, with `{page}` where the number goes. Renders links instead of buttons.
        href: Option<String>,
        /// Pages shown on each side of the current one. Fewer are shown on phones.
        siblings: u32 = 1,
        /// Accessible name of the navigation. "Pagination" unless set.
        label: Option<String>,
    }
}

impl Pagination {
    /// Pagination showing `page` of `page_count`.
    pub fn new(page: u32, page_count: u32) -> Self {
        Pagination::default().page(page).page_count(page_count)
    }
}

/// The page numbers to show, with `None` for a gap.
fn page_slots(page: u32, count: u32, sib: u32) -> Vec<Option<u32>> {
    let slots = sib * 2 + 5;
    if count <= slots {
        return (1..=count).map(Some).collect();
    }
    let (page, count_i, sib_i) = (i64::from(page), i64::from(count), i64::from(sib));
    let left = (page - sib_i).min(count_i - sib_i * 2 - 2).max(2);
    let right = (page + sib_i).max(sib_i * 2 + 3).min(count_i - 1);
    let mut out = vec![Some(1)];
    if left > 2 {
        out.push(None);
    }
    out.extend((left..=right).map(|p| Some(p as u32)));
    if right < count_i - 1 {
        out.push(None);
    }
    out.push(Some(count));
    out
}

impl Render for Pagination {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let (page, count) = (self.page.max(1), self.page_count.max(1));
        let control = |target: u32, content: Markup, label: String, current: bool, disabled: bool, icon: bool| -> El {
            let e = match self.href.as_deref() {
                Some(pattern) if !disabled => el("a").attr("href", pattern.replace("{page}", &target.to_string())),
                _ => el("button").attr("type", "button").attr("disabled", disabled).attr("data-lg-page", (!disabled).then_some(target)),
            };
            e.class("lg-pagination__item").attr("aria-label", label).attr("aria-current", current.then_some("page")).flag("data-icon", icon).child(content)
        };
        // Phones get fewer page numbers. Both sets are written, each item marked with the set it belongs to, and the
        // stylesheet shows the one that fits. Every number of the narrow set is also in the wide one.
        let wide = page_slots(page, count, self.siblings);
        let narrow = page_slots(page, count, 0);
        let gap = |only: Option<&'static str>| el("li").class("lg-pagination__gap").attr("aria-hidden", "true").attr("data-lg-only", only).child("…");
        let number = |p: u32, only: Option<&'static str>| el("li").attr("data-lg-only", only).child(control(p, p.render(), fill_n(m.page, p), p == page, false, false));
        let mut list = el("ul").child(el("li").child(control(page.saturating_sub(1), Icon::CHEVRON_LEFT.render(), m.previous_page.to_string(), false, page <= 1, true)));
        let (mut i, mut j) = (0, 0);
        while i < wide.len() || j < narrow.len() {
            match (wide.get(i).copied(), narrow.get(j).copied()) {
                (Some(Some(a)), Some(Some(b))) if a == b => {
                    list = list.child(number(a, None));
                    i += 1;
                    j += 1;
                }
                (Some(None), Some(None)) => {
                    list = list.child(gap(None));
                    i += 1;
                    j += 1;
                }
                // The narrow set's gap goes right before the number that follows it.
                (Some(Some(a)), Some(None)) if narrow.get(j + 1).copied().flatten() == Some(a) => {
                    list = list.child(gap(Some("narrow")));
                    j += 1;
                }
                (Some(Some(a)), _) => {
                    list = list.child(number(a, Some("wide")));
                    i += 1;
                }
                (Some(None), _) => {
                    list = list.child(gap(Some("wide")));
                    i += 1;
                }
                (None, Some(Some(b))) => {
                    list = list.child(number(b, Some("narrow")));
                    j += 1;
                }
                (None, Some(None)) => {
                    list = list.child(gap(Some("narrow")));
                    j += 1;
                }
                (None, None) => break,
            }
        }
        list = list.child(el("li").child(control(page + 1, Icon::CHEVRON_RIGHT.render(), m.next_page.to_string(), false, page >= count, true)));
        // With buttons, the script can redraw the list for another page: LogosUI.setPage(nav, page).
        let buttons = self.href.is_none();
        el("nav")
            .attr("aria-label", self.label.as_deref().unwrap_or(m.pagination))
            .class("lg-pagination")
            .attr("data-lg-count", buttons.then_some(count))
            .attr("data-lg-siblings", (buttons && self.siblings != 1).then_some(self.siblings))
            .attrs(&self.attrs)
            .child(list)
            .render_to(out);
    }
}

#[cfg(test)]
mod tests {
    use super::page_slots;

    #[test]
    fn slots() {
        let show = |v: Vec<Option<u32>>| v.iter().map(|s| s.map_or("…".to_string(), |p| p.to_string())).collect::<Vec<_>>().join(" ");
        assert_eq!(show(page_slots(5, 10, 1)), "1 … 4 5 6 … 10");
        assert_eq!(show(page_slots(1, 10, 1)), "1 2 3 4 5 … 10");
        assert_eq!(show(page_slots(10, 10, 1)), "1 … 6 7 8 9 10");
        assert_eq!(show(page_slots(4, 7, 1)), "1 2 3 4 5 6 7");
        assert_eq!(show(page_slots(4, 7, 0)), "1 … 4 … 7");
        assert_eq!(show(page_slots(1, 10, 0)), "1 2 3 … 10");
        assert_eq!(show(page_slots(2, 3, 1)), "1 2 3");
    }

    #[test]
    fn both_sets_are_written() {
        use crate::html::Render;
        let html = super::Pagination::new(4, 7).render().into_string();
        // Wide: 1 2 3 4 5 6 7. Narrow: 1 … 4 … 7.
        assert_eq!(html.matches("data-lg-only=\"wide\"").count(), 4);
        assert_eq!(html.matches("data-lg-only=\"narrow\"").count(), 2);
        let html = super::Pagination::new(5, 10).render().into_string();
        assert_eq!(html.matches("data-lg-only=\"wide\"").count(), 2);
        assert_eq!(html.matches("data-lg-only=\"narrow\"").count(), 0);
        let html = super::Pagination::new(2, 4).render().into_string();
        assert!(!html.contains("data-lg-only"));
    }
}
