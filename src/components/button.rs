use crate::html::{el, Render};
use crate::macros::{choices, component};

choices! {
    /// How much visual weight a button carries.
    pub enum ButtonVariant { Primary = "primary", Secondary = "secondary", Outline = "outline", Soft = "soft", Ghost = "ghost", Danger = "danger", Link = "link" }
    /// Button sizes. `Icon` and `IconSm` are square, for buttons that hold only an icon.
    pub enum ButtonSize { Md = "md", Sm = "sm", Lg = "lg", Icon = "icon", IconSm = "icon-sm" }
    /// What a button does inside a form.
    pub enum ButtonType { Button = "button", Submit = "submit", Reset = "reset" }
}

component! {
    /// The basic action. A native `<button>`, so keyboard activation, form submission and focus come for free.
    ///
    /// Icon-only buttons need [`aria_label`](Button::aria_label). With [`href`](Button::href) it becomes a link that looks like a button.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let save = Button::new("Save changes").kind(ButtonType::Submit);
    /// let more = Button::new("Read more").variant(ButtonVariant::Outline).href("/archive");
    /// assert!(save.render().as_str().starts_with("<button class=\"lg-btn\" type=\"submit\""));
    /// assert!(more.render().as_str().starts_with("<a class=\"lg-btn\" href=\"/archive\""));
    /// ```
    pub struct Button(children) {
        /// Visual weight. `Primary` for the main action on a view; one per group.
        variant: ButtonVariant = ButtonVariant::Primary,
        /// `Icon` and `IconSm` are square, for buttons that hold only an icon; give those an `aria_label`.
        size: ButtonSize = ButtonSize::Md,
        /// Fully rounded ends, as used for filters and share actions.
        pill: bool,
        /// Shows a spinner, sets `aria-busy` and blocks clicks.
        loading: bool,
        /// Stretches to the container's width.
        full_width: bool,
        /// Switches the button off.
        disabled: bool,
        /// `Submit` sends the form the button is in. A plain button unless set.
        kind: ButtonType = ButtonType::Button,
        /// Renders a link (`<a>`) with this address, styled as the button.
        href: Option<String>,
        /// Name sent with the form when this button submits it.
        name: Option<String>,
        /// Value sent with the form when this button submits it.
        value: Option<String>,
        /// Accessible name, required when the button shows only an icon.
        aria_label: Option<String>,
        /// Closes the dialog, sheet, drawer or popover the button is in. Needs the script.
        closes_layer: bool,
        /// Opens the dialog, sheet or drawer with this id. Needs the script.
        opens: Option<String>,
        /// Shows the spinner while the form the button submits is on its way. Needs the script.
        loading_on_submit: bool,
    }
}

impl Button {
    /// A button with the given label. Text is escaped; pass a tuple to put an icon beside the text.
    pub fn new(content: impl Render) -> Self {
        Button::default().child(content)
    }
}

impl Render for Button {
    fn render_to(&self, out: &mut String) {
        let link = self.href.is_some();
        let mut e = el(if link { "a" } else { "button" }).class("lg-btn");
        if link {
            e = e.attr("href", self.href.as_deref()).flag("aria-disabled", self.disabled || self.loading);
        } else {
            e = e.attr("type", self.kind).attr("disabled", self.disabled || self.loading).attr("name", self.name.as_deref()).attr("value", self.value.as_deref());
        }
        e = e
            .attr("data-variant", self.variant)
            .attr("data-size", self.size)
            .flag("data-pill", self.pill)
            .flag("data-full", self.full_width)
            .flag("data-loading", self.loading)
            .flag("aria-busy", self.loading)
            .attr("aria-label", self.aria_label.as_deref())
            .attr("data-lg-close", self.closes_layer)
            .attr("data-lg-open", self.opens.as_deref())
            .attr("aria-haspopup", self.opens.as_ref().map(|_| "dialog"))
            .attr("data-lg-loading-on-submit", self.loading_on_submit)
            .attrs(&self.attrs)
            .child(&self.children);
        if self.loading && !link {
            e = e.child(el("span").class("lg-btn__spinner").attr("aria-hidden", "true").child(el("span").class("lg-spinner").attr("data-size", "sm")));
        }
        e.render_to(out);
    }
}

component! {
    /// Joins related buttons into one segmented shape.
    pub struct ButtonGroup(children) {
        /// Accessible name for the group.
        label: Option<String>,
    }
}

impl ButtonGroup {
    /// A group holding the given buttons.
    pub fn new(buttons: impl Render) -> Self {
        ButtonGroup::default().child(buttons)
    }
}

impl Render for ButtonGroup {
    fn render_to(&self, out: &mut String) {
        el("div").attr("role", "group").attr("aria-label", self.label.as_deref()).class("lg-btn-group").attrs(&self.attrs).child(&self.children).render_to(out);
    }
}
