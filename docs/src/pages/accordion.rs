use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Accordion and disclosure", "Ways to show a heading and keep its content folded until asked: an accordion for a set of questions, and three lighter disclosures.")
        .components(&["Accordion", "Collapsible", "Details", "ShowMore"])
        .demo("basic", "Accordion", "", basic)
        .demo("multiple", "Several open at once", "", multiple)
        .demo("others", "Details, collapsible, show more", "", others)
        .usage(&[
            "Do not fold away content most people need. Folding saves space at the cost of a click and of findability.",
            "Prefer Details when you can: it needs no script.",
        ])
        .a11y(&[
            "Each accordion header is a button inside a heading, with aria-expanded and a region for its panel.",
            "ShowMore clamps visually only: the full text stays available to screen readers and in-page search.",
            "Chevrons rotate to show state, and the animation is skipped under reduced motion.",
        ])
        .keyboard(&[("Enter / Space", "Opens or closes the focused section")])
}

fn basic() -> Markup {
    col_with(
        16,
        Some(620),
        Accordion::new()
            .value(["visit"])
            .item("visit", "Do I need to book before visiting?", "No. Bring an identity card on your first visit and we will make a reader's pass while you wait.")
            .item("copy", "Can I get copies?", "Yes. Scans of up to twenty pages are free; larger orders are charged at cost.")
            .item("donate", "How do I donate material?", "Write to us with a short description. An archivist will reply within a week."),
    )
    .render()
}

fn multiple() -> Markup {
    col_with(
        16,
        Some(620),
        Accordion::new()
            .multiple(true)
            .heading_level(3)
            .item("a", "Several panels can be open at once", "With multiple, opening one panel leaves the others as they are.")
            .item("b", "Headings set the outline", "headingLevel chooses the heading element around each button."),
    )
    .render()
}

fn others() -> Markup {
    col_with(
        16,
        Some(620),
        (
            Details::new("Method and sources", "Counts come from the catalogue as of December. The browser's own disclosure element: it works without JavaScript and is found by in-page search."),
            Collapsible::new(
                Button::new("Advanced search options").variant(ButtonVariant::Outline).size(ButtonSize::Sm),
                Text::new("Any element can be the trigger; it receives aria-expanded.").size(TextSize::Sm).attr("style", "padding-top:12px"),
            ),
            ShowMore::new(Text::new(
                "She describes learning wax-resist dyeing from her mother, the long hours at the copper pot, and the day the workshop received its first order from abroad. The interview goes on to the years when dyes were scarce, how patterns were traded between families, and what she taught the eleven women who worked beside her.",
            ))
            .lines(2),
        ),
    )
    .render()
}
