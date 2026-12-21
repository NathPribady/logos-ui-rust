use crate::site::*;
use crate::sample::{PLACES, RECORDS};
use logosid_ui::geo::parse_geojson;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Map", "A pannable, zoomable map with markers, popups, bulk points and lines, at a fraction of the weight of a map library.")
        .components(&["Map", "MapMarker", "MapPoints", "MapPoint", "MapBubbles", "MapBubble", "MapLines", "MapLine", "MapAreas", "MapArea"])
        .demo("markers", "Markers with popups", "Each marker is a button. Its popup takes focus, closes with Escape, and the map slides so it is fully in view.", markers)
        .demo("points", "Hundreds of points", "MapPoints draws all dots as a few SVG paths, so thousands stay smooth. Hover for a label, click to select.", points)
        .demo("bubbles", "Circles sized by a number", "MapBubbles scales each circle's area to its value and draws the large ones first, so small ones stay on top. Pair it with the same figures as a list.", bubbles)
        .demo("lines", "Lines and dot markers", "Curved lines suit connections between places; straight ones suit routes.", lines)
        .demo("areas", "Outlines instead of tiles", "With `no_tiles` the map loads nothing from outside: MapAreas draws the land from your own GeoJSON, and the layers sit on top. A layer named with `id` can be refilled from script with `setLayer`.", areas)
        .demo("controlled", "Moving the map from outside", "`LogosUI.map(element)` gives `flyTo`, `fitBounds`, `getView` and `setMarkers` to your own script.", controlled)
        .usage(&[
            "By default the map does not steal the page scroll: zooming needs Ctrl or ⌘ with the wheel, or two fingers on touch screens, and a hint says so. Use `MapGestures::Greedy` only when the map fills the screen.",
            "Give the same records as a list or table next to the map. A map is a poor way to find one item, and bulk points cannot be reached from the keyboard.",
            "Markers pile up when zoomed out. Past a few dozen places, switch to MapPoints or group them by region.",
            "With `no_tiles` and MapAreas the map needs no tile provider, works offline and passes a strict Content-Security-Policy. Simplify the shapes first; a regional map rarely needs more than a few thousand points.",
            "On dark themes the tiles are inverted and muted with a CSS filter, so the data stays the brightest thing on the map.",
        ])
        .a11y(&[
            "The map is a named region with one tab stop and a description of its keys; markers follow in the tab order.",
            "Tabbing to a marker that is outside the view brings it to the centre.",
            "Zoom and reset are real buttons with names, 44 pixels on touch screens.",
            "Circles you can press are buttons named by their label, and answer on at least 24 pixels however small they are drawn. Circles without an action are hidden from screen readers, so give their numbers as a list.",
            "Map tiles are images of text and cannot be made accessible: anything that matters must also be in your markers, labels or the accompanying list.",
        ])
        .keyboard(&[("↑ / ↓ / ← / →", "Moves the map"), ("+ / −", "Zooms in or out"), ("0", "Returns to the starting view"), ("Tab", "Moves to the next marker or control"), ("Enter / Space", "Opens a marker's popup"), ("Escape", "Closes the popup")])
        .body(guide)
}

fn markers() -> Markup {
    let places = PLACES.iter().filter(|p| !["Bandung", "Semarang", "Yogyakarta", "Denpasar"].contains(&p.name));
    Map::new("Cities with a reading room (sample data)")
        .bounds(95.0, -11.0, 141.0, 6.0)
        .height(380)
        .markers(places.map(|p| {
            let found = match RECORDS.iter().filter(|r| r.place == p.name).count() {
                0 => "No sample records. ".to_string(),
                1 => "1 sample record. ".to_string(),
                n => format!("{n} sample records. "),
            };
            MapMarker::new(p.position.0, p.position.1, p.name).popup((found, Link::new("./map.html", "Open the list")))
        }))
        .render()
}

/// 600 invented points scattered around the sample cities.
fn cloud() -> impl Iterator<Item = MapPoint> {
    PLACES.iter().enumerate().flat_map(|(i, p)| {
        (0..38).map(move |k| {
            let angle = f64::from(k) * 2.399963;
            let radius = 0.08 * f64::from(k + 1).sqrt() * (1.0 + (i % 3) as f64 * 0.3);
            let point = MapPoint::new(p.position.0 + angle.cos() * radius, p.position.1 + angle.sin() * radius * 0.8).label(format!("{}, record {}", p.name, k + 1));
            if k % 4 == 0 {
                point.color("var(--lg-chart-2)")
            } else {
                point
            }
        })
    })
}

