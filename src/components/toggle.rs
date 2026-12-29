use crate::html::{el, El, Markup, Render};
use crate::icons::Icon;
use crate::locale::{fill, t};
use crate::macros::{choices, component};

/// A hidden input that carries a script-driven control's value in a form post.
pub(crate) fn form_value(name: &str, value: &str, on: bool) -> El {
    el("input").attr("type", "hidden").attr("name", name.to_string()).attr("value", value.to_string()).attr("disabled", !on).attr("data-lg-form", true)
}

choices! {
    /// `Outline` adds a border, for a toggle that stands alone.
    pub enum ToggleVariant { Default = "default", Outline = "outline" }
    /// Heights of toggles and segmented controls: more on touch screens.
    pub enum ToggleSize { Md = "md", Sm = "sm" }
}

component! {
    /// A button that stays pressed: bold, bookmark, mute. Announced as a toggle button. Needs the script.
    ///
    /// With a [`name`](Toggle::name) it takes part in forms like a checkbox.
    pub struct Toggle(children) {
        /// On to begin with.
        pressed: bool,
        /// `Outline` adds a border, for a toggle that stands alone.
        variant: ToggleVariant = ToggleVariant::Default,
        /// Height: 30 or 36 pixels, more on touch screens.
        size: ToggleSize = ToggleSize::Md,
        /// Name sent with the form while the toggle is on.
        name: Option<String>,
        /// Value sent with the form while the toggle is on. `on` unless set.
        value: Option<String>,
        /// Switches the toggle off.
        disabled: bool,
        /// Accessible name, required when the toggle shows only an icon.
        aria_label: Option<String>,
    }
}

impl Toggle {
    /// A toggle button with the given label or icon.
    pub fn new(content: impl Render) -> Self {
        Toggle::default().child(content)
    }
}

impl Render for Toggle {
    fn render_to(&self, out: &mut String) {
        el("button")
            .attr("type", "button")
            .state("aria-pressed", self.pressed)
            .class("lg-toggle")
            .attr("data-variant", self.variant)
            .attr("data-size", self.size)
            .attr("disabled", self.disabled)
            .attr("aria-label", self.aria_label.as_deref())
            .attrs(&self.attrs)
            .child(&self.children)
            .child(self.name.as_deref().map(|name| form_value(name, self.value.as_deref().unwrap_or("on"), self.pressed)))
            .render_to(out);
    }
}

/// One option of a [`SegmentedControl`] or [`ToggleGroup`].
#[derive(Clone, Debug, Default)]
pub struct ToggleOption {
    pub(crate) value: String,
    pub(crate) label: Markup,
    pub(crate) count: Markup,
    pub(crate) disabled: bool,
    pub(crate) aria_label: Option<String>,
}

impl ToggleOption {
    /// An option with the value the group reports and the text or icon shown.
    pub fn new(value: impl Into<String>, label: impl Render) -> Self {
        ToggleOption { value: value.into(), label: label.render(), ..ToggleOption::default() }
    }
    /// A number shown after the label, for example a result count.
    pub fn count(mut self, count: impl Render) -> Self {
        self.count = count.render();
        self
    }
    /// The option is shown but cannot be chosen.
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// Accessible name, required when the label is only an icon.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl<V: Into<String>, L: Render> From<(V, L)> for ToggleOption {
    /// `(value, label)`.
    fn from((value, label): (V, L)) -> Self {
        ToggleOption::new(value, label)
    }
}

choices! {
    /// `Segmented` joins the options in one track; `Pills` lets them wrap as separate chips.
    pub enum SegmentedVariant { Segmented = "segmented", Pills = "pills" }
}

fn seg_content(o: &ToggleOption) -> (&Markup, Option<El>) {
    (&o.label, (!o.count.is_empty()).then(|| el("span").class("lg-seg__count").child(&o.count)))
}

component! {
    /// Picks one of a few views or filters: List / Grid, All / Books / Magazines. Needs the script.
    ///
    /// A radio group underneath: one tab stop, arrow keys move and select. With a
    /// [`name`](SegmentedControl::name) the chosen value is sent with the form.
    pub struct SegmentedControl() {
        /// Accessible name for the group.
        label: String,
        /// The choices. `(value, label)` pairs work.
        options: Vec<ToggleOption>,
        /// Value of the chosen option. The first option unless set.
        value: Option<String>,
        /// `Segmented` joins the options in one track; `Pills` lets them wrap as separate chips.
        variant: SegmentedVariant = SegmentedVariant::Segmented,
        /// `Sm` suits toolbars and dense filters. Both grow on touch screens.
        size: ToggleSize = ToggleSize::Md,
        /// Stretches to the container's width.
        full_width: bool,
        /// Name sent with the form, with the chosen value.
        name: Option<String>,
    }
}

