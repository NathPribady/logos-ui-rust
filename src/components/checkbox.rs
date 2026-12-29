use super::field::Fieldset;
use crate::html::{el, El, Markup, Render};
use crate::macros::{choices, component};

/// The label and description beside a checkbox, radio button or switch.
fn check_text(label: &Markup, description: &Markup, desc_id: &str) -> Option<El> {
    (!label.is_empty() || !description.is_empty()).then(|| {
        el("span")
            .class("lg-check__text")
            .child((!label.is_empty()).then(|| el("span").class("lg-check__label").child(label)))
            .child((!description.is_empty()).then(|| el("span").attr("id", desc_id.to_string()).class("lg-check__desc").child(description)))
    })
}

component! {
    /// A native checkbox with a custom look.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let terms = Checkbox::new("I accept the reading room rules").name("rules").required(true);
    /// assert!(terms.render().as_str().contains("type=\"checkbox\""));
    /// ```
    pub struct Checkbox() {
        /// Text beside the box. Without one, give the box an `aria-label`.
        label: Markup,
        /// Secondary line under the label.
        description: Markup,
        /// Marks the box as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// The "some but not all" state of a parent checkbox. Needs the script.
        indeterminate: bool,
        /// Draws the option as a selectable card.
        card: bool,
        /// Name sent with the form.
        name: Option<String>,
        /// Value sent with the form when the box is ticked. `on` unless set.
        value: Option<String>,
        /// Ticked to begin with.
        checked: bool,
        /// The box must be ticked before the form can be sent.
        required: bool,
        /// Switches the box off.
        disabled: bool,
    }
}

impl Checkbox {
    /// A checkbox with the given label.
    pub fn new(label: impl Render) -> Self {
        Checkbox::default().label(label)
    }
}

impl Render for Checkbox {
    fn render_to(&self, out: &mut String) {
        let mut input_attrs = self.attrs.clone().without_class();
        let id = input_attrs.get("id").map(str::to_string).unwrap_or_else(crate::ids::next);
        input_attrs.remove("id");
        let desc_id = format!("{id}-desc");
        el("label")
            .attr("for", id.as_str())
            .class("lg-check")
            .class(self.attrs.get("class").unwrap_or(""))
            .flag("data-disabled", self.disabled)
            .flag("data-card", self.card)
            .child(
                el("input")
                    .attr("id", id.as_str())
                    .attr("type", "checkbox")
                    .class("lg-check__input")
                    .attr("disabled", self.disabled)
                    .attr("aria-describedby", (!self.description.is_empty()).then_some(desc_id.as_str()))
                    .attr("name", self.name.as_deref())
                    .attr("value", self.value.as_deref())
                    .attr("checked", self.checked)
                    .attr("required", self.required)
                    .attr("data-lg-indeterminate", self.indeterminate)
                    .attrs(&input_attrs)
                    .attr("aria-invalid", self.invalid.then_some("true")),
            )
            .child(check_text(&self.label, &self.description, &desc_id))
            .render_to(out);
    }
}

/// One option of a [`CheckboxGroup`] or [`RadioGroup`].
#[derive(Clone, Debug, Default)]
pub struct ChoiceOption {
    pub(crate) value: String,
    pub(crate) label: Markup,
    pub(crate) description: Markup,
    pub(crate) disabled: bool,
}

