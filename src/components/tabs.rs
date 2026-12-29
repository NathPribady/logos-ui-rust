use super::card::heading_tag;
use super::layout::Orientation;
use crate::html::{el, Attrs, Markup, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::{choices, component};

choices! {
    /// `Line` for page-level sections, `Pills` for switching views inside a panel.
    pub enum TabsVariant { Line = "line", Pills = "pills" }
}

#[derive(Clone, Debug)]
pub(crate) struct TabEntry {
    value: String,
    label: Markup,
    panel: Markup,
    disabled: bool,
}

component! {
    /// Switches between panels of related content. Needs the script.
    ///
    /// Arrow keys move between tabs and show the panel at once (the WAI-ARIA tabs pattern). Every
    /// panel is in the page, so the content of a hidden tab is there for in-page search engines
    /// and stays filled in while people switch.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let tabs = Tabs::new("Record").tab("about", "About", "Minutes of the 1952 congress.").tab("files", "Files", "48 pages").value("files");
    /// assert!(tabs.render().as_str().contains("aria-selected=\"true\""));
    /// ```
    pub struct Tabs() {
        /// Accessible name for the set of tabs.
        label: String,
        /// The selected tab. The first tab unless set.
        value: Option<String>,
        /// `Line` for page-level sections, `Pills` for switching views inside a panel.
        variant: TabsVariant = TabsVariant::Line,
        /// `Vertical` lists the tabs beside the panel on wide screens. Phones always get a horizontal list.
        orientation: Orientation = Orientation::Horizontal,
        [tabs: Vec<TabEntry> = Vec::new()],
    }
}

impl Tabs {
    /// A set of tabs with its accessible name. Add each tab with [`tab`](Tabs::tab).
    pub fn new(label: impl Into<String>) -> Self {
        Tabs::default().label(label)
    }

    /// Adds a tab: the value that identifies it, its label and its panel.
    pub fn tab(mut self, value: impl Into<String>, label: impl Render, panel: impl Render) -> Self {
        self.tabs.push(TabEntry { value: value.into(), label: label.render(), panel: panel.render(), disabled: false });
        self
    }

    /// Adds a tab that is shown but cannot be selected.
    pub fn tab_disabled(mut self, value: impl Into<String>, label: impl Render) -> Self {
        self.tabs.push(TabEntry { value: value.into(), label: label.render(), panel: Markup::new(), disabled: true });
        self
    }
}

impl Render for Tabs {
    fn render_to(&self, out: &mut String) {
        let mut attrs = self.attrs.clone();
        let id = attrs.get("id").map(str::to_string).unwrap_or_else(crate::ids::next);
        attrs.remove("id");
        let current = self.value.as_deref().or(self.tabs.iter().find(|t| !t.disabled).map(|t| t.value.as_str())).unwrap_or("");
        let list = el("div").attr("role", "tablist").attr("aria-label", self.label.as_str()).attr("aria-orientation", self.orientation).class("lg-tabs__list").children(self.tabs.iter().map(|tab| {
            let on = tab.value == current;
            el("button")
                .attr("type", "button")
                .attr("role", "tab")
                .attr("id", format!("{id}-tab-{}", tab.value))
                .state("aria-selected", on)
                .attr("aria-controls", format!("{id}-panel-{}", tab.value))
                .attr("tabindex", if on { "0" } else { "-1" })
                .attr("data-value", tab.value.as_str())
                .attr("disabled", tab.disabled)
                .class("lg-tabs__tab")
                .child(&tab.label)
        }));
        el("div")
            .class("lg-tabs")
            .attr("data-variant", self.variant)
            .attr("data-orientation", self.orientation)
            .attr("data-lg-orientation", (self.orientation == Orientation::Vertical).then_some("vertical"))
            .attrs(&attrs)
            .child(list)
            .children(self.tabs.iter().filter(|t| !t.disabled).map(|tab| {
                let on = tab.value == current;
                el("div")
                    .attr("role", "tabpanel")
                    .attr("id", format!("{id}-panel-{}", tab.value))
                    .attr("aria-labelledby", format!("{id}-tab-{}", tab.value))
                    .attr("tabindex", "0")
                    .attr("hidden", !on)
                    .attr("data-lg-kept", !on)
                    .class("lg-tabs__panel")
                    .child(&tab.panel)
            }))
            .render_to(out);
    }
}

#[derive(Clone, Debug)]
pub(crate) struct AccordionSection {
    value: String,
    title: Markup,
    content: Markup,
    disabled: bool,
}

component! {
    /// Stacked sections that expand and collapse: FAQs, long forms, filter groups. Needs the script.
    ///
    /// Each title is a heading and a button (the WAI-ARIA accordion pattern); arrow keys move between them.
    pub struct Accordion() {
        /// Lets several sections stay open at once.
        multiple: bool,
        /// The sections that are open to begin with, by value.
        value: Vec<String>,
        /// Heading level of each section title, 2 to 5, to fit the page outline.
        title_level: u8 = 3,
        [sections: Vec<AccordionSection> = Vec::new()],
    }
}

impl Accordion {
    /// An accordion. Add each section with [`item`](Accordion::item).
    pub fn new() -> Self {
        Accordion::default()
    }

    /// Adds a section: the value that identifies it, its heading and its content.
    pub fn item(mut self, value: impl Into<String>, title: impl Render, content: impl Render) -> Self {
        self.sections.push(AccordionSection { value: value.into(), title: title.render(), content: content.render(), disabled: false });
        self
    }

    /// Adds a section that cannot be opened or closed.
    pub fn item_disabled(mut self, value: impl Into<String>, title: impl Render, content: impl Render) -> Self {
        self.sections.push(AccordionSection { value: value.into(), title: title.render(), content: content.render(), disabled: true });
        self
    }
}

impl Render for Accordion {
    fn render_to(&self, out: &mut String) {
        let mut attrs = self.attrs.clone();
        let id = attrs.get("id").map(str::to_string).unwrap_or_else(crate::ids::next);
        attrs.remove("id");
        el("div")
            .class("lg-accordion")
            .attr("data-lg-multiple", self.multiple)
            .attrs(&attrs)
            .children(self.sections.iter().map(|s| {
                let expanded = self.value.contains(&s.value);
                let (trigger, panel) = (format!("{id}-{}-trigger", s.value), format!("{id}-{}-panel", s.value));
                el("div")
                    .class("lg-accordion__item")
                    .child(
                        el(heading_tag(self.title_level, 2, 5)).class("lg-accordion__heading").child(
                            el("button")
                                .attr("type", "button")
                                .attr("id", trigger.clone())
                                .class("lg-accordion__trigger")
                                .state("aria-expanded", expanded)
                                .attr("aria-controls", panel.clone())
                                .attr("disabled", s.disabled)
                                .child(el("span").child(&s.title))
                                .child(Icon::CHEVRON_DOWN.size(18).class("lg-accordion__chevron")),
                        ),
                    )
                    .child(el("div").attr("id", panel).attr("role", "region").attr("aria-labelledby", trigger).class("lg-accordion__panel").attr("hidden", !expanded).child(&s.content))
            }))
            .render_to(out);
    }
}

component! {
    /// One region shown or hidden by a button of your choosing. Needs the script.
    pub struct Collapsible(children) {
        /// The element that toggles the content; it receives `aria-expanded` and `aria-controls`.
        trigger: Markup,
        /// Shown to begin with.
        open: bool,
    }
}

impl Collapsible {
    /// A collapsible region with the button that toggles it.
    pub fn new(trigger: impl Render, content: impl Render) -> Self {
        Collapsible::default().trigger(trigger).child(content)
    }
}

impl Render for Collapsible {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        let mut wiring = Attrs::new();
        wiring.set("aria-expanded", if self.open { "true" } else { "false" });
        wiring.set("aria-controls", id.as_str());
        el("div")
            .class("lg-collapsible")
            .state("data-open", self.open)
            .attrs(&self.attrs)
            .child(self.trigger.with_attrs(&wiring))
            .child(el("div").attr("id", id).class("lg-collapsible__content").attr("hidden", !self.open).child(&self.children))
            .render_to(out);
    }
}

