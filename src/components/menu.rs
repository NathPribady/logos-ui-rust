use super::button::ButtonType;
use super::checkbox::ChoiceOption;
use super::popover::{trigger_attrs, FloatAlign, Side};
use super::toggle::form_value;
use crate::html::{el, El, Markup, Render};
use crate::icons::Icon;
use crate::macros::{component, simple};

/// The hidden floating list every kind of menu shares.
fn menu_panel(id: &str, label: Option<&str>, side: Side, align: FloatAlign, items: &Markup) -> El {
    el("div")
        .attr("id", id.to_string())
        .attr("role", "menu")
        .attr("aria-label", label.map(str::to_string))
        .attr("tabindex", "-1")
        .class("lg-menu")
        .attr("hidden", true)
        .attr("data-lg-layer", "menu")
        .attr("data-lg-side", (side != Side::Bottom).then_some(side))
        .attr("data-lg-align", (align != FloatAlign::Start).then_some(align))
        .child(items)
}

component! {
    /// A dropdown list of actions. Needs the script.
    ///
    /// Arrow keys move, typing jumps to a matching item, Enter activates, Escape closes and returns
    /// focus to the button (the WAI-ARIA menu button pattern).
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let menu = Menu::new(
    ///     Button::new("Actions").variant(ButtonVariant::Outline),
    ///     (MenuItem::new("Download").href("/records/12.pdf"), MenuSeparator::new(), MenuItem::new("Delete").danger(true)),
    /// );
    /// assert!(menu.render().as_str().contains("role=\"menu\""));
    /// ```
    pub struct Menu(children) {
        /// The button that opens the menu.
        trigger: Markup,
        /// Side of the trigger the menu opens on. It flips when there is no room.
        side: Side = Side::Bottom,
        /// How the menu lines up with the trigger.
        align: FloatAlign = FloatAlign::Start,
        /// Accessible name; the trigger's text unless set.
        label: Option<String>,
    }
}

impl Menu {
    /// A menu with the button that opens it and its items.
    pub fn new(trigger: impl Render, items: impl Render) -> Self {
        Menu::default().trigger(trigger).child(items)
    }
}

impl Render for Menu {
    fn render_to(&self, out: &mut String) {
        let id = self.attrs.get("id").map(str::to_string).unwrap_or_else(crate::ids::next);
        self.trigger.with_attrs(&trigger_attrs("data-lg-menu", &id, Some("menu"), Some(false))).render_to(out);
        let mut attrs = self.attrs.clone();
        attrs.remove("id");
        menu_panel(&id, self.label.as_deref(), self.side, self.align, &self.children).attrs(&attrs).render_to(out);
    }
}

component! {
    /// One action in a [`Menu`], [`ContextMenu`] or [`Menubar`].
    ///
    /// Choosing it sends an `lg:select` event. With [`href`](MenuItem::href) it is a link; with
    /// `.kind(ButtonType::Submit)` it submits the form it is in.
    pub struct MenuItem(children) {
        /// An icon before the label.
        icon: Markup,
        /// A keyboard shortcut shown at the trailing edge (display only).
        shortcut: Option<String>,
        /// For danger actions.
        danger: bool,
        /// Renders the item as a link.
        href: Option<String>,
        /// With `href`: opens the link in a new tab, with `rel="noopener noreferrer"`.
        new_tab: bool,
        /// Keeps the menu open after selecting.
        keep_open: bool,
        /// The item is shown but cannot be chosen.
        disabled: bool,
        /// `Submit` sends the form the item is in.
        kind: ButtonType = ButtonType::Button,
        /// Name sent with the form when this item submits it.
        name: Option<String>,
        /// Value sent with the form when this item submits it.
        value: Option<String>,
    }
}

impl MenuItem {
    /// An item with the given label.
    pub fn new(label: impl Render) -> Self {
        MenuItem::default().child(label)
    }
}

impl Render for MenuItem {
    fn render_to(&self, out: &mut String) {
        let e = match self.href.as_deref() {
            Some(href) if !self.disabled => el("a").attr("href", href).attr("target", self.new_tab.then_some("_blank")).attr("rel", self.new_tab.then_some("noopener noreferrer")),
            _ => el("button").attr("type", self.kind).attr("name", self.name.as_deref()).attr("value", self.value.as_deref()),
        };
        e.attr("role", "menuitem")
            .attr("tabindex", "-1")
            .class("lg-menu__item")
            .flag("data-danger", self.danger)
            .flag("aria-disabled", self.disabled)
            .attr("data-lg-keep-open", self.keep_open)
            .attrs(&self.attrs)
            .child((!self.icon.is_empty()).then(|| el("span").class("lg-menu__icon").child(&self.icon)))
            .child(el("span").class("lg-menu__text").child(&self.children))
            .child(self.shortcut.as_deref().map(|s| el("span").class("lg-menu__shortcut").child(s)))
            .render_to(out);
    }
}

component! {
    /// A menu item that toggles an option on or off. The menu stays open so several can be changed.
    ///
    /// Toggling it sends an `lg:change` event. With a [`name`](MenuCheckboxItem::name) it takes part in forms like a checkbox.
    pub struct MenuCheckboxItem(children) {
        /// Whether the item is ticked.
        checked: bool,
        /// The item is shown but cannot be toggled.
        disabled: bool,
        /// Name sent with the form while the item is ticked.
        name: Option<String>,
        /// Value sent with the form while the item is ticked. `on` unless set.
        value: Option<String>,
    }
}

impl MenuCheckboxItem {
    /// A checkbox item with the given label.
    pub fn new(label: impl Render) -> Self {
        MenuCheckboxItem::default().child(label)
    }
}

impl Render for MenuCheckboxItem {
    fn render_to(&self, out: &mut String) {
        el("button")
            .attr("type", "button")
            .attr("role", "menuitemcheckbox")
            .state("aria-checked", self.checked)
            .flag("aria-disabled", self.disabled)
            .attr("tabindex", "-1")
            .class("lg-menu__item")
            .attrs(&self.attrs)
            .child(el("span").class("lg-menu__icon").child(self.checked.then_some(Icon::CHECK)))
            .child(el("span").class("lg-menu__text").child(&self.children))
            .child(self.name.as_deref().map(|name| form_value(name, self.value.as_deref().unwrap_or("on"), self.checked)))
            .render_to(out);
    }
}

component! {
    /// A set of mutually exclusive menu items, such as a sort order.
    ///
    /// Choosing one sends an `lg:change` event with its value. With a [`name`](MenuRadioGroup::name) the value is sent with the form.
    pub struct MenuRadioGroup() {
        /// Heading above the options, and the group's accessible name.
        label: Option<String>,
        /// Value of the chosen item.
        value: String,
        /// The choices. `(value, label)` pairs work.
        options: Vec<ChoiceOption>,
        /// Name sent with the form, with the chosen value.
        name: Option<String>,
    }
}

impl MenuRadioGroup {
    /// A group with the chosen value and the choices.
    pub fn new<I>(value: impl Into<String>, options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<ChoiceOption>,
    {
        MenuRadioGroup::default().value(value).options(options)
    }
}

impl Render for MenuRadioGroup {
    fn render_to(&self, out: &mut String) {
        el("div")
            .attr("role", "group")
            .attr("aria-label", self.label.as_deref())
            .attrs(&self.attrs)
            .child(self.label.as_deref().map(MenuLabel::new))
            .children(self.options.iter().map(|o| {
                let checked = o.value == self.value;
                el("button")
                    .attr("type", "button")
                    .attr("role", "menuitemradio")
                    .state("aria-checked", checked)
                    .flag("aria-disabled", o.disabled)
                    .attr("tabindex", "-1")
                    .class("lg-menu__item")
                    .attr("data-lg-value", o.value.as_str())
                    .child(el("span").class("lg-menu__icon").child(checked.then(|| el("span").class("lg-menu__dot"))))
                    .child(el("span").class("lg-menu__text").child(&o.label))
            }))
            .child(self.name.as_deref().map(|name| form_value(name, &self.value, true)))
            .render_to(out);
    }
}

simple! {
    /// A non-interactive heading for a group of menu items.
    pub struct MenuLabel = "div" "lg-menu__label";
}

/// A rule between groups of menu items.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuSeparator;

impl MenuSeparator {
    /// A separator.
    pub fn new() -> Self {
        MenuSeparator
    }
}

impl Render for MenuSeparator {
    fn render_to(&self, out: &mut String) {
        out.push_str("<div role=\"separator\" class=\"lg-menu__separator\"></div>");
    }
}

component! {
    /// A menu opened by right-click or long-press on an area. Needs the script.
    ///
    /// A shortcut only: every action in it must also be reachable another way, because not everyone
    /// can right-click (WCAG 2.1.1).
    pub struct ContextMenu(children) {
        /// The area that responds to right-click, long-press, or the Menu key and Shift+F10.
        target: Markup,
        /// Accessible name of the menu.
        label: Option<String>,
    }
}

impl ContextMenu {
    /// A context menu for the given area, with its items.
    pub fn new(target: impl Render, items: impl Render) -> Self {
        ContextMenu::default().target(target).child(items)
    }
}

impl Render for ContextMenu {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        self.target.with_attrs(&trigger_attrs("data-lg-contextmenu", &id, None, None)).render_to(out);
        menu_panel(&id, self.label.as_deref(), Side::Bottom, FloatAlign::Start, &self.children).attrs(&self.attrs).render_to(out);
    }
}

component! {
    /// One top-level menu inside a [`Menubar`]. Its children are menu items.
    pub struct MenubarMenu(children) {
        /// The text of the top-level item.
        label: String,
        /// The item is shown but its menu cannot be opened.
        disabled: bool,
    }
}

impl MenubarMenu {
    /// A top-level menu with its label and items.
    pub fn new(label: impl Into<String>, items: impl Render) -> Self {
        MenubarMenu::default().label(label).child(items)
    }
}

component! {
    /// A row of menus, as in a desktop application. Needs the script.
    ///
    /// One tab stop; left and right arrows move between menus, down opens one (the WAI-ARIA menubar).
    pub struct Menubar() {
        /// Accessible name, for example "Document".
        label: String,
        /// The top-level menus.
        menus: Vec<MenubarMenu>,
    }
}

impl Menubar {
    /// A menubar with its accessible name and menus.
    pub fn new(label: impl Into<String>, menus: impl IntoIterator<Item = MenubarMenu>) -> Self {
        Menubar::default().label(label).menus(menus)
    }
}

impl Render for Menubar {
    fn render_to(&self, out: &mut String) {
        let first = self.menus.iter().position(|m| !m.disabled);
        let mut bar = el("div").attr("role", "menubar").attr("aria-label", self.label.as_str()).class("lg-menubar").attrs(&self.attrs);
        for (i, menu) in self.menus.iter().enumerate() {
            let id = crate::ids::next();
            bar = bar
                .child(
                    el("button")
                        .attr("type", "button")
                        .attr("role", "menuitem")
                        .attr("data-menu-id", id.as_str())
                        .attr("aria-haspopup", "menu")
                        .attr("aria-expanded", "false")
                        .attr("disabled", menu.disabled)
                        .attr("tabindex", if Some(i) == first { "0" } else { "-1" })
                        .class("lg-menubar__item")
                        .attrs(&menu.attrs)
                        .child(menu.label.as_str())
                        .child(Icon::CHEVRON_DOWN.size(14)),
                )
                .child(menu_panel(&format!("{id}-menu"), Some(menu.label.as_str()), Side::Bottom, FloatAlign::Start, &menu.children));
        }
        bar.render_to(out);
    }
}

impl Render for MenubarMenu {
    /// On its own a menubar menu renders nothing useful; put it in a [`Menubar`].
    fn render_to(&self, out: &mut String) {
        Menubar::new(self.label.clone(), [self.clone()]).render_to(out);
    }
}
