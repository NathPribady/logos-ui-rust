use crate::html::{el, Markup, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::{choices, component};

choices! {
    /// `Stacked` puts each value under its label; `Inline` puts them side by side; `Grid` flows pairs into columns.
    pub enum DescriptionLayout { Stacked = "stacked", Inline = "inline", Grid = "grid" }
}

component! {
    /// Label and value pairs: a record's metadata, key facts, specifications. A real `<dl>`, so the pairing is announced.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let facts = DescriptionList::new([("Creator", "Harbour office"), ("Year", "1974")]);
    /// assert!(facts.render().as_str().contains("<dt>Year</dt><dd>1974</dd>"));
    /// ```
    pub struct DescriptionList() {
        /// `Stacked` puts each value under its label; `Inline` puts them side by side; `Grid` flows pairs into columns.
        layout: DescriptionLayout = DescriptionLayout::Stacked,
        /// Draws a rule between the pairs.
        divided: bool,
    }
}

impl DescriptionList {
    /// A list of the given pairs of term and description.
    pub fn new<I, T, D>(items: I) -> Self
    where
        I: IntoIterator<Item = (T, D)>,
        T: Render,
        D: Render,
    {
        items.into_iter().fold(DescriptionList::default(), |list, (term, description)| list.item(term, description))
    }

    /// Adds one pair.
    pub fn item(mut self, term: impl Render, description: impl Render) -> Self {
        self.children.push(el("div").class("lg-dl__row").child(el("dt").child(term)).child(el("dd").child(description)));
        self
    }
}

impl Render for DescriptionList {
    fn render_to(&self, out: &mut String) {
        el("dl").class("lg-dl").attr("data-layout", self.layout).flag("data-divided", self.divided).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

choices! {
    /// `Compact` tightens the spacing of a timeline, for long chronologies.
    pub enum TimelineDensity { Default = "default", Compact = "compact" }
    /// Colour of a timeline marker. Meaning must also be in the text.
    pub enum TimelineTone { Default = "default", Primary = "primary", Success = "success", Warning = "warning", Danger = "danger" }
}

component! {
    /// A chronology: events in order down a line. An ordered list, so the sequence is announced.
    pub struct Timeline(children) {
        /// `Compact` tightens spacing for long chronologies.
        density: TimelineDensity = TimelineDensity::Default,
    }
}

impl Timeline {
    /// A timeline of the given [`TimelineItem`]s.
    pub fn new(items: impl Render) -> Self {
        Timeline::default().child(items)
    }
}

impl Render for Timeline {
    fn render_to(&self, out: &mut String) {
        el("ol").class("lg-timeline").attr("data-density", self.density).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

component! {
    /// One event of a [`Timeline`]. Its children are the description.
    pub struct TimelineItem(children) {
        /// When it happened. Pass `date_time` too for a machine-readable date.
        time: Markup,
        /// The same moment in machine-readable form, for example "1957-03-14".
        date_time: Option<String>,
        /// What happened.
        title: Markup,
        /// Colour of the marker. Meaning must also be in the text.
        tone: TimelineTone = TimelineTone::Default,
        /// Replaces the dot.
        icon: Markup,
    }
}

impl TimelineItem {
    /// An event with the given title.
    pub fn new(title: impl Render) -> Self {
        TimelineItem::default().title(title)
    }
}

impl Render for TimelineItem {
    fn render_to(&self, out: &mut String) {
        el("li")
            .class("lg-timeline__item")
            .attr("data-tone", self.tone)
            .attrs(&self.attrs)
            .child(el("span").class("lg-timeline__marker").attr("aria-hidden", "true").child(&self.icon))
            .child(
                el("div")
                    .class("lg-timeline__body")
                    .child((!self.time.is_empty()).then(|| el("time").class("lg-timeline__time").attr("datetime", self.date_time.as_deref()).child(&self.time)))
                    .child(el("div").class("lg-timeline__title").child(&self.title))
                    .child((!self.children.is_empty()).then(|| el("div").class("lg-timeline__desc").child(&self.children))),
            )
            .render_to(out);
    }
}

/// One step of a [`Stepper`].
#[derive(Clone, Debug, Default)]
pub struct Step {
    pub(crate) label: Markup,
    pub(crate) description: Markup,
}

impl Step {
    /// A step with the given name.
    pub fn new(label: impl Render) -> Self {
        Step { label: label.render(), description: Markup::new() }
    }
    /// A line under the step's name.
    pub fn description(mut self, description: impl Render) -> Self {
        self.description = description.render();
        self
    }
}

impl From<&str> for Step {
    fn from(label: &str) -> Self {
        Step::new(label)
    }
}

component! {
    /// Shows progress through a short, fixed sequence: a donation flow, a sign-up. Horizontal steppers stack on phones.
    pub struct Stepper() {
        /// The steps, in order.
        steps: Vec<Step>,
        /// Index of the step in progress, starting at 0. Steps before it are complete.
        current: usize = 0,
        /// `Vertical` lists the steps from top to bottom, with room for descriptions.
        orientation: super::Orientation = super::Orientation::Horizontal,
        /// Lets people jump back to completed steps: the address of a step, with `{step}` where its index goes.
        href: Option<String>,
        /// Or makes completed steps buttons that send an `lg:step` event, for flows that stay on one page.
        clickable: bool,
        /// Accessible name, for example "Checkout progress".
        label: String,
    }
}

impl Stepper {
    /// A stepper with its accessible name and steps. Plain strings work as steps.
    pub fn new<I>(label: impl Into<String>, steps: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Step>,
    {
        Stepper::default().label(label).steps(steps)
    }
}

impl Render for Stepper {
    fn render_to(&self, out: &mut String) {
        el("ol")
            .attr("aria-label", self.label.as_str())
            .class("lg-stepper")
            .attr("data-orientation", self.orientation)
            .attr("data-lg-clickable", self.clickable)
            .attrs(&self.attrs)
            .children(self.steps.iter().enumerate().map(|(i, s)| {
                let state = if i < self.current {
                    "complete"
                } else if i == self.current {
                    "current"
                } else {
                    "upcoming"
                };
                let marker = el("span").class("lg-stepper__marker").attr("aria-hidden", "true");
                let marker = if state == "complete" { marker.child(Icon::CHECK.size(14).stroke_width(3)) } else { marker.child(i + 1) };
                let text = el("span")
                    .class("lg-stepper__text")
                    .child(el("span").class("lg-stepper__label").child(&s.label).child((state == "complete").then(|| el("span").class("lg-sr-only").child(format!(" ({})", t().completed)))))
                    .child((!s.description.is_empty()).then(|| el("span").class("lg-stepper__desc").child(&s.description)));
                let inner = match self.href.as_deref() {
                    Some(pattern) if state == "complete" => el("a").attr("href", pattern.replace("{step}", &i.to_string())),
                    None if state == "complete" && self.clickable => el("button").attr("type", "button"),
                    _ => el("span"),
                };
                el("li").class("lg-stepper__step").attr("data-state", state).attr("aria-current", (state == "current").then_some("step")).child(inner.class("lg-stepper__btn").child(marker).child(text))
            }))
            .render_to(out);
    }
}

choices! {
    /// Text size of long-form content. `Lg` for long reads.
    pub enum ProseSize { Md = "md", Lg = "lg" }
}

component! {
    /// Typography for long-form content you do not control tag by tag: articles, encyclopedia entries, rendered Markdown.
    ///
    /// Styles headings, lists, quotes, figures, tables and footnotes, and keeps lines to a readable length.
    /// The script makes wide tables and code inside it reachable by keyboard while they scroll sideways.
    pub struct Prose(children) {
        /// `Lg` for long reads.
        size: ProseSize = ProseSize::Md,
    }
}

impl Prose {
    /// Long-form content. Pass rendered Markdown as [`raw`](crate::raw) HTML, after sanitising it.
    pub fn new(content: impl Render) -> Self {
        Prose::default().child(content)
    }
}

impl Render for Prose {
    fn render_to(&self, out: &mut String) {
        el("div").class("lg-prose").attr("data-size", self.size).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

component! {
    /// Marks search terms inside a text with `<mark>`, as in result snippets.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let html = Highlight::new("Harbour census and price lists", "census PRICE").render();
    /// assert_eq!(html.as_str(), "<span>Harbour <mark class=\"lg-mark\">census</mark> and <mark class=\"lg-mark\">price</mark> lists</span>");
    /// ```
    pub struct Highlight() {
        /// The text to search in.
        text: String,
        /// The terms to mark, separated by spaces. Matching ignores case.
        query: String,
    }
}

impl Highlight {
    /// Marks every word of `query` inside `text`.
    pub fn new(text: impl Into<String>, query: impl Into<String>) -> Self {
        Highlight::default().text(text).query(query)
    }
}

/// Byte length of `term` at the start of `text`, ignoring case, if it is there.
fn match_len(text: &str, term: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    for want in term.chars() {
        let (_, got) = chars.next()?;
        if !got.to_lowercase().eq(want.to_lowercase()) {
            return None;
        }
    }
    Some(chars.next().map_or(text.len(), |(i, _)| i))
}

impl Render for Highlight {
    fn render_to(&self, out: &mut String) {
        let terms: Vec<&str> = self.query.split_whitespace().collect();
        let mut span = el("span").attrs(&self.attrs);
        let text = self.text.as_str();
        let (mut plain_from, mut i) = (0, 0);
        while i < text.len() {
            match terms.iter().find_map(|term| match_len(&text[i..], term)) {
                Some(len) if len > 0 => {
                    span = span.child(&text[plain_from..i]).child(el("mark").class("lg-mark").child(&text[i..i + len]));
                    i += len;
                    plain_from = i;
                }
                _ => i += text[i..].chars().next().map_or(1, char::len_utf8),
            }
        }
        span.child(&text[plain_from..]).render_to(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlight() {
        let h = |text: &str, query: &str| Highlight::new(text, query).render().into_string();
        assert_eq!(h("Plain", ""), "<span>Plain</span>");
        assert_eq!(h("Édith ÉCRIT", "édith écrit"), "<span><mark class=\"lg-mark\">Édith</mark> <mark class=\"lg-mark\">ÉCRIT</mark></span>");
        assert_eq!(h("aaa", "aa"), "<span><mark class=\"lg-mark\">aa</mark>a</span>");
        assert_eq!(h("a<b", "<"), "<span>a<mark class=\"lg-mark\">&lt;</mark>b</span>");
    }
}
