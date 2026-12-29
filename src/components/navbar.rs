use crate::html::{el, Markup, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::{choices, component};

choices! {
    /// Width below which a navbar's links collapse behind a menu button: `Lg` is 1024 pixels, `Md` is 768.
    pub enum CollapseAt { Lg = "lg", Md = "md" }
}

component! {
    /// The site header. Its children are [`NavLink`] and [`NavDropdown`] items.
    ///
    /// Links sit inline on wide screens and collapse behind a menu button on narrow ones; the button
    /// reports its state with `aria-expanded` and Escape closes the menu. Needs the script for the menu button.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let header = Navbar::new((NavLink::new("/archive", "Archive").active(true), NavLink::new("/about", "About")))
    ///     .brand(NavBrand::new("/", "Logos ID"))
    ///     .end(ThemeToggle::new());
    /// assert!(header.render().as_str().contains("aria-current=\"page\""));
    /// ```
    pub struct Navbar(children) {
        /// Logo and site name; usually a [`NavBrand`].
        brand: Markup,
        /// Actions at the trailing edge: donate button, theme toggle.
        end: Markup,
        /// Hides `end` on small screens (repeat what matters in `menu_end`).
        hide_end_on_mobile: bool,
        /// Extra content at the bottom of the collapsed menu on small screens.
        menu_end: Markup,
        /// Accessible name of the navigation landmark. "Main" unless set.
        label: Option<String>,
        /// Lets the header scroll away with the page instead of sticking to the top.
        not_sticky: bool,
        /// Width below which links collapse behind a menu button.
        collapse_at: CollapseAt = CollapseAt::Lg,
    }
}

impl Navbar {
    /// A header with the given navigation items. Pass `()` for a header with only a brand and actions.
    pub fn new(items: impl Render) -> Self {
        Navbar::default().child(items)
    }
}

impl Render for Navbar {
    fn render_to(&self, out: &mut String) {
        let m = t();
        // A header with only a brand and actions needs no menu button.
        let has_menu = !self.children.is_empty() || !self.menu_end.is_empty();
        let id = crate::ids::next();
        let nav = if has_menu {
            el("nav").attr("aria-label", self.label.as_deref().unwrap_or(m.main_navigation)).class("lg-navbar__navwrap").child(
                el("ul").attr("id", id.as_str()).class("lg-navbar__nav").child(&self.children).child((!self.menu_end.is_empty()).then(|| el("li").class("lg-navbar__menu-end").child(&self.menu_end))),
            )
        } else {
            el("span").class("lg-navbar__navwrap")
        };
        el("header")
            .class("lg-navbar")
            .flag("data-sticky", !self.not_sticky)
            .attr("data-collapse", self.collapse_at)
            .attrs(&self.attrs)
            .child(
                el("div")
                    .class("lg-container lg-navbar__inner")
                    .child(&self.brand)
                    .child(nav)
                    .child((!self.end.is_empty()).then(|| el("div").class("lg-navbar__end").attr("data-mobile", self.hide_end_on_mobile.then_some("hidden")).child(&self.end)))
                    .child(has_menu.then(|| {
                        el("button")
                            .attr("type", "button")
                            .class("lg-btn lg-navbar__toggle")
                            .attr("data-variant", "ghost")
                            .attr("data-size", "icon")
                            .attr("aria-label", m.menu)
                            .attr("aria-expanded", "false")
                            .attr("aria-controls", id.as_str())
                            .child(Icon::MENU.size(20))
                    })),
            )
            .render_to(out);
    }
}

component! {
    /// The logo and site name, linking home.
    ///
    /// When the bar runs out of room (a narrow phone, a wide typeface, a long name) the name is cut
    /// short with an ellipsis; the logo and the controls beside it keep their size.
    pub struct NavBrand() {
        /// Where the brand links to, usually the home page.
        href: String,
        /// The logo: an `<img>` or an icon. Give an image an empty `alt` when the name follows.
        logo: Markup,
        /// The site name.
        name: String,
    }
}

impl NavBrand {
    /// A brand that links to `href` and shows the site name.
    pub fn new(href: impl Into<String>, name: impl Into<String>) -> Self {
        NavBrand::default().href(href).name(name)
    }
}

impl Render for NavBrand {
    fn render_to(&self, out: &mut String) {
        el("a")
            .class("lg-navbar__brand")
            .attr("href", self.href.as_str())
            .attrs(&self.attrs)
            .child(&self.logo)
            .child((!self.name.is_empty()).then(|| el("span").class("lg-navbar__brand-text").child(self.name.as_str())))
            .render_to(out);
    }
}

component! {
    /// A top-level link in the [`Navbar`].
    pub struct NavLink(children) {
        /// Where the link goes.
        href: String,
        /// Marks the link for the current page (`aria-current="page"`).
        active: bool,
    }
}

impl NavLink {
    /// A link to `href` with the given text.
    pub fn new(href: impl Into<String>, label: impl Render) -> Self {
        NavLink::default().href(href).child(label)
    }
}

impl Render for NavLink {
    fn render_to(&self, out: &mut String) {
        el("li").child(el("a").class("lg-navbar__link").attr("aria-current", self.active.then_some("page")).attr("href", self.href.as_str()).attrs(&self.attrs).child(&self.children)).render_to(out);
    }
}

component! {
    /// A [`Navbar`] item that reveals a panel of links. Its children are [`NavDropdownLink`] items. Needs the script.
    ///
    /// A disclosure button, not an ARIA menu, so the links stay ordinary links: Tab moves through
    /// them and Escape closes the panel.
    pub struct NavDropdown(children) {
        /// Text of the button that opens the dropdown.
        label: Markup,
        /// Highlights the item as the current section.
        active: bool,
    }
}

impl NavDropdown {
    /// A dropdown with the text of its button and its links.
    pub fn new(label: impl Render, links: impl Render) -> Self {
        NavDropdown::default().label(label).child(links)
    }
}

impl Render for NavDropdown {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        el("li")
            .class("lg-navbar__dropdown")
            .attrs(&self.attrs)
            .child(
                el("button")
                    .attr("type", "button")
                    .class("lg-navbar__link")
                    .flag("data-active", self.active)
                    .attr("aria-expanded", "false")
                    .attr("aria-controls", id.as_str())
                    .child(&self.label)
                    .child(Icon::CHEVRON_DOWN.size(14).class("lg-navbar__chevron")),
            )
            .child(el("div").attr("id", id.as_str()).class("lg-navbar__panel").attr("hidden", true).child(el("ul").child(&self.children)))
            .render_to(out);
    }
}

