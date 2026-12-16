use super::layout::Orientation;
use crate::html::{el, num, Render};
use crate::locale::t;
use crate::macros::component;

component! {
    /// Two panes with a draggable divider. Needs the script.
    ///
    /// The divider is a focusable separator: arrow keys resize, Home and End jump to the limits
    /// (the WAI-ARIA window splitter). On narrow screens the panes stack.
    pub struct Resizable() {
        /// Content of the first pane: the left one, or the top one when vertical.
        first: Markup,
        /// Content of the second pane.
        second: Markup,
        /// `Horizontal` places the panes side by side.
        orientation: Orientation = Orientation::Horizontal,
        /// Size of the first pane to begin with, in percent.
        size: f64 = 50.0,
        /// Smallest size of the first pane, in percent.
        min: f64 = 15.0,
        /// Largest size of the first pane, in percent.
        max: f64 = 85.0,
        /// Names the divider, for example "Resize the results list".
        label: Option<String>,
        /// Below this width in pixels the panes stack and the divider is removed.
        stack_below: u32 = 640,
    }
}

impl Resizable {
    /// Two panes with the given content.
    pub fn new(first: impl Render, second: impl Render) -> Self {
        Resizable::default().first(first).second(second)
    }
}

impl Render for Resizable {
    fn render_to(&self, out: &mut String) {
        let horizontal = self.orientation == Orientation::Horizontal;
        el("div")
            .class("lg-resizable")
            .attr("data-orientation", self.orientation)
            .style("--lg-resizable-size", format!("{}%", num(self.size)))
            .attr("data-lg-stack-below", (self.stack_below != 640).then_some(self.stack_below))
            .attrs(&self.attrs)
            .child(el("div").class("lg-resizable__pane").child(&self.first))
            .child(
                el("div")
                    .attr("role", "separator")
                    .attr("tabindex", "0")
                    .attr("aria-orientation", if horizontal { "vertical" } else { "horizontal" })
                    .attr("aria-label", self.label.as_deref().unwrap_or(t().resize))
                    .attr("aria-valuenow", num(self.size))
                    .attr("aria-valuemin", num(self.min))
                    .attr("aria-valuemax", num(self.max))
                    .class("lg-resizable__handle"),
            )
            .child(el("div").class("lg-resizable__pane").child(&self.second))
            .render_to(out);
    }
}

component! {
    /// Groups related controls into one tab stop. Needs the script.
    ///
    /// Tab enters and leaves, arrow keys move between the controls, Home and End jump to the ends
    /// (the WAI-ARIA toolbar). Use it for three or more controls.
    pub struct Toolbar(children) {
        /// Names the toolbar, for example "Text formatting".
        label: String,
        /// Direction of the toolbar, and of the arrow keys that move between its controls.
        orientation: Orientation = Orientation::Horizontal,
    }
}

impl Toolbar {
    /// A toolbar with its accessible name and controls.
    pub fn new(label: impl Into<String>, controls: impl Render) -> Self {
        Toolbar::default().label(label).child(controls)
    }
}

impl Render for Toolbar {
    fn render_to(&self, out: &mut String) {
        el("div").attr("role", "toolbar").attr("aria-label", self.label.as_str()).attr("aria-orientation", self.orientation).class("lg-toolbar").attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

/// A divider between groups of controls in a [`Toolbar`].
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolbarSeparator;

impl ToolbarSeparator {
    /// A separator.
    pub fn new() -> Self {
        ToolbarSeparator
    }
}

impl Render for ToolbarSeparator {
    fn render_to(&self, out: &mut String) {
        out.push_str("<span role=\"separator\" aria-orientation=\"vertical\" class=\"lg-toolbar__separator\"></span>");
    }
}
