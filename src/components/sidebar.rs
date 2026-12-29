use super::dialog::{Sheet, SheetSide};
use crate::html::{el, Markup, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::component;

component! {
    /// A page shell with a navigation sidebar. Needs the script.
    ///
    /// On wide screens the sidebar sits beside the content and can be collapsed; on narrow screens
    /// it becomes a drawer opened by a [`SidebarTrigger`].
    pub struct SidebarLayout(children) {
        /// The sidebar's content: [`SidebarGroup`]s of [`SidebarItem`]s.
        sidebar: Markup,
        /// Accessible name of the sidebar navigation.
        label: String,
        /// Starts with the sidebar hidden on wide screens.
        collapsed: bool,
        /// Sidebar width in pixels.
        width: u32 = 264,
    }
}

impl SidebarLayout {
    /// A shell with the accessible name of its navigation, the sidebar's content and the page content.
    pub fn new(label: impl Into<String>, sidebar: impl Render, content: impl Render) -> Self {
        SidebarLayout::default().label(label).sidebar(sidebar).child(content)
    }
}

impl Render for SidebarLayout {
    fn render_to(&self, out: &mut String) {
        el("div")
            .class("lg-sidebar-layout")
            .flag("data-collapsed", self.collapsed)
            .style("--lg-sidebar-width", format!("{}px", self.width))
            .attrs(&self.attrs)
            .child(el("div").class("lg-sidebar").child(el("nav").attr("aria-label", self.label.as_str()).class("lg-sidebar__nav").child(&self.sidebar)))
            // On narrow screens the script moves the navigation into this sheet while it is open.
            .child(Sheet::new(self.label.as_str()).title_hidden(true).side(SheetSide::Left).size(self.width + 40).class("lg-sidebar-sheet").child(Markup::raw("<!---->")))
            .child(el("div").class("lg-sidebar-layout__main").child(&self.children))
            .render_to(out);
    }
}

component! {
    /// The button that shows or hides the sidebar. Place it in your header, inside the [`SidebarLayout`].
    pub struct SidebarTrigger() {}
}

impl SidebarTrigger {
    /// A sidebar toggle button.
    pub fn new() -> Self {
        SidebarTrigger::default()
    }
}

impl Render for SidebarTrigger {
    fn render_to(&self, out: &mut String) {
        el("button")
            .attr("type", "button")
            .class("lg-btn")
            .attr("data-variant", "ghost")
            .attr("data-size", "icon")
            .attr("aria-label", t().toggle_sidebar)
            .attr("aria-expanded", "true")
            .attr("data-lg-sidebar-trigger", true)
            .attrs(&self.attrs)
            .child(Icon::PANEL_LEFT.size(18))
            .render_to(out);
    }
}

component! {
    /// A titled set of sidebar links. Its children are [`SidebarItem`]s.
    pub struct SidebarGroup(children) {
        /// Heading of the group.
        label: Markup,
        /// Lets the group fold away. Needs the script.
        collapsible: bool,
        /// With `collapsible`: folded to begin with.
        closed: bool,
    }
}

impl SidebarGroup {
    /// A group of the given links. Give it a heading with [`label`](SidebarGroup::label).
    pub fn new(items: impl Render) -> Self {
        SidebarGroup::default().child(items)
    }
}

impl Render for SidebarGroup {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        let has_label = !self.label.is_empty();
        let open = !(self.collapsible && self.closed);
        let label = has_label.then(|| {
            if self.collapsible {
                el("button").attr("type", "button").class("lg-sidebar__label").state("aria-expanded", open).attr("aria-controls", id.as_str()).child(&self.label).child(Icon::CHEVRON_DOWN.size(14))
            } else {
                el("div").class("lg-sidebar__label").attr("id", format!("{id}-label")).child(&self.label)
            }
        });
        el("div")
            .class("lg-sidebar__group")
            .attrs(&self.attrs)
            .child(label)
            .child(el("ul").attr("id", id.as_str()).attr("hidden", !open).attr("aria-labelledby", (has_label && !self.collapsible).then(|| format!("{id}-label"))).child(&self.children))
            .render_to(out);
    }
}

