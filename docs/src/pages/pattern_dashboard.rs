use crate::site::*;
use crate::sample::{Record, PLACES, RECORDS, YEARS};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Dashboard", "A summary screen: a few headline figures, one trend, one ranking, one breakdown and the table behind them. All figures are sample data.")
        .demo_plain("dashboard", "A working example", "The grid needs no breakpoints: tiles and charts wrap as the width allows.", dashboard)
        .usage(&[
            "Lead with at most four figures, each with a label that says what it counts and a line of context.",
            "Give every chart one job: a line for the trend, a bar list for the ranking, a segmented bar for the split.",
            "Keep series colours in the same order on every chart, so a colour always means the same thing.",
            "End with the table, so people can check the numbers behind the pictures.",
        ])
        .a11y(&[
            "Each chart has a title and a table view; the bar list and the segmented bar print every value.",
            "Stat tiles read value first, then label and context.",
            "The table stacks into cards on phones instead of scrolling sideways.",
        ])
}

fn row(r: &Record) -> DataTableRow {
    let access = Badge::new(r.access).size(BadgeSize::Sm).variant(if r.access == "Open" { BadgeVariant::Success } else { BadgeVariant::Neutral });
    DataTableRow::new(r.id).cell(r.title).cell(r.kind).cell(DataTableCell::new(r.year).number(r.year)).cell(DataTableCell::new(access))
}

fn dashboard() -> Markup {
    let last = YEARS[YEARS.len() - 12..].iter().map(|y| y.1);
    let columns = [DataTableColumn::new("title", "Title").sortable(true), DataTableColumn::new("type", "Type").sortable(true), DataTableColumn::new("year", "Year").sortable(true).numeric(true), DataTableColumn::new("access", "Access")];
    el("div")
        .attr("style", "padding:clamp(16px, 3vw, 28px);display:grid;grid-template-columns:minmax(0, 1fr);gap:20px")
        .child((
            Grid::new((
                Stat::new("12,480", "Records").card(true).description(Sparkline::new("Records added per year, last twelve years: steady", last)),
                Stat::new("1,284", "Readers this month").card(true).description("Up from 1,102 last month"),
                Stat::new("64%", "Open access").card(true).description("7,987 of 12,480 records"),
                Stat::new("Rp 8.2 m", "Donations this month").card(true).tone(StatTone::Primary).description("82% of the monthly goal"),
            ))
            .min("160px")
            .gap(4),
            Grid::new((
                Card::new(
                    LineChart::new("Records received per year", "Year", YEARS.iter().map(|y| y.0), [ChartSeries::new("Records", YEARS.iter().map(|y| y.1)), ChartSeries::new("Photographs", YEARS.iter().map(|y| y.2))]).height(240),
                ),
                Card::new((
                    CardHeader::new(CardTitle::new("Where the records come from")),
                    BarList::new("Records by city", PLACES.iter().enumerate().map(|(i, p)| (p.name, (48 + (i * 37) % 160) as f64))).limit(5),
                )),
            ))
            .min("320px")
            .gap(4),
            Card::new((
                CardHeader::new(CardTitle::new("The collection by format")),
                SegmentedBar::new("Collection by format", [("Documents", 5210), ("Photographs", 3412), ("Newspapers", 2652), ("Recordings", 1206)]),
            )),
            DataTable::new("Recently catalogued", columns).caption_visible(true).rows(RECORDS.iter().map(row)).page_size(5).searchable(true).sort("year", Sort::Descending).stack(true),
        ))
        .render()
}