component! {
    /// One link in a [`NavDropdown`] panel.
    pub struct NavDropdownLink(children) {
        /// Where the link goes.
        href: String,
        /// A line under the link's text.
        description: Markup,
        /// An icon before the text.
        icon: Markup,
    }
}

impl NavDropdownLink {
    /// A link to `href` with the given text.
    pub fn new(href: impl Into<String>, label: impl Render) -> Self {
        NavDropdownLink::default().href(href).child(label)
    }
}

impl Render for NavDropdownLink {
    fn render_to(&self, out: &mut String) {
        el("li")
            .child(
                el("a")
                    .class("lg-navbar__panel-link")
                    .attr("href", self.href.as_str())
                    .attrs(&self.attrs)
                    .child((!self.icon.is_empty()).then(|| el("span").class("lg-navbar__panel-icon").child(&self.icon)))
                    .child(el("span").child(el("span").class("lg-navbar__panel-title").child(&self.children)).child((!self.description.is_empty()).then(|| el("span").class("lg-navbar__panel-desc").child(&self.description)))),
            )
            .render_to(out);
    }
}

component! {
    /// The site footer: a brand block, columns of links, and a bottom line. Its children are [`FooterColumn`]s.
    pub struct Footer(children) {
        /// Logo, name and a line about the site.
        brand: Markup,
        /// The small print: copyright, licence, social links.
        bottom: Markup,
    }
}

impl Footer {
    /// A footer with the given columns. Pass `()` for none.
    pub fn new(columns: impl Render) -> Self {
        Footer::default().child(columns)
    }
}

impl Render for Footer {
    fn render_to(&self, out: &mut String) {
        el("footer")
            .class("lg-footer")
            .attrs(&self.attrs)
            .child(
                el("div")
                    .class("lg-container")
                    .child(
                        el("div")
                            .class("lg-footer__top")
                            .child((!self.brand.is_empty()).then(|| el("div").class("lg-footer__brand").child(&self.brand)))
                            .child((!self.children.is_empty()).then(|| el("div").class("lg-footer__columns").child(&self.children))),
                    )
                    .child((!self.bottom.is_empty()).then(|| el("div").class("lg-footer__bottom").child(&self.bottom))),
            )
            .render_to(out);
    }
}

