use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Field and form", "Field ties a label, a hint and an error to one control. Form adds validation that speaks your language and sends focus to the first problem.")
        .components(&["Field", "Fieldset", "Form", "Label"])
        .demo("basic", "Label, hint and error", "Wrap any single control. Field gives it an id, connects the hint and error with aria-describedby, and marks it invalid when there is an error.", basic)
        .demo("validation", "Validation", "Submit this form empty. Native constraints (`required`, `type`, `minlength`) are checked, each message appears under its field, and focus moves to the first invalid one.", validation)
        .demo("groups", "Fieldset", "Groups related fields under a legend.", groups)
        .usage(&[
            "Write errors that say what to do: “Enter a date after today”, not “Invalid”.",
            "Mark the less common case. If most fields are required, mark the optional ones.",
            "Put hints under the label before the user types, not in placeholders: placeholders vanish and often fail contrast.",
            "Set autocomplete on personal fields so browsers can fill them (WCAG 1.3.5).",
        ])
        .a11y(&[
            "The label is a real <label> bound to the control; clicking it focuses the control.",
            "Errors are text with an icon, linked to the field, and the field gets aria-invalid. Colour is never the only signal.",
            "Form turns off the browser's own bubbles (they cannot be styled or translated) and shows the same constraint messages inline, in the language of the locale.",
            "Required fields show an asterisk with the word “required” for screen readers.",
        ])
}

fn basic() -> Markup {
    col_with(
        16,
        Some(420),
        (
            Field::new("Full name", Input::new().name("name").autocomplete("name")).required(true),
            Field::new("Email", Input::new().kind("email").name("email").autocomplete("email")).hint("We only use it to send your reading-room pass."),
            Field::new("Membership number", Input::new().name("member").value("12345").attr("inputmode", "numeric")).optional(true).error("This number is not in our records. Check the six digits on your card."),
        ),
    )
    .render()
}

fn validation() -> Markup {
    // Try sending it empty. The script reports each field's problem inline; the page's own script then shows a toast
    // instead of sending the form anywhere.
    Form::new(col((
        Field::new("Full name", Input::new().name("name").autocomplete("name").attr("minlength", "2")).required(true),
        Field::new("Email", Input::new().kind("email").name("email").autocomplete("email")).required(true),
        Field::new("Purpose of visit", NativeSelect::new([("research", "Research"), ("teaching", "Teaching"), ("family", "Family history")]).name("purpose").placeholder("Choose one")).required(true),
        Field::new("What would you like to see?", Textarea::new().name("request").auto_resize(true).rows(3)).hint("Titles or shelf marks, if you know them."),
        Checkbox::new("I have read the reading-room rules").name("terms").required(true),
        row(Button::new("Send request").kind(ButtonType::Submit)),
    )))
    .attr("style", "max-width:420px")
    .attr("data-docs-form", true)
    .render()
}

fn groups() -> Markup {
    Fieldset::new(
        "Postal address",
        col_with(
            16,
            Some(420),
            (
                Field::new("Street and number", Input::new().autocomplete("address-line1")),
                row_with(
                    "flex-start",
                    12,
                    (
                        el("div").style("flex", "1 1 120px").child(Field::new("Postcode", Input::new().autocomplete("postal-code").attr("inputmode", "numeric"))),
                        el("div").style("flex", "2 1 180px").child(Field::new("City", Input::new().autocomplete("address-level2"))),
                    ),
                ),
            ),
        ),
    )
    .hint("For sending copies you order.")
    .render()
}
