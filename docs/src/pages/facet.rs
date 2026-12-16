use crate::site::*;
use crate::sample::{PLACES, RECORDS, RECORD_TYPES, YEARS};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Facets", "The filter sidebar of a search page: collapsible groups of options with result counts.")
        .components(&["FacetGroup", "FacetList", "FacetOption"])
        .demo("sidebar", "A filter sidebar", "Checkboxes for any number of values, a search box and “Show all” for long lists, a range slider for years, radios for a single choice.", sidebar)
        .demo("links", "Filters as links", "Each filter can be a URL. Give `href` a function from an option to its address and the options become links; the current ones are marked with aria-current.", links)
        .usage(&[
            "Show counts so people do not filter down to nothing.",
            "On phones, put the sidebar in a Sheet or Drawer opened by a “Filters” button.",
            "Echo active filters above the results as removable Chips.",
        ])
        .a11y(&[
            "Each group is a native <details>, so it works before JavaScript loads and its options are found by in-page search.",
            "The options are a fieldset named after the group; counts are read after each label.",
            "The number of active filters is shown as a badge and spoken as “2 selected”.",
        ])
}

fn sidebar() -> Markup {
    // In a real page this sits in a form: give each list a `name` and the choices post with it. The count beside
    // each title and the "Clear" buttons follow the boxes as they are ticked.
    let of_type = |kind: &str| RECORDS.iter().filter(|r| r.kind == kind).count() as f64;
    let of_place = |place: &str| RECORDS.iter().filter(|r| r.place == place).count() as f64;
    el("div")
        .style("max-width", "300px")
        .child((
            FacetGroup::new("Type", FacetList::new("Type", RECORD_TYPES.iter().map(|t| FacetOption::new(*t, *t).count(of_type(t)))).value(["Photograph"])).active_count(1).clearable(true),
            FacetGroup::new("Place", FacetList::new("Place", PLACES.iter().map(|p| FacetOption::new(p.name, p.name).count(of_place(p.name)))).searchable(true).limit(5)).clearable(true),
            FacetGroup::new("Years", RangeSlider::new("Years").min(1950).max(1994).value(1950, 1994).histogram(YEARS.iter().map(|y| y.1)).show_values(true)).clearable(true),
            FacetGroup::new("Access", FacetList::new("Access", [FacetOption::new("open", "Open access").count(11), FacetOption::new("members", "Members").count(5)]).single(true)).closed(true),
        ))
        .render()
}

fn links() -> Markup {
    // Each filter is a link, so the page works without the script and every state has its own address.
    el("div")
        .style("max-width", "300px")
        .child(
            FacetList::new("Type", RECORD_TYPES.iter().map(|t| FacetOption::new(*t, *t).count(RECORDS.iter().filter(|r| r.kind == *t).count() as f64)))
                .value(["Document"])
                .href(|value, selected| format!("./facet.html#{}", if selected { String::new() } else { value.to_lowercase() })),
        )
        .render()
}
