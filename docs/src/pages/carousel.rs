use crate::site::*;
use crate::sample::{picture, RECORDS};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Carousel", "A row of slides that scrolls sideways, built on native scrolling and scroll snap.")
        .components(&["Carousel"])
        .demo("slides", "One slide at a time", "Swipe, scroll, use the buttons, or focus the track and press the arrow keys.", slides)
        .demo("cards", "Several per view", "Three per view on wide screens; on phones one slide with the next peeking in, to show there is more.", cards)
        .usage(&[
            "People rarely go past the first slide. Put only optional or equal content in a carousel, never the one thing everyone must see.",
            "There is no autoplay, on purpose: content that moves by itself must have a pause control and distracts readers (WCAG 2.2.2).",
        ])
        .a11y(&[
            "The carousel is a named region; each slide is a group labelled “2 of 7”.",
            "The track is a scrollable tab stop, so the arrow keys scroll it natively.",
            "Previous and next are real buttons, disabled at the ends, and the dots have names and a current state.",
            "Smooth scrolling is turned off under reduced motion.",
        ])
        .keyboard(&[("← / →", "Scrolls the focused track")])
}

fn slides() -> Markup {
    Carousel::new(
        "Photographs from the collection (generated placeholders)",
        (0..4).map(|i| {
            el("figure").attr("style", "margin:0").child((
                el("img").attr("src", picture(i, 960, 420)).attr("alt", format!("Placeholder landscape {}", i + 1)).attr("style", "display:block;width:100%;border-radius:12px"),
                el("figcaption").attr("style", "margin-top:8px;font-size:14px;color:var(--lg-fg-muted)").child(format!("Placeholder image {} of 4", i + 1)),
            ))
        }),
    )
    .render()
}

fn cards() -> Markup {
    Carousel::new(
        "Recently added",
        RECORDS[..7].iter().map(|r| Card::new((CardTitle::new(r.title), CardDescription::new(format!("{}, {}, {}", r.kind, r.place, r.year)))).padding(CardPadding::Sm).attr("style", "height:100%")),
    )
    .per_view(3)
    .render()
}
