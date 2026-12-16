use crate::site::*;
use crate::sample::PLACES;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Select", "Chooses one option from a list. Unlike the native select, options can carry icons, descriptions and groups.")
        .components(&["Select"])
        .demo("basic", "With icons and descriptions", "", basic)
        .demo("grouped", "Grouped, with type-ahead", "", grouped)
        .usage(&[
            "For plain text options, NativeSelect is lighter and gives phones their own picker.",
            "From about fifteen options, use Combobox so people can type to filter.",
        ])
        .a11y(&[
            "The select-only combobox pattern: the button has role combobox and controls a listbox; the highlighted option is tracked with aria-activedescendant while focus stays on the button.",
            "The current option is marked with a check and a brand bar, not just a tint.",
            "With `name`, the value posts with a form through a hidden input.",
        ])
        .keyboard(&[("Enter / Space / ↓", "Opens the list"), ("↑ / ↓", "Moves the highlight"), ("Home / End", "Jumps to the first or last option"), ("A–Z", "Jumps to the next option starting with the typed letters"), ("Enter", "Chooses the highlighted option"), ("Escape", "Closes without changing the value")])
}

fn basic() -> Markup {
    col_with(
        16,
        Some(360),
        Field::new(
            "Format",
            Select::new([
                SelectOption::new("book", "Book").description("Printed and bound").icon(Icon::BOOK.size(16)),
                SelectOption::new("photo", "Photograph").description("Prints, negatives, slides").icon(Icon::IMAGE.size(16)),
                SelectOption::new("audio", "Recording").description("Tape, disc, digital").icon(Icon::MUSIC.size(16)),
            ])
            .value("photo"),
        ),
    )
    .render()
}

fn grouped() -> Markup {
    let west = ["Banda Aceh", "Medan", "Padang", "Palembang", "Jakarta", "Bandung", "Semarang", "Yogyakarta", "Surabaya", "Pontianak"];
    col_with(
        16,
        Some(360),
        Field::new(
            "City",
            Select::new(PLACES.iter().map(|p| SelectOption::new(p.name, p.name).group(if west.contains(&p.name) { "West" } else { "East" }))).name("city").placeholder("Choose a city"),
        )
        .hint("Type a letter to jump to a city."),
    )
    .render()
}
