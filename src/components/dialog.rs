use super::button::{Button, ButtonSize, ButtonType, ButtonVariant};
use super::popover::trigger_attrs;
use crate::html::{el, Attrs, El, Length, Markup, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::{choices, component};

/// The parts every modal layer shares.
struct Modal<'a> {
    title: &'a Markup,
    description: &'a Markup,
    title_hidden: bool,
    footer: &'a Markup,
    dismissible: bool,
    trigger: &'a Markup,
    open: bool,
    body: &'a Markup,
    attrs: &'a Attrs,
}

impl Modal<'_> {
    /// Writes the trigger and the hidden layer. `panel` receives the id and builds the dialog element without its content.
    fn render(&self, out: &mut String, panel: impl FnOnce(El) -> El, lead: Option<El>) {
        let mut attrs = self.attrs.clone();
        let id = attrs.get("id").map(str::to_string).unwrap_or_else(crate::ids::next);
        attrs.remove("id");
        if !self.trigger.is_empty() {
            self.trigger.with_attrs(&trigger_attrs("data-lg-open", &id, Some("dialog"), None)).render_to(out);
        }
        let has_desc = !self.description.is_empty();
        let base = el("div")
            .attr("id", id.as_str())
            .attr("aria-modal", "true")
            .attr("aria-labelledby", format!("{id}-title"))
            .attr("aria-describedby", has_desc.then(|| format!("{id}-desc")))
            .attr("tabindex", "-1")
            .attr("data-lg-static", !self.dismissible);
        let dialog = panel(base)
            .attrs(&attrs)
            .child(lead)
            .child(
                el("div")
                    .class("lg-dialog__header")
                    .flag("data-hidden", self.title_hidden && !has_desc)
                    .child(el("h2").attr("id", format!("{id}-title")).class(if self.title_hidden { "lg-sr-only" } else { "lg-dialog__title" }).child(self.title))
                    .child(has_desc.then(|| el("p").attr("id", format!("{id}-desc")).class("lg-dialog__description").child(self.description))),
            )
            .child((!self.body.is_empty()).then(|| el("div").class("lg-dialog__body").child(self.body)))
            .child((!self.footer.is_empty()).then(|| el("div").class("lg-dialog__footer").child(self.footer)))
            .child(self.dismissible.then(|| Button::new(Icon::X).variant(ButtonVariant::Ghost).size(ButtonSize::IconSm).class("lg-dialog__close").aria_label(t().close).attr("data-autofocus-skip", "true")));
        el("div")
            .class("lg-root lg-portal")
            .attr("hidden", !self.open)
            .attr("data-lg-layer", "modal")
            .child(el("div").class("lg-overlay").attr("aria-hidden", "true"))
            .child(dialog)
            .render_to(out);
    }
}

choices! {
    /// Widest a dialog gets: 400, 480, 640 or 880 pixels. It always leaves a margin on small screens.
    pub enum DialogSize { Md = "md", Sm = "sm", Lg = "lg", Xl = "xl" }
}

