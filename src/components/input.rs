use super::field::{control, Control, Wiring};
use crate::html::{el, El, Markup, Render};
use crate::macros::{choices, component, simple};

choices! {
    /// Heights of a control: 32, 40 or 48 pixels. `Lg` is the tall search-box size.
    pub enum ControlSize { Md = "md", Sm = "sm", Lg = "lg" }
}

component! {
    /// A single-line text field. Pair it with [`Field`](crate::Field) for its label.
    ///
    /// The common attributes have their own setters; use `.attr()` for the rest (`min`, `max`, `pattern`, `minlength`, `inputmode`…).
    pub struct Input() {
        /// `Lg` is the tall search-box size.
        size: ControlSize = ControlSize::Md,
        /// Marks the field as invalid. A `Field` with an error sets this for you.
        invalid: bool,
        /// The input type: `email`, `url`, `tel`, `number`, `date`… Text unless set.
        kind: Option<String>,
        /// Name sent with the form.
        name: Option<String>,
        /// The field's value.
        value: Option<String>,
        /// Example text shown while the field is empty. Not a replacement for a label.
        placeholder: Option<String>,
        /// The field must be filled in.
        required: bool,
        /// Switches the field off.
        disabled: bool,
        /// The value can be read and copied but not changed.
        readonly: bool,
        /// What the browser may fill in: `email`, `name`, `off`…
        autocomplete: Option<String>,
    }
}

impl Input {
    /// An empty text field.
    pub fn new() -> Self {
        Input::default()
    }

    pub(crate) fn build(&self, w: &Wiring) -> El {
        let e = el("input")
            .class("lg-input")
            .attr("data-size", self.size)
            .attr("type", self.kind.as_deref())
            .attr("name", self.name.as_deref())
            .attr("value", self.value.as_deref())
            .attr("placeholder", self.placeholder.as_deref())
            .attr("disabled", self.disabled)
            .attr("readonly", self.readonly)
            .attr("autocomplete", self.autocomplete.as_deref())
            .attrs(&self.attrs);
        w.apply(e, self.required, self.invalid)
    }
}
control!(Input);

component! {
    /// A multi-line text field.
    pub struct Textarea() {
        /// Marks the field as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Grows with the content instead of scrolling. Needs the script.
        auto_resize: bool,
        /// Name sent with the form.
        name: Option<String>,
        /// The field's text.
        value: String,
        /// Example text shown while the field is empty.
        placeholder: Option<String>,
        /// Height in lines of text.
        rows: Option<u32>,
        /// The field must be filled in.
        required: bool,
        /// Switches the field off.
        disabled: bool,
        /// The text can be read and copied but not changed.
        readonly: bool,
    }
}

impl Textarea {
    /// An empty multi-line field.
    pub fn new() -> Self {
        Textarea::default()
    }

    pub(crate) fn build(&self, w: &Wiring) -> El {
        let e = el("textarea")
            .class("lg-input lg-textarea")
            .attr("name", self.name.as_deref())
            .attr("placeholder", self.placeholder.as_deref())
            .attr("rows", self.rows)
            .attr("disabled", self.disabled)
            .attr("readonly", self.readonly)
            .attr("data-lg-autoresize", self.auto_resize)
            .attrs(&self.attrs)
            .child(self.value.as_str());
        w.apply(e, self.required, self.invalid)
    }
}
control!(Textarea);

enum Part {
    Fixed(Markup),
    Control(Box<dyn Control>),
}

/// Joins an input with text or buttons on either side.
///
/// Inside a [`Field`](crate::Field), the label, hint and error are passed on to the input, where they belong.
///
/// ```
/// use logosid_ui::prelude::*;
///
/// let amount = InputGroup::new().addon("Rp").control(Input::new().name("amount")).addon(",00");
/// assert!(amount.render().as_str().contains("lg-input-group__addon"));
/// ```
#[derive(Default)]
pub struct InputGroup {
    parts: Vec<Part>,
    attrs: crate::html::Attrs,
}

impl std::fmt::Debug for InputGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputGroup").field("parts", &self.parts.len()).finish_non_exhaustive()
    }
}

impl InputGroup {
    /// An empty group; add its parts in order.
    pub fn new() -> Self {
        InputGroup::default()
    }
    /// Adds static text, such as a unit or an address prefix.
    pub fn addon(mut self, content: impl Render) -> Self {
        self.parts.push(Part::Fixed(InputAddon::new(content).render()));
        self
    }
    /// Adds the input. A surrounding `Field` labels the first one.
    pub fn control(mut self, control: impl Control + 'static) -> Self {
        self.parts.push(Part::Control(Box::new(control)));
        self
    }
    /// Adds anything else, such as a button.
    pub fn child(mut self, content: impl Render) -> Self {
        self.parts.push(Part::Fixed(content.render()));
        self
    }
    /// Adds class names to the group.
    pub fn class(mut self, names: &str) -> Self {
        self.attrs.add_class(names);
        self
    }
    /// Sets any other attribute on the group.
    pub fn attr(mut self, name: impl Into<std::borrow::Cow<'static, str>>, value: impl crate::html::AttrValue) -> Self {
        self.attrs.set(name, value);
        self
    }
}

