use crate::sample::{place_of, records_json, Record, RECORDS};
use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Map explorer", "A map that answers “where, and when?”: markers filtered by kind and by a year you can drag or play through, with the same data as a ranked list beside it.")
        .demo_plain(
            "mapexplorer",
            "A working example",
            "Drag the year or press play. Marker colour shows the kind of the earliest record at each place; the legend names the colours. A script of the page redraws the markers, with `LogosUI.map(element)` and its `setMarkers`.",
            map_explorer,
        )
        .usage(&[
            "Always pair the map with a list or ranking of the same data. People compare numbers in the list and find places on the map.",
            "Animation needs a pause button and a slider that can be operated directly; here play stops by itself at the last year.",
            "Keep colour to three or four categories on a map, and name them in a legend.",
            "For hundreds of places, switch from `MapMarker` to `MapPoints` and keep the list as the accessible route to each record.",
        ])
        .a11y(&[
            "Play is a named button whose label changes to Pause; nothing starts moving without being asked (WCAG 2.2.2).",
            "The year slider is a native range input, so it works from the keyboard and announces its value.",
            "Each marker is a button named with its place and count, and the ranked list repeats those numbers as text.",
        ])
}

const COLORS: [(&str, &str); 3] = [("Text", "var(--lg-chart-1)"), ("Image", "var(--lg-chart-2)"), ("Sound", "var(--lg-chart-4)")];

fn kind_of(r: &Record) -> &'static str {
    match r.kind {
        "Photograph" => "Image",
        "Recording" => "Sound",
        _ => "Text",
    }
}

fn map_explorer() -> Markup {
    let year = 1975;
    // The records up to the year, by place, in the order the places first appear.
    let mut by_place: Vec<(&str, Vec<&Record>)> = Vec::new();
    for r in RECORDS.iter().filter(|r| r.year <= year) {
        match by_place.iter_mut().find(|(name, _)| *name == r.place) {
            Some((_, list)) => list.push(r),
            None => by_place.push((r.place, vec![r])),
        }
    }
    let records = |n: usize| format!("{n} {}", if n == 1 { "record" } else { "records" });
    let shown: usize = by_place.iter().map(|(_, list)| list.len()).sum();
    let markers = by_place.iter().map(|(name, list)| {
        let at = place_of(name).position;
        let color = COLORS.iter().find(|(kind, _)| *kind == kind_of(list[0])).map_or("", |(_, color)| color);
        MapMarker::new(at.0, at.1, format!("{name}: {}", records(list.len())))
            .variant(MapMarkerVariant::Dot)
            .color(color)
            .popup(fragment(list.iter().map(|r| el("div").child(format!("{}: {}", r.year, r.title)))))
    });
    el("div")
        .attr("style", "padding:clamp(16px, 3vw, 28px);display:grid;grid-template-columns:minmax(0, 1fr);gap:16px")
        .attr("data-docs-map-explorer", true)
        .child((
            el("div").attr("style", "display:flex;flex-wrap:wrap;align-items:center;gap:12px").child((
                SegmentedControl::new("Kind of record", [("all", "All"), ("Text", "Text"), ("Image", "Images"), ("Sound", "Sound")]).variant(SegmentedVariant::Pills).size(ToggleSize::Sm).value("all"),
                Legend::new(COLORS.iter().map(|(label, color)| LegendItem::new(*label).color(*color).shape(LegendShape::Dot))).attr("style", "margin-left:auto"),
            )),
            // The ranking sits beside the map from 900 pixels and under it below that.
            el("div").class("docs-split").attr("style", "--docs-side:260px;gap:24px").child((
                el("div").attr("style", "display:grid;grid-template-columns:minmax(0, 1fr);gap:12px;min-width:0").child((
                    Map::new(format!("Sample records up to {year}")).bounds(95.0, -11.0, 141.0, 6.0).height(400).markers(markers).class("docs-map"),
                    el("div").attr("style", "display:flex;align-items:center;gap:12px").child((
                        Button::new(Icon::PLAY).variant(ButtonVariant::Outline).size(ButtonSize::Icon).attr("aria-label", "Play through the years").attr("data-docs-play", true),
                        Slider::new().min(1950).max(1994).value(year).show_value(true).attr("aria-label", "Show records up to year").attr("style", "flex:1"),
                        el("template").child(Icon::PAUSE),
                    )),
                )),
                el("div").attr("style", "display:grid;grid-template-columns:minmax(0, 1fr);gap:20px").child((
                    Stat::new(shown, format!("Records up to {year}")).description(format!("In {} {}", by_place.len(), if by_place.len() == 1 { "place" } else { "places" })),
                    BarList::new("Records by place", by_place.iter().map(|(name, list)| (*name, list.len() as f64))).limit(6),
                )),
            )),
            records_json(),
        ))
        .render()
}