fn points() -> Markup {
    // A press on a dot sends `lg:point` with its index and label; the page's own script prints the label.
    col((
        Map::new("Where the sample records were made").center(110.4, -7.2).zoom(7).height(380).points(MapPoints::new(cloud()).radius(4).opacity(0.85).clickable(true)),
        row((
            Legend::new([LegendItem::new("Documents").shape(LegendShape::Dot).color("var(--lg-chart-1)"), LegendItem::new("Photographs").shape(LegendShape::Dot).color("var(--lg-chart-2)")]),
            Text::new("Click a dot").tag("span").size(TextSize::Sm).tone(TextTone::Muted).attr("role", "status"),
        )),
    ))
    .render()
}

/// Invented counts. Neighbouring cities get smaller numbers, so the circles overlap only a little.
const COUNTS: [(&str, u32); 9] = [("Jakarta", 196), ("Makassar", 184), ("Medan", 159), ("Surabaya", 142), ("Palembang", 88), ("Denpasar", 71), ("Yogyakarta", 61), ("Padang", 47), ("Pontianak", 35)];

fn bubbles() -> Markup {
    let by_place: Vec<(&str, (f64, f64), u32)> = PLACES.iter().filter_map(|p| COUNTS.iter().find(|(name, _)| *name == p.name).map(|(_, n)| (p.name, p.position, *n))).collect();
    // A press on a circle sends `lg:bubble`; the page's own script prints the place.
    Grid::new((
        Map::new("Records by place").bounds(97.0, -10.0, 121.0, 5.0).height(360).bubbles(
            MapBubbles::new(by_place.iter().map(|(name, position, n)| MapBubble::new(position.0, position.1, *n).label(format!("{name}: {n} records")))).max_radius(24).show_values(true).clickable(true),
        ),
        col_with(
            12,
            None,
            (
                BarList::new("Records by place", by_place.iter().map(|(name, _, n)| (*name, *n))).limit(6),
                Text::new("Press a circle to choose a place").size(TextSize::Sm).tone(TextTone::Muted).attr("role", "status"),
            ),
        ),
    ))
    .min("260px")
    .gap(4)
    .render()
}

fn lines() -> Markup {
    let hub = &PLACES[0];
    let others = &PLACES[5..16];
    Map::new("Letters sent from Jakarta (sample data)")
        .bounds(95.0, -11.0, 141.0, 6.0)
        .height(360)
        .lines(MapLines::new(others.iter().map(|p| MapLine::new([hub.position, p.position]))).curved(true))
        .markers(others.iter().map(|p| MapMarker::new(p.position.0, p.position.1, p.name).variant(MapMarkerVariant::Dot).color("var(--lg-chart-2)")))
        .marker(MapMarker::new(hub.position.0, hub.position.1, hub.name))
        .render()
}

fn areas() -> Markup {
    let countries = parse_geojson(include_str!("../../data/southeast-asia.json")).expect("the sample shapes are GeoJSON");
    // A press on a country sends `lg:area`; the page's own script prints its name.
    col((
        Map::new("Sample records over country outlines, no tiles")
            .bounds(95.0, -11.0, 141.0, 6.0)
            .height(380)
            .no_tiles(true)
            .max_zoom(9)
            .areas(MapAreas::from_features(&countries).clickable(true))
            .points(MapPoints::new(cloud()).radius(3).opacity(0.85).id("records")),
        Text::new("Click a country").tag("span").size(TextSize::Sm).tone(TextTone::Muted).attr("role", "status"),
    ))
    .render()
}

fn controlled() -> Markup {
    // From your own script: (await LogosUI.map(element)).flyTo({ center: [longitude, latitude], zoom: 9 }), and
    // .fitBounds([[west, south], [east, north]]). The map reports its view with `lg:view`.
    col((
        row_with(
            "center",
            8,
            (
                fragment(PLACES[..4].iter().map(|p| Button::new(p.name).size(ButtonSize::Sm).variant(ButtonVariant::Outline).attr("data-docs-fly", format!("{},{}", p.position.0, p.position.1)))),
                Button::new("Show all").size(ButtonSize::Sm).variant(ButtonVariant::Ghost).attr("data-docs-fit", "95,-11,141,6"),
            ),
        ),
        Map::new("A map moved by buttons").height(320),
        Text::new("").size(TextSize::Sm).tone(TextTone::Muted),
    ))
    .render()
}

fn guide() -> Markup {
    el("div")
        .class("docs-guide")
        .child(el("p").child((
            "The map draws standard web-map tiles and positions your markers itself, with no map library behind it. By default the tiles come from OpenStreetMap's public servers, which are meant for light use: for a production site, pass ",
            Code::new("tile_url"),
            " and ",
            Code::new("attribution"),
            " for your own tile provider. Whatever the source, the attribution must stay visible.",
        )))
        .render()
}