impl Control for InputGroup {
    fn control_id(&self) -> Option<&str> {
        self.parts.iter().find_map(|p| match p {
            Part::Control(c) => c.control_id(),
            Part::Fixed(_) => None,
        })
    }
    fn render_wired(&self, wiring: &Wiring, out: &mut String) {
        let mut body = String::new();
        let mut first = true;
        for part in &self.parts {
            match part {
                Part::Fixed(m) => body.push_str(m.as_str()),
                Part::Control(c) => {
                    c.render_wired(if first { wiring } else { &Wiring { id: None, required: None, described_by: None, invalid: false } }, &mut body);
                    first = false;
                }
            }
        }
        el("div").class("lg-input-group").attrs(&self.attrs).child(Markup::raw(body)).render_to(out);
    }
}

impl Render for InputGroup {
    fn render_to(&self, out: &mut String) {
        self.render_wired(&Wiring::default(), out);
    }
}

impl std::fmt::Display for InputGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.render().as_str())
    }
}

impl From<InputGroup> for Markup {
    fn from(group: InputGroup) -> Markup {
        group.render()
    }
}

#[cfg(feature = "maud")]
impl maud::ToHtml for InputGroup {
    fn append_html_to(&self, output: &mut maud::Output) {
        // The component has escaped its own text.
        output.push_already_escaped(self.render().as_str());
    }
}

simple! {
    /// Static text attached to an input inside an [`InputGroup`], such as a unit or an address prefix.
    pub struct InputAddon = "span" "lg-input-group__addon";
}

/// One choice of a [`NativeSelect`], [`Select`](crate::Select) or other list of options.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectOption {
    pub(crate) value: String,
    pub(crate) label: String,
    pub(crate) disabled: bool,
    pub(crate) description: Option<String>,
    pub(crate) group: Option<String>,
    pub(crate) keywords: Option<String>,
    pub(crate) icon: Markup,
}

impl SelectOption {
    /// An option with the value sent with the form and the text shown.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        SelectOption { value: value.into(), label: label.into(), ..SelectOption::default() }
    }
    /// The option is shown but cannot be chosen.
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// A second line under the label. Not used by `NativeSelect`.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }
    /// Puts the option under a group heading. Options of one group must follow each other.
    pub fn group(mut self, name: impl Into<String>) -> Self {
        self.group = Some(name.into());
        self
    }
    /// Extra words a search should match.
    pub fn keywords(mut self, words: impl Into<String>) -> Self {
        self.keywords = Some(words.into());
        self
    }
    /// An icon before the label. Not used by `NativeSelect`.
    pub fn icon(mut self, icon: impl Render) -> Self {
        self.icon = icon.render();
        self
    }
}

impl From<&str> for SelectOption {
    /// An option whose value is its label.
    fn from(label: &str) -> Self {
        SelectOption::new(label, label)
    }
}
impl From<String> for SelectOption {
    fn from(label: String) -> Self {
        SelectOption::new(label.clone(), label)
    }
}
impl<V: Into<String>, L: Into<String>> From<(V, L)> for SelectOption {
    /// `(value, label)`.
    fn from((value, label): (V, L)) -> Self {
        SelectOption::new(value, label)
    }
}

component! {
    /// The browser's own `<select>`, styled.
    ///
    /// It opens the platform picker, which is the best experience on phones; reach for
    /// [`Select`](crate::Select) only when options need icons or descriptions.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let select = NativeSelect::new([("id", "Bahasa Indonesia"), ("en", "English")]).name("lang").value("en");
    /// assert!(select.render().as_str().contains("<option value=\"en\" selected>English</option>"));
    /// ```
    pub struct NativeSelect(children) {
        /// Height of the control: 32, 40 or 48 pixels.
        size: ControlSize = ControlSize::Md,
        /// Marks the control as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// The choices. Strings and `(value, label)` pairs work.
        options: Vec<SelectOption>,
        /// Shown as the first, empty choice.
        placeholder: Option<String>,
        /// Name sent with the form.
        name: Option<String>,
        /// The chosen value.
        value: Option<String>,
        /// A choice must be made.
        required: bool,
        /// Switches the control off.
        disabled: bool,
    }
}

impl NativeSelect {
    /// A select with the given choices. Strings and `(value, label)` pairs work.
    pub fn new<I>(options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<SelectOption>,
    {
        NativeSelect::default().options(options)
    }

    pub(crate) fn build(&self, w: &Wiring) -> El {
        let required = w.required.unwrap_or(self.required);
        let mut e = el("select").class("lg-input lg-select").attr("data-size", self.size).attr("name", self.name.as_deref()).attr("disabled", self.disabled).attrs(&self.attrs);
        if let Some(placeholder) = &self.placeholder {
            // With a placeholder and no value yet, start on the placeholder rather than the first real option.
            e = e.child(el("option").attr("value", "").attr("disabled", required).attr("hidden", required).attr("selected", self.value.as_deref().is_none_or(str::is_empty)).child(placeholder.as_str()));
        }
        for o in &self.options {
            e = e.child(el("option").attr("value", o.value.as_str()).attr("disabled", o.disabled).attr("selected", self.value.as_deref() == Some(o.value.as_str())).child(o.label.as_str()));
        }
        w.apply(e.child(&self.children), self.required, self.invalid)
    }
}
control!(NativeSelect);
