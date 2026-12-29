use crate::site::*;
use crate::sample::RECORDS;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Resizable panes", "Two panes with a divider you can drag, for list-and-detail and map-and-results layouts.")
        .components(&["Resizable"])
        .demo("sideways", "Side by side", "Below 640 pixels the panes stack and the divider is removed.", sideways)
        .demo("vertical", "Stacked", "", vertical)
        .a11y(&[
            "The divider is a focusable separator (the WAI-ARIA window splitter): it exposes its position as a percentage and has a name.",
            "Its visible line is thin, but the grab area is 24 pixels wide, with a grip that shows on hover and focus.", "Nothing has to be dragged: a press moves the divider by 10%, and turns around at the limits (WCAG 2.5.7).",
        ])
        .keyboard(&[("← / → (↑ / ↓ when stacked)", "Moves the divider by 2%"), ("Shift + arrow", "Moves it by 10%"), ("Home / End", "Moves it to its minimum or maximum")])
}

fn sideways() -> Markup {
    Resizable::new(
        ItemGroup::new(fragment(RECORDS[..5].iter().map(|r| Item::new(r.title).tag("li").size(ItemSize::Sm).meta(format!("{}, {}", r.kind, r.year))))).divided(true).attr("style", "padding:4px 16px"),
        el("div").attr("style", "padding:16px").child((Text::new(RECORDS[0].title).weight(TextWeight::Semibold).tone(TextTone::Default), Text::new(RECORDS[0].excerpt).size(TextSize::Sm))),
    )
    .size(38.0)
    .label("Resize the list of records")
    .attr("style", "height:260px;border:1px solid var(--lg-border);border-radius:12px")
    .render()
}

fn vertical() -> Markup {
    let pane = |name: &str| el("div").class("demo-box").attr("style", "height:100%;border:0;border-radius:0").child(name.to_string());
    Resizable::new(pane("Map"), pane("Results")).orientation(Orientation::Vertical).size(60.0).attr("style", "height:280px;border:1px solid var(--lg-border);border-radius:12px").render()
}
