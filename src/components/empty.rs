use crate::html::{el, Render};
use crate::icons::Icon;
use crate::macros::{choices, component};

component! {
    /// Shown where content would be when there is none: no results, nothing saved yet. Point to the next step.
    pub struct Empty() {
        /// An icon or small illustration above the title. An inbox icon unless set.
        icon: Markup,
        /// What is missing, in plain words.
        title: Markup,
        /// What the person can do about it.
        description: Markup,
        /// The action that fills the space.
        actions: Markup,
        /// Drops the dashed frame when the empty state sits inside a card or table.
        plain: bool,
    }
}

impl Empty {
    /// An empty state that says what is missing.
    pub fn new(title: impl Render) -> Self {
        Empty::default().title(title)
    }
}

impl Render for Empty {
    fn render_to(&self, out: &mut String) {
        let icon = el("span").class("lg-empty__icon").attr("aria-hidden", "true");
        let icon = if self.icon.is_empty() { icon.child(Icon::INBOX.size(36).stroke_width(1.5)) } else { icon.child(&self.icon) };
        el("div")
            .class("lg-empty")
            .flag("data-plain", self.plain)
            .attrs(&self.attrs)
            .child(icon)
            .child(el("p").class("lg-empty__title").child(&self.title))
            .child((!self.description.is_empty()).then(|| el("p").class("lg-empty__desc").child(&self.description)))
            .child((!self.actions.is_empty()).then(|| el("div").class("lg-empty__actions").child(&self.actions)))
            .render_to(out);
    }
}

choices! {
    /// Colour of a stat's figure.
    pub enum StatTone { Default = "default", Primary = "primary" }
    /// `Lg` for a headline figure.
    pub enum StatSize { Md = "md", Lg = "lg" }
}

component! {
    /// A headline figure with its label. Use a row of these instead of a chart when the numbers are the story.
    pub struct Stat() {
        /// The figure. Pass it formatted: "250+", "12.467 – 31.512".
        value: Markup,
        /// What the figure counts.
        label: Markup,
        /// A qualifying line: the period, the source, the breakdown.
        description: Markup,
        /// Colour of the figure.
        tone: StatTone = StatTone::Default,
        /// `Lg` for a headline figure.
        size: StatSize = StatSize::Md,
        /// Draws it as a bordered card.
        card: bool,
    }
}

impl Stat {
    /// A figure and what it counts.
    pub fn new(value: impl Render, label: impl Render) -> Self {
        Stat::default().value(value).label(label)
    }
}

impl Render for Stat {
    fn render_to(&self, out: &mut String) {
        el("div")
            .class("lg-stat")
            .attr("data-tone", self.tone)
            .attr("data-size", self.size)
            .flag("data-card", self.card)
            .attrs(&self.attrs)
            .child(el("span").class("lg-stat__value").child(&self.value))
            .child(el("span").class("lg-stat__label").child(&self.label))
            .child((!self.description.is_empty()).then(|| el("span").class("lg-stat__desc").child(&self.description)))
            .render_to(out);
    }
}
