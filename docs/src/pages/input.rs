use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Input", "Text fields, multi-line text, add-ons, and the browser's own select.")
        .components(&["Input", "Textarea", "InputGroup", "InputAddon", "NativeSelect"])
        .demo("sizes", "Sizes", "", sizes)
        .demo("states", "States", "", states)
        .demo("groups", "With add-ons", "InputGroup joins an input with text or icons before or after it.", groups)
        .demo("textarea", "Textarea", "", text_area)
        .demo("native", "Native select", "Opens the platform's own picker, which is the best experience on phones. Reach for Select only when options need icons or descriptions.", native)
        .a11y(&[
            "The border is dark enough (3 to 1) to show where the field is without relying on its background.",
            "On touch screens the text is 16 pixels, so iOS does not zoom in when a field is focused.",
            "Always give a field a visible label with Field. A placeholder is not a label.",
        ])
}

fn sizes() -> Markup {
    col_with(
        16,
        Some(420),
        (
            Input::new().size(ControlSize::Sm).attr("aria-label", "Small").placeholder("Small"),
            Input::new().attr("aria-label", "Medium").placeholder("Medium"),
            Input::new().size(ControlSize::Lg).attr("aria-label", "Large").placeholder("Large, for a page's main search"),
        ),
    )
    .render()
}

fn states() -> Markup {
    col_with(
        16,
        Some(420),
        (
            Input::new().attr("aria-label", "Disabled").disabled(true).value("Disabled"),
            Input::new().attr("aria-label", "Read only").readonly(true).value("Read only"),
            Input::new().attr("aria-label", "Invalid").invalid(true).value("Invalid value"),
        ),
    )
    .render()
}

fn groups() -> Markup {
    col_with(
        16,
        Some(420),
        (
            Field::new("Website", InputGroup::new().addon("https://").control(Input::new().placeholder("example.org"))),
            Field::new("Monthly donation", InputGroup::new().addon("Rp").control(Input::new().attr("inputmode", "numeric").value("50.000")).addon("per month")),
            Field::new("Shelf mark", InputGroup::new().addon(Icon::SEARCH.size(16)).control(Input::new().placeholder("KITLV 1234"))),
        ),
    )
    .render()
}

fn text_area() -> Markup {
    col_with(16, Some(420), Field::new("Notes", Textarea::new().auto_resize(true).rows(2).value("The second reel is damaged near the start.")).hint("Grows as you type.")).render()
}

fn native() -> Markup {
    col_with(16, Some(420), Field::new("Language of the record", NativeSelect::new([("id", "Indonesian"), ("jv", "Javanese"), ("nl", "Dutch"), ("en", "English")]).placeholder("Any language"))).render()
}
