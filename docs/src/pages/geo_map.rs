use crate::site::*;
use logosid_ui::geo::{parse_geojson, GeoFeature};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Region map", "Colours regions by a number (a choropleth), drawn straight from GeoJSON with no tiles and no map library.")
        .components(&["GeoMap"])
        .demo("choropleth", "A choropleth in a chart frame", "The colour runs from light to dark on one hue, in rounded steps. The frame adds the table of the same numbers.", choropleth)
        .demo("selectable", "Selectable regions, custom thresholds", "Give `thresholds` to set the class boundaries yourself, and turn on `selectable` to let people choose a region. With a `name`, the choice is sent with a form.", selectable)
        .usage(&[
            "Map rates, not raw counts, when regions differ in size or population; otherwise the map mostly shows where people live.",
            "Large regions dominate the picture. Pair the map with a ranked BarList so small regions are not lost.",
            "Regions without data are drawn grey and labelled “No data”. Never colour them as zero.",
            "`geo::parse_geojson` reads a GeoJSON FeatureCollection into the features the map takes. Simplify the shapes first; a regional map rarely needs more than a few thousand points.",
        ])
        .a11y(&[
            "The map is one tab stop. The arrow keys move to the neighbouring region in that direction, and its name and value are announced.",
            "Light steps of the ramp do not reach 3 to 1 against the page, so regions are separated by outlines and the value is always available as text: in the tooltip, in the announcement, and in the table you provide.",
            "The colour scale has a legend with its boundaries written out.",
        ])
        .keyboard(&[("↑ / ↓ / ← / →", "Moves to the nearest region in that direction"), ("Enter / Space", "Selects the region, when regions are selectable"), ("Escape", "Hides the tooltip")])
}

/// Simplified country outlines from Natural Earth, as GeoJSON.
fn features() -> Vec<GeoFeature> {
    parse_geojson(include_str!("../../data/southeast-asia.json")).expect("the sample shapes are GeoJSON")
}

/// Invented figures, keyed by the ISO numeric code that is each feature's id.
const LIBRARIES: [(&str, u32); 10] = [("104", 22), ("116", 31), ("360", 412), ("458", 138), ("598", 14), ("608", 174), ("626", 9), ("702", 18), ("704", 121), ("764", 96)];

fn choropleth() -> Markup {
    let features = features();
    let mut table = ChartTableData::new(["Country", "Libraries"]);
    for (id, n) in LIBRARIES {
        let name = features.iter().find(|f| f.id.as_deref() == Some(id)).and_then(|f| f.name.clone()).unwrap_or_default();
        table = table.row(name, [n]);
    }
    ChartFrame::new("Partner libraries by country", GeoMap::new("Partner libraries by country", features).values(LIBRARIES).value_label("Libraries"))
        .description("Sample data. Countries without a figure are grey.")
        .table(table)
        .footer("Shapes: Natural Earth.")
        .render()
}

fn selectable() -> Markup {
    // A choice sends `lg:select` with the region's id; the page's own script prints it below. With `.name("country")`
    // the choice also travels with a form.
    col((
        GeoMap::new("Choose a country", features()).values(LIBRARIES).value_label("Libraries").thresholds([25, 100, 200]).selected("360").selectable(true),
        Text::new("Indonesia: 412 libraries").size(TextSize::Sm).tone(TextTone::Muted).attr("role", "status"),
    ))
    .render()
}