component! {
    /// The browser's own `<details>` disclosure, styled. Works without the script, and its content is found by in-page search.
    pub struct Details(children) {
        /// The always-visible line that toggles the content.
        summary: Markup,
        /// Open to begin with.
        open: bool,
        /// Disclosures sharing a name close each other, like an accordion, without any script.
        name: Option<String>,
    }
}

impl Details {
    /// A disclosure with its summary line and content.
    pub fn new(summary: impl Render, content: impl Render) -> Self {
        Details::default().summary(summary).child(content)
    }
}

impl Render for Details {
    fn render_to(&self, out: &mut String) {
        el("details")
            .class("lg-details")
            .attr("open", self.open)
            .attr("name", self.name.as_deref())
            .attrs(&self.attrs)
            .child(el("summary").class("lg-details__summary").child(Icon::CHEVRON_DOWN.size(16).class("lg-details__chevron")).child(el("span").child(&self.summary)))
            .child(el("div").class("lg-details__content").child(&self.children))
            .render_to(out);
    }
}

component! {
    /// Clamps long text to a few lines with a "Show more" button. Needs the script.
    ///
    /// The full text stays available to screen readers, and without the script it is simply shown in full.
    pub struct ShowMore(children) {
        /// Lines shown while collapsed.
        lines: u32 = 3,
        /// Text of the button while collapsed. "Show more" unless set.
        more_label: Option<String>,
        /// Text of the button while expanded. "Show less" unless set.
        less_label: Option<String>,
    }
}

impl ShowMore {
    /// Text that is clamped to three lines.
    pub fn new(content: impl Render) -> Self {
        ShowMore::default().child(content)
    }
}

impl Render for ShowMore {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        el("div")
            .class("lg-showmore")
            .attrs(&self.attrs)
            .child(el("div").attr("id", id.as_str()).class("lg-showmore__content").attr("data-clamped", "true").style("--lg-clamp", self.lines).child(&self.children))
            .child(
                el("button")
                    .attr("type", "button")
                    .class("lg-btn")
                    .attr("data-variant", "link")
                    .attr("data-size", "sm")
                    .attr("aria-expanded", "false")
                    .attr("aria-controls", id.as_str())
                    .attr("data-lg-more", self.more_label.as_deref())
                    .attr("data-lg-less", self.less_label.as_deref())
                    .child(self.more_label.as_deref().unwrap_or(t().show_more)),
            )
            .render_to(out);
    }
}
