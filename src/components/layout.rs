use crate::html::{el, num, Length, Render};
use crate::macros::{choices, component};

/// A gap: a number counts 4-pixel steps, a string is any CSS length.
#[derive(Clone, Debug, PartialEq)]
pub struct Space(pub(crate) String);

impl From<i32> for Space {
    fn from(steps: i32) -> Self {
        Space(format!("{}rem", num(f64::from(steps) * 0.25)))
    }
}
impl From<f64> for Space {
    fn from(steps: f64) -> Self {
        Space(format!("{}rem", num(steps * 0.25)))
    }
}
impl From<&str> for Space {
    fn from(css: &str) -> Self {
        Space(css.to_string())
    }
}
impl std::fmt::Display for Space {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

choices! {
    /// Widths of the page column: `Narrow` (720px) suits articles, `Default` is 1120px, `Wide` is 1320px.
    pub enum ContainerSize { Default = "default", Narrow = "narrow", Wide = "wide", Full = "full" }
}

component! {
    /// Centres content and applies the page gutters.
    pub struct Container(children) {
        /// `Narrow` (720px) suits articles; `Default` is 1120px; `Wide` is 1320px.
        size: ContainerSize = ContainerSize::Default,
        /// The element to render: `div`, `main`, `section`, `header`, `footer`, `nav` or `article`.
        tag: &'static str = "div",
    }
}

impl Container {
    /// A centred column holding the given content.
    pub fn new(content: impl Render) -> Self {
        Container::default().child(content)
    }
}

impl Render for Container {
    fn render_to(&self, out: &mut String) {
        el(self.tag).class("lg-container").attr("data-size", self.size).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

choices! {
    /// The way a stack lays out its children.
    pub enum Direction { Column = "column", Row = "row" }
    /// Alignment across a stack's direction.
    pub enum Align { Start = "start", Center = "center", End = "end", Stretch = "stretch", Baseline = "baseline" }
    /// Distribution along a stack's direction.
    pub enum Justify { Start = "start", Center = "center", End = "end", Between = "between" }
}

component! {
    /// One-dimensional layout: children in a row or column with an even gap.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let actions = Stack::row((Button::new("Save"), Button::new("Cancel").variant(ButtonVariant::Ghost))).gap(2);
    /// assert!(actions.render().as_str().contains("--lg-stack-gap:0.5rem"));
    /// ```
    pub struct Stack(children) {
        /// `Row` lays the children side by side.
        direction: Direction = Direction::Column,
        /// Gap in 4-pixel steps (a number) or any CSS length (a string).
        gap: Option<Space>,
        /// Lets the children flow onto new lines.
        wrap: bool,
        /// Alignment across the stack's direction.
        align: Option<Align>,
        /// Distribution along the stack's direction.
        justify: Option<Justify>,
        /// For rows: stack vertically on phones.
        responsive: bool,
        /// The element to render: `div`, `section`, `ul`, `ol`, `nav`, `form`, `header` or `footer`.
        tag: &'static str = "div",
    }
}

impl Stack {
    /// A column of the given children.
    pub fn new(content: impl Render) -> Self {
        Stack::default().child(content)
    }

    /// A row of the given children.
    pub fn row(content: impl Render) -> Self {
        Stack::new(content).direction(Direction::Row)
    }
}

impl Render for Stack {
    fn render_to(&self, out: &mut String) {
        el(self.tag)
            .class("lg-stack")
            .attr("data-direction", self.direction)
            .flag("data-responsive", self.responsive)
            .flag("data-wrap", self.wrap)
            .attr("data-align", self.align)
            .attr("data-justify", self.justify)
            .style_opt("--lg-stack-gap", self.gap.as_ref())
            .attrs(&self.attrs)
            .child(&self.children)
            .render_to(out);
    }
}

component! {
    /// A responsive grid without media queries: set a minimum column width, or a column count.
    pub struct Grid(children) {
        /// Smallest column width, as a CSS length; the grid fits as many columns as there is room for.
        min: Option<String>,
        /// Or a fixed column count from 2 to 6, reduced automatically on small screens.
        columns: Option<u8>,
        /// Gap in 4-pixel steps (a number) or any CSS length (a string).
        gap: Option<Space>,
        /// The element to render: `div`, `ul`, `ol` or `section`.
        tag: &'static str = "div",
    }
}

impl Grid {
    /// A grid of the given children.
    pub fn new(content: impl Render) -> Self {
        Grid::default().child(content)
    }
}

impl Render for Grid {
    fn render_to(&self, out: &mut String) {
        el(self.tag)
            .class("lg-grid")
            .attr("data-columns", self.columns.map(|c| c.clamp(2, 6)))
            .style_opt("--lg-grid-min", self.min.as_deref())
            .style_opt("--lg-grid-gap", self.gap.as_ref())
            .attrs(&self.attrs)
            .child(&self.children)
            .render_to(out);
    }
}

choices! {
    /// The way something runs: across or down.
    pub enum Orientation { Horizontal = "horizontal", Vertical = "vertical" }
}

component! {
    /// A hairline between groups of content.
    pub struct Separator() {
        /// `Vertical` draws an upright rule between items in a row.
        orientation: Orientation = Orientation::Horizontal,
        /// Announces the rule as a separator instead of treating it as decoration.
        semantic: bool,
    }
}

impl Separator {
    /// A decorative horizontal rule.
    pub fn new() -> Self {
        Separator::default()
    }
}

impl Render for Separator {
    fn render_to(&self, out: &mut String) {
        el("div")
            .attr("role", if self.semantic { "separator" } else { "none" })
            .attr("aria-orientation", (self.semantic && self.orientation == Orientation::Vertical).then_some("vertical"))
            .attr("data-orientation", self.orientation)
            .class("lg-separator")
            .attrs(&self.attrs)
            .render_to(out);
    }
}

choices! {
    /// `Alt` paints the subtle band used to set page sections apart.
    pub enum SectionTone { Default = "default", Alt = "alt", Primary = "primary" }
    /// Vertical padding of a page section.
    pub enum SectionPadding { Md = "md", Sm = "sm", Lg = "lg" }
}

component! {
    /// A full-width page band with consistent vertical rhythm.
    pub struct Section(children) {
        /// `Alt` paints the subtle band used to set page sections apart.
        tone: SectionTone = SectionTone::Default,
        /// Vertical padding.
        padding: SectionPadding = SectionPadding::Md,
        /// Skips the inner container, for full-bleed content.
        bleed: bool,
    }
}

impl Section {
    /// A page band holding the given content.
    pub fn new(content: impl Render) -> Self {
        Section::default().child(content)
    }
}

impl Render for Section {
    fn render_to(&self, out: &mut String) {
        let e = el("section").class("lg-section").attr("data-tone", self.tone).attr("data-padding", self.padding).attrs(&self.attrs);
        if self.bleed { e.child(&self.children) } else { e.child(el("div").class("lg-container").child(&self.children)) }.render_to(out);
    }
}

component! {
    /// Keeps its child (image, video, map) at a fixed ratio so the page does not jump while media loads.
    pub struct AspectRatio(children) {
        /// Width divided by height, for example `16.0 / 9.0`.
        ratio: f64 = 16.0 / 9.0,
    }
}

impl AspectRatio {
    /// A 16:9 box holding the given content.
    pub fn new(content: impl Render) -> Self {
        AspectRatio::default().child(content)
    }
}

impl Render for AspectRatio {
    fn render_to(&self, out: &mut String) {
        el("div").class("lg-aspect").style("aspect-ratio", num(self.ratio)).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

choices! {
    /// Which way a scroll area scrolls.
    pub enum ScrollOrientation { Vertical = "vertical", Horizontal = "horizontal", Both = "both" }
}

component! {
    /// A scrollable region with slim scrollbars.
    ///
    /// It is focusable so keyboard users can scroll it with the arrow keys (WCAG 2.1.1).
    pub struct ScrollArea(children) {
        /// Names the region for assistive technology, since it is a keyboard tab stop.
        label: String,
        /// Scrolls beyond this height: a number of pixels or any CSS length.
        max_height: Option<Length>,
        /// Which way the content scrolls.
        orientation: ScrollOrientation = ScrollOrientation::Vertical,
    }
}

impl ScrollArea {
    /// A scrollable region with its accessible name and content.
    pub fn new(label: impl Into<String>, content: impl Render) -> Self {
        ScrollArea::default().label(label).child(content)
    }
}

impl Render for ScrollArea {
    fn render_to(&self, out: &mut String) {
        el("div")
            .attr("role", "region")
            .attr("aria-label", self.label.as_str())
            .attr("tabindex", "0")
            .class("lg-scroll")
            .attr("data-orientation", self.orientation)
            .style_opt("max-height", self.max_height.as_ref())
            .attrs(&self.attrs)
            .child(&self.children)
            .render_to(out);
    }
}
