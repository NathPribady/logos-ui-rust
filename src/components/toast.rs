use crate::html::{el, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::{choices, component};

choices! {
    /// Colour and icon for the kind of message.
    pub enum ToastVariant { Default = "default", Primary = "primary", Success = "success", Danger = "danger", Warning = "warning", Info = "info" }
}
choices! {
    /// Where toasts appear on wide screens.
    pub enum ToastPosition { BottomRight = "bottom-right", BottomLeft = "bottom-left", BottomCenter = "bottom-center", TopRight = "top-right", TopCenter = "top-center" }
}

component! {
    /// One brief message inside a [`Toaster`], written by the server: "Saved", after a form was posted, say.
    ///
    /// Messages that come from the page itself are shown with the script: `LogosUI.toast("Saved")`, or the
    /// attribute `data-lg-toast="Saved"` on any button or link.
    pub struct Toast() {
        /// The message.
        title: Markup,
        /// A second line of detail.
        description: Markup,
        /// Colour and icon for the kind of message.
        variant: ToastVariant = ToastVariant::Default,
        /// Milliseconds before it leaves; 0 keeps it until dismissed. Default 5000, or 10000 with an action.
        duration: Option<u32>,
        /// Label of one follow-up action, such as "Undo". It is a button that sends an `lg:action` event,
        /// or a link when `action_href` is set.
        action: Markup,
        /// Where the action leads.
        action_href: Option<String>,
    }
}

impl Toast {
    /// A message.
    pub fn new(title: impl Render) -> Self {
        Toast::default().title(title)
    }
}

impl Render for Toast {
    fn render_to(&self, out: &mut String) {
        let action = (!self.action.is_empty()).then(|| {
            match self.action_href.as_deref() {
                Some(href) => el("a").attr("href", href),
                None => el("button").attr("type", "button"),
            }
            .class("lg-btn lg-toast__action")
            .attr("data-variant", "link")
            .attr("data-size", "sm")
            .child(&self.action)
        });
        el("div")
            .attr("role", if self.variant == ToastVariant::Danger { "alert" } else { "status" })
            .class("lg-toast")
            .attr("data-variant", (self.variant != ToastVariant::Default).then_some(self.variant))
            .attr("data-lg-duration", self.duration)
            .attrs(&self.attrs)
            .child(el("div").class("lg-toast__body").child(el("p").class("lg-toast__title").child(&self.title)).child((!self.description.is_empty()).then(|| el("p").class("lg-toast__desc").child(&self.description))).child(action))
            .child(el("button").attr("type", "button").class("lg-btn lg-toast__close").attr("data-variant", "ghost").attr("data-size", "icon-sm").attr("aria-label", t().dismiss).child(Icon::X))
            .render_to(out);
    }
}

component! {
    /// The place where toasts appear. Write it once, near the end of the page. Needs the script.
    ///
    /// Messages are announced politely (errors assertively), and the timer pauses while a toast is hovered
    /// or focused, so there is time to read and act (WCAG 2.2.1). Pages without a toaster get one in the
    /// bottom right corner the first time the script shows a message.
    pub struct Toaster(children) {
        /// Where toasts appear on wide screens. On phones they span the width.
        position: ToastPosition = ToastPosition::BottomRight,
        /// Most toasts shown at once; older ones wait their turn.
        max: u32 = 4,
    }
}

impl Toaster {
    /// An empty toaster.
    pub fn new() -> Self {
        Toaster::default()
    }
    /// Adds a message to show as soon as the page opens.
    pub fn toast(self, toast: Toast) -> Self {
        self.child(toast)
    }
}

impl Render for Toaster {
    fn render_to(&self, out: &mut String) {
        el("div")
            .class("lg-toaster")
            .attr("data-position", self.position)
            .attr("data-lg-live", "")
            .attr("role", "region")
            .attr("aria-label", t().notifications)
            .attr("data-lg-max", (self.max != 4).then_some(self.max))
            .attrs(&self.attrs)
            .child(&self.children)
            .render_to(out);
    }
}
