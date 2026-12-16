use crate::sample::{cover, records_json, CoverRatio, Record, PLACES, RECORDS, RECORD_TYPES};
use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Search results", "A complete search page built from the library: a search box, facets with counts, active filters as chips, sortable results and pagination.")
        .demo_plain(
            "searchpage",
            "A working example",
            "Everything filters the sample records. Below 900 pixels the facets move into a drawer behind a Filters button that shows how many are active. This site has no server, so a script of the page does the filtering that a request would do on yours.",
            search_page,
        )
        .usage(&[
            "Keep the search box and the result count at the top, and update the count as filters change.",
            "Show each active filter as a removable chip above the results, with one “Clear all”.",
            "Counts beside facet options should say what choosing the option would give, so nobody filters down to nothing.",
            "Make every filter and page a URL (`FacetList::href`, `Chip::remove_href`, `Pagination::href`), so results can be shared and bookmarked, and the page works before any script has loaded.",
        ])
        .a11y(&[
            "The form has role search; filters and results are labelled regions, so screen-reader users can jump between them.",
            "The result count is a status region: it is announced whenever the results change.",
            "Result titles are headings, which makes the list quick to scan with a screen reader.",
        ])
}

const PAGE: usize = 4;

fn result(index: usize, r: &Record) -> Item {
    let access = if r.access == "Members" { Badge::new("Members").variant(BadgeVariant::Neutral) } else { Badge::new("Open access").variant(BadgeVariant::Success) };
    Item::new(Highlight::new(r.title, "").attr("data-docs-mark", "title"))
        .tag("li")
        .title_level(3)
        .href("./pattern-record.html")
        .media(el("img").attr("src", cover(r.title, index, CoverRatio::Cover)).attr("alt", ""))
        .eyebrow(r.kind)
        .meta(format!("{}, {}, {}", r.creator, r.place, r.year))
        .description(Highlight::new(r.excerpt, "").attr("data-docs-mark", "excerpt"))
        .clamp(2)
        .tags(access.size(BadgeSize::Sm))
        // The first page is shown; the page's script shows and hides the rest.
        .attr("data-docs-record", r.id)
        .attr("hidden", index >= PAGE)
        .attr("data-lg-kept", index >= PAGE)
}

fn search_page() -> Markup {
    let count = |matches: &dyn Fn(&Record) -> bool| RECORDS.iter().filter(|r| matches(r)).count() as f64;
    let filters = (
        FacetGroup::new("Type", FacetList::new("Type", RECORD_TYPES.iter().map(|t| FacetOption::new(*t, *t).count(count(&|r| r.kind == *t))))).clearable(true),
        FacetGroup::new("Place", FacetList::new("Place", PLACES.iter().map(|p| FacetOption::new(p.name, p.name).count(count(&|r| r.place == p.name)))).searchable(true).limit(5)).clearable(true),
        FacetGroup::new("Years", RangeSlider::new("Years").min(1950).max(1994).value(1950, 1994).show_values(true)),
    );
    let filters_button = Button::new((Icon::FILTER.size(16), "Filters", Badge::new("0").size(BadgeSize::Sm).attr("hidden", true))).variant(ButtonVariant::Outline).size(ButtonSize::Sm);
    let chip = Chip::new("").size(ToggleSize::Sm).removable(true).remove_label("Remove filter");
    el("div")
        .attr("style", "padding:clamp(16px, 3vw, 28px);display:grid;grid-template-columns:minmax(0, 1fr);gap:20px")
        .attr("data-docs-search-page", true)
        .child((
            el("form").attr("role", "search").attr("style", "display:flex;gap:8px").child((
                SearchInput::new().size(ControlSize::Lg).aria_label("Search the archive").placeholder("Search the archive").attr("style", "flex:1"),
                Button::new("Search").kind(ButtonType::Submit).size(ButtonSize::Lg),
            )),
            // One column on narrow screens, where the filters wait in a drawer; two from 900 pixels.
            el("div").class("docs-split docs-split--start").attr("style", "--docs-side:240px;gap:32px").child((
                el("aside").attr("aria-label", "Filters").class("docs-wide").child(filters),
                el("section").attr("aria-label", "Results").attr("style", "min-width:0;display:grid;grid-template-columns:minmax(0, 1fr);gap:12px").child((
                    el("div").attr("style", "display:flex;flex-wrap:wrap;align-items:center;gap:12px").child((
                        el("p").attr("role", "status").attr("style", "margin:0;margin-right:auto;font-weight:600").child(format!("{} records", RECORDS.len())),
                        // The page's script moves the filters in here while the screen is narrow.
                        el("div").class("docs-narrow").child(Drawer::new("Filters").trigger(filters_button).child(el("div").attr("data-docs-filters", true))),
                        NativeSelect::new([("relevance", "Most relevant"), ("newest", "Newest first"), ("oldest", "Oldest first")]).size(ControlSize::Sm).attr("aria-label", "Sort by").value("relevance").attr("style", "width:auto"),
                    )),
                    el("div").class("docs-chips").attr("hidden", true).attr("data-lg-kept", true).child((
                        el("template").child(chip),
                        Button::new("Clear all").variant(ButtonVariant::Link).size(ButtonSize::Sm),
                    )),
                    Empty::new("No records match these filters")
                        .icon(Icon::SEARCH)
                        .description("Try fewer words or remove a filter.")
                        .actions(Button::new("Start again").variant(ButtonVariant::Outline))
                        .attr("hidden", true)
                        .attr("data-lg-kept", true),
                    ItemGroup::new(fragment(RECORDS.iter().enumerate().map(|(i, r)| result(i, r)))).divided(true),
                    Pagination::new(1, RECORDS.len().div_ceil(PAGE) as u32),
                )),
            )),
            records_json(),
        ))
        .render()
}
