use crate::html::{Attrs, el, El, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::{choices, component};

choices! {
    /// The side of its anchor a floating element opens on. It flips when there is no room.
    pub enum Side { Bottom = "bottom", Top = "top", Left = "left", Right = "right" }
    /// How a floating element lines up with its anchor.
    pub enum FloatAlign { Start = "start", Center = "center", End = "end" }
}

/// The attributes that tie a trigger to the layer it opens.
pub(crate) fn trigger_attrs(hook: &'static str, id: &str, haspopup: Option<&'static str>, expanded: Option<bool>) -> Attrs {
    let mut a = Attrs::new();
    a.set("aria-haspopup", haspopup);
    a.set("aria-expanded", expanded.map(|e| if e { "true" } else { "false" }));
    a.set(hook, id);
    a
}

/// Wraps a floating element so it can be written anywhere its trigger can: inside a paragraph, a heading or a
/// table row, where the HTML parser would move a `div` out. The script unpacks it when the page opens.
pub(crate) fn unpacked(layer: El) -> El {
    el("template").attr("data-lg-unpack", true).child(layer)
}

component! {
    /// A small floating panel tied to a button: filters, a short form, extra options. Needs the script.
    ///
    /// Focus moves in on open and returns to the button on close; Escape and clicking outside close it.
    /// The panel stays where it is in the page, so fields inside it belong to the form around it.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let filters = Popover::new("Filters", Button::new("Filters").variant(ButtonVariant::Outline), Checkbox::new("Open access only").name("open"));
    /// assert!(filters.render().as_str().contains("aria-haspopup=\"dialog\""));
    /// ```
    pub struct Popover(children) {
        /// The element that toggles the popover; usually a [`Button`](crate::Button).
        trigger: Markup,
        /// Side of the trigger the popover opens on. It flips when there is no room.
        side: Side = Side::Bottom,
        /// How the popover lines up with the trigger.
        align: FloatAlign = FloatAlign::Start,
        /// Names the popover for assistive technology.
        label: String,
        /// Makes the popover at least as wide as the trigger.
        match_width: bool,
        /// Shown to begin with.
        open: bool,
    }
}

impl Popover {
    /// A popover with its accessible name, the button that toggles it and its content.
    pub fn new(label: impl Into<String>, trigger: impl Render, content: impl Render) -> Self {
        Popover::default().label(label).trigger(trigger).child(content)
    }
}

impl Render for Popover {
    fn render_to(&self, out: &mut String) {
        let mut attrs = self.attrs.clone();
        let id = attrs.get("id").map(str::to_string).unwrap_or_else(crate::ids::next);
        attrs.remove("id");
        self.trigger.with_attrs(&trigger_attrs("data-lg-popover", &id, Some("dialog"), Some(self.open))).render_to(out);
        el("div")
            .attr("id", id)
            .attr("role", "dialog")
            .attr("aria-label", self.label.as_str())
            .attr("tabindex", "-1")
            .class("lg-popover")
            .attr("hidden", !self.open)
            .attr("data-lg-layer", "popover")
            .attr("data-lg-side", self.side)
            .attr("data-lg-align", self.align)
            .attr("data-lg-match-width", self.match_width)
            .attrs(&attrs)
            .child(&self.children)
            .render_to(out);
    }
}

component! {
    /// The ⓘ button beside a figure or label that explains it. Needs the script.
    ///
    /// Unlike a tooltip it opens on click or Enter, so it works on touch screens, and its text is
    /// announced when it opens.
    pub struct InfoTip(children) {
        /// Accessible name of the button. "More information" unless set.
        label: Option<String>,
        /// Side of the button the explanation opens on. It flips when there is no room.
        side: Side = Side::Top,
    }
}

impl InfoTip {
    /// An info button with its explanation. Keep it to a sentence or two of plain text.
    pub fn new(explanation: impl Render) -> Self {
        InfoTip::default().child(explanation)
    }
}

impl Render for InfoTip {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        el("button")
            .attr("type", "button")
            .class("lg-infotip")
            .attr("aria-label", self.label.as_deref().unwrap_or(t().more_info))
            .attr("aria-expanded", "false")
            .attr("data-lg-infotip", id.as_str())
            .attr("data-lg-side", self.side)
            .attrs(&self.attrs)
            .child(Icon::INFO.size(16))
            .render_to(out);
        el("template").attr("id", id).child(&self.children).render_to(out);
    }
}

