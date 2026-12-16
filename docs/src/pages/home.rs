use crate::nav::{href, NAV};
use crate::sample::{place_of, records_json, Record, RECORDS, RECORD_TYPES};
use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Overview", "A lightweight and accessible Rust component library. Designed for Logos ID websites and mobile apps.").full(home)
}

const FIRST: i32 = 1950;
const LAST: i32 = 1994;

/// A small archive browser built only from library components: search, type filters, a year range with a
/// histogram, a result list and a map that stay in step. All records are sample data. The server writes the
/// unfiltered state; this site has no server to ask for the next one, so a script of the page filters it.
fn explorer() -> El {
    let records = |n: usize| format!("{n} {}", if n == 1 { "record" } else { "records" });
    let mut by_place: Vec<(&str, Vec<&Record>)> = Vec::new();
    for r in RECORDS {
        match by_place.iter_mut().find(|(name, _)| *name == r.place) {
            Some((_, list)) => list.push(r),
            None => by_place.push((r.place, vec![r])),
        }
    }
    // Records per five-year bin, for the bars above the year slider.
    let bins = (0..(LAST - FIRST + 1) / 5).map(|i| RECORDS.iter().filter(|r| r.year >= FIRST + i * 5 && r.year < FIRST + (i + 1) * 5).count() as f64);
    let markers = by_place.iter().map(|(name, list)| {
        let at = place_of(name).position;
        MapMarker::new(at.0, at.1, format!("{name}: {}", records(list.len()))).popup(fragment(list.iter().map(|r| el("div").child(format!("{}, {}", r.title, r.year)))))
    });
    let row = |r: &Record| {
        Item::new(Highlight::new(r.title, "").attr("data-docs-mark", "title"))
            .tag("li")
            .size(ItemSize::Sm)
            .class("explorer__item")
            .attr("data-current", "false")
            .attr("data-docs-record", r.id)
            .meta(format!("{}, {}, {}", r.kind, r.place, r.year))
            .tags((r.access == "Members").then(|| Badge::new("Members").variant(BadgeVariant::Neutral).size(BadgeSize::Sm)))
            .actions(Button::new(Icon::MAP_PIN.size(16)).variant(ButtonVariant::Ghost).size(ButtonSize::IconSm).attr("aria-label", format!("Show {} on the map", r.place)).attr("aria-pressed", "false"))
    };
    el("div").class("explorer").child((
        el("div").class("explorer__bar").child((
            SearchInput::new().aria_label("Search the sample archive").placeholder("Search titles, places, creators"),
            ToggleGroup::new("Record type", RECORD_TYPES.iter().map(|t| (*t, format!("{t}s")))).variant(SegmentedVariant::Pills).size(ToggleSize::Sm),
        )),
        el("div").class("explorer__body").child((
            el("div").class("explorer__map").child((
                Map::new("Places of the records found").bounds(95.0, -11.0, 141.0, 6.0).height(340).markers(markers),
                RangeSlider::new("Years").min(FIRST).max(LAST).value(FIRST, LAST).histogram(bins).show_values(true),
            )),
            el("div").class("explorer__list").child((
                el("p").class("explorer__count").attr("role", "status").child(format!("{0} of {0} records", RECORDS.len())),
                Empty::new("No records match")
                    .plain(true)
                    .icon(Icon::SEARCH)
                    .description("Try a wider range of years or fewer filters.")
                    .actions(Button::new("Clear filters").variant(ButtonVariant::Outline).size(ButtonSize::Sm))
                    .attr("hidden", true),
                ItemGroup::new(fragment(RECORDS.iter().map(row))).divided(true).class("explorer__results").attr("tabindex", "0").attr("aria-label", "Records found"),
            )),
        )),
        records_json(),
    ))
}

fn home() -> Markup {
    let sizes = include_str!("../../data/sizes.json");
    let size = |file: &str| sizes.lines().find_map(|line| line.trim().strip_prefix(&format!("\"{file}\": "))?.trim_end_matches(',').parse::<f64>().ok()).unwrap_or(0.0);
    let script = ((size("logos-ui.js") + size("logos-ui-core.js")) / 1024.0).round();
    let principle = |title: &str, text: String| el("div").child((el("h3").child(title), el("p").child(text)));
    el("div")
        .class("home")
        .child((
            el("div").class("home__hero").child((
                el("h1").child("Logos UI"),
                el("p").child("A lightweight and accessible Rust component library. Designed for Logos ID websites and mobile apps."),
                el("div").class("home__actions").child((
                    Button::new("Get started").href(href("installation")).size(ButtonSize::Lg),
                    Button::new("Browse components").href(href("button")).size(ButtonSize::Lg).variant(ButtonVariant::Outline),
                )),
                Snippet::new("cargo add logosid-ui").prefix("$"),
            )),
            el("figure").class("home__figure").child((
                explorer(),
                el("figcaption").child("A working example made only of library components: search, filters, a map and a year range that stay in step. The records are sample data."),
            )),
            el("h2").attr("id", "contents").child("Contents"),
            el("nav").attr("aria-labelledby", "contents").class("home__contents").children(
                NAV.iter().skip(1).map(|group| el("section").child((el("h3").child(group.label), el("ul").children(group.pages.iter().map(|p| el("li").child(el("a").attr("href", href(p.slug)).child(p.title))))))),
            ),
            el("h2").child("How it is built"),
            el("div").class("home__principles").child((
                principle(
                    "Light by construction",
                    format!("The crate has no dependencies, and no framework is sent to the browser. The server writes finished HTML; one stylesheet and about {script} kB of script do the rest, and the code for maps, charts and date pickers is fetched only by the pages that show them."),
                ),
                principle(
                    "Accessible by default",
                    "Built to WCAG 2.2 AA: checked contrast in light and dark, visible focus, keyboard patterns from the WAI-ARIA Authoring Practices, 44 pixel targets on touch screens, reduced motion honoured, and every built-in label translatable. Headings, labels and links are in the page before any script runs.".to_string(),
                ),
                principle(
                    "One design for every stack",
                    "The markup, the class names and the stylesheet are those of the React library, compared example by example when this site is built. A site can move from React to Rust one page at a time and look the same throughout.".to_string(),
                ),
            )),
        ))
        .render()
}
