use super::field::{control, Wiring};
use crate::html::{el, num, El, Render};
use crate::locale::{self, t};
use crate::macros::component;

/// Fills a value template: `{value}` is the plain number, `{number}` the number with the locale's separators.
pub(crate) fn value_text(template: Option<&str>, value: f64) -> String {
    match template {
        Some(template) => template.replace("{value}", &num(value)).replace("{number}", &locale::current().number(value)),
        None => num(value),
    }
}

component! {
    /// A native range input: keyboard, touch and screen-reader support are built in.
    ///
    /// Give it a label through [`Field`](super::Field) or `aria-label`. The script keeps the filled part of
    /// the track and the printed value in step as the thumb moves; without it the slider still works.
    pub struct Slider() {
        /// Lowest value.
        min: f64 = 0.0,
        /// Highest value.
        max: f64 = 100.0,
        /// Distance between the values that can be chosen.
        step: f64 = 1.0,
        /// The value to begin with. Defaults to the lowest.
        value: Option<f64>,
        /// The field's name in the form.
        name: Option<String>,
        /// The slider is shown but cannot be moved.
        disabled: bool,
        /// How the value is announced and, with `show_value`, displayed: a template such as `"{value}%"`.
        /// `{value}` is the plain number, `{number}` the number with the locale's separators.
        value_format: Option<String>,
        /// Shows the current value beside the track.
        show_value: bool,
    }
}

impl Slider {
    /// A slider from 0 to 100.
    pub fn new() -> Self {
        Slider::default()
    }

    pub(crate) fn build(&self, w: &Wiring) -> El {
        let value = self.value.unwrap_or(self.min);
        let ratio = if self.max > self.min { (value - self.min) / (self.max - self.min) } else { 0.0 };
        let (frame, rest) = self.attrs.split_box();
        let input = el("input")
            .attr("type", "range")
            .class("lg-slider")
            .attr("min", num(self.min))
            .attr("max", num(self.max))
            .attr("step", num(self.step))
            .attr("value", num(value))
            .attr("name", self.name.as_deref())
            .attr("disabled", self.disabled)
            .attr("aria-valuetext", self.value_format.as_deref().map(|f| value_text(Some(f), value)))
            .attr("data-lg-format", self.value_format.as_deref())
            .style("--lg-slider-ratio", num(ratio))
            .attrs(&rest);
        let input = w.apply(input, false, false);
        if !self.show_value {
            return input.attrs(&frame);
        }
        el("span").class("lg-slider-wrap").attrs(&frame).child(input).child(el("output").class("lg-slider__value").attr("aria-hidden", "true").child(value_text(self.value_format.as_deref(), value)))
    }
}
control!(Slider);

component! {
    /// Two thumbs selecting a span, such as a range of years. Needs the script.
    ///
    /// Built from two native range inputs, so each thumb is keyboard- and touch-operable and announces its
    /// own value. The script keeps the thumbs from crossing and sends `lg:change` with both values.
    pub struct RangeSlider() {
        /// Names the pair of thumbs for assistive technology, for example "Year".
        label: String,
        /// Lowest value.
        min: f64 = 0.0,
        /// Highest value.
        max: f64 = 100.0,
        /// Distance between the values that can be chosen.
        step: f64 = 1.0,
        /// Smallest allowed gap between the two thumbs.
        min_distance: f64 = 0.0,
        /// How values are announced and, with `show_values`, displayed: a template such as `"{value} km"`.
        value_format: Option<String>,
        /// Shows the selected range as text above the track.
        show_values: bool,
        /// Counts per equal-width bucket across the whole track, drawn as bars above it so people can see
        /// where the data is before narrowing the range.
        histogram: Vec<f64>,
        /// Both thumbs are shown but cannot be moved.
        disabled: bool,
        [range: Option<(f64, f64)> = None],
        [names: Option<(String, String)> = None],
    }
}

impl RangeSlider {
    /// A range slider with the name of what it selects.
    pub fn new(label: impl Into<String>) -> Self {
        RangeSlider::default().label(label)
    }
    /// The lower and upper value to begin with. Defaults to the whole track.
    pub fn value(mut self, from: impl Into<f64>, to: impl Into<f64>) -> Self {
        self.range = Some((from.into(), to.into()));
        self
    }
    /// Form field names for the lower and upper value.
    pub fn names(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.names = Some((from.into(), to.into()));
        self
    }
}

impl Render for RangeSlider {
    fn render_to(&self, out: &mut String) {
        let (min, max) = (self.min, self.max);
        let (from, to) = self.range.unwrap_or((min, max));
        let span = if max - min == 0.0 { 1.0 } else { max - min };
        let text = |v: f64| value_text(self.value_format.as_deref(), v);
        let peak = self.histogram.iter().copied().fold(1.0, f64::max);
        let buckets = self.histogram.len() as f64;
        let thumb = |value: f64, end: &str, name: Option<&String>| {
            el("input")
                .attr("type", "range")
                .class("lg-range__input")
                .attr("aria-label", format!("{}: {}", self.label, end))
                .attr("aria-valuetext", text(value))
                .attr("name", name.map(String::as_str))
                .attr("min", num(min))
                .attr("max", num(max))
                .attr("step", num(self.step))
                .attr("value", num(value))
                .attr("disabled", self.disabled)
        };
        el("div")
            .attr("role", "group")
            .attr("aria-label", self.label.as_str())
            .class("lg-range")
            .flag("data-disabled", self.disabled)
            .attr("data-lg-min-distance", (self.min_distance != 0.0).then(|| num(self.min_distance)))
            .attr("data-lg-format", self.value_format.as_deref())
            .attrs(&self.attrs)
            .style("--lg-range-from", num((from - min) / span))
            .style("--lg-range-to", num((to - min) / span))
            .child(self.show_values.then(|| el("div").class("lg-range__values").attr("aria-hidden", "true").child(el("span").child(text(from))).child(el("span").child(text(to)))))
            .child((!self.histogram.is_empty()).then(|| {
                el("div").class("lg-range__hist").attr("aria-hidden", "true").children(self.histogram.iter().enumerate().map(|(i, n)| {
                    let mid = min + ((i as f64 + 0.5) / buckets) * span;
                    el("span").class("lg-range__bar").flag("data-in", mid >= from && mid <= to).style("height", format!("{}%", num(n / peak * 100.0)))
                }))
            }))
            .child(
                el("div")
                    .class("lg-range__track")
                    .child(el("span").class("lg-range__fill"))
                    .child(thumb(from, t().minimum, self.names.as_ref().map(|n| &n.0)).flag("data-top", from > min + span / 2.0))
                    .child(thumb(to, t().maximum, self.names.as_ref().map(|n| &n.1))),
            )
            .render_to(out);
    }
}
