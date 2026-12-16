use crate::html::{el, num, Length, Render};
use crate::locale::t;
use crate::macros::{choices, component};

choices! {
    /// Spinner sizes. The size follows the text around it: `Sm` sits in a line of text, `Lg` suits a whole panel.
    pub enum SpinnerSize { Md = "md", Sm = "sm", Lg = "lg" }
}

component! {
    /// An indeterminate loading indicator with a screen-reader label.
    pub struct Spinner() {
        /// The size follows the text around it: `Sm` sits in a line of text, `Lg` suits a whole panel.
        size: SpinnerSize = SpinnerSize::Md,
        /// Text for screen readers. "Loading" unless set.
        label: Option<String>,
    }
}

impl Spinner {
    /// A spinner announced as "Loading".
    pub fn new() -> Self {
        Spinner::default()
    }
}

impl Render for Spinner {
    fn render_to(&self, out: &mut String) {
        el("span")
            .attr("role", "status")
            .class("lg-spinner")
            .attr("data-size", self.size)
            .attrs(&self.attrs)
            .child(el("span").class("lg-sr-only").child(self.label.as_deref().unwrap_or(t().loading)))
            .render_to(out);
    }
}

choices! {
    /// `Rect` for blocks and images, `Circle` for avatars, `Text` for a line of text.
    pub enum SkeletonShape { Rect = "rect", Circle = "circle", Text = "text" }
}

component! {
    /// A placeholder shaped like the content that is loading.
    ///
    /// It is hidden from assistive technology: put `aria-busy="true"` on the region being loaded.
    pub struct Skeleton() {
        /// `Rect` for blocks and images, `Circle` for avatars, `Text` for a line of text.
        shape: SkeletonShape = SkeletonShape::Rect,
        /// A number of pixels or any CSS length.
        width: Option<Length>,
        /// A number of pixels or any CSS length.
        height: Option<Length>,
    }
}

impl Skeleton {
    /// A rectangular placeholder; set its `width` and `height`.
    pub fn new() -> Self {
        Skeleton::default()
    }
}

impl Render for Skeleton {
    fn render_to(&self, out: &mut String) {
        el("span")
            .attr("aria-hidden", "true")
            .class("lg-skeleton")
            .attr("data-shape", self.shape)
            .style_opt("width", self.width.as_ref())
            .style_opt("height", self.height.as_ref())
            .attrs(&self.attrs)
            .render_to(out);
    }
}

choices! {
    /// Thickness of a progress bar.
    pub enum ProgressSize { Md = "md", Sm = "sm", Lg = "lg" }
}

component! {
    /// A linear progress bar for a task with a beginning and an end.
    pub struct Progress() {
        /// 0 to `max`. Leave it unset while the amount of work is unknown.
        value: Option<f64>,
        /// The value that means complete.
        max: f64 = 100.0,
        /// Thickness of the bar.
        size: ProgressSize = ProgressSize::Md,
        /// Accessible name, for example "Uploading scans".
        label: Option<String>,
    }
}

impl Progress {
    /// A bar that shows work of unknown length until [`value`](Progress::value) is set.
    pub fn new() -> Self {
        Progress::default()
    }
}

impl Render for Progress {
    fn render_to(&self, out: &mut String) {
        let pct = self.value.map(|v| (v / self.max * 100.0).clamp(0.0, 100.0));
        el("div")
            .attr("role", "progressbar")
            .attr("aria-label", self.label.as_deref().unwrap_or(t().loading))
            .attr("aria-valuemin", "0")
            .attr("aria-valuemax", num(self.max))
            .attr("aria-valuenow", self.value.map(num))
            .attr("aria-valuetext", pct.map(|p| format!("{}%", num(p.round()))))
            .class("lg-progress")
            .attr("data-size", self.size)
            .flag("data-indeterminate", self.value.is_none())
            .attrs(&self.attrs)
            .child(el("div").class("lg-progress__bar").style_opt("width", pct.map(|p| format!("{}%", num(p)))))
            .render_to(out);
    }
}

component! {
    /// Circular progress, for compact spots such as cards and buttons.
    pub struct ProgressRing(children) {
        /// 0 to `max`. Leave it unset while the amount of work is unknown.
        value: Option<f64>,
        /// The value that means complete.
        max: f64 = 100.0,
        /// Diameter in pixels.
        size: f64 = 48.0,
        /// Width of the ring's stroke in pixels.
        thickness: f64 = 4.0,
        /// Accessible name, for example "Uploading scans".
        label: Option<String>,
    }
}

