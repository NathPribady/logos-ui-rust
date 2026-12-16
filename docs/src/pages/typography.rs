use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Typography", "Inter in a compact scale. Heading size and heading level are separate, so the outline of the page can stay correct whatever size you need.")
        .components(&["Heading", "Text", "Lead", "Link", "Kbd", "Code", "Blockquote", "SkipLink", "VisuallyHidden"])
        .demo("headings", "Headings", "`level` sets the element (h1 to h6); `size` sets how it looks.", headings)
        .demo("body", "Body text", "", body)
        .demo("tones", "Text tones", "", tones)
        .demo("quote", "Blockquote", "", quote)
        .a11y(&[
            "Choose the heading level from the page outline, never for its looks; use size for the looks.",
            "Links in running text are underlined, so they do not depend on colour to be found.",
            "Text can be resized to 200% without loss: sizes are in rem and nothing has a fixed height.",
        ])
}

fn headings() -> Markup {
    col_with(
        12,
        None,
        (
            Heading::new("Display: stories from the archive").size(HeadingSize::Display),
            Heading::new("Extra large heading").size(HeadingSize::Xl),
            Heading::new("Large heading").size(HeadingSize::Lg),
            Heading::new("Medium heading").level(3).size(HeadingSize::Md),
            Heading::new("Small heading").level(4).size(HeadingSize::Sm),
            Heading::new("Heading with the brand accent").size(HeadingSize::Lg).accent(true),
        ),
    )
    .render()
}

fn body() -> Markup {
    col_with(
        12,
        Some(620),
        (
            Lead::new("A lead paragraph introduces a page in a slightly larger size."),
            Text::new("Body text is 16 pixels with generous line height. Lines stay under about seventy characters so they are easy to follow."),
            Text::new("Muted small text is for captions and secondary details.").tone(TextTone::Muted).size(TextSize::Sm),
            Text::new(
                "Clamped text is cut after a set number of lines. This paragraph is long enough to show it: the harbour census lists every ship that called between January and December, the cargo it carried, the name of its master and the price that cloves, nutmeg and dried fish fetched at the market that month.",
            )
            .clamp(2),
            Text::new(("Read the ", Link::new("https://www.w3.org/WAI/ARIA/apg/", "Authoring Practices"), ", press ", Kbd::new("Ctrl"), " ", Kbd::new("K"), " to search, or set ", Code::new("data-theme=\"dark\""), ".")),
        ),
    )
    .render()
}

fn quote() -> Markup {
    Blockquote::new("We walked two days between the valley schools, and the children had kept every page we left them.").attribution("Letter from a village teacher, 1965 (sample text)").render()
}

fn tones() -> Markup {
    row_with(
        "center",
        20,
        (
            Text::new("Body").tag("span"),
            Text::new("Default, semibold").tag("span").tone(TextTone::Default).weight(TextWeight::Semibold),
            Text::new("Muted").tag("span").tone(TextTone::Muted),
            Text::new("Subtle").tag("span").tone(TextTone::Subtle),
            Text::new("Primary").tag("span").tone(TextTone::Primary),
            Text::new("Danger").tag("span").tone(TextTone::Danger),
        ),
    )
    .render()
}
