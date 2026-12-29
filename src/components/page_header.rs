use super::card::heading_tag;
use crate::html::{el, Render};
use crate::macros::component;

component! {
    /// The top of a page: where you are, what this is, and what you can do with it.
    pub struct PageHeader(children) {
        /// A [`Breadcrumb`](crate::Breadcrumb).
        breadcrumb: Markup,
        /// A short line above the title: the content type, the date.
        eyebrow: Markup,
        /// The page's main heading.
        title: Markup,
        /// One or two sentences introducing the page.
        lead: Markup,
        /// Facts about the page as chips or badges: period, place, status.
        meta: Markup,
        /// Page-level actions: share, save, edit.
        actions: Markup,
        /// Heading level of the title: 1 or 2.
        title_level: u8 = 1,
    }
}

impl PageHeader {
    /// A page header with its title.
    pub fn new(title: impl Render) -> Self {
        PageHeader::default().title(title)
    }
}

impl Render for PageHeader {
    fn render_to(&self, out: &mut String) {
        el("header")
            .class("lg-pagehead")
            .attrs(&self.attrs)
            .child(&self.breadcrumb)
            .child(
                el("div")
                    .class("lg-pagehead__main")
                    .child((!self.eyebrow.is_empty()).then(|| el("p").class("lg-pagehead__eyebrow").child(&self.eyebrow)))
                    .child(el(heading_tag(self.title_level, 1, 2)).class("lg-heading").attr("data-size", "lg").child(&self.title))
                    .child((!self.lead.is_empty()).then(|| el("p").class("lg-pagehead__lead").child(&self.lead))),
            )
            .child((!self.meta.is_empty()).then(|| el("div").class("lg-pagehead__meta").child(&self.meta)))
            .child((!self.actions.is_empty()).then(|| el("div").class("lg-pagehead__actions").child(&self.actions)))
            .child(&self.children)
            .render_to(out);
    }
}

component! {
    /// A section title with an optional "see all" link on the same line.
    pub struct SectionHeader() {
        /// The section's heading.
        title: Markup,
        /// A sentence under the heading.
        description: Markup,
        /// A link or button at the trailing edge, typically "See all".
        actions: Markup,
        /// Heading level of the title, 2 to 4, to fit the page outline.
        title_level: u8 = 2,
        /// Id for the heading, to label the section with `aria-labelledby`.
        heading_id: Option<String>,
    }
}

impl SectionHeader {
    /// A section header with its title.
    pub fn new(title: impl Render) -> Self {
        SectionHeader::default().title(title)
    }
}

impl Render for SectionHeader {
    fn render_to(&self, out: &mut String) {
        let level = self.title_level.clamp(2, 4);
        el("div")
            .class("lg-sechead")
            .attrs(&self.attrs)
            .child(
                el("div")
                    .class("lg-sechead__text")
                    .child(el(heading_tag(level, 2, 4)).attr("id", self.heading_id.as_deref()).class("lg-heading").attr("data-size", if level == 2 { "md" } else { "sm" }).child(&self.title))
                    .child((!self.description.is_empty()).then(|| el("p").class("lg-sechead__desc").child(&self.description))),
            )
            .child((!self.actions.is_empty()).then(|| el("div").class("lg-sechead__action").child(&self.actions)))
            .render_to(out);
    }
}
