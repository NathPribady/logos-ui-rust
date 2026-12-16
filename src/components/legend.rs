use crate::html::{el, Markup, Render};
use crate::macros::{choices, component};

/// The categorical colour for a series position (0-based). Positions past the sixth share the neutral colour: fold them into "Other".
pub fn chart_color(index: usize) -> String {
    if index < 6 {
        format!("var(--lg-chart-{})", index + 1)
    } else {
        "var(--lg-chart-muted)".to_string()
    }
}

/// The sequential ramp, light to dark.
pub const SEQUENTIAL_COLORS: [&str; 6] = ["var(--lg-seq-1)", "var(--lg-seq-2)", "var(--lg-seq-3)", "var(--lg-seq-4)", "var(--lg-seq-5)", "var(--lg-seq-6)"];

choices! {
    /// The mark a legend entry shows: `Square` for bars and areas, `Line` for lines, `Dot` for points.
    pub enum LegendShape { Square = "square", Line = "line", Dashed = "dashed", Dot = "dot" }
}

/// One entry of a [`Legend`].
#[derive(Clone, Debug, Default)]
pub struct LegendItem {
    pub(crate) label: Markup,
    pub(crate) color: Option<String>,
    pub(crate) shape: LegendShape,
    pub(crate) value: Markup,
}

impl LegendItem {
    /// An entry named after its series or category.
    pub fn new(label: impl Render) -> Self {
        LegendItem { label: label.render(), ..LegendItem::default() }
    }
    /// Any CSS colour. The categorical colour for the entry's position unless set.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
    /// Matches the mark: `Square` for bars and areas, `Line` for lines, `Dot` for points.
    pub fn shape(mut self, shape: LegendShape) -> Self {
        self.shape = shape;
        self
    }
    /// A value shown after the label.
    pub fn value(mut self, value: impl Render) -> Self {
        self.value = value.render();
        self
    }
}

impl From<&str> for LegendItem {
    fn from(label: &str) -> Self {
        LegendItem::new(label)
    }
}

component! {
    /// A key for chart and map colours. Labels stay in text colour; only the swatch carries the series colour.
    pub struct Legend() {
        /// One entry per series or category, in the order they are drawn.
        items: Vec<LegendItem>,
        /// `Vertical` lists one entry per line.
        orientation: super::Orientation = super::Orientation::Horizontal,
    }
}

impl Legend {
    /// A legend with the given entries. Plain strings work as entries.
    pub fn new<I>(items: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<LegendItem>,
    {
        Legend::default().items(items)
    }
}

fn swatch(shape: LegendShape, color: &str) -> crate::html::El {
    el("span").class("lg-legend__swatch").attr("data-shape", shape).style("color", color).attr("aria-hidden", "true")
}

impl Render for Legend {
    fn render_to(&self, out: &mut String) {
        el("ul")
            .class("lg-legend")
            .attr("data-orientation", self.orientation)
            .attrs(&self.attrs)
            .children(self.items.iter().enumerate().map(|(i, it)| {
                el("li")
                    .class("lg-legend__item")
                    .child(swatch(it.shape, &it.color.clone().unwrap_or_else(|| chart_color(i))))
                    .child(el("span").class("lg-legend__label").child(&it.label))
                    .child((!it.value.is_empty()).then(|| el("span").class("lg-legend__value").child(&it.value)))
            }))
            .render_to(out);
    }
}

component! {
    /// A stepped colour scale for choropleth maps and heatmaps.
    pub struct LegendRamp() {
        /// What the colour measures, for example "Events per regency".
        title: Markup,
        /// Colours from low to high. The sequential ramp unless set.
        colors: Vec<String>,
        /// Labels for the boundaries: one more than the number of colours, or just the two ends.
        ticks: Vec<String>,
        /// Adds a swatch for regions without data, with this label.
        no_data: Markup,
    }
}

impl LegendRamp {
    /// A ramp with labels for its boundaries: one more than the number of colours, or just the two ends.
    pub fn new<I>(ticks: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        LegendRamp::default().ticks(ticks)
    }
}

impl Render for LegendRamp {
    fn render_to(&self, out: &mut String) {
        let colors: Vec<&str> = if self.colors.is_empty() { SEQUENTIAL_COLORS.to_vec() } else { self.colors.iter().map(String::as_str).collect() };
        let ends = self.ticks.len() != colors.len() + 1;
        let ticks: Vec<&str> = if ends { self.ticks.first().into_iter().chain(self.ticks.last()).map(String::as_str).collect() } else { self.ticks.iter().map(String::as_str).collect() };
        el("div")
            .class("lg-ramp")
            .attrs(&self.attrs)
            .child((!self.title.is_empty()).then(|| el("div").class("lg-ramp__title").child(&self.title)))
            .child(
                el("div")
                    .class("lg-ramp__row")
                    .child(
                        el("div")
                            .class("lg-ramp__scale")
                            .child(el("div").class("lg-ramp__steps").attr("aria-hidden", "true").children(colors.iter().map(|c| el("span").style("background", c))))
                            .child(el("div").class("lg-ramp__ticks").flag("data-ends", ends).children(ticks.iter().map(|t| el("span").child(*t)))),
                    )
                    .child((!self.no_data.is_empty()).then(|| el("div").class("lg-legend__item lg-ramp__nodata").child(swatch(LegendShape::Square, "var(--lg-bg-active)")).child(el("span").class("lg-legend__label").child(&self.no_data)))),
            )
            .render_to(out);
    }
}
