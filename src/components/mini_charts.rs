use super::layout::Orientation;
use super::legend::{chart_color, Legend, LegendItem};
use crate::html::{el, fixed, num, Render};
use crate::locale::{self, fill_n, t};
use crate::macros::{choices, component};
use crate::scale::scale_linear;
use std::sync::Arc;

/// Turns a number into the text shown for it.
#[derive(Clone)]
pub(crate) struct Formatter(pub(crate) Arc<dyn Fn(f64) -> String + Send + Sync>);

impl std::fmt::Debug for Formatter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Formatter")
    }
}

pub(crate) fn format_value(format: &Option<Formatter>, value: f64) -> String {
    match format {
        Some(f) => (f.0)(value),
        None => locale::current().number(value),
    }
}

choices! {
    /// How a sparkline draws its values.
    pub enum SparklineKind { Line = "line", Area = "area", Bar = "bar" }
}

component! {
    /// A word-sized trend line for tables and stat tiles. It has no axes, so say the takeaway in the label.
    pub struct Sparkline() {
        /// The values, in order.
        data: Vec<f64>,
        /// A text equivalent, for example "Visitors, last 12 months: rising from 1,200 to 3,400".
        label: String,
        /// A line, a filled area, or one bar per value.
        kind: SparklineKind = SparklineKind::Line,
        /// Width in pixels.
        width: f64 = 96.0,
        /// Height in pixels.
        height: f64 = 28.0,
        /// Any CSS colour.
        color: String = "var(--lg-chart-1)".to_string(),
    }
}

impl Sparkline {
    /// A sparkline with its text equivalent and values.
    pub fn new<I>(label: impl Into<String>, data: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<f64>,
    {
        Sparkline::default().label(label).data(data)
    }
}

impl Render for Sparkline {
    fn render_to(&self, out: &mut String) {
        let (width, height, pad) = (self.width, self.height, 4.0);
        let data = &self.data;
        let floor = if self.kind == SparklineKind::Line { f64::INFINITY } else { 0.0 };
        let lo = data.iter().copied().fold(floor, f64::min);
        let hi = data.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let y = scale_linear(lo, if hi == lo { lo + 1.0 } else { hi }, height - pad, pad);
        let step = if data.len() > 1 { (width - pad * 2.0) / (data.len() - 1) as f64 } else { 0.0 };
        let points: Vec<(f64, f64)> = data.iter().enumerate().map(|(i, v)| (pad + i as f64 * step, y(*v))).collect();
        let line: String = points.iter().enumerate().map(|(i, (px, py))| format!("{}{} {}", if i > 0 { "L" } else { "M" }, fixed(*px, 1), fixed(*py, 1))).collect();
        let color = self.color.as_str();
        let mut svg = el("svg")
            .attr("role", "img")
            .attr("aria-label", self.label.as_str())
            .class("lg-spark")
            .attr("width", num(width))
            .attr("height", num(height))
            .attr("viewBox", format!("0 0 {} {}", num(width), num(height)))
            .attrs(&self.attrs);
        if self.kind == SparklineKind::Bar {
            let bw = if data.is_empty() { 0.0 } else { (width - (data.len() - 1) as f64 * 2.0) / data.len() as f64 };
            svg = svg.children(data.iter().enumerate().map(|(i, v)| {
                el("rect")
                    .attr("x", num(i as f64 * (bw + 2.0)))
                    .attr("y", num(y(*v).min(height - pad - 1.0)))
                    .attr("width", num(bw.max(1.0)))
                    .attr("height", num((height - pad - y(*v)).max(1.0)))
                    .attr("rx", "1")
                    .style("fill", color)
            }));
        } else {
            let end = points.last().copied();
            if let (SparklineKind::Area, Some((ex, _))) = (self.kind, end) {
                svg = svg.child(el("path").attr("d", format!("{line}L{} {}L{} {}Z", fixed(ex, 1), num(height - pad), num(pad), num(height - pad))).style("fill", color).style("opacity", "0.14"));
            }
            svg = svg.child(el("path").attr("d", line).attr("fill", "none").attr("stroke-width", "2").attr("stroke-linejoin", "round").attr("stroke-linecap", "round").style("stroke", color));
            if let Some((ex, ey)) = end {
                svg = svg.child(el("circle").attr("cx", num(ex)).attr("cy", num(ey)).attr("r", "3").attr("stroke-width", "1.5").style("fill", color).style("stroke", "var(--lg-bg)"));
            }
        }
        svg.render_to(out);
    }
}

/// One row of a [`BarList`].
#[derive(Clone, Debug)]
pub struct BarListItem {
    label: String,
    value: f64,
    href: Option<String>,
    color: Option<String>,
}

impl BarListItem {
    /// A row with its name and the number that sets the length of its bar.
    pub fn new(label: impl Into<String>, value: impl Into<f64>) -> Self {
        BarListItem { label: label.into(), value: value.into(), href: None, color: None }
    }
    /// Makes the label a link.
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }
    /// Any CSS colour. Use it to tell categories apart, not to rank.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

impl<L: Into<String>, V: Into<f64>> From<(L, V)> for BarListItem {
    /// `(label, value)`.
    fn from((label, value): (L, V)) -> Self {
        BarListItem::new(label, value)
    }
}

component! {
    /// A ranked list of horizontal bars: the clearest way to compare many named things.
    ///
    /// Every value is printed, so nothing depends on hover or colour. With a `limit`, the rows beyond it are
    /// in the page but hidden, and the script's "Show all" button reveals them.
    pub struct BarList() {
        /// The rows.
        items: Vec<BarListItem>,
        /// Accessible name of the list, for example "Events by regency".
        label: String,
        /// The value that fills the whole track. Defaults to the largest value.
        max: Option<f64>,
        /// Keeps the rows in the order given instead of sorting from largest to smallest.
        not_sorted: bool,
        /// Shows this many rows, then a "Show all" button.
        limit: Option<usize>,
        /// Numbers the rows.
        ranked: bool,
        /// Colour for bars without their own.
        color: Option<String>,
        [format: Option<Formatter> = None],
    }
}

impl BarList {
    /// A list with its accessible name and rows.
    pub fn new<I>(label: impl Into<String>, items: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<BarListItem>,
    {
        BarList::default().label(label).items(items)
    }
    /// Formats the value at the end of each row.
    pub fn value_format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(Formatter(Arc::new(format)));
        self
    }
}

impl Render for BarList {
    fn render_to(&self, out: &mut String) {
        let mut list: Vec<&BarListItem> = self.items.iter().collect();
        if !self.not_sorted {
            list.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap_or(std::cmp::Ordering::Equal));
        }
        let top = self.max.unwrap_or_else(|| self.items.iter().map(|i| i.value).fold(1.0, f64::max));
        let limit = self.limit.unwrap_or(usize::MAX);
        el("ol")
            .attr("aria-label", self.label.as_str())
            .class("lg-barlist")
            .flag("data-rank", self.ranked)
            .attrs(&self.attrs)
            .children(list.iter().enumerate().map(|(i, it)| {
                let label = match &it.href {
                    Some(href) => el("a").attr("href", href.as_str()),
                    None => el("span"),
                };
                el("li")
                    .class("lg-barlist__item")
                    .attr("hidden", i >= limit)
                    .attr("data-lg-kept", i >= limit)
                    .child(label.class("lg-barlist__label").child(it.label.as_str()))
                    .child(el("span").class("lg-barlist__value").child(format_value(&self.format, it.value)))
                    .child(el("span").class("lg-barlist__track").attr("aria-hidden", "true").child(
                        el("span").class("lg-barlist__bar").style("width", format!("{}%", num((it.value / top * 100.0).clamp(0.0, 100.0)))).style_opt("background", it.color.as_ref().or(self.color.as_ref())),
                    ))
            }))
            .render_to(out);
        if list.len() > limit {
            el("button")
                .attr("type", "button")
                .class("lg-btn")
                .attr("data-variant", "link")
                .attr("data-size", "sm")
                .attr("aria-expanded", "false")
                .attr("data-lg-reveal", true)
                .attr("data-lg-less", t().show_less)
                .child(fill_n(t().show_all, list.len()))
                .render_to(out);
        }
    }
}

