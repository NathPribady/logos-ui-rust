use super::field::{control, Wiring};
use super::input::{ControlSize, SelectOption};
use crate::html::{el, El, Markup, Render};
use crate::icons::Icon;
use crate::locale::{fill, fill_n, t};
use crate::macros::{choices, component};

/// The popup list shared by the selection components, written hidden; the script shows and positions it.
pub(crate) fn option_list(id: &str, options: &[SelectOption], selected: &dyn Fn(&SelectOption) -> bool, multiple: bool, labelled_by: &str, empty_text: Option<&str>) -> El {
    let row = |(i, o): (usize, &SelectOption)| {
        let on = selected(o);
        el("div")
            .attr("id", format!("{id}-opt-{i}"))
            .attr("role", "option")
            .state("aria-selected", on)
            .flag("aria-disabled", o.disabled)
            .class("lg-option")
            .attr("data-lg-value", o.value.as_str())
            .attr("data-lg-keywords", o.keywords.as_deref())
            .attr("data-lg-group", o.group.as_deref())
            .child((!o.icon.is_empty()).then(|| el("span").class("lg-option__icon").child(&o.icon)))
            .child(el("span").class("lg-option__text").child(el("span").class("lg-option__label").child(o.label.as_str())).child(o.description.as_deref().map(|d| el("span").class("lg-option__desc").child(d))))
            .child(el("span").class("lg-option__check").attr("aria-hidden", "true").child(on.then(|| Icon::CHECK.size(16))))
    };
    let empty = options.is_empty();
    let mut list = el("div").attr("id", id.to_string());
    if !empty {
        list = list.attr("role", "listbox").attr("aria-labelledby", labelled_by.to_string()).attr("aria-multiselectable", multiple.then_some("true"));
    }
    list = list.class("lg-listbox").attr("hidden", true).attr("data-lg-layer", "listbox").attr("data-lg-empty", empty_text);
    // Options sharing a group name are listed together under that heading.
    let mut i = 0;
    let mut group_index = 0;
    while i < options.len() {
        let name = options[i].group.as_deref();
        let end = (i..options.len()).find(|j| options[*j].group.as_deref() != name).unwrap_or(options.len());
        let rows = options[i..end].iter().enumerate().map(|(k, o)| row((i + k, o)));
        list = match name {
            Some(name) => {
                let heading = format!("{id}-group-{group_index}");
                list.child(el("div").attr("role", "group").attr("aria-labelledby", heading.clone()).class("lg-listbox__group").child(el("div").attr("id", heading).class("lg-listbox__heading").attr("role", "presentation").child(name)).children(rows))
            }
            None => list.children(rows),
        };
        group_index += 1;
        i = end;
    }
    if empty {
        list = list.child(el("div").attr("role", "status").class("lg-listbox__empty").child(empty_text.unwrap_or(t().no_results)));
    }
    list
}

component! {
    /// A custom-drawn single select for options that need icons, descriptions or groups. Needs the script.
    ///
    /// Arrow keys, Home, End and typing work as in a native select (the WAI-ARIA select-only
    /// combobox). For plain lists, [`NativeSelect`](crate::NativeSelect) is lighter and uses the
    /// platform picker on phones. With a [`name`](Select::name) the value is sent with the form.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let select = Select::new([
    ///     SelectOption::new("book", "Book").description("Printed and bound"),
    ///     SelectOption::new("photo", "Photograph"),
    /// ])
    /// .name("type")
    /// .value("photo");
    /// assert!(select.render().as_str().contains("<input type=\"hidden\" name=\"type\" value=\"photo\">"));
    /// ```
    pub struct Select() {
        /// The choices. Strings and `(value, label)` pairs work.
        options: Vec<SelectOption>,
        /// Value of the selected option.
        value: Option<String>,
        /// Shown while nothing is selected.
        placeholder: Option<String>,
        /// Height of the button: 32, 40 or 48 pixels.
        size: ControlSize = ControlSize::Md,
        /// Marks the button as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Sends the value with a form under this name.
        name: Option<String>,
        /// Accessible name, when there is no visible label.
        aria_label: Option<String>,
        /// Switches the control off.
        disabled: bool,
    }
}

