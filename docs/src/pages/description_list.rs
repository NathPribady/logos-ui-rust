use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Description list", "Label and value pairs: the metadata of a record, key facts of a case, order details.")
        .components(&["DescriptionList"])
        .demo("stacked", "Stacked", "The value under its label. Works in a narrow sidebar.", stacked)
        .demo("inline", "Inline", "", inline)
        .demo("asgrid", "Grid", "Pairs flow into as many columns as fit.", as_grid)
        .a11y(&[
            "Rendered as a real <dl>, so screen readers announce each value with its term and say how many pairs there are.",
        ])
}

fn facts() -> Vec<(&'static str, Markup)> {
    vec![
        ("Creator", "Oral history team".render()),
        ("Date", "14 March 1961".render()),
        ("Place", Link::new("./description-list.html", "Yogyakarta").render()),
        ("Format", "Recording, 42 minutes".render()),
        ("Language", "Javanese, Indonesian".render()),
        ("Shelf mark", "OH-0612".render()),
    ]
}

fn stacked() -> Markup {
    col_with(16, Some(320), DescriptionList::new(facts().into_iter().take(4)).divided(true)).render()
}

fn inline() -> Markup {
    col_with(16, Some(420), DescriptionList::new(facts()).layout(DescriptionLayout::Inline).divided(true)).render()
}

fn as_grid() -> Markup {
    DescriptionList::new(facts()).layout(DescriptionLayout::Grid).render()
}