impl ProgressRing {
    /// A ring that spins until [`value`](ProgressRing::value) is set. Add a child for the centre, such as the percentage.
    pub fn new() -> Self {
        ProgressRing::default()
    }
}

impl Render for ProgressRing {
    fn render_to(&self, out: &mut String) {
        let (size, thickness) = (self.size, self.thickness);
        let r = (size - thickness) / 2.0;
        let c = 2.0 * std::f64::consts::PI * r;
        let ratio = self.value.map_or(0.25, |v| (v / self.max).clamp(0.0, 1.0));
        let (s, half) = (num(size), num(size / 2.0));
        let circle = |class: &'static str| el("circle").class(class).attr("cx", half.as_str()).attr("cy", half.as_str()).attr("r", num(r)).attr("stroke-width", num(thickness));
        el("div")
            .attr("role", "progressbar")
            .attr("aria-label", self.label.as_deref().unwrap_or(t().loading))
            .attr("aria-valuemin", "0")
            .attr("aria-valuemax", num(self.max))
            .attr("aria-valuenow", self.value.map(num))
            .class("lg-ring")
            .flag("data-indeterminate", self.value.is_none())
            .style("width", format!("{s}px"))
            .style("height", format!("{s}px"))
            .attrs(&self.attrs)
            .child(
                el("svg")
                    .attr("width", s.as_str())
                    .attr("height", s.as_str())
                    .attr("viewBox", format!("0 0 {s} {s}"))
                    .attr("aria-hidden", "true")
                    .child(circle("lg-ring__track"))
                    .child(circle("lg-ring__bar").attr("stroke-dasharray", format!("{} {}", num(c * ratio), num(c))).attr("transform", format!("rotate(-90 {half} {half})"))),
            )
            .child((!self.children.is_empty()).then(|| el("span").class("lg-ring__label").child(&self.children)))
            .render_to(out);
    }
}

choices! {
    /// Colour of a meter. Colour carries severity; the label and figure carry the meaning.
    pub enum MeterTone { Primary = "primary", Success = "success", Warning = "warning", Danger = "danger" }
    /// Thickness of a meter's bar.
    pub enum MeterSize { Md = "md", Sm = "sm" }
}

component! {
    /// A known quantity within a range: storage used, a quota, a score. Not for task progress; use [`Progress`].
    pub struct Meter() {
        /// What is being measured.
        label: Markup,
        /// The measurement.
        value: f64 = 0.0,
        /// The lowest possible value.
        min: f64 = 0.0,
        /// The highest possible value.
        max: f64 = 100.0,
        /// The figure shown beside the label and announced, for example "7.2 GB of 10 GB". A percentage unless set.
        value_label: Option<String>,
        /// Colour carries severity; the label and figure carry the meaning.
        tone: MeterTone = MeterTone::Primary,
        /// Thickness of the bar.
        size: MeterSize = MeterSize::Md,
    }
}

impl Meter {
    /// A meter with its label and measurement.
    pub fn new(label: impl Render, value: impl Into<f64>) -> Self {
        Meter::default().label(label).value(value)
    }
}

impl Render for Meter {
    fn render_to(&self, out: &mut String) {
        let span = self.max - self.min;
        let ratio = ((self.value - self.min) / if span == 0.0 { 1.0 } else { span }).clamp(0.0, 1.0);
        let text = self.value_label.clone().unwrap_or_else(|| format!("{}%", num((ratio * 100.0).round())));
        let id = crate::ids::next();
        el("div")
            .class("lg-meter")
            .attr("data-tone", self.tone)
            .attr("data-size", self.size)
            .attrs(&self.attrs)
            .child(el("div").class("lg-meter__head").child(el("span").attr("id", id.as_str()).class("lg-meter__label").child(&self.label)).child(el("span").class("lg-meter__value").child(text.as_str())))
            .child(
                el("div")
                    .attr("role", "meter")
                    .attr("aria-labelledby", id.as_str())
                    .attr("aria-valuemin", num(self.min))
                    .attr("aria-valuemax", num(self.max))
                    .attr("aria-valuenow", num(self.value))
                    .attr("aria-valuetext", text.as_str())
                    .class("lg-meter__track")
                    .child(el("div").class("lg-meter__bar").style("width", format!("{}%", num(ratio * 100.0)))),
            )
            .render_to(out);
    }
}