/// One part of a [`SegmentedBar`].
#[derive(Clone, Debug)]
pub struct Segment {
    label: String,
    value: f64,
    color: Option<String>,
}

impl Segment {
    /// A part with its name and size.
    pub fn new(label: impl Into<String>, value: impl Into<f64>) -> Self {
        Segment { label: label.into(), value: value.into(), color: None }
    }
    /// Any CSS colour. Defaults to the chart palette, by position.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

impl<L: Into<String>, V: Into<f64>> From<(L, V)> for Segment {
    /// `(label, value)`.
    fn from((label, value): (L, V)) -> Self {
        Segment::new(label, value)
    }
}

component! {
    /// One bar split into parts of a whole.
    ///
    /// Easier to read than a donut: lengths on a shared line compare directly, and every part is labelled
    /// with its value. Keep it to five parts or fewer; fold the rest into "Other".
    pub struct SegmentedBar() {
        /// Accessible name, for example "Collection by format".
        label: String,
        /// The parts, in a fixed order.
        segments: Vec<Segment>,
        /// Leaves out each part's share of the total beside its value.
        no_percent: bool,
        /// Thickness of the bar in pixels.
        thickness: u32 = 12,
        /// `Vertical` lists the legend one part per line.
        legend_orientation: Orientation = Orientation::Horizontal,
        [format: Option<Formatter> = None],
    }
}

impl SegmentedBar {
    /// A bar with its accessible name and parts.
    pub fn new<I>(label: impl Into<String>, segments: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Segment>,
    {
        SegmentedBar::default().label(label).segments(segments)
    }
    /// Formats each part's value in the legend.
    pub fn value_format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(Formatter(Arc::new(format)));
        self
    }
}

impl Render for SegmentedBar {
    fn render_to(&self, out: &mut String) {
        let sum: f64 = self.segments.iter().map(|s| s.value.max(0.0)).sum();
        let total = if sum == 0.0 { 1.0 } else { sum };
        let color = |i: usize, s: &Segment| s.color.clone().unwrap_or_else(|| chart_color(i));
        el("div")
            .attr("role", "group")
            .attr("aria-label", self.label.as_str())
            .class("lg-segbar")
            .attrs(&self.attrs)
            .child(el("div").class("lg-segbar__bar").style("height", format!("{}px", self.thickness)).attr("aria-hidden", "true").children(
                self.segments.iter().enumerate().filter(|(_, s)| s.value > 0.0).map(|(i, s)| el("span").class("lg-segbar__seg").style("flex", format!("{} 0 0", num(s.value))).style("background", color(i, s))),
            ))
            .child(
                Legend::new(self.segments.iter().enumerate().map(|(i, s)| {
                    let value = format_value(&self.format, s.value);
                    LegendItem::new(s.label.as_str()).color(color(i, s)).value(if self.no_percent { value } else { format!("{value} ({})", locale::current().percent(s.value.max(0.0) / total)) })
                }))
                .orientation(self.legend_orientation),
            )
            .render_to(out);
    }
}