component! {
    /// One link in a sidebar.
    pub struct SidebarItem(children) {
        /// Where the link goes.
        href: String,
        /// An icon before the label.
        icon: Markup,
        /// Marks the link for the current page.
        active: bool,
        /// A count or tag at the trailing edge.
        badge: Markup,
    }
}

impl SidebarItem {
    /// A link to `href` with the given text.
    pub fn new(href: impl Into<String>, label: impl Render) -> Self {
        SidebarItem::default().href(href).child(label)
    }
}

impl Render for SidebarItem {
    fn render_to(&self, out: &mut String) {
        el("li")
            .child(
                el("a")
                    .class("lg-sidebar__item")
                    .attr("aria-current", self.active.then_some("page"))
                    .attr("href", self.href.as_str())
                    .attrs(&self.attrs)
                    .child((!self.icon.is_empty()).then(|| el("span").class("lg-sidebar__icon").child(&self.icon)))
                    .child(el("span").class("lg-sidebar__text").child(&self.children))
                    .child((!self.badge.is_empty()).then(|| el("span").class("lg-sidebar__badge").child(&self.badge))),
            )
            .render_to(out);
    }
}

/// One entry of a [`TableOfContents`].
#[derive(Clone, Debug, Default)]
pub struct TocItem {
    pub(crate) id: String,
    pub(crate) label: Markup,
    pub(crate) level: u8,
}

impl TocItem {
    /// An entry pointing at the heading with this id, with the entry's text.
    pub fn new(id: impl Into<String>, label: impl Render) -> Self {
        TocItem { id: id.into(), label: label.render(), level: 1 }
    }
    /// Nesting depth, starting at 1.
    pub fn level(mut self, level: u8) -> Self {
        self.level = level;
        self
    }
}

impl<I: Into<String>, L: Render> From<(I, L)> for TocItem {
    /// `(id, label)`.
    fn from((id, label): (I, L)) -> Self {
        TocItem::new(id, label)
    }
}

component! {
    /// "On this page" links that track the section being read. Needs the script for the tracking.
    pub struct TableOfContents() {
        /// The headings to list, in page order. `(id, label)` pairs work.
        items: Vec<TocItem>,
        /// Heading of the list, and accessible name of the navigation. "On this page" unless set.
        label: Option<String>,
        /// Distance from the top of the viewport at which a section counts as current, for example the sticky header's height.
        offset: u32 = 96,
    }
}

impl TableOfContents {
    /// A table of contents for the given headings.
    pub fn new<I>(items: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<TocItem>,
    {
        TableOfContents::default().items(items)
    }
}

impl Render for TableOfContents {
    fn render_to(&self, out: &mut String) {
        let name = self.label.as_deref().unwrap_or(t().on_this_page);
        el("nav")
            .attr("aria-label", name)
            .class("lg-toc")
            .attr("data-lg-offset", (self.offset != 96).then_some(self.offset))
            .attrs(&self.attrs)
            .child(el("p").class("lg-toc__title").child(name))
            .child(el("ul").children(self.items.iter().enumerate().map(|(i, it)| el("li").attr("data-level", it.level.max(1)).child(el("a").attr("href", format!("#{}", it.id)).attr("aria-current", (i == 0).then_some("location")).child(&it.label)))))
            .render_to(out);
    }
}

component! {
    /// A floating button that appears on long pages and returns to the top. Needs the script.
    pub struct BackToTop() {
        /// Scroll distance in pixels after which the button appears.
        threshold: u32 = 600,
        /// Id of the element to focus after scrolling, so keyboard users continue from the top.
        focus_id: Option<String>,
    }
}

impl BackToTop {
    /// A back-to-top button.
    pub fn new() -> Self {
        BackToTop::default()
    }
}

impl Render for BackToTop {
    fn render_to(&self, out: &mut String) {
        el("button")
            .attr("type", "button")
            .class("lg-btn lg-backtotop")
            .attr("data-variant", "outline")
            .attr("data-size", "icon")
            .attr("aria-label", t().back_to_top)
            .attr("hidden", true)
            .attr("data-lg-kept", true)
            .attr("data-lg-threshold", (self.threshold != 600).then_some(self.threshold))
            .attr("data-lg-focus", self.focus_id.as_deref())
            .attrs(&self.attrs)
            .child(Icon::ARROW_UP.size(18))
            .render_to(out);
    }
}
