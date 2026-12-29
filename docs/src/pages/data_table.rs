use crate::site::*;
use crate::sample::{Record, RECORDS, RECORD_TYPES};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Data table", "A table that sorts, searches, pages and selects by itself. Give it columns and rows; switch to manual mode when your server does the work.")
        .components(&["DataTable", "DataTableColumn", "DataTableRow", "DataTableCell"])
        .demo("full", "Sorting, search, paging and selection", "Click a header to sort (ascending, descending, then back to the original order). The search matches every column, ignoring case and accents.", full)
        .demo("simple", "Just sorting", "", simple)
        .usage(&[
            "Keep to the columns people compare. Details belong on the record's own page.",
            "For server-side data, set `manual` and `row_count`. Give `sort_href`, `page_href` and `search_name`, and sorting and paging are links and the search box is a field of your form: no script is involved. Without them the table tells your script what was asked for, with `lg:sort`, `lg:page` and `lg:query`.",
            "Turn on `stack` for tables that must work on phones; otherwise the table scrolls sideways. A stacked table has no header row to press, so on narrow screens a “Sort by” control appears above the rows.",
        ])
        .a11y(&[
            "Built on Table: real markup, a caption, scoped headers and aria-sort.",
            "The range line (“1–5 of 16”) is a live region, so sorting, searching and paging are announced.",
            "Row checkboxes are named after their row (“Select row: Harbour census”); the header checkbox shows a mixed state when some rows are selected.",
            "Sorting uses the browser's collation for the current locale, with numbers in natural order.",
        ])
}

fn columns() -> Vec<DataTableColumn> {
    vec![
        DataTableColumn::new("title", "Title").sortable(true),
        DataTableColumn::new("type", "Type").sortable(true),
        DataTableColumn::new("place", "Place").sortable(true),
        DataTableColumn::new("year", "Year").sortable(true).numeric(true),
        DataTableColumn::new("pages", "Pages").sortable(true).numeric(true),
        DataTableColumn::new("access", "Access"),
    ]
}

/// One cell per column. Text and numbers become cells by themselves; a year is printed without separators and
/// sorted as a number; the badge is sorted and filtered by its text.
fn row(r: &Record) -> DataTableRow {
    let access = Badge::new(r.access).size(BadgeSize::Sm).variant(if r.access == "Open" { BadgeVariant::Success } else { BadgeVariant::Neutral });
    DataTableRow::new(r.id).cell(r.title).cell(r.kind).cell(r.place).cell(DataTableCell::new(r.year).number(r.year)).cell(r.pages).cell(DataTableCell::new(access))
}

fn full() -> Markup {
    // Every row is in the page; the script sorts, searches and pages them. The select in the toolbar filters the
    // "type" column through its `data-lg-filter` attribute, with no script of your own.
    let types = NativeSelect::new(RECORD_TYPES.iter().map(|t| (*t, *t))).placeholder("All types").value("").attr("aria-label", "Type").attr("style", "width:auto").attr("data-lg-filter", "type");
    DataTable::new("Sample records", columns())
        .rows(RECORDS.iter().map(row))
        .searchable(true)
        .search_placeholder("Search records")
        .toolbar(types)
        .sort("year", Sort::Ascending)
        .page_size(5)
        .page_size_options([5, 10, 20])
        .selectable(true)
        // A press sends `lg:action` with the selected ids; the page's own script answers with a toast.
        .bulk_actions(Button::new("Add to list").size(ButtonSize::Sm).variant(ButtonVariant::Outline))
        .stack(true)
        .render()
}

fn simple() -> Markup {
    DataTable::new("Sample records, compact", columns().into_iter().take(4)).rows(RECORDS[..6].iter().map(row)).density(TableDensity::Compact).striped(true).render()
}