component! {
    /// A preview card shown when a link is hovered or focused: a person, a document, a place. Needs the script.
    ///
    /// It is not announced, so everything in it must also be available at the link's destination.
    pub struct HoverCard() {
        /// The element being previewed, typically a link.
        trigger: Markup,
        /// The preview. It supplements the link's destination and must not be the only way to reach anything.
        content: Markup,
        /// Side of the element the card opens on. It flips when there is no room.
        side: Side = Side::Bottom,
        /// How the card lines up with the element.
        align: FloatAlign = FloatAlign::Start,
        /// Milliseconds the pointer must rest on the element before the card opens.
        open_delay: u32 = 400,
        /// Milliseconds the card stays after the pointer leaves, so it can be reached.
        close_delay: u32 = 150,
    }
}

impl HoverCard {
    /// A preview card for the given element.
    pub fn new(trigger: impl Render, content: impl Render) -> Self {
        HoverCard::default().trigger(trigger).content(content)
    }
}

impl Render for HoverCard {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        self.trigger.with_attrs(&trigger_attrs("data-lg-hovercard", &id, None, None)).render_to(out);
        let card = el("div")
            .attr("id", id)
            .class("lg-popover lg-hovercard")
            .attr("hidden", true)
            .attr("data-lg-layer", "hovercard")
            .attr("data-lg-side", self.side)
            .attr("data-lg-align", self.align)
            .attr("data-lg-open-delay", (self.open_delay != 400).then_some(self.open_delay))
            .attr("data-lg-close-delay", (self.close_delay != 150).then_some(self.close_delay))
            .attrs(&self.attrs)
            .child(&self.content);
        unpacked(card).render_to(out);
    }
}

component! {
    /// A hint shown on hover and on keyboard focus. Needs the script.
    ///
    /// It can be dismissed with Escape, stays while the pointer is over it, and is linked to its
    /// element with `aria-describedby` (WCAG 1.4.13).
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let copy = Tooltip::new("Copy the permanent link", Button::new(Icon::LINK).size(ButtonSize::Icon).aria_label("Copy link"));
    /// assert!(copy.render().as_str().contains("role=\"tooltip\""));
    /// ```
    pub struct Tooltip() {
        /// A short text label. For anything longer or interactive, use [`Popover`] or [`InfoTip`].
        content: Markup,
        /// The element being described. Must be focusable.
        trigger: Markup,
        /// Side of the element the tooltip opens on. It flips when there is no room.
        side: Side = Side::Top,
        /// Delay before showing on hover, in milliseconds.
        open_delay: u32 = 300,
    }
}

impl Tooltip {
    /// A tooltip with its text, for the given element.
    pub fn new(content: impl Render, trigger: impl Render) -> Self {
        Tooltip::default().content(content).trigger(trigger)
    }
}

impl Render for Tooltip {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        self.trigger.with_attrs(&trigger_attrs("data-lg-tooltip", &id, None, None)).render_to(out);
        let tip = el("div")
            .attr("id", id)
            .attr("role", "tooltip")
            .class("lg-tooltip")
            .attr("hidden", true)
            .attr("data-lg-layer", "tooltip")
            .attr("data-lg-side", self.side)
            .attr("data-lg-delay", (self.open_delay != 300).then_some(self.open_delay))
            .attrs(&self.attrs)
            .child(&self.content);
        unpacked(tip).render_to(out);
    }
}
