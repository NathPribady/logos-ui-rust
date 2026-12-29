use crate::site::*;
use crate::sample::{PLACES, RECORDS};
use logosid_ui::html::json_str;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Combobox", "A text field that filters a list as you type: an autocomplete for one value, or a tag field for several.")
        .components(&["Combobox", "MultiSelect"])
        .demo("basic", "Combobox", "Matching ignores case and accents.", basic)
        .demo("remote", "Search suggestions", "With `prefiltered` the matching is yours: listen for `lg:input`, ask your search API, and hand the answers to `LogosUI.setOptions`. `allow_custom_value` keeps whatever was typed.", remote)
        .demo("multi", "Multi-select", "", multi)
        .a11y(&[
            "The editable combobox pattern with list autocomplete: focus stays in the input and the highlighted option is announced through aria-activedescendant.",
            "The number of results and the empty state are part of the listbox, so they are read out.",
            "Selected tags are buttons with a name such as “Remove Yogyakarta”.",
        ])
        .keyboard(&[("↓ / ↑", "Opens the list and moves the highlight"), ("Enter", "Chooses the highlighted option"), ("Escape", "Closes the list; pressed again, clears the field"), ("Backspace", "In an empty multi-select, removes the last tag")])
}

fn cities() -> impl Iterator<Item = &'static str> {
    PLACES.iter().map(|p| p.name)
}

fn basic() -> Markup {
    col_with(
        16,
        Some(360),
        (
            Field::new("City", Combobox::new(cities()).value("Yogyakarta").placeholder("Type to filter")),
            // The combobox sends `lg:change` with its value; the page's own script prints it here.
            Text::new("Value: Yogyakarta").size(TextSize::Sm).tone(TextTone::Muted),
        ),
    )
    .render()
}

fn remote() -> Markup {
    // `prefiltered` leaves the matching to you: listen for `lg:input`, ask your search API, then hand the answers to
    // LogosUI.setOptions(combobox, options, { loading }). The page's own script does that with the sample records
    // below, after a short pause that stands in for the request.
    let records = format!(
        "[{}]",
        RECORDS.iter().map(|r| format!("{{\"value\":{},\"label\":{},\"description\":{}}}", json_str(r.id), json_str(r.title), json_str(&format!("{}, {}, {}", r.kind, r.place, r.year)))).collect::<Vec<_>>().join(",")
    );
    col_with(
        16,
        Some(460),
        Field::new(
            "Find a record",
            Combobox::new(Vec::<SelectOption>::new()).prefiltered(true).allow_custom_value(true).start_icon(Icon::SEARCH.size(16)).empty_text("Start typing a title").attr("data-docs-remote", records),
        )
        .hint("Try “harbour” or “women”."),
    )
    .render()
}

fn multi() -> Markup {
    col_with(
        16,
        Some(460),
        (
            Field::new("Places", MultiSelect::new(cities()).value(["Yogyakarta", "Surabaya"]).placeholder("Add a place")).hint("Backspace removes the last one."),
            Field::new("Keywords", MultiSelect::new(["labour", "education", "press", "trade", "music"]).allow_custom_value(true).value(["labour", "education"])).hint("Type a new word and press Enter to create it."),
        ),
    )
    .render()
}