impl ChoiceOption {
    /// An option with the value the group reports and the text shown.
    pub fn new(value: impl Into<String>, label: impl Render) -> Self {
        ChoiceOption { value: value.into(), label: label.render(), ..ChoiceOption::default() }
    }
    /// A secondary line under the label.
    pub fn description(mut self, description: impl Render) -> Self {
        self.description = description.render();
        self
    }
    /// The option is shown but cannot be chosen.
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

impl<V: Into<String>, L: Render> From<(V, L)> for ChoiceOption {
    /// `(value, label)`.
    fn from((value, label): (V, L)) -> Self {
        ChoiceOption::new(value, label)
    }
}

choices! {
    /// `Horizontal` lays the options of a group out in a row that wraps.
    pub enum ChoicesOrientation { Vertical = "vertical", Horizontal = "horizontal" }
    /// `Cards` draws each option of a group as a bordered, fully clickable card.
    pub enum ChoicesVariant { Default = "default", Cards = "cards" }
}

component! {
    /// Several checkboxes answering one question.
    pub struct CheckboxGroup() {
        /// The question being asked, rendered as the group's legend.
        label: Markup,
        /// The choices. `(value, label)` pairs work.
        options: Vec<ChoiceOption>,
        /// Values of the boxes that are ticked.
        value: Vec<String>,
        /// Field name for form posts; each ticked box sends its value.
        name: Option<String>,
        /// `Horizontal` lays the options out in a row that wraps.
        orientation: ChoicesOrientation = ChoicesOrientation::Vertical,
        /// `Cards` draws each option as a bordered, fully clickable card.
        variant: ChoicesVariant = ChoicesVariant::Default,
        /// Help text under the legend.
        hint: Markup,
        /// Error message for the whole group. It is announced when it appears.
        error: Markup,
    }
}

impl CheckboxGroup {
    /// A group with its question and choices.
    pub fn new<I>(label: impl Render, options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<ChoiceOption>,
    {
        CheckboxGroup::default().label(label).options(options)
    }
}

impl Render for CheckboxGroup {
    fn render_to(&self, out: &mut String) {
        let boxes = el("div").class("lg-choices").attr("data-orientation", self.orientation).attr("data-variant", self.variant).children(self.options.iter().map(|o| {
            let mut c = Checkbox::new(&o.label).description(&o.description).value(o.value.as_str()).disabled(o.disabled).card(self.variant == ChoicesVariant::Cards).checked(self.value.contains(&o.value));
            if let Some(name) = &self.name {
                c = c.name(name.as_str());
            }
            c
        }));
        let mut fieldset = Fieldset::new(&self.label, boxes).hint(&self.hint).error(&self.error);
        fieldset.attrs = self.attrs.clone();
        fieldset.render_to(out);
    }
}

component! {
    /// A native radio button. Use it through [`RadioGroup`].
    pub struct Radio() {
        /// Text beside the button. Without one, give the button an `aria-label`.
        label: Markup,
        /// Secondary line under the label.
        description: Markup,
        /// Marks the button as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Draws the option as a selectable card.
        card: bool,
        /// Name shared by the buttons of one group.
        name: Option<String>,
        /// Value sent with the form when this button is chosen.
        value: Option<String>,
        /// Chosen to begin with.
        checked: bool,
        /// One button of the group must be chosen before the form can be sent.
        required: bool,
        /// Switches the button off.
        disabled: bool,
    }
}

impl Radio {
    /// A radio button with the given label.
    pub fn new(label: impl Render) -> Self {
        Radio::default().label(label)
    }
}

impl Render for Radio {
    fn render_to(&self, out: &mut String) {
        let mut input_attrs = self.attrs.clone().without_class();
        let id = input_attrs.get("id").map(str::to_string).unwrap_or_else(crate::ids::next);
        input_attrs.remove("id");
        let desc_id = format!("{id}-desc");
        el("label")
            .attr("for", id.as_str())
            .class("lg-check")
            .class(self.attrs.get("class").unwrap_or(""))
            .flag("data-disabled", self.disabled)
            .flag("data-card", self.card)
            .child(
                el("input")
                    .attr("id", id.as_str())
                    .attr("type", "radio")
                    .class("lg-check__input")
                    .attr("disabled", self.disabled)
                    .attr("aria-describedby", (!self.description.is_empty()).then_some(desc_id.as_str()))
                    .attr("name", self.name.as_deref())
                    .attr("value", self.value.as_deref())
                    .attr("checked", self.checked)
                    .attr("required", self.required)
                    .attrs(&input_attrs)
                    .attr("aria-invalid", self.invalid.then_some("true")),
            )
            .child(check_text(&self.label, &self.description, &desc_id))
            .render_to(out);
    }
}

component! {
    /// One choice from a few. Native radios in a fieldset: arrow keys work without any script.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let access = RadioGroup::new("Access", "access", [("open", "Open"), ("members", "Members only")]).value("open");
    /// assert_eq!(access.render().as_str().matches("type=\"radio\"").count(), 2);
    /// ```
    pub struct RadioGroup() {
        /// The question being asked, rendered as the group's legend.
        label: Markup,
        /// Shared field name; required for the browser's arrow-key navigation.
        name: String,
        /// The choices. `(value, label)` pairs work.
        options: Vec<ChoiceOption>,
        /// Value of the chosen option.
        value: Option<String>,
        /// `Horizontal` lays the options out in a row that wraps.
        orientation: ChoicesOrientation = ChoicesOrientation::Vertical,
        /// `Cards` draws each option as a bordered, fully clickable card.
        variant: ChoicesVariant = ChoicesVariant::Default,
        /// One option must be chosen before the form can be sent.
        required: bool,
        /// Help text under the legend.
        hint: Markup,
        /// Error message for the whole group. It is announced when it appears.
        error: Markup,
    }
}

impl RadioGroup {
    /// A group with its question, its field name and its choices.
    pub fn new<I>(label: impl Render, name: impl Into<String>, options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<ChoiceOption>,
    {
        RadioGroup::default().label(label).name(name).options(options)
    }
}

impl Render for RadioGroup {
    fn render_to(&self, out: &mut String) {
        let radios = el("div").class("lg-choices").attr("data-orientation", self.orientation).attr("data-variant", self.variant).children(self.options.iter().map(|o| {
            Radio::new(&o.label)
                .description(&o.description)
                .name(self.name.as_str())
                .value(o.value.as_str())
                .disabled(o.disabled)
                .required(self.required)
                .card(self.variant == ChoicesVariant::Cards)
                .checked(self.value.as_deref() == Some(o.value.as_str()))
        }));
        let mut fieldset = Fieldset::new(&self.label, radios).hint(&self.hint).error(&self.error);
        fieldset.attrs = self.attrs.clone();
        fieldset.render_to(out);
    }
}

choices! {
    /// Switch sizes. `Sm` fits dense settings lists; it still grows to a comfortable size on touch screens.
    pub enum SwitchSize { Md = "md", Sm = "sm" }
    /// Where a switch's label sits. `Start` puts the label first and pushes the switch to the far edge, as in settings lists.
    pub enum LabelPosition { End = "end", Start = "start" }
}

component! {
    /// An on/off setting that takes effect immediately. A checkbox with `role="switch"`.
    pub struct Switch() {
        /// Text beside the switch. Name what is on when the switch is on.
        label: Markup,
        /// Secondary line under the label.
        description: Markup,
        /// `Sm` fits dense settings lists.
        size: SwitchSize = SwitchSize::Md,
        /// `Start` puts the label before the switch and pushes the switch to the far edge.
        label_position: LabelPosition = LabelPosition::End,
        /// Name sent with the form.
        name: Option<String>,
        /// Value sent with the form when the switch is on. `on` unless set.
        value: Option<String>,
        /// On to begin with.
        checked: bool,
        /// Switches the control off.
        disabled: bool,
    }
}

impl Switch {
    /// A switch with the given label.
    pub fn new(label: impl Render) -> Self {
        Switch::default().label(label)
    }
}

impl Render for Switch {
    fn render_to(&self, out: &mut String) {
        let mut input_attrs = self.attrs.clone().without_class();
        let id = input_attrs.get("id").map(str::to_string).unwrap_or_else(crate::ids::next);
        input_attrs.remove("id");
        let desc_id = format!("{id}-desc");
        el("label")
            .attr("for", id.as_str())
            .class("lg-switch")
            .class(self.attrs.get("class").unwrap_or(""))
            .attr("data-size", self.size)
            .flag("data-disabled", self.disabled)
            .attr("data-label", self.label_position)
            .child(
                el("input")
                    .attr("id", id.as_str())
                    .attr("type", "checkbox")
                    .attr("role", "switch")
                    .class("lg-switch__input")
                    .attr("disabled", self.disabled)
                    .attr("aria-describedby", (!self.description.is_empty()).then_some(desc_id.as_str()))
                    .attr("name", self.name.as_deref())
                    .attr("value", self.value.as_deref())
                    .attr("checked", self.checked)
                    .attrs(&input_attrs),
            )
            .child(check_text(&self.label, &self.description, &desc_id))
            .render_to(out);
    }
}
