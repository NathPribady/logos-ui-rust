use std::fmt;

use crate::html::{el, Attrs, El, Markup, Render};
use crate::locale::t;
use crate::macros::component;

/// What a [`Field`] passes to the control inside it.
#[derive(Clone, Debug, Default)]
pub struct Wiring {
    /// The id the label points at.
    pub id: Option<String>,
    /// Overrides the control's own `required` setting.
    pub required: Option<bool>,
    /// Ids of the error and hint texts, for `aria-describedby`.
    pub described_by: Option<String>,
    /// The field has an error.
    pub invalid: bool,
}

impl Wiring {
    /// Writes the id, `required` and the ARIA attributes onto the control's element.
    ///
    /// `required` and `invalid` are the control's own settings; the field's take precedence.
    pub fn apply(&self, control: El, required: bool, invalid: bool) -> El {
        let described = self.described_by(control.get_attr("aria-describedby"));
        let mut control = control.attr("required", self.required.unwrap_or(required)).attr("aria-invalid", (self.invalid || invalid).then_some("true")).attr("aria-describedby", described);
        if let Some(id) = &self.id {
            control = control.attr("id", id.as_str());
        }
        control
    }

    /// The control's own `aria-describedby` followed by the field's.
    pub fn described_by(&self, own: Option<&str>) -> Option<String> {
        let joined = [own, self.described_by.as_deref()].into_iter().flatten().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
        (!joined.is_empty()).then_some(joined)
    }
}

/// A form control that a [`Field`] can label.
///
/// Every input-like component implements it. Implement it for a control of
/// your own to use that inside a `Field` too.
pub trait Control {
    /// The id the control was given, if any. The field makes one up otherwise.
    fn control_id(&self) -> Option<&str>;
    /// Writes the control with the id and ARIA attributes the field gives it.
    fn render_wired(&self, wiring: &Wiring, out: &mut String);
}

impl Control for El {
    fn control_id(&self) -> Option<&str> {
        self.get_attr("id")
    }
    fn render_wired(&self, wiring: &Wiring, out: &mut String) {
        let (required, invalid) = (self.get_attr("required").is_some() || self.has_attr("required"), self.get_attr("aria-invalid") == Some("true"));
        wiring.apply(self.clone().without_attr("required"), required, invalid).render_to(out);
    }
}

/// `Control` and `Render` for a component that has a `build(&self, &Wiring) -> El` method and keeps its control's attributes in `attrs`.
macro_rules! control {
    ($name:ident) => {
        impl $crate::components::field::Control for $name {
            fn control_id(&self) -> Option<&str> {
                self.attrs.get("id")
            }
            fn render_wired(&self, wiring: &$crate::components::field::Wiring, out: &mut String) {
                $crate::html::Render::render_to(&self.build(wiring), out);
            }
        }
        impl $crate::html::Render for $name {
            fn render_to(&self, out: &mut String) {
                $crate::html::Render::render_to(&self.build(&$crate::components::field::Wiring::default()), out);
            }
        }
    };
}
pub(crate) use control;

component! {
    /// A form label. Use it through [`Field`] unless you are wiring ids by hand.
    pub struct Label(children) {
        /// The id of the control this labels.
        for_id: Option<String>,
        /// Adds the required marker. The control itself must also be `required`.
        required: bool,
        /// Adds "(optional)" after the label.
        optional: bool,
    }
}

impl Label {
    /// A label with the given text.
    pub fn new(content: impl Render) -> Self {
        Label::default().child(content)
    }
}

impl Render for Label {
    fn render_to(&self, out: &mut String) {
        el("label")
            .class("lg-label")
            .attr("for", self.for_id.as_deref())
            .attrs(&self.attrs)
            .child(&self.children)
            .child(self.required.then(|| el("span").class("lg-label__mark").attr("aria-hidden", "true").child(" *")))
            .child(self.optional.then(|| el("span").class("lg-label__optional").child(format!(" ({})", t().optional))))
            .render_to(out);
    }
}

/// Wires a label, hint and error to one control (WCAG 1.3.1, 3.3.1, 3.3.2).
///
/// Give it an error from your own validation with [`error`](Field::error). Inside
/// a [`Form`], the script also shows the browser's validation result as an inline
/// message in the page's language: mark the control `required`, or give it a type
/// or a pattern.
///
/// ```
/// use logosid_ui::prelude::*;
///
/// let field = Field::new("Email", Input::new().kind("email").name("email")).hint("We only write about your request.").required(true);
/// let html = field.render();
/// assert!(html.as_str().contains("<label class=\"lg-label\" for="));
/// assert!(html.as_str().contains("aria-describedby="));
/// ```
pub struct Field {
    label: Markup,
    hint: Markup,
    error: Markup,
    required: Option<bool>,
    optional: bool,
    label_hidden: bool,
    control: Box<dyn Control>,
    control_id: Option<String>,
    attrs: Attrs,
}

impl fmt::Debug for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Field").field("label", &self.label).field("hint", &self.hint).field("error", &self.error).finish_non_exhaustive()
    }
}