component! {
    /// A modal window. Needs the script.
    ///
    /// Focus moves in and is kept inside, the page behind is hidden from assistive technology and cannot
    /// scroll, Escape closes it, and focus returns to where it was (the WAI-ARIA dialog pattern).
    ///
    /// Open it with a [`trigger`](Dialog::trigger), with any element that has `data-lg-open="its-id"`, with
    /// `LogosUI.open(element)`, or render it [`open`](Dialog::open). Anything inside with
    /// `data-lg-close` closes it.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let dialog = Dialog::new("Request a copy")
    ///     .trigger(Button::new("Request a copy"))
    ///     .description("We will email you when it is ready.")
    ///     .child(Field::new("Email", Input::new().kind("email").name("email")))
    ///     .footer((Button::new("Cancel").variant(ButtonVariant::Outline).closes_layer(true), Button::new("Send request").kind(ButtonType::Submit)));
    /// assert!(dialog.render().as_str().contains("role=\"dialog\""));
    /// ```
    pub struct Dialog(children) {
        /// An element (usually a [`Button`]) that opens the dialog when clicked.
        trigger: Markup,
        /// The accessible name, shown as the heading unless `title_hidden`.
        title: Markup,
        /// A sentence of context under the title.
        description: Markup,
        /// Keeps the title for screen readers only.
        title_hidden: bool,
        /// Actions, right-aligned. Put the main action last.
        footer: Markup,
        /// Takes away closing with Escape, the overlay and the close button. Use it only when a choice is mandatory.
        not_dismissible: bool,
        /// Use for confirmations that interrupt: announced as an alert dialog.
        alert: bool,
        /// Widest the dialog gets: 400, 480, 640 or 880 pixels.
        size: DialogSize = DialogSize::Md,
        /// Exact width; overrides `size`.
        width: Option<Length>,
        /// Fills the screen on phones, for long forms.
        full_screen_on_mobile: bool,
        /// Shown when the page loads, for example to report the result of a form.
        open: bool,
    }
}

impl Dialog {
    /// A dialog with the given title. Add its body with `.child()`.
    pub fn new(title: impl Render) -> Self {
        Dialog::default().title(title)
    }
}

impl Render for Dialog {
    fn render_to(&self, out: &mut String) {
        Modal { title: &self.title, description: &self.description, title_hidden: self.title_hidden, footer: &self.footer, dismissible: !self.not_dismissible, trigger: &self.trigger, open: self.open, body: &self.children, attrs: &self.attrs }.render(
            out,
            |e| {
                e.attr("role", if self.alert { "alertdialog" } else { "dialog" })
                    .class("lg-dialog")
                    .attr("data-size", self.size)
                    .attr("data-mobile", self.full_screen_on_mobile.then_some("full"))
                    .style_opt("--lg-dialog-width", self.width.as_ref())
            },
            None,
        );
    }
}

component! {
    /// Asks for confirmation before something that cannot be undone. Needs the script.
    ///
    /// Focus starts on Cancel, and the dialog cannot be dismissed by clicking outside. The confirm
    /// button is a submit button: put the dialog inside the form it confirms, or point it at one
    /// with [`form`](AlertDialog::form). Pressing it also sends an `lg:confirm` event.
    pub struct AlertDialog(children) {
        /// An element (usually a [`Button`]) that opens the dialog when clicked.
        trigger: Markup,
        /// The question, as the dialog's heading.
        title: Markup,
        /// What will happen, in a sentence.
        description: Markup,
        /// Names the action: "Delete archive", not "OK".
        confirm_label: Markup,
        /// Text of the button that backs out.
        cancel_label: Markup,
        /// Styles the confirm button as danger.
        danger: bool,
        /// The id of the form the confirm button submits, when the dialog is not inside it.
        form: Option<String>,
        /// Name sent with the form when the confirm button submits it.
        name: Option<String>,
        /// Value sent with the form when the confirm button submits it.
        value: Option<String>,
        /// Exact width.
        width: Option<Length>,
        /// Shown when the page loads.
        open: bool,
    }
}

impl AlertDialog {
    /// A confirmation with its question and the labels of its two buttons.
    pub fn new(title: impl Render, confirm_label: impl Render, cancel_label: impl Render) -> Self {
        AlertDialog::default().title(title).confirm_label(confirm_label).cancel_label(cancel_label)
    }
}