impl Select {
    /// A select with the given choices.
    pub fn new<I>(options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<SelectOption>,
    {
        Select::default().options(options)
    }

    pub(crate) fn build(&self, w: &Wiring) -> Markup {
        let id = w.id.clone().or_else(|| self.attrs.get("id").map(str::to_string)).unwrap_or_else(crate::ids::next);
        let current = self.value.as_deref().unwrap_or("");
        let selected = self.options.iter().find(|o| o.value == current);
        let invalid = self.invalid || w.invalid || self.attrs.get("aria-invalid") == Some("true");
        let button = el("button")
            .attr("type", "button")
            .attr("role", "combobox")
            .attr("aria-haspopup", "listbox")
            .attr("aria-expanded", "false")
            .attr("disabled", self.disabled)
            .class("lg-control lg-select-trigger")
            .attr("data-size", self.size)
            .flag("data-invalid", invalid)
            .flag("data-disabled", self.disabled)
            .flag("data-placeholder", selected.is_none())
            .attr("data-lg-placeholder", self.placeholder.as_deref())
            .attr("aria-label", self.aria_label.as_deref())
            .attrs(&self.attrs)
            .attr("id", id.as_str())
            .child(selected.filter(|o| !o.icon.is_empty()).map(|o| el("span").class("lg-option__icon").child(&o.icon)))
            .child(el("span").class("lg-select-trigger__value").child(selected.map(|o| o.label.as_str()).or(self.placeholder.as_deref()).unwrap_or(t().select)))
            .child(Icon::CHEVRONS_UP_DOWN.size(16).class("lg-select-trigger__icon"));
        let button = Wiring { id: None, required: None, ..w.clone() }.apply(button, false, self.invalid);
        (
            button,
            self.name.as_deref().map(|name| el("input").attr("type", "hidden").attr("name", name).attr("value", current)),
            option_list(&format!("{id}-list"), &self.options, &|o| o.value == current, false, &id, None),
        )
            .render()
    }
}
control!(Select);

component! {
    /// A text field with a filtered list of suggestions. Needs the script.
    ///
    /// Type to narrow, arrow keys to move, Enter to choose, Escape to close (the WAI-ARIA combobox with
    /// list autocomplete). Use it for long lists, and for search boxes that suggest. With a
    /// [`name`](Combobox::name) the chosen value is sent with the form. Attributes set with `.attr()`
    /// go to the inner `<input>`; `class` and `style` go to the box around it.
    pub struct Combobox() {
        /// The suggestions. Strings and `(value, label)` pairs work.
        options: Vec<SelectOption>,
        /// The selected option's value.
        value: Option<String>,
        /// The text in the field, when it should differ from the selected option's label.
        input_value: Option<String>,
        /// The options are already filtered (a server-side search): the script shows them all and sends `lg:input` as the person types.
        prefiltered: bool,
        /// Accepts text that matches no option, as in a search box with suggestions.
        allow_custom_value: bool,
        /// Shows a spinner while suggestions are being fetched.
        loading: bool,
        /// Shown when nothing matches. "No results" unless set.
        empty_text: Option<String>,
        /// An icon inside the leading edge, such as a search glass.
        start_icon: Markup,
        /// Height of the field: 32, 40 or 48 pixels.
        size: ControlSize = ControlSize::Md,
        /// Marks the field as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Leaves out the clear button.
        not_clearable: bool,
        /// Sends the selected value with a form under this name.
        name: Option<String>,
        /// Example text shown while the field is empty.
        placeholder: Option<String>,
        /// Accessible name, when there is no visible label.
        aria_label: Option<String>,
        /// The field must be filled in.
        required: bool,
        /// Switches the field off.
        disabled: bool,
    }
}

impl Combobox {
    /// A combobox with the given suggestions.
    pub fn new<I>(options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<SelectOption>,
    {
        Combobox::default().options(options)
    }

    pub(crate) fn build(&self, w: &Wiring) -> Markup {
        let (outer, mut inner) = self.attrs.split_box();
        let id = w.id.clone().or_else(|| inner.get("id").map(str::to_string)).unwrap_or_else(crate::ids::next);
        inner.remove("id");
        let selected = self.value.as_deref().and_then(|v| self.options.iter().find(|o| o.value == v));
        let text = self.input_value.as_deref().or(selected.map(|o| o.label.as_str())).unwrap_or("");
        let invalid = self.invalid || w.invalid || inner.get("aria-invalid") == Some("true");
        let side_button = || el("button").attr("type", "button").class("lg-control__btn");
        let input = el("input")
            .attr("id", id.as_str())
            .attr("type", "text")
            .attr("role", "combobox")
            .attr("aria-autocomplete", "list")
            .attr("aria-expanded", "false")
            .attr("autocomplete", "off")
            .attr("autocapitalize", "none")
            .attr("spellcheck", "false")
            .attr("disabled", self.disabled)
            .attr("placeholder", self.placeholder.as_deref())
            .class("lg-control__input")
            .attr("value", text)
            .attr("aria-label", self.aria_label.as_deref())
            .attrs(&inner);
        let field = el("div")
            .class("lg-control lg-combobox")
            .attrs(&outer)
            .attr("data-size", self.size)
            .flag("data-invalid", invalid)
            .flag("data-disabled", self.disabled)
            .attr("data-lg-custom", self.allow_custom_value)
            .attr("data-lg-prefiltered", self.prefiltered)
            .attr("data-lg-not-clearable", self.not_clearable)
            .child((!self.start_icon.is_empty()).then(|| el("span").class("lg-control__icon").child(&self.start_icon)))
            .child(Wiring { id: None, ..w.clone() }.apply(input, self.required, self.invalid))
            .child(self.loading.then(|| el("span").class("lg-spinner lg-combobox__spinner").attr("data-size", "sm").attr("aria-hidden", "true")))
            .child((!self.not_clearable && !text.is_empty() && !self.disabled).then(|| side_button().attr("aria-label", t().clear).attr("tabindex", "-1").child(Icon::X.size(14))))
            .child((!self.allow_custom_value).then(|| side_button().attr("aria-hidden", "true").attr("tabindex", "-1").attr("disabled", self.disabled).child(Icon::CHEVRON_DOWN.size(16))));
        let current = self.value.as_deref().unwrap_or(if self.allow_custom_value { text } else { "" });
        (
            field,
            self.name.as_deref().map(|name| el("input").attr("type", "hidden").attr("name", name).attr("value", current)),
            option_list(&format!("{id}-list"), &self.options, &|o| Some(o.value.as_str()) == self.value.as_deref(), false, &id, self.empty_text.as_deref()),
        )
            .render()
    }
}
control!(Combobox);

choices! {
    /// Smallest height of a multi-select: 40 or 48 pixels. It grows as values wrap.
    pub enum MultiSelectSize { Md = "md", Lg = "lg" }
}

component! {
    /// Choose several options, shown as removable chips inside the field. Needs the script.
    ///
    /// Type to filter; Enter toggles the highlighted option; Backspace in an empty field removes the
    /// last chip. With a [`name`](MultiSelect::name) every chosen value is sent with the form.
    pub struct MultiSelect() {
        /// The choices. Strings and `(value, label)` pairs work.
        options: Vec<SelectOption>,
        /// The chosen values.
        value: Vec<String>,
        /// Lets people add values that are not in the list (a tag input). Enter or comma adds the typed text.
        allow_custom_value: bool,
        /// Most values that can be chosen.
        max: Option<u32>,
        /// Shown when nothing matches. "No results" unless set.
        empty_text: Option<String>,
        /// Smallest height of the field: 40 or 48 pixels. It grows as values wrap.
        size: MultiSelectSize = MultiSelectSize::Md,
        /// Marks the field as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Each chosen value is sent with a form under this name.
        name: Option<String>,
        /// Example text shown while nothing is chosen.
        placeholder: Option<String>,
        /// Accessible name, when there is no visible label.
        aria_label: Option<String>,
        /// Switches the field off.
        disabled: bool,
    }
}

impl MultiSelect {
    /// A multi-select with the given choices.
    pub fn new<I>(options: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<SelectOption>,
    {
        MultiSelect::default().options(options)
    }

    pub(crate) fn build(&self, w: &Wiring) -> Markup {
        let (outer, mut inner) = self.attrs.split_box();
        let m = t();
        let id = w.id.clone().or_else(|| inner.get("id").map(str::to_string)).unwrap_or_else(crate::ids::next);
        inner.remove("id");
        let invalid = self.invalid || w.invalid || inner.get("aria-invalid") == Some("true");
        let label_of = |v: &str| self.options.iter().find(|o| o.value == v).map_or(v, |o| o.label.as_str()).to_string();
        let chips = self.value.iter().map(|v| {
            let label = label_of(v);
            el("span")
                .class("lg-chip")
                .attr("data-size", "sm")
                .attr("data-removable", "true")
                .attr("data-lg-value", v.as_str())
                .child(el("span").class("lg-chip__label").child(label.as_str()))
                .child(el("button").attr("type", "button").class("lg-chip__remove").attr("disabled", self.disabled).attr("aria-label", fill(m.remove, &[("label", &label)])).child(Icon::X.size(12)))
        });
        let input = el("input")
            .attr("id", id.as_str())
            .attr("type", "text")
            .attr("role", "combobox")
            .attr("aria-autocomplete", "list")
            .attr("aria-expanded", "false")
            .attr("autocomplete", "off")
            .attr("disabled", self.disabled)
            .attr("placeholder", if self.value.is_empty() { self.placeholder.as_deref() } else { None })
            .class("lg-control__input")
            .attr("value", "")
            .attr("aria-label", self.aria_label.as_deref())
            .attrs(&inner);
        let field = el("div")
            .class("lg-control lg-multiselect")
            .attrs(&outer)
            .attr("data-size", self.size)
            .flag("data-invalid", invalid)
            .flag("data-disabled", self.disabled)
            .attr("data-lg-name", self.name.as_deref())
            .attr("data-lg-creatable", self.allow_custom_value)
            .attr("data-lg-max", self.max)
            .attr("data-lg-placeholder", self.placeholder.as_deref())
            .children(chips)
            .child(Wiring { id: None, required: None, ..w.clone() }.apply(input, false, self.invalid));
        (
            field,
            self.name.as_deref().map(|name| self.value.iter().map(|v| el("input").attr("type", "hidden").attr("name", name.to_string()).attr("value", v.as_str())).collect::<Vec<_>>()),
            el("span").class("lg-sr-only").attr("role", "status").child((!self.value.is_empty()).then(|| fill_n(m.selected_count, self.value.len()))),
            option_list(&format!("{id}-list"), &self.options, &|o| self.value.contains(&o.value), true, &id, self.empty_text.as_deref()),
        )
            .render()
    }
}
control!(MultiSelect);