impl SegmentedControl {
    /// A control with its accessible name and choices.
    pub fn new<I>(label: impl Into<String>, options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<ToggleOption>,
    {
        SegmentedControl::default().label(label).options(options)
    }
}

impl Render for SegmentedControl {
    fn render_to(&self, out: &mut String) {
        let chosen = self.value.as_deref().or(self.options.first().map(|o| o.value.as_str())).unwrap_or("");
        el("div")
            .attr("role", "radiogroup")
            .attr("aria-label", self.label.as_str())
            .class("lg-seg")
            .attr("data-variant", self.variant)
            .attr("data-size", self.size)
            .flag("data-full", self.full_width)
            .attrs(&self.attrs)
            .children(self.options.iter().map(|o| {
                let on = o.value == chosen;
                el("button")
                    .attr("type", "button")
                    .attr("role", "radio")
                    .state("aria-checked", on)
                    .attr("aria-label", o.aria_label.as_deref())
                    .attr("tabindex", if on { "0" } else { "-1" })
                    .attr("disabled", o.disabled)
                    .attr("data-value", o.value.as_str())
                    .class("lg-seg__item")
                    .child(seg_content(o))
            }))
            .child(self.name.as_deref().map(|name| form_value(name, chosen, true)))
            .render_to(out);
    }
}

component! {
    /// Several independent on/off options shown together: formatting marks, days of the week, active filters. Needs the script.
    ///
    /// With a [`name`](ToggleGroup::name) every option that is on sends its value with the form.
    pub struct ToggleGroup() {
        /// Accessible name for the group.
        label: String,
        /// The choices. `(value, label)` pairs work.
        options: Vec<ToggleOption>,
        /// Values of the options that are on.
        value: Vec<String>,
        /// `Segmented` joins the options in one track; `Pills` lets them wrap as separate chips.
        variant: SegmentedVariant = SegmentedVariant::Segmented,
        /// `Sm` suits toolbars and dense filters. Both grow on touch screens.
        size: ToggleSize = ToggleSize::Md,
        /// Stretches to the container's width.
        full_width: bool,
        /// Name sent with the form, once for each option that is on.
        name: Option<String>,
    }
}

impl ToggleGroup {
    /// A group with its accessible name and choices.
    pub fn new<I>(label: impl Into<String>, options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<ToggleOption>,
    {
        ToggleGroup::default().label(label).options(options)
    }
}

impl Render for ToggleGroup {
    fn render_to(&self, out: &mut String) {
        el("div")
            .attr("role", "group")
            .attr("aria-label", self.label.as_str())
            .class("lg-seg")
            .attr("data-variant", self.variant)
            .attr("data-size", self.size)
            .flag("data-full", self.full_width)
            .attrs(&self.attrs)
            .children(self.options.iter().map(|o| {
                let on = self.value.contains(&o.value);
                el("button")
                    .attr("type", "button")
                    .state("aria-pressed", on)
                    .attr("aria-label", o.aria_label.as_deref())
                    .attr("disabled", o.disabled)
                    .attr("data-lg-value", o.value.as_str())
                    .class("lg-seg__item")
                    .child(seg_content(o))
                    .child(self.name.as_deref().map(|name| form_value(name, &o.value, on)))
            }))
            .render_to(out);
    }
}

component! {
    /// A compact, rounded label that can be acted on: a suggested search, a filter to switch on, a tag to remove.
    ///
    /// For a static label use [`Badge`](crate::Badge). A chip is a link with [`href`](Chip::href), a toggle
    /// with [`selected`](Chip::selected), and removable with [`removable`](Chip::removable) or
    /// [`remove_href`](Chip::remove_href).
    pub struct Chip(children) {
        /// Makes the chip a toggle, on or off to begin with. Needs the script.
        selected: Option<bool>,
        /// Adds a remove button. The script takes the chip away when it is pressed and sends `lg:remove`.
        removable: bool,
        /// Adds a remove link: the address of the page without this filter or tag.
        remove_href: Option<String>,
        /// Makes the chip a link.
        href: Option<String>,
        /// A number after the label, for example a result count.
        count: Markup,
        /// An icon before the label.
        icon: Markup,
        /// The chip is shown but cannot be pressed.
        disabled: bool,
        /// Height: 26 or 32 pixels. Chips that can be pressed grow on touch screens.
        size: ToggleSize = ToggleSize::Md,
        /// Accessible name of the remove button. "Remove" plus the chip's text unless set.
        remove_label: Option<String>,
        /// For a toggle chip: name sent with the form while it is on.
        name: Option<String>,
        /// For a toggle chip: value sent with the form while it is on. `on` unless set.
        value: Option<String>,
    }
}

impl Chip {
    /// A chip with the given text.
    pub fn new(label: impl Render) -> Self {
        Chip::default().child(label)
    }
}

/// The text of markup that holds no elements, for use in a label.
fn plain_text(markup: &Markup) -> String {
    let s = markup.as_str();
    if s.contains('<') {
        return String::new();
    }
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&amp;", "&")
}

impl Render for Chip {
    fn render_to(&self, out: &mut String) {
        let inner = (&self.icon, el("span").class("lg-chip__label").child(&self.children), (!self.count.is_empty()).then(|| el("span").class("lg-seg__count").child(&self.count)));
        let shared = |e: El| e.class("lg-chip").attr("data-size", self.size).attrs(&self.attrs);
        if self.removable || self.remove_href.is_some() {
            let label = self.remove_label.clone().unwrap_or_else(|| fill(t().remove, &[("label", &plain_text(&self.children))]).trim().to_string());
            let remove = match self.remove_href.as_deref() {
                Some(href) => el("a").attr("href", href),
                None => el("button").attr("type", "button").attr("disabled", self.disabled),
            };
            return shared(el("span")).attr("data-removable", "true").child(inner).child(remove.class("lg-chip__remove").attr("aria-label", label).child(Icon::X.size(12))).render_to(out);
        }
        if let (Some(href), false) = (self.href.as_deref(), self.disabled) {
            return shared(el("a").attr("href", href)).child(inner).render_to(out);
        }
        if let Some(selected) = self.selected {
            return shared(el("button").attr("type", "button").state("aria-pressed", selected).attr("disabled", self.disabled))
                .child(inner)
                .child(self.name.as_deref().map(|name| form_value(name, self.value.as_deref().unwrap_or("on"), selected)))
                .render_to(out);
        }
        shared(el("span")).child(inner).render_to(out);
    }
}
