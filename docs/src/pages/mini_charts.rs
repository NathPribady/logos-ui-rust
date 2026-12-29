use crate::site::*;
use crate::sample::{PLACES, RECORDS, YEARS};
use logosid_ui::locale;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Bar list, sparkline, parts of a whole", "Three small charts that print their numbers: a ranked list of bars, a word-sized trend line, and one bar split into parts.")
        .components(&["BarList", "BarListItem", "Sparkline", "SegmentedBar", "Segment"])
        .demo("ranked", "Bar list", "The clearest way to compare many named things. Every value is written out, so nothing depends on hover.", ranked)
        .demo("counted", "Bar list with units", "", counted)
        .demo("parts", "Segmented bar", "Parts of a whole on a single line. Lengths on a shared baseline compare more easily than the slices of a donut, which is why there is no donut chart.", parts)
        .demo("sparks", "Sparkline", "A trend at the size of a word, for tables and stat tiles.", sparks)
        .usage(&[
            "Sort a bar list from largest to smallest unless the order itself means something (age groups, months).",
            "Keep a segmented bar to five parts or fewer, and fold the rest into “Other”.",
            "A sparkline has no axes. Say the takeaway in its label.",
        ])
        .a11y(&[
            "BarList is an ordered list of names and values; the bars are decoration.",
            "SegmentedBar's legend carries every value and share as text.",
            "Sparkline is an image with a required text alternative.",
        ])
}

fn ranked() -> Markup {
    let items = PLACES.iter().enumerate().map(|(i, p)| BarListItem::new(p.name, (48 + (i * 37) % 160) as f64).href("./mini-charts.html"));
    col_with(16, Some(460), BarList::new("Records by city (sample data)", items).limit(6).ranked(true)).render()
}

fn parts() -> Markup {
    col_with(16, Some(520), SegmentedBar::new("Collection by format (sample data)", [("Documents", 5210), ("Photographs", 3412), ("Newspapers", 2652), ("Recordings", 1206)])).render()
}

fn sparks() -> Markup {
    let rows = ["Documents", "Photographs", "Recordings"].into_iter().enumerate().map(|(i, kind)| {
        let series: Vec<f64> = YEARS
            .iter()
            .map(|&(year, records, photographs)| match i {
                0 => records,
                1 => photographs,
                _ => (records * 0.3 + (year - 1950) as f64 + 0.5).floor(),
            })
            .collect();
        let label = format!("{kind}: from {} in 1950 to {} in 1994", series[0], series[series.len() - 1]);
        el("tr").child((
            TH::row(kind),
            TD::new(locale::EN.number(series.iter().sum())).numeric(true),
            TD::new(Sparkline::new(label, series).kind(if i == 2 { SparklineKind::Area } else { SparklineKind::Line })),
        ))
    });
    Table::new((THead::new(el("tr").child((TH::new("Type"), TH::new("Total").numeric(true), TH::new("Trend, 1950 to 1994")))), TBody::new(fragment(rows))))
        .caption("Yearly intake by type (sample data)")
        .caption_hidden(true)
        .density(TableDensity::Compact)
        .render()
}

fn counted() -> Markup {
    let count = |place: &str| RECORDS.iter().filter(|r| r.place == place).count() as f64;
    col_with(
        16,
        Some(460),
        BarList::new("Sample records by place", ["Yogyakarta", "Jakarta", "Bandung", "Surabaya"].map(|p| (p, count(p)))).color("var(--lg-chart-2)").value_format(|v| format!("{v} records")),
    )
    .render()
}
