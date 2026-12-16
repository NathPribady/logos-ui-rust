use crate::sample::picture;
use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Card", "A bordered surface that groups related content. Cards are flat: a hairline border, no shadow.")
        .components(&["Card", "CardHeader", "CardTitle", "CardDescription", "CardContent", "CardFooter", "CardMedia"])
        .demo("basic", "Parts", "`CardHeader`, `CardTitle`, `CardDescription`, `CardContent`, `CardFooter` and `CardMedia` are optional parts; use the ones you need.", basic)
        .demo("variants", "Variants", "`Accent` adds the left bar used for cases and featured stories.", variants)
        .demo("interactive", "Clickable cards", "With `interactive`, the link in the title covers the whole card, so there is one link per card and its text is the title.", interactive)
        .usage(&[
            "Do not put cards inside cards. If content needs sub-grouping, use spacing, a Separator or a DescriptionList.",
            "A grid of identical cards is a list: when the items are rows of a result set, Item or Table reads faster.",
        ])
        .a11y(&[
            "`CardTitle` renders a heading; pick its `level` to fit the page outline.",
            "A clickable card contains a single link, stretched with CSS. Screen readers meet one link with a clear name instead of a block of link text.",
        ])
}

fn basic() -> Markup {
    Grid::new((
        Card::new((
            CardHeader::new((CardTitle::new("Reading room"), CardDescription::new("Open Tuesday to Saturday, nine to five."))),
            CardContent::new(Text::new("Bring an identity card on your first visit. Lockers are free.").size(TextSize::Sm)),
            CardFooter::new((Button::new("Book a seat").size(ButtonSize::Sm), Button::new("Rules").size(ButtonSize::Sm).variant(ButtonVariant::Ghost))),
        )),
        Card::new((
            CardMedia::new(picture(2, 640, 360), "").attr("style", "aspect-ratio:16 / 9"),
            CardHeader::new((CardTitle::new("Weaving the archive"), CardDescription::new("An exhibition of textiles and the letters that travelled with them."))),
            CardFooter::new(Badge::new("Until 30 March").variant(BadgeVariant::Neutral)),
        )),
    ))
    .min("240px")
    .gap(4)
    .render()
}

fn variants() -> Markup {
    let all = [CardVariant::Default, CardVariant::Muted, CardVariant::Tinted, CardVariant::Soft, CardVariant::Accent];
    Grid::new(all.map(|v| Card::new((CardTitle::new(v.as_str()), CardDescription::new(format!("The {v} surface.")))).variant(v).padding(CardPadding::Sm)))
        .min("200px")
        .gap(4)
        .render()
}

fn interactive() -> Markup {
    Grid::new((
        Card::new((
            CardTitle::new(el("a").attr("href", "./card.html").child("The printers' strike of 1961")),
            CardDescription::new("How a wage dispute at two presses spread to every daily in the city."),
        ))
        .tag("article")
        .interactive(true)
        .variant(CardVariant::Accent),
        Card::new((
            CardTitle::new(el("a").attr("href", "./card.html").child("Reading rooms for every village")),
            CardDescription::new("A handbook on lending books to new readers."),
        ))
        .tag("article")
        .interactive(true),
    ))
    .min("240px")
    .gap(4)
    .render()
}