component! {
    /// A titled list of links inside a [`Footer`]. Its children are [`FooterLink`]s.
    pub struct FooterColumn(children) {
        /// Heading of the column.
        title: Markup,
    }
}

impl FooterColumn {
    /// A column with its heading and links.
    pub fn new(title: impl Render, links: impl Render) -> Self {
        FooterColumn::default().title(title).child(links)
    }
}

impl Render for FooterColumn {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        el("nav")
            .attr("aria-labelledby", id.as_str())
            .class("lg-footer__column")
            .attrs(&self.attrs)
            .child(el("h2").attr("id", id.as_str()).class("lg-footer__title").child(&self.title))
            .child(el("ul").child(&self.children))
            .render_to(out);
    }
}

component! {
    /// One link in a [`FooterColumn`].
    pub struct FooterLink(children) {
        /// Where the link goes.
        href: String,
    }
}

impl FooterLink {
    /// A link to `href` with the given text.
    pub fn new(href: impl Into<String>, label: impl Render) -> Self {
        FooterLink::default().href(href).child(label)
    }
}

impl Render for FooterLink {
    fn render_to(&self, out: &mut String) {
        el("li").child(el("a").class("lg-footer__link").attr("href", self.href.as_str()).attrs(&self.attrs).child(&self.children)).render_to(out);
    }
}

/// One destination of a [`BottomNav`].
#[derive(Clone, Debug, Default)]
pub struct BottomNavItem {
    pub(crate) label: String,
    pub(crate) icon: Markup,
    pub(crate) href: Option<String>,
    pub(crate) active: bool,
    pub(crate) badge: Markup,
}

impl BottomNavItem {
    /// A destination with the text under its icon (keep it to one word), its icon and its address.
    pub fn new(label: impl Into<String>, icon: impl Render, href: impl Into<String>) -> Self {
        BottomNavItem { label: label.into(), icon: icon.render(), href: Some(href.into()), ..BottomNavItem::default() }
    }
    /// A destination that is a button instead of a link; pressing it sends an `lg:select` event.
    pub fn button(label: impl Into<String>, icon: impl Render) -> Self {
        BottomNavItem { label: label.into(), icon: icon.render(), ..BottomNavItem::default() }
    }
    /// Marks the item for the current page.
    pub fn active(mut self, on: bool) -> Self {
        self.active = on;
        self
    }
    /// A small count or dot on the icon.
    pub fn badge(mut self, badge: impl Render) -> Self {
        self.badge = badge.render();
        self
    }
}

component! {
    /// The tab bar at the bottom of a mobile app: three to five top-level destinations within thumb reach.
    ///
    /// It respects the device's safe area. Add bottom padding of `var(--lg-bottom-nav-height)` to the
    /// page so nothing hides behind it.
    pub struct BottomNav() {
        /// Accessible name of the landmark.
        label: String,
        /// Three to five destinations.
        items: Vec<BottomNavItem>,
        /// Shows the bar on every screen size instead of phones only.
        always_visible: bool,
    }
}

impl BottomNav {
    /// A bottom bar with its accessible name and destinations.
    pub fn new(label: impl Into<String>, items: impl IntoIterator<Item = BottomNavItem>) -> Self {
        BottomNav::default().label(label).items(items)
    }
}

impl Render for BottomNav {
    fn render_to(&self, out: &mut String) {
        el("nav")
            .attr("aria-label", self.label.as_str())
            .class("lg-bottomnav")
            .flag("data-always", self.always_visible)
            .attrs(&self.attrs)
            .child(el("ul").children(self.items.iter().map(|it| {
                let item = match it.href.as_deref() {
                    Some(href) => el("a").attr("href", href),
                    None => el("button").attr("type", "button"),
                };
                el("li").child(
                    item.class("lg-bottomnav__item")
                        .attr("aria-current", it.active.then_some("page"))
                        .child(el("span").class("lg-bottomnav__icon").child(&it.icon).child((!it.badge.is_empty()).then(|| el("span").class("lg-bottomnav__badge").child(&it.badge))))
                        .child(el("span").class("lg-bottomnav__label").child(it.label.as_str())),
                )
            })))
            .render_to(out);
    }
}
