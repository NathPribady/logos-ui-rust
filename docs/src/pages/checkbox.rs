use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Checkbox, radio, switch", "Real inputs with a custom look. Checkboxes for any number of choices, radios for exactly one, a switch for a setting that applies at once.")
        .components(&["Checkbox", "CheckboxGroup", "Radio", "RadioGroup", "ChoiceOption", "Switch"])
        .demo("checkboxes", "Checkbox", "With a description, a disabled state, and the indeterminate state of a parent.", checkboxes)
        .demo("checkgroup", "Checkbox group", "", check_group)
        .demo("radios", "Radio group", "", radios)
        .demo("cards", "As cards", "The same radio group with larger targets, for a few important options.", cards)
        .demo("switches", "Switch", "", switches)
        .usage(&[
            "Use a switch only when the change takes effect immediately. In a form with a Save button, use a checkbox.",
            "With more than about seven options, use a Select or Combobox instead of radios.",
        ])
        .a11y(&[
            "Groups are a <fieldset> with a <legend>, so the question is announced with each option.",
            "The whole label is the click target, and on touch screens rows grow to 44 pixels.",
            "Checked states are drawn with a mark or a moved thumb as well as a colour.",
            "Switch is a checkbox with role switch, announced as on or off.",
        ])
        .keyboard(&[("Space", "Toggles a checkbox or switch"), ("↑ / ↓ / ← / →", "Moves the choice within a radio group")])
}

fn checkboxes() -> Markup {
    // "All formats" is a parent box: the page's own script ticks and clears the three below it, and sets its
    // "some but not all" state.
    col_with(
        10,
        None,
        (
            Checkbox::new("All formats").indeterminate(true).attr("data-docs-check-all", true),
            el("div").attr("style", "display:grid;gap:10px;padding-left:32px").child((Checkbox::new("Books").checked(true), Checkbox::new("Photographs"), Checkbox::new("Recordings"))),
            Checkbox::new("Send me the monthly letter").description("One email a month. Unsubscribe at any time."),
            Checkbox::new("Unavailable").disabled(true),
        ),
    )
    .render()
}

fn check_group() -> Markup {
    CheckboxGroup::new("Notify me about", [("classes", "New classes"), ("books", "New books in the library"), ("events", "Events near me")]).hint("Choose any.").value(["classes"]).render()
}

fn radios() -> Markup {
    RadioGroup::new(
        "Delivery",
        "delivery",
        [
            ChoiceOption::new("post", "By post").description("Five to seven working days."),
            ChoiceOption::new("pickup", "Collect at the reading room").description("Ready the next working day."),
            ChoiceOption::new("scan", "Digital copy").disabled(true),
        ],
    )
    .value("post")
    .render()
}

fn cards() -> Markup {
    RadioGroup::new(
        "Membership",
        "plan",
        [
            ChoiceOption::new("reader", "Reader").description("Free. Read everything that is open access."),
            ChoiceOption::new("member", "Member").description("Rp 50,000 a month. Members' collections and classes."),
            ChoiceOption::new("patron", "Patron").description("Rp 250,000 a month. Supports digitisation."),
        ],
    )
    .variant(ChoicesVariant::Cards)
    .value("reader")
    .render()
}

fn switches() -> Markup {
    col_with(
        12,
        Some(420),
        (
            Switch::new("Show records without a date").checked(true),
            Switch::new("Email receipts").description("Sent after every donation."),
            Switch::new("Compact rows").size(SwitchSize::Sm).label_position(LabelPosition::Start),
        ),
    )
    .render()
}
