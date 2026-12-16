use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Toggle and chips", "Controls that stay on or off: a single toggle, one choice from a few, several choices from a few, and chips for filters and topics.")
        .components(&["Toggle", "SegmentedControl", "ToggleGroup", "ToggleOption", "Chip"])
        .demo("toggles", "Toggle", "A button with a pressed state.", toggles)
        .demo("segmented", "Segmented control", "Exactly one option is chosen. It is a radio group, so the arrow keys move the choice. The pills variant wraps and can show counts.", segmented)
        .demo("group", "Toggle group", "Any number of options can be on.", group)
        .demo("chips", "Chip", "Removable for active filters, selectable for quick filters, or a link to a topic.", chips)
        .usage(&[
            "Use a segmented control for two to five short options that change the view at once. For settings saved with a form, use radio buttons.",
            "A toggle changes something immediately. If it only takes effect after Save, use a checkbox.",
        ])
        .a11y(&[
            "Toggle and ToggleGroup use aria-pressed; SegmentedControl is a radiogroup with roving focus.",
            "The chosen state is shown with a filled background, not only a colour change, so it survives greyscale and forced-colours modes.",
            "A chip's remove button has its own accessible name; give `remove_label` to name what is removed.",
        ])
        .keyboard(&[("Space / Enter", "Presses a toggle or chip"), ("← / →", "Moves the choice in a segmented control"), ("Tab", "Moves between the buttons of a toggle group")])
}

fn toggles() -> Markup {
    row((
        Toggle::new(Icon::HEART.size(16)).aria_label("Favourite").pressed(true),
        Toggle::new("Show map").variant(ToggleVariant::Outline),
        Toggle::new("Only open access").variant(ToggleVariant::Outline).size(ToggleSize::Sm),
    ))
    .render()
}

fn segmented() -> Markup {
    col((
        SegmentedControl::new("View", [("list", "List"), ("grid", "Grid"), ("map", "Map")]).value("list"),
        SegmentedControl::new(
            "Period",
            [ToggleOption::new("all", "All years").count(482), ToggleOption::new("1950", "1950s").count(96), ToggleOption::new("1960", "1960s").count(231), ToggleOption::new("1970", "1970s").count(155)],
        )
        .variant(SegmentedVariant::Pills)
        .value("all"),
    ))
    .render()
}

fn group() -> Markup {
    ToggleGroup::new("Record types", [("book", "Books"), ("photo", "Photographs"), ("audio", "Recordings"), ("paper", "Newspapers")]).variant(SegmentedVariant::Pills).value(["book"]).render()
}

fn chips() -> Markup {
    col((
        // Pressing a remove button takes the chip away and sends `lg:remove`. With `.remove_href(..)` it is a link
        // to the page without that filter instead.
        row_with("center", 8, ["Yogyakarta", "1960s", "Photographs"].map(|f| Chip::new(f).removable(true).remove_label(format!("Remove filter {f}")))),
        row_with(
            "center",
            8,
            (Chip::new("Open access").selected(true), Chip::new("Women's movement").href("./toggle.html").count(48), Chip::new("Small, static").size(ToggleSize::Sm)),
        ),
    ))
    .render()
}