impl Render for AlertDialog {
    fn render_to(&self, out: &mut String) {
        let mut confirm = Button::new(&self.confirm_label).variant(if self.danger { ButtonVariant::Danger } else { ButtonVariant::Primary }).kind(ButtonType::Submit).attr("data-lg-confirm", true).attr("form", self.form.as_deref());
        if let Some(name) = &self.name {
            confirm = confirm.name(name.as_str());
        }
        if let Some(value) = &self.value {
            confirm = confirm.value(value.as_str());
        }
        let footer = (Button::new(&self.cancel_label).variant(ButtonVariant::Outline).closes_layer(true).attr("data-lg-autofocus", true), confirm).render();
        Modal { title: &self.title, description: &self.description, title_hidden: false, footer: &footer, dismissible: false, trigger: &self.trigger, open: self.open, body: &self.children, attrs: &self.attrs }.render(
            out,
            |e| e.attr("role", "alertdialog").class("lg-dialog").attr("data-size", "sm").style_opt("--lg-dialog-width", self.width.as_ref()),
            None,
        );
    }
}

choices! {
    /// The edge of the screen a sheet slides from.
    pub enum SheetSide { Right = "right", Left = "left", Top = "top", Bottom = "bottom" }
}

component! {
    /// A modal panel anchored to an edge of the screen: filters, navigation, details. Same behaviour as [`Dialog`]. Needs the script.
    pub struct Sheet(children) {
        /// An element (usually a [`Button`]) that opens the sheet when clicked.
        trigger: Markup,
        /// The accessible name, shown as the heading unless `title_hidden`.
        title: Markup,
        /// A sentence of context under the title.
        description: Markup,
        /// Keeps the title for screen readers only.
        title_hidden: bool,
        /// Actions, right-aligned. Put the main action last.
        footer: Markup,
        /// Takes away closing with Escape, the overlay and the close button.
        not_dismissible: bool,
        /// Edge the panel slides from.
        side: SheetSide = SheetSide::Right,
        /// Width (left and right) or greatest height (top and bottom).
        size: Option<Length>,
        /// Shown when the page loads.
        open: bool,
    }
}

impl Sheet {
    /// A sheet with the given title. Add its body with `.child()`.
    pub fn new(title: impl Render) -> Self {
        Sheet::default().title(title)
    }
}

impl Render for Sheet {
    fn render_to(&self, out: &mut String) {
        Modal { title: &self.title, description: &self.description, title_hidden: self.title_hidden, footer: &self.footer, dismissible: !self.not_dismissible, trigger: &self.trigger, open: self.open, body: &self.children, attrs: &self.attrs }.render(
            out,
            |e| e.attr("role", "dialog").class("lg-sheet").attr("data-side", self.side).style_opt("--lg-sheet-size", self.size.as_ref()),
            None,
        );
    }
}

component! {
    /// A bottom sheet for phones: slides up, and can be dragged down by its handle to close. Needs the script.
    ///
    /// The close button and Escape do the same for people who cannot drag (WCAG 2.5.7).
    pub struct Drawer(children) {
        /// An element (usually a [`Button`]) that opens the drawer when clicked.
        trigger: Markup,
        /// The accessible name, shown as the heading unless `title_hidden`.
        title: Markup,
        /// A sentence of context under the title.
        description: Markup,
        /// Keeps the title for screen readers only.
        title_hidden: bool,
        /// Actions, right-aligned. Put the main action last.
        footer: Markup,
        /// Takes away closing with Escape, the overlay, the close button and dragging.
        not_dismissible: bool,
        /// Greatest height of the drawer.
        size: Option<Length>,
        /// Shown when the page loads.
        open: bool,
    }
}

impl Drawer {
    /// A drawer with the given title. Add its body with `.child()`.
    pub fn new(title: impl Render) -> Self {
        Drawer::default().title(title)
    }
}

impl Render for Drawer {
    fn render_to(&self, out: &mut String) {
        Modal { title: &self.title, description: &self.description, title_hidden: self.title_hidden, footer: &self.footer, dismissible: !self.not_dismissible, trigger: &self.trigger, open: self.open, body: &self.children, attrs: &self.attrs }.render(
            out,
            |e| e.attr("role", "dialog").class("lg-sheet lg-drawer").attr("data-side", "bottom").style_opt("--lg-sheet-size", self.size.as_ref()),
            Some(el("div").class("lg-drawer__grip").attr("aria-hidden", "true").child(el("span"))),
        );
    }
}
