use super::field::{control, Wiring};
use super::input::ControlSize;
use super::toggle::form_value;
use crate::html::{el, num, El, Render};
use crate::icons::Icon;
use crate::locale::{self, fill, fill_n, t};
use crate::macros::{choices, component};

component! {
    /// A search field with an icon and a clear button. Needs the script for the clear button.
    ///
    /// Put it in a `<form role="search">` with a submit button for the full pattern, and give it
    /// an [`aria_label`](SearchInput::aria_label) or a [`Field`](crate::Field) label. Attributes set
    /// with `.attr()` go to the inner `<input>`; `class` and `style` go to the box around it.
    pub struct SearchInput() {
        /// The text in the field.
        value: String,
        /// Height of the field: 32, 40 or 48 pixels.
        size: ControlSize = ControlSize::Md,
        /// Replaces the search icon with a spinner while results load.
        loading: bool,
        /// Marks the field as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Content at the trailing edge, such as a shortcut hint.
        end_slot: Markup,
        /// Name sent with the form.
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

impl SearchInput {
    /// An empty search field.
    pub fn new() -> Self {
        SearchInput::default()
    }

    pub(crate) fn build(&self, w: &Wiring) -> El {
        let (outer, inner) = self.attrs.split_box();
        let invalid = self.invalid || w.invalid || inner.get("aria-invalid") == Some("true");
        let icon = el("span").class("lg-control__icon");
        let icon = if self.loading { icon.child(el("span").class("lg-spinner").attr("data-size", "sm")) } else { icon.child(Icon::SEARCH.size(if self.size == ControlSize::Lg { 20 } else { 16 })) };
        let input = el("input")
            .attr("type", "search")
            .attr("enterkeyhint", "search")
            .attr("autocomplete", "off")
            .attr("disabled", self.disabled)
            .class("lg-control__input")
            .attr("value", self.value.as_str())
            .attr("name", self.name.as_deref())
            .attr("placeholder", self.placeholder.as_deref())
            .attr("aria-label", self.aria_label.as_deref())
            .attrs(&inner);
        let clear = (!self.value.is_empty() && !self.disabled).then(|| el("button").attr("type", "button").class("lg-control__btn").attr("aria-label", t().clear).child(Icon::X.size(14)));
        el("div")
            .class("lg-control lg-search")
            .attrs(&outer)
            .attr("data-size", self.size)
            .flag("data-invalid", invalid)
            .flag("data-disabled", self.disabled)
            .child(icon)
            .child(w.apply(input, self.required, self.invalid))
            .child(clear)
            .child(&self.end_slot)
    }
}
control!(SearchInput);

component! {
    /// A password field with a show and hide button, so people can check what they typed. Needs the script for the button.
    ///
    /// Paste and password managers work as with any field (WCAG 3.3.8).
    pub struct PasswordInput() {
        /// Height of the field: 32, 40 or 48 pixels.
        size: ControlSize = ControlSize::Md,
        /// Marks the field as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Name sent with the form.
        name: Option<String>,
        /// What the browser may fill in: `current-password` unless set; use `new-password` on sign-up forms.
        autocomplete: String = "current-password".to_string(),
        /// The field must be filled in.
        required: bool,
        /// Switches the field off.
        disabled: bool,
    }
}

impl PasswordInput {
    /// An empty password field.
    pub fn new() -> Self {
        PasswordInput::default()
    }

    pub(crate) fn build(&self, w: &Wiring) -> El {
        let (outer, inner) = self.attrs.split_box();
        let invalid = self.invalid || w.invalid || inner.get("aria-invalid") == Some("true");
        let input = el("input").attr("type", "password").attr("autocomplete", self.autocomplete.as_str()).attr("disabled", self.disabled).class("lg-control__input").attr("name", self.name.as_deref()).attrs(&inner);
        el("div")
            .class("lg-control")
            .attrs(&outer)
            .attr("data-size", self.size)
            .flag("data-invalid", invalid)
            .flag("data-disabled", self.disabled)
            .attr("data-lg-password", true)
            .child(w.apply(input, self.required, self.invalid))
            .child(el("button").attr("type", "button").class("lg-control__btn").attr("aria-label", t().show_password).attr("aria-pressed", "false").attr("disabled", self.disabled).child(Icon::EYE.size(16)))
    }
}
control!(PasswordInput);

component! {
    /// A number field with minus and plus buttons. Needs the script.
    ///
    /// Arrow keys step, PageUp and PageDown step by ten, Home and End jump to the limits. The buttons are
    /// large pointer targets; keyboard users have the arrow keys, so the buttons stay out of the tab order.
    pub struct NumberInput() {
        /// The number. Leave it unset for an empty field.
        value: Option<f64>,
        /// Smallest value allowed.
        min: Option<f64>,
        /// Largest value allowed.
        max: Option<f64>,
        /// How much the buttons and arrow keys add or take away. Its decimals set the precision.
        step: f64 = 1.0,
        /// Height of the field: 32, 40 or 48 pixels.
        size: ControlSize = ControlSize::Md,
        /// Marks the field as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Text before the number when the field is not being edited, for example `"Rp "`.
        prefix: Option<String>,
        /// Text after the number when the field is not being edited, for example `" kg"`.
        suffix: Option<String>,
        /// Shows thousands separators when the field is not being edited.
        grouped: bool,
        /// Name sent with the form. The plain number is sent, whatever the display format.
        name: Option<String>,
        /// The field must be filled in.
        required: bool,
        /// Switches the field off.
        disabled: bool,
    }
}

/// The number of decimal places a step implies: 0.25 gives 2.
fn decimals_of(step: f64) -> usize {
    num(step).split_once('.').map_or(0, |(_, d)| d.len())
}

impl NumberInput {
    /// An empty number field.
    pub fn new() -> Self {
        NumberInput::default()
    }

    fn formatted(&self, n: f64) -> Option<String> {
        if self.prefix.is_none() && self.suffix.is_none() && !self.grouped {
            return None;
        }
        let body = if self.grouped { locale::current().number(n) } else { num(n) };
        Some(format!("{}{}{}", self.prefix.as_deref().unwrap_or(""), body, self.suffix.as_deref().unwrap_or("")))
    }

    pub(crate) fn build(&self, w: &Wiring) -> El {
        let (outer, inner) = self.attrs.split_box();
        let m = t();
        let invalid = self.invalid || w.invalid || inner.get("aria-invalid") == Some("true");
        let decimals = decimals_of(self.step);
        let display = self.value.and_then(|n| self.formatted(n));
        let button = |label: &str, icon: Icon, at_limit: bool| el("button").attr("type", "button").class("lg-control__btn").attr("tabindex", "-1").attr("aria-label", label.to_string()).attr("disabled", self.disabled || at_limit).child(icon.size(14));
        let input = el("input")
            .attr("type", "text")
            .attr("inputmode", if decimals > 0 { "decimal" } else { "numeric" })
            .attr("role", "spinbutton")
            .attr("aria-valuenow", self.value.map(num))
            .attr("aria-valuemin", self.min.map(num))
            .attr("aria-valuemax", self.max.map(num))
            .attr("aria-valuetext", display.clone())
            .attr("autocomplete", "off")
            .attr("disabled", self.disabled)
            .class("lg-control__input")
            .attr("value", display.clone().or(self.value.map(num)).unwrap_or_default())
            .attr("name", if display.is_some() || self.formatted(0.0).is_some() { None } else { self.name.as_deref() })
            .attrs(&inner);
        el("div")
            .class("lg-control lg-number")
            .attrs(&outer)
            .attr("data-size", self.size)
            .flag("data-invalid", invalid)
            .flag("data-disabled", self.disabled)
            .attr("data-lg-step", (self.step != 1.0).then(|| num(self.step)))
            .attr("data-lg-prefix", self.prefix.as_deref())
            .attr("data-lg-suffix", self.suffix.as_deref())
            .attr("data-lg-grouped", self.grouped.then(|| locale::current().group))
            .attr("data-lg-decimal", self.grouped.then(|| locale::current().decimal))
            .child(button(m.decrease, Icon::MINUS, matches!((self.value, self.min), (Some(v), Some(min)) if v <= min)))
            .child(w.apply(input, self.required, self.invalid))
            .child(button(m.increase, Icon::PLUS, matches!((self.value, self.max), (Some(v), Some(max)) if v >= max)))
            .child(match (self.formatted(0.0), self.name.as_deref()) {
                (Some(_), Some(name)) => Some(form_value(name, &self.value.map(num).unwrap_or_default(), true)),
                _ => None,
            })
    }
}
control!(NumberInput);

choices! {
    /// What a one-time code may contain. `Numeric` shows the number keypad; `Text` allows letters.
    pub enum OtpMode { Numeric = "numeric", Text = "text" }
}

component! {
    /// A one-time-code field. Needs the script to draw the characters into the slots.
    ///
    /// One real input sits over the visual slots, so pasting, SMS autofill and screen readers all
    /// work as with a normal field (WCAG 3.3.8: no memory test, paste allowed).
    pub struct InputOTP() {
        /// Number of characters.
        length: usize = 6,
        /// The characters entered so far.
        value: String,
        /// `Numeric` shows the number keypad; `Text` allows letters.
        mode: OtpMode = OtpMode::Numeric,
        /// Marks the slots as wrong, for example after a code is refused.
        invalid: bool,
        /// Inserts a gap after this many slots, for example 3 for "123 456".
        group_size: Option<usize>,
        /// Name sent with the form.
        name: Option<String>,
        /// The code must be filled in.
        required: bool,
        /// Switches the field off.
        disabled: bool,
    }
}

impl InputOTP {
    /// A six-digit code field.
    pub fn new() -> Self {
        InputOTP::default()
    }

    pub(crate) fn build(&self, w: &Wiring) -> El {
        let (outer, inner) = self.attrs.split_box();
        let invalid = self.invalid || w.invalid || inner.get("aria-invalid") == Some("true");
        let numeric = self.mode == OtpMode::Numeric;
        let value: Vec<char> = self.value.chars().filter(|c| if numeric { c.is_ascii_digit() } else { !c.is_whitespace() }).take(self.length).collect();
        let mut slots = el("div").class("lg-otp__slots").attr("aria-hidden", "true");
        for i in 0..self.length {
            if self.group_size.is_some_and(|g| g > 0 && i > 0 && i % g == 0) {
                slots = slots.child(el("span").class("lg-otp__gap"));
            }
            slots = slots.child(el("span").class("lg-otp__slot").flag("data-filled", i < value.len()).child(value.get(i).copied()));
        }
        let input = el("input")
            .attr("type", "text")
            .attr("inputmode", if numeric { "numeric" } else { "text" })
            .attr("pattern", numeric.then_some("[0-9]*"))
            .attr("autocomplete", "one-time-code")
            .attr("maxlength", self.length)
            .attr("disabled", self.disabled)
            .class("lg-otp__input")
            .attr("value", value.iter().collect::<String>())
            .attr("name", self.name.as_deref())
            .attrs(&inner);
        el("div")
            .class("lg-otp")
            .attrs(&outer)
            .flag("data-invalid", invalid)
            .flag("data-disabled", self.disabled)
            .style("--lg-otp-length", self.length)
            .child(slots)
            .child(w.apply(input, self.required, self.invalid))
    }
}
control!(InputOTP);

choices! {
    /// Size of a rating's stars.
    pub enum RatingSize { Md = "md", Sm = "sm", Lg = "lg" }
}

component! {
    /// A star rating.
    ///
    /// Editable ratings are a radio group (arrow keys change the value, and the choice is sent
    /// with the form); read-only ratings are a single image with a text equivalent.
    pub struct Rating() {
        /// Names the rating, for example "Rate this class".
        label: String,
        /// The rating, from 0 (none) to `max`.
        value: f64 = 0.0,
        /// Number of stars.
        max: u32 = 5,
        /// Shows the value without letting it be changed.
        read_only: bool,
        /// Size of the stars.
        size: RatingSize = RatingSize::Md,
        /// Field name for form posts.
        name: Option<String>,
    }
}

impl Rating {
    /// A rating with its accessible name.
    pub fn new(label: impl Into<String>) -> Self {
        Rating::default().label(label)
    }
}

impl Render for Rating {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let px = match self.size {
            RatingSize::Sm => 16,
            RatingSize::Md => 22,
            RatingSize::Lg => 28,
        };
        let star = |on: bool| Icon::STAR.size(px).class("lg-rating__star").attr("data-on", on.then_some("true"));
        if self.read_only {
            let text = fill(m.rating, &[("value", &num(self.value)), ("max", &self.max.to_string())]);
            // Half-way values round up, as in the React library.
            let filled = (self.value + 0.5).floor();
            return el("span")
                .attr("role", "img")
                .attr("aria-label", format!("{}: {}", self.label, text))
                .class("lg-rating")
                .attr("data-size", self.size)
                .attrs(&self.attrs)
                .children((0..self.max).map(|i| star(f64::from(i) < filled)))
                .render_to(out);
        }
        let name = self.name.clone().unwrap_or_else(crate::ids::next);
        el("fieldset")
            .class("lg-rating")
            .attr("data-size", self.size)
            .attrs(&self.attrs)
            .child(el("legend").class("lg-sr-only").child(self.label.as_str()))
            .children((1..=self.max).map(|n| {
                el("label")
                    .class("lg-rating__item")
                    .child(el("input").attr("type", "radio").class("lg-sr-only").attr("name", name.as_str()).attr("value", n).attr("checked", self.value == f64::from(n)))
                    .child(star(f64::from(n) <= self.value))
                    .child(el("span").class("lg-sr-only").child(fill_n(m.stars, n)))
            }))
            .render_to(out);
    }
}

component! {
    /// A drop zone around a real file input. Needs the script for the file list and for dragging.
    ///
    /// Dragging is optional: the input is focusable and opens the normal file dialog, and each chosen
    /// file is listed with its size and a remove button. Rejected files are explained. The files stay
    /// in the input, so they are sent with the form: give the form `enctype("multipart/form-data")`.
    pub struct FileUpload() {
        /// Largest accepted file, in bytes.
        max_size: Option<u64>,
        /// Most files kept.
        max_files: Option<u32>,
        /// The main line of the drop zone. "Drag files here, or choose files" unless set.
        prompt: Markup,
        /// A line about what is accepted: "PDF or JPG, up to 10 MB".
        hint: Markup,
        /// Marks the drop zone as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Lets several files be chosen.
        multiple: bool,
        /// The file types accepted, as in the `accept` attribute: ".pdf,image/*".
        accept: Option<String>,
        /// Name sent with the form.
        name: Option<String>,
        /// A file must be chosen.
        required: bool,
        /// Switches the control off.
        disabled: bool,
    }
}

impl FileUpload {
    /// A drop zone for one file.
    pub fn new() -> Self {
        FileUpload::default()
    }

    pub(crate) fn build(&self, w: &Wiring) -> El {
        let (outer, mut inner) = self.attrs.split_box();
        let m = t();
        let id = w.id.clone().or_else(|| inner.get("id").map(str::to_string)).unwrap_or_else(crate::ids::next);
        inner.remove("id");
        let invalid = self.invalid || w.invalid || inner.get("aria-invalid") == Some("true");
        let prompt = el("span").class("lg-upload__prompt");
        let prompt = if self.prompt.is_empty() { prompt.child((m.upload_prompt, " ", el("span").class("lg-upload__browse").child(m.upload_browse))) } else { prompt.child(&self.prompt) };
        let input = el("input")
            .attr("id", id.as_str())
            .attr("type", "file")
            .class("lg-upload__input")
            .attr("multiple", self.multiple)
            .attr("accept", self.accept.as_deref())
            .attr("disabled", self.disabled)
            .attr("name", self.name.as_deref())
            .attrs(&inner);
        let wiring = Wiring { id: None, ..w.clone() };
        el("div").class("lg-upload").attrs(&outer).attr("data-lg-max-size", self.max_size).attr("data-lg-max-files", self.max_files).child(
            el("label")
                .attr("for", id.as_str())
                .class("lg-upload__zone")
                .flag("data-invalid", invalid)
                .flag("data-disabled", self.disabled)
                .child(Icon::UPLOAD.size(24).class("lg-upload__icon"))
                .child(prompt)
                .child((!self.hint.is_empty()).then(|| el("span").class("lg-upload__hint").child(&self.hint)))
                .child(wiring.apply(input, self.required, self.invalid)),
        )
    }
}
control!(FileUpload);
