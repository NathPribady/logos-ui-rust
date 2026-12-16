use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Rating", "Collects or shows a score in stars.")
        .components(&["Rating"])
        .demo("editable", "Editable", "Click the current star again to clear the rating.", editable)
        .demo("readonly", "Read only", "", read_only)
        .a11y(&[
            "The editable rating is a group of radio buttons named “1 star” to “5 stars”, so arrow keys change it.",
            "The read-only rating is one image with a text alternative such as “Average rating: 4 out of 5”.",
            "Filled stars differ from empty ones by fill as well as colour.",
        ])
        .keyboard(&[("← / →", "Lowers or raises the rating")])
}

fn editable() -> Markup {
    row((
        Rating::new("Rate this class").value(4.0),
        // The rating sends `lg:change` with its new value; the page's own script prints it here.
        Text::new("4 of 5").tag("span").size(TextSize::Sm).tone(TextTone::Muted),
    ))
    .render()
}

fn read_only() -> Markup {
    col_with(
        8,
        None,
        (
            Rating::new("Average rating").value(4.0).read_only(true).size(RatingSize::Sm),
            Rating::new("Average rating").value(3.0).read_only(true),
            Rating::new("Average rating").value(5.0).read_only(true).size(RatingSize::Lg),
        ),
    )
    .render()
}