impl Field {
    /// A field with its visible label and its control: any single input-like component.
    pub fn new(label: impl Render, control: impl Control + 'static) -> Self {
        Field { label: label.render(), hint: Markup::new(), error: Markup::new(), required: None, optional: false, label_hidden: false, control: Box::new(control), control_id: None, attrs: Attrs::new() }
    }
    /// Help text, linked to the control with `aria-describedby`.
    pub fn hint(mut self, hint: impl Render) -> Self {
        self.hint = hint.render();
        self
    }
    /// Error message. Sets `aria-invalid` on the control and is announced.
    pub fn error(mut self, error: impl Render) -> Self {
        self.error = error.render();
        self
    }
    /// Marks the control as required and adds the marker to the label.
    pub fn required(mut self, on: bool) -> Self {
        self.required = Some(on);
        self
    }
    /// Adds "(optional)" to the label.
    pub fn optional(mut self, on: bool) -> Self {
        self.optional = on;
        self
    }
    /// Keeps the label for screen readers but hides it visually.
    pub fn label_hidden(mut self, on: bool) -> Self {
        self.label_hidden = on;
        self
    }
    /// Sets the id of the control; the hint and error ids are derived from it.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.control_id = Some(id.into());
        self
    }
    /// Adds class names to the field's wrapper.
    pub fn class(mut self, names: &str) -> Self {
        self.attrs.add_class(names);
        self
    }
    /// Sets any other attribute on the field's wrapper.
    pub fn attr(mut self, name: impl Into<std::borrow::Cow<'static, str>>, value: impl crate::html::AttrValue) -> Self {
        self.attrs.set(name, value);
        self
    }
}

impl Render for Field {
    fn render_to(&self, out: &mut String) {
        let id = self.control_id.clone().or_else(|| self.control.control_id().map(str::to_string)).unwrap_or_else(crate::ids::next);
        let (has_error, has_hint) = (!self.error.is_empty(), !self.hint.is_empty());
        let (err_id, hint_id) = (format!("{id}-error"), format!("{id}-hint"));
        let described: Vec<&str> = [has_error.then_some(err_id.as_str()), has_hint.then_some(hint_id.as_str())].into_iter().flatten().collect();
        let wiring = Wiring { id: Some(id.clone()), required: self.required, described_by: (!described.is_empty()).then(|| described.join(" ")), invalid: has_error };
        let mut control = String::new();
        self.control.render_wired(&wiring, &mut control);
        el("div")
            .class("lg-field")
            .flag("data-invalid", has_error)
            .attrs(&self.attrs)
            .child((!self.label.is_empty()).then(|| {
                Label::new(&self.label).for_id(id.as_str()).required(self.required.unwrap_or(false)).optional(self.optional).class(if self.label_hidden { "lg-sr-only" } else { "" })
            }))
            .child(Markup::raw(control))
            .child(has_error.then(|| el("p").attr("id", err_id.as_str()).class("lg-field__error").attr("role", "alert").child(&self.error)))
            .child(has_hint.then(|| el("p").attr("id", hint_id.as_str()).class("lg-field__hint").child(&self.hint)))
            .render_to(out);
    }
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.render().as_str())
    }
}

impl From<Field> for Markup {
    fn from(field: Field) -> Markup {
        field.render()
    }
}

#[cfg(feature = "maud")]
impl maud::ToHtml for Field {
    fn append_html_to(&self, output: &mut maud::Output) {
        // The component has escaped its own text.
        output.push_already_escaped(self.render().as_str());
    }
}

component! {
    /// Groups related controls under one legend (radio groups, address blocks).
    pub struct Fieldset(children) {
        /// The group's label, rendered as `<legend>`.
        legend: Markup,
        /// Help text under the legend.
        hint: Markup,
        /// Error message for the whole group. It is announced when it appears.
        error: Markup,
        /// Keeps the legend for screen readers but hides it visually.
        legend_hidden: bool,
        /// Switches every control in the group off.
        disabled: bool,
    }
}

impl Fieldset {
    /// A group with its legend and controls.
    pub fn new(legend: impl Render, controls: impl Render) -> Self {
        Fieldset::default().legend(legend).child(controls)
    }
}

impl Render for Fieldset {
    fn render_to(&self, out: &mut String) {
        let (has_error, has_hint) = (!self.error.is_empty(), !self.hint.is_empty());
        let id = (has_error || has_hint).then(crate::ids::next).unwrap_or_default();
        let described: Vec<String> = [has_error.then(|| format!("{id}-error")), has_hint.then(|| format!("{id}-hint"))].into_iter().flatten().collect();
        el("fieldset")
            .class("lg-fieldset")
            .attr("aria-describedby", (!described.is_empty()).then(|| described.join(" ")))
            .flag("data-invalid", has_error)
            .attr("disabled", self.disabled)
            .attrs(&self.attrs)
            .child(el("legend").class(if self.legend_hidden { "lg-sr-only" } else { "lg-label" }).child(&self.legend))
            .child(has_hint.then(|| el("p").attr("id", format!("{id}-hint")).class("lg-field__hint").child(&self.hint)))
            .child(&self.children)
            .child(has_error.then(|| el("p").attr("id", format!("{id}-error")).class("lg-field__error").attr("role", "alert").child(&self.error)))
            .render_to(out);
    }
}

component! {
    /// A `<form>` that validates with the browser's own rules but reports through [`Field`].
    ///
    /// On a failed submit the script shows each invalid field's message inline and moves focus
    /// to the first one, so nobody has to hunt for the problem (WCAG 3.3.1, 3.3.3). Without the
    /// script the form still submits, so validate on the server as well.
    pub struct Form(children) {
        /// Where the form is sent.
        action: Option<String>,
        /// `get` or `post`.
        method: Option<String>,
        /// How the data is encoded: `multipart/form-data` for file uploads.
        enctype: Option<String>,
    }
}

impl Form {
    /// A form holding the given fields and buttons.
    pub fn new(content: impl Render) -> Self {
        Form::default().child(content)
    }
}

impl Render for Form {
    fn render_to(&self, out: &mut String) {
        el("form")
            .attr("novalidate", true)
            .class("lg-form")
            .attr("action", self.action.as_deref())
            .attr("method", self.method.as_deref())
            .attr("enctype", self.enctype.as_deref())
            .attrs(&self.attrs)
            .child(&self.children)
            .render_to(out);
    }
}

