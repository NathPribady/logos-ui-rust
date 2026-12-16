use crate::site::*;
use crate::sample::YEARS;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Stat", "One number with its label. Use it for the few figures that summarise a page.")
        .components(&["Stat"])
        .demo("basic", "Stat tiles", "", basic)
        .demo("withcontext", "Ranges, notes and trends", "An honest range reads better than false precision. An InfoTip explains a figure; a Sparkline shows its direction.", with_context)
        .demo("plain", "Without a card", "", plain)
        .usage(&[
            "Three or four stats are a summary; twelve are a table.",
            "Say what the number counts and over what period, in the label or the description.",
        ])
        .a11y(&[
            "The value and label are read together, value first, as a group.",
            "Numbers use tabular figures so they do not shift as they update.",
        ])
}

fn basic() -> Markup {
    Grid::new((
        Stat::new("12,480", "Records").card(true).description("Across 38 collections"),
        Stat::new("1,206", "Recordings").card(true).description("812 hours of audio"),
        Stat::new("64%", "Open access").card(true).tone(StatTone::Primary).description("Free to read without an account"),
    ))
    .min("180px")
    .gap(4)
    .render()
}

fn with_context() -> Markup {
    Grid::new((
        Stat::new("3,400–4,100", ("Estimated photographs ", InfoTip::new("A range, because two donated collections are still being counted.").label("About this estimate")))
            .card(true)
            .description("Counted so far: 3,412"),
        Stat::new("1,284", "Visitors this month").card(true).description(Sparkline::new("Visitors over the last twelve months, rising", YEARS[YEARS.len() - 12..].iter().map(|y| y.1))),
    ))
    .min("220px")
    .gap(4)
    .render()
}

fn plain() -> Markup {
    Grid::new((Stat::new("1952", "Oldest record").size(StatSize::Lg), Stat::new("16", "Cities").size(StatSize::Lg), Stat::new("5", "Languages").size(StatSize::Lg))).min("160px").gap(8).render()
}
