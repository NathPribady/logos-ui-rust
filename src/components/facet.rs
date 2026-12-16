use super::checkbox::{Checkbox, Radio};
use super::inputs::SearchInput;
use super::input::ControlSize;
use crate::html::{el, Render};
use crate::icons::Icon;
use crate::locale::{self, fill_n, t};
use crate::macros::component;
use std::sync::Arc;

component! {
    /// One collapsible group in a filter sidebar.
    ///
    /// Built on `<details>`, so it works before the script loads and its contents are found by in-page
    /// search. With the script, the count beside the title and the "Clear" button follow the boxes ticked
    /// inside the group.
    pub struct FacetGroup(children) {
        /// The group's heading, which also opens and closes it.
        title: Markup,
        /// How many filters in this group are active; shown beside the title.
        active_count: u32 = 0,
        /// Starts closed.
        closed: bool,
        /// Offers a "Clear" button while filters are active. It unticks the group's boxes, resets its
        /// sliders and sends `lg:clear`.
        clearable: bool,
        /// Makes "Clear" a link instead: the address of the page without this group's filters.
        clear_href: Option<String>,
    }
}

impl FacetGroup {
    /// A group with its heading and filters.
    pub fn new(title: impl Render, filters: impl Render) -> Self {
        FacetGroup::default().title(title).child(filters)
    }
}

impl Render for FacetGroup {
    fn render_to(&self, out: &mut String) {
        let n = self.active_count;
        let clear = (n > 0).then(|| match self.clear_href.as_deref() {
            Some(href) => Some(el("a").attr("href", href)),
            None => self.clearable.then(|| el("button").attr("type", "button").attr("data-lg-facet-clear", true)),
        });
        el("details")
            .class("lg-facet")
            .attr("open", !self.closed)
            .attr("data-lg-clearable", self.clearable && self.clear_href.is_none())
            .attrs(&self.attrs)
            .child(
                el("summary")
                    .class("lg-facet__summary")
                    .child(el("span").class("lg-facet__title").child(&self.title))
                    .child((n > 0).then(|| el("span").class("lg-facet__active").child(n).child(el("span").class("lg-sr-only").child(format!(" {}", fill_n(t().selected_count, n))))))
                    .child(Icon::CHEVRON_DOWN.size(16).class("lg-facet__chevron")),
            )
            .child(el("div").class("lg-facet__content").child(&self.children).child(clear.flatten().map(|c| c.class("lg-btn").attr("data-variant", "link").attr("data-size", "sm").child(t().clear))))
            .render_to(out);
    }
}

/// One filter of a [`FacetList`].
#[derive(Clone, Debug)]
pub struct FacetOption {
    value: String,
    label: String,
    count: Option<f64>,
    disabled: bool,
}

impl FacetOption {
    /// A filter with the value it reports and its text.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        FacetOption { value: value.into(), label: label.into(), count: None, disabled: false }
    }
    /// Number of results this option would give.
    pub fn count(mut self, count: impl Into<f64>) -> Self {
        self.count = Some(count.into());
        self
    }
    /// The option is shown but cannot be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<V: Into<String>, L: Into<String>> From<(V, L)> for FacetOption {
    /// `(value, label)`.
    fn from((value, label): (V, L)) -> Self {
        FacetOption::new(value, label)
    }
}

type HrefFn = dyn Fn(&str, bool) -> String + Send + Sync;

/// Builds the address of a filter link from its value and whether it is on.
#[derive(Clone)]
pub(crate) struct Href(Arc<HrefFn>);

impl std::fmt::Debug for Href {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Href")
    }
}

component! {
    /// The options of one filter with their result counts: checkboxes by default, radios with `single`,
    /// or links with `href`.
    ///
    /// With a `name` the choices post with a plain GET form. The script adds the search box's filtering,
    /// the "Show all" button, and `lg:change` with every chosen value.
    pub struct FacetList() {
        /// Names the group for assistive technology (usually the title of its [`FacetGroup`]).
        label: String,
        /// The filters to offer.
        options: Vec<FacetOption>,
        /// The values chosen to begin with.
        value: Vec<String>,
        /// Allows one choice only (radio buttons).
        single: bool,
        /// Shows this many options, then a "Show all" button.
        limit: Option<usize>,
        /// Adds a box that filters the options; worth it from about ten options.
        searchable: bool,
        /// Field name, so the choices post with a plain GET form.
        name: Option<String>,
        [links: Option<Href> = None],
    }
}

impl FacetList {
    /// A list with its accessible name and filters.
    pub fn new<I>(label: impl Into<String>, options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<FacetOption>,
    {
        FacetList::default().label(label).options(options)
    }
    /// Renders links instead of checkboxes, for pages where each filter is an address. The function gets
    /// the option's value and whether it is on, and returns where the link leads.
    pub fn href(mut self, href: impl Fn(&str, bool) -> String + Send + Sync + 'static) -> Self {
        self.links = Some(Href(Arc::new(href)));
        self
    }
}

impl Render for FacetList {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let group_name = self.name.clone().unwrap_or_else(crate::ids::next);
        let limit = self.limit.filter(|limit| self.options.len() > *limit);
        let items = self.options.iter().enumerate().map(|(i, o)| {
            let on = self.value.contains(&o.value);
            let text = (el("span").class("lg-facet__label").child(o.label.as_str()), o.count.map(|c| el("span").class("lg-facet__count").child(locale::current().number(c))));
            let kept = limit.is_some_and(|limit| i >= limit && !on);
            el("li").attr("hidden", kept).attr("data-lg-kept", kept).child(match &self.links {
                Some(href) => el("a")
                    .attr("href", (href.0)(&o.value, on))
                    .class("lg-facet-list__link")
                    .attr("aria-current", on.then_some("true"))
                    .attr("aria-disabled", o.disabled.then_some("true"))
                    .child(el("span").class("lg-facet-list__mark").attr("aria-hidden", "true").child(on.then(|| Icon::CHECK.size(12).stroke_width(3.0))))
                    .child(text)
                    .render(),
                None if self.single => Radio::new(text).name(group_name.as_str()).value(o.value.as_str()).checked(on).disabled(o.disabled).render(),
                None => {
                    let mut box_ = Checkbox::new(text).value(o.value.as_str()).checked(on).disabled(o.disabled);
                    if let Some(name) = &self.name {
                        box_ = box_.name(name.as_str());
                    }
                    box_.render()
                }
            })
        });
        el("fieldset")
            .class("lg-facet-list")
            .attr("data-lg-limit", limit)
            .attrs(&self.attrs)
            .child(el("legend").class("lg-sr-only").child(self.label.as_str()))
            .child(self.searchable.then(|| SearchInput::new().size(ControlSize::Sm).value("").aria_label(format!("{}: {}", m.search, self.label)).placeholder(m.search)))
            .child(if self.options.is_empty() { el("p").class("lg-facet__empty").attr("role", "status").child(m.no_results) } else { el("ul").class("lg-facet-list__options").children(items) })
            .child(limit.map(|_| {
                el("button")
                    .attr("type", "button")
                    .class("lg-btn")
                    .attr("data-variant", "link")
                    .attr("data-size", "sm")
                    .attr("aria-expanded", "false")
                    .attr("data-lg-facet-more", true)
                    .attr("data-lg-less", m.show_less)
                    .child(fill_n(m.show_all, self.options.len()))
            }))
            .render_to(out);
    }
}
