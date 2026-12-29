use crate::site::*;
use crate::sample::{PERIODS, RECORDS};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Table", "Rows and columns of data, with real table markup. For sorting, search and paging in one component, see Data table.")
        .components(&["Table", "THead", "TBody", "TFoot", "TR", "TH", "TD"])
        .demo("basic", "A table", "Numbers are right-aligned in tabular figures so digits line up.", basic)
        .demo("sortable", "Sortable headers", "A header with `sort` becomes a button and reports its state with aria-sort; with `sort_href` it is a link to the sorted page instead.", sortable)
        .demo("stacked", "Stacked on phones", "With `stack`, each row becomes a card of labelled values below 640 pixels. Shown here in a phone-width frame: narrow your window to see it switch.", stacked)
        .usage(&[
            "Give every table a caption. If a heading above already names it, hide the caption visually with `caption_hidden`.",
            "Mark the cell that identifies a row as a row header (th scope=\"row\").",
            "On phones a table either scrolls sideways or stacks. Set `min_width` so a scrolling table keeps readable columns instead of squeezing them, or set `stack` for tables people read row by row.",
        ])
        .a11y(&[
            "A wide table scrolls sideways inside its own region rather than the page (WCAG 1.4.10). The region is a named tab stop, so keyboard users can scroll it.",
            "DataTableColumn headers have scope set; sort state is exposed with aria-sort and shown with an arrow.",
            "Stacked mode repeats each column name next to its value, so nothing depends on the header row, which is hidden there together with its buttons.",
        ])
}

fn basic() -> Markup {
    let rows = &PERIODS[..5];
    Table::new((
        THead::new(TR::new((TH::new("Period"), TH::new("Documents").numeric(true), TH::new("Photographs").numeric(true), TH::new("Recordings").numeric(true)))),
        TBody::new(fragment(rows.iter().map(|(period, documents, photographs, recordings)| TR::new((TH::row(*period), TD::new(*documents).numeric(true), TD::new(*photographs).numeric(true), TD::new(*recordings).numeric(true)))))),
        TFoot::new(TR::new((
            TH::row("Total"),
            TD::new(rows.iter().map(|p| p.1).sum::<f64>()).numeric(true),
            TD::new(rows.iter().map(|p| p.2).sum::<f64>()).numeric(true),
            TD::new(rows.iter().map(|p| p.3).sum::<f64>()).numeric(true),
        ))),
    ))
    .caption("Records received by period (sample data)")
    .hoverable(true)
    .min_width(440)
    .render()
}

fn sortable() -> Markup {
    // Each sortable header is a button that sends an `lg:sort` event; here the page's own script reorders the rows.
    // With `.sort_href("/records?sort=title")` it is a link instead, and the server sends the rows in the new order.
    Table::new((
        THead::new(TR::new((TH::new("Title").sort(Sort::None), TH::new("Type"), TH::new("Year").numeric(true).sort(Sort::Ascending)))),
        TBody::new(fragment(RECORDS[..6].iter().map(|r| TR::new((TH::row(r.title), TD::new(r.kind), TD::new(r.year).numeric(true)))))),
    ))
    .caption("Sample records")
    .caption_hidden(true)
    .striped(true)
    .min_width(520)
    .render()
}

fn stacked() -> Markup {
    el("div")
        .class("demo-phone")
        .style("padding", "12px")
        .child(
            Table::new((
                THead::new(TR::new((TH::new("Title"), TH::new("Place"), TH::new("Access")))),
                TBody::new(fragment(RECORDS[..3].iter().map(|r| {
                    TR::new((
                        TH::row(r.title).attr("data-label", "Title"),
                        TD::new(r.place).label("Place"),
                        TD::new(Badge::new(r.access).size(BadgeSize::Sm).variant(if r.access == "Open" { BadgeVariant::Success } else { BadgeVariant::Neutral })).label("Access"),
                    ))
                }))),
            ))
            .caption("Sample records, stacked")
            .caption_hidden(true)
            .stack(true),
        )
        .render()
}
