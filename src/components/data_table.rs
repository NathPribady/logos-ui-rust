use super::checkbox::Checkbox;
use super::input::{ControlSize, NativeSelect};
use super::inputs::SearchInput;
use super::navigation::Pagination;
use super::table::{Sort, TBody, THead, Table, TableDensity, TD, TH};
use crate::dates::Date;
use crate::html::{el, num, Length, Markup, Render};
use crate::locale::{self, fill, t};
use crate::macros::component;
use std::cmp::Ordering;

/// The text inside markup: tags dropped, entities read back.
fn plain_text(markup: &Markup) -> String {
    let mut text = String::new();
    let mut inside = false;
    for ch in markup.as_str().chars() {
        match ch {
            '<' => inside = true,
            '>' if inside => inside = false,
            _ if !inside => text.push(ch),
            _ => {}
        }
    }
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&amp;", "&").trim().to_string()
}

/// One column of a [`DataTable`].
#[derive(Clone, Debug)]
pub struct DataTableColumn {
    key: String,
    header: String,
    sortable: bool,
    numeric: bool,
    width: Option<Length>,
    searchable: bool,
}

impl DataTableColumn {
    /// A column with a key that is unique in the table, and its heading.
    pub fn new(key: impl Into<String>, header: impl Into<String>) -> Self {
        DataTableColumn { key: key.into(), header: header.into(), sortable: false, numeric: false, width: None, searchable: true }
    }
    /// Lets people sort by this column.
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }
    /// Right-aligns the column, with tabular figures.
    pub fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }
    /// DataTableColumn width: a number of pixels or any CSS length.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = Some(width.into());
        self
    }
    /// Set to false to leave this column out of the search.
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }
}

/// What a cell is sorted by.
#[derive(Clone, Debug, PartialEq)]
enum SortValue {
    Text(String),
    Number(f64),
}

/// One cell of a [`DataTable`]: what it shows, and the value it is sorted and filtered by.
///
/// Text, numbers and dates convert into cells by themselves: numbers and dates are written the way the
/// locale writes them and sorted by their value. Use [`DataTableCell::new`] for anything else, such as a badge.
#[derive(Clone, Debug)]
pub struct DataTableCell {
    content: Markup,
    value: Option<SortValue>,
}

impl DataTableCell {
    /// A cell with custom content. It is sorted by its text unless [`value`](DataTableCell::value) or
    /// [`number`](DataTableCell::number) says otherwise.
    pub fn new(content: impl Render) -> Self {
        DataTableCell { content: content.render(), value: None }
    }
    /// The text this cell is sorted and filtered by, when it differs from what the cell shows.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(SortValue::Text(value.into()));
        self
    }
    /// The number this cell is sorted by: for a year printed without separators, a price with its currency.
    pub fn number(mut self, value: impl Into<f64>) -> Self {
        self.value = Some(SortValue::Number(value.into()));
        self
    }
    /// What the cell shows, as plain text.
    fn text(&self) -> String {
        plain_text(&self.content)
    }
    fn sort_value(&self) -> SortValue {
        self.value.clone().unwrap_or_else(|| SortValue::Text(self.text()))
    }
}

impl From<&str> for DataTableCell {
    fn from(text: &str) -> Self {
        DataTableCell::new(text)
    }
}
impl From<String> for DataTableCell {
    fn from(text: String) -> Self {
        DataTableCell::new(text)
    }
}
impl From<Markup> for DataTableCell {
    fn from(content: Markup) -> Self {
        DataTableCell { content, value: None }
    }
}
impl From<Date> for DataTableCell {
    /// Written as the locale writes short dates, sorted by the date itself.
    fn from(date: Date) -> Self {
        DataTableCell::new(locale::current().date_input(date)).value(date.to_string())
    }
}
impl<T: Into<DataTableCell>> From<Option<T>> for DataTableCell {
    /// `None` is an empty cell; empty cells sort last.
    fn from(value: Option<T>) -> Self {
        value.map(Into::into).unwrap_or(DataTableCell { content: Markup::default(), value: None })
    }
}
macro_rules! number_cells {
    ($($t:ty)*) => {$(
        impl From<$t> for DataTableCell {
            /// Written with the locale's separators, sorted by the number itself.
            fn from(n: $t) -> Self {
                DataTableCell::new(locale::current().number(n as f64)).number(n as f64)
            }
        }
    )*};
}
number_cells!(i32 i64 u32 u64 usize f64);

/// One row of a [`DataTable`].
#[derive(Clone, Debug)]
pub struct DataTableRow {
    id: String,
    cells: Vec<DataTableCell>,
}

impl DataTableRow {
    /// A row with a stable id, used for selection. Add one cell per column, in the order of the columns.
    pub fn new(id: impl Into<String>) -> Self {
        DataTableRow { id: id.into(), cells: Vec::new() }
    }
    /// Adds the next cell.
    pub fn cell(mut self, cell: impl Into<DataTableCell>) -> Self {
        self.cells.push(cell.into());
        self
    }
}

/// Orders text the way people expect: without regard to case, and with runs of digits compared as numbers.
fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().flat_map(char::to_lowercase).peekable(), b.chars().flat_map(char::to_lowercase).peekable());
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => {
                let run = |it: &mut std::iter::Peekable<_>| {
                    let mut n = 0u128;
                    while let Some(digit) = it.peek().and_then(|ch: &char| ch.to_digit(10)) {
                        n = n.saturating_mul(10).saturating_add(digit as u128);
                        it.next();
                    }
                    n
                };
                match run(&mut x).cmp(&run(&mut y)) {
                    Ordering::Equal => {}
                    other => return other,
                }
            }
            (Some(c), Some(d)) => {
                if c != d {
                    return c.cmp(&d);
                }
                x.next();
                y.next();
            }
        }
    }
}

fn compare(a: &SortValue, b: &SortValue) -> Ordering {
    match (a, b) {
        (SortValue::Number(x), SortValue::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (SortValue::Text(x), SortValue::Text(y)) => natural_cmp(x, y),
        (SortValue::Number(x), SortValue::Text(y)) => natural_cmp(&num(*x), y),
        (SortValue::Text(x), SortValue::Number(y)) => natural_cmp(x, &num(*y)),
    }
}

component! {
    /// A table with sorting, search, pagination and row selection built in. Needs the script.
    ///
    /// Write every row into the page and the script sorts, filters and pages them in the browser; the sort
    /// state is exposed with `aria-sort`, result counts are announced, and on phones the rows can stack into
    /// cards. For data too large for that, use `manual`: your server sorts, filters and pages, and the table
    /// reports what was asked for (`lg:sort`, `lg:page`, `lg:select`), or links to it with `sort_href` and
    /// `page_href`.
    pub struct DataTable() {
        /// Describes the table. It names the table for assistive technology.
        caption: String,
        /// Shows the caption above the table instead of keeping it for screen readers only.
        caption_visible: bool,
        /// The columns, in order.
        columns: Vec<DataTableColumn>,
        /// The data, one row per record.
        rows: Vec<DataTableRow>,
        /// Key of the column that identifies a row; written as its row header. Defaults to the first column.
        row_header: Option<String>,
        /// Shows a search box that filters rows.
        searchable: bool,
        /// Placeholder of the search box.
        search_placeholder: Option<String>,
        /// The text in the search box to begin with.
        query: String,
        /// Names the search box, so a form around the table sends what was typed: the way to search on the server.
        search_name: Option<String>,
        /// Rows per page. Leave out to show every row.
        page_size: Option<u32>,
        /// Offers a rows-per-page choice.
        page_size_options: Vec<u32>,
        /// The page on screen, starting at 1.
        page: u32 = 1,
        /// Adds a checkbox column.
        selectable: bool,
        /// Ids of the rows selected to begin with.
        selected: Vec<String>,
        /// Gives the row checkboxes this name and the row's id as value, so the selection posts with a form.
        select_name: Option<String>,
        /// Buttons shown while rows are selected, such as Export or Delete. A press sends `lg:action` with
        /// the selected ids and the button's `value`.
        bulk_actions: Markup,
        /// Extra filters shown beside the search box. A control with `data-lg-filter="<column key>"` filters
        /// the rows to those whose value in that column equals its own.
        toolbar: Markup,
        /// Shown instead of rows when nothing matches.
        empty: Markup,
        /// Marks the table busy while rows are being fetched, and says "Loading" instead of "No results".
        loading: bool,
        /// The rows are already sorted, filtered and paged by your server. The table then only reports what is
        /// asked for: `lg:sort`, `lg:page`, `lg:size`, `lg:query` and `lg:select`. Give `row_count` for the total,
        /// and `sort_href`, `page_href` and `search_name` to make sorting, paging and searching plain links and a
        /// plain form field that need no script.
        manual: bool,
        /// With `manual`: the number of rows on all pages together.
        row_count: Option<usize>,
        /// With `manual`: makes the sortable headings links. `{key}` and `{direction}` are replaced by the
        /// column and "ascending", "descending" or "none".
        sort_href: Option<String>,
        /// With `manual`: makes the page numbers links, with `{page}` where the number goes.
        page_href: Option<String>,
        /// Shades every other row.
        striped: bool,
        /// `Compact` tightens the rows.
        density: TableDensity = TableDensity::Default,
        /// Keeps the header row in view while the rows scroll (needs `max_height`).
        sticky_header: bool,
        /// Scrolls the rows beyond this height.
        max_height: Option<Length>,
        /// On phones, shows each row as a stacked card instead of scrolling sideways. Sorting then moves from the
        /// header row, which is hidden there, to a “Sort by” select above the rows.
        stack: bool,
        /// The narrowest the table may get before it scrolls sideways. Ignored while rows are stacked.
        min_width: Option<Length>,
        [sorted: Option<(String, Sort)> = None],
    }
}

impl DataTable {
    /// A table with its caption and columns. Add the rows with [`rows`](DataTable::rows).
    pub fn new(caption: impl Into<String>, columns: impl IntoIterator<Item = DataTableColumn>) -> Self {
        DataTable::default().caption(caption).columns(columns)
    }
    /// The sort to begin with: a column key and a direction.
    pub fn sort(mut self, key: impl Into<String>, direction: Sort) -> Self {
        self.sorted = (direction != Sort::None).then(|| (key.into(), direction));
        self
    }
}

impl Render for DataTable {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let header_key = self.row_header.as_deref().or(self.columns.first().map(|c| c.key.as_str()));
        let header_at = self.columns.iter().position(|c| Some(c.key.as_str()) == header_key);
        let column_of = |key: &str| self.columns.iter().position(|c| c.key == key);
        // Rows in the order they are shown, each with its place in the data.
        let mut order: Vec<(usize, &DataTableRow)> = self.rows.iter().enumerate().collect();
        let sort_at = self.sorted.as_ref().and_then(|(key, _)| column_of(key));
        if let (false, Some(at), Some((_, direction))) = (self.manual, sort_at, &self.sorted) {
            let value = |row: &DataTableRow| row.cells.get(at).map(DataTableCell::sort_value).filter(|v| *v != SortValue::Text(String::new()));
            order.sort_by(|a, b| match (value(a.1), value(b.1)) {
                // Empty values go last, either way.
                (None, None) => Ordering::Equal,
                (None, _) => Ordering::Greater,
                (_, None) => Ordering::Less,
                (Some(x), Some(y)) if *direction == Sort::Descending => compare(&y, &x),
                (Some(x), Some(y)) => compare(&x, &y),
            });
        }
        let total = if self.manual { self.row_count.unwrap_or(self.rows.len()) } else { self.rows.len() };
        let size = self.page_size.map(|s| s.max(1) as usize);
        let page_count = size.map_or(1, |s| total.div_ceil(s).max(1));
        let current = (self.page.max(1) as usize).min(page_count);
        let from = size.map_or(0, |s| (current - 1) * s);
        let on_page = |i: usize| self.manual || size.is_none_or(|s| i >= from && i < from + s);
        let page_ids: Vec<&str> = order.iter().enumerate().filter(|(i, _)| on_page(*i)).map(|(_, (_, row))| row.id.as_str()).collect();
        let picked = page_ids.iter().filter(|id| self.selected.iter().any(|s| s == *id)).count();
        let span = self.columns.len() + usize::from(self.selectable);
        // A column whose values are all numbers is sorted as numbers.
        let numbers = |at: usize| self.rows.iter().filter_map(|r| r.cells.get(at)).all(|c| matches!(c.value, Some(SortValue::Number(_))) || c.content.is_empty());

        let toolbar_shown = self.searchable || !self.toolbar.is_empty() || (self.selectable && !self.selected.is_empty());
        let toolbar = (toolbar_shown || self.selectable).then(|| {
            el("div")
                .class("lg-datatable__toolbar")
                .attr("hidden", !toolbar_shown)
                .attr("data-lg-kept", !toolbar_shown)
                .child(self.searchable.then(|| {
                    let search = SearchInput::new()
                        .class("lg-datatable__search")
                        .value(self.query.as_str())
                        .placeholder(self.search_placeholder.as_deref().unwrap_or(m.search))
                        .aria_label(format!("{}: {}", m.search, self.caption));
                    match &self.search_name {
                        Some(name) => search.name(name.as_str()),
                        None => search,
                    }
                }))
                .child(&self.toolbar)
                .child(self.selectable.then(|| {
                    let none = self.selected.is_empty();
                    el("div")
                        .class("lg-datatable__bulk")
                        .attr("hidden", none)
                        .attr("data-lg-kept", none)
                        .child(el("span").child(fill(m.rows_selected, &[("n", &self.selected.len().to_string()), ("total", &total.to_string())])))
                        .child(&self.bulk_actions)
                }))
        });

        // A stacked table has no header row to press on a narrow screen: there, sorting moves to a select.
        let sorter = (self.stack && self.columns.iter().any(|c| c.sortable)).then(|| {
            let current = match &self.sorted {
                Some((key, direction)) if *direction != Sort::None => format!("{key}:{}", direction.as_str()),
                _ => String::new(),
            };
            let href = |key: &str, direction: Sort| match (self.manual, self.sort_href.as_deref()) {
                (true, Some(pattern)) => Some(pattern.replace("{key}", key).replace("{direction}", direction.as_str())),
                _ => None,
            };
            let option = |value: String, label: String, href: Option<String>| el("option").attr("selected", value == current).attr("value", value).attr("data-lg-href", href).child(label);
            let sortable = || self.columns.iter().filter(|c| c.sortable);
            let unsorted = self.sorted.as_ref().map(|(key, _)| key.as_str()).or(sortable().next().map(|c| c.key.as_str())).unwrap_or("");
            let select = el("select").class("lg-input lg-select").attr("data-size", "sm").child(option(String::new(), m.sort_original.to_string(), href(unsorted, Sort::None))).children(sortable().flat_map(|c| {
                [(Sort::Ascending, m.sort_ascending), (Sort::Descending, m.sort_descending)].map(|(direction, label)| option(format!("{}:{}", c.key, direction.as_str()), fill(label, &[("label", &c.header)]), href(&c.key, direction)))
            }));
            el("label").class("lg-datatable__sort").child(el("span").child(m.sort_label)).child(select)
        });

        let head = el("tr")
            .child(self.selectable.then(|| {
                el("th").attr("scope", "col").class("lg-datatable__check").child(
                    Checkbox::new("")
                        .attr("aria-label", m.select_all_rows)
                        .checked(!page_ids.is_empty() && picked == page_ids.len())
                        .indeterminate(picked > 0 && picked < page_ids.len())
                        .disabled(page_ids.is_empty()),
                )
            }))
            .children(self.columns.iter().enumerate().map(|(at, c)| {
                let state = match &self.sorted {
                    Some((key, direction)) if *key == c.key => *direction,
                    _ => Sort::None,
                };
                let mut th = TH::new(c.header.as_str()).numeric(c.numeric).attr("data-lg-key", c.key.as_str());
                if let Some(width) = &c.width {
                    th = th.attr("style", format!("width:{}", width.0));
                }
                if c.sortable {
                    th = th.sort(state).attr("data-lg-sort", numbers(at).then_some("number"));
                    if let (true, Some(pattern)) = (self.manual, self.sort_href.as_deref()) {
                        let next = match state {
                            Sort::None => Sort::Ascending,
                            Sort::Ascending => Sort::Descending,
                            Sort::Descending => Sort::None,
                        };
                        th = th.sort_href(pattern.replace("{key}", &c.key).replace("{direction}", next.as_str()));
                    }
                }
                th.attr("data-lg-nosearch", !c.searchable)
            }));

        let empty_text = || if self.empty.is_empty() { (if self.loading { m.loading } else { m.no_results }).render() } else { self.empty.clone() };
        // The script shows this row whenever a search leaves nothing.
        let empty_row = (page_ids.is_empty() || !self.manual).then(|| {
            el("tr").attr("hidden", !page_ids.is_empty()).attr("data-lg-kept", !page_ids.is_empty()).child(el("td").attr("colspan", span).class("lg-datatable__empty").child(empty_text()))
        });
        let body = order.iter().enumerate().map(|(i, (index, row))| {
            let on = self.selected.contains(&row.id);
            let shown = on_page(i);
            let head_text = header_at.and_then(|at| row.cells.get(at)).map(DataTableCell::text).unwrap_or_else(|| row.id.clone());
            let mut tr = el("tr").attr("data-lg-row", row.id.as_str()).attr("data-lg-i", (sort_at.is_some() && !self.manual).then_some(*index)).attr("hidden", !shown).attr("data-lg-kept", !shown);
            if self.selectable {
                tr = tr.state("aria-selected", on).flag("data-selected", on).child(el("td").class("lg-datatable__check").child({
                    let mut check = Checkbox::new("").attr("aria-label", format!("{}: {}", m.select_row, head_text)).checked(on);
                    if let Some(name) = &self.select_name {
                        check = check.name(name.as_str()).value(row.id.as_str());
                    }
                    check
                }));
            }
            tr.children(self.columns.iter().enumerate().map(|(at, c)| {
                let cell = row.cells.get(at);
                let content = cell.map(|cell| cell.content.clone()).unwrap_or_default();
                // The raw value travels with the cell when sorting by the text would go wrong.
                let raw = cell.and_then(|cell| match &cell.value {
                    Some(SortValue::Number(n)) => Some(num(*n)),
                    Some(SortValue::Text(text)) => Some(text.clone()),
                    None => None,
                });
                let raw = raw.filter(|raw| cell.is_some_and(|cell| *raw != cell.text()));
                if Some(at) == header_at {
                    el("th").attr("scope", "row").flag("data-numeric", c.numeric).attr("data-label", c.header.as_str()).attr("data-lg-v", raw).child(content).render()
                } else {
                    TD::new(content).numeric(c.numeric).label(c.header.as_str()).attr("data-lg-v", raw).render()
                }
            }))
        });

        let mut table = Table::new((THead::new(head), TBody::new((empty_row, crate::html::fragment(body)))))
            .caption(self.caption.as_str())
            .caption_hidden(!self.caption_visible)
            .striped(self.striped)
            .density(self.density)
            .sticky_header(self.sticky_header)
            .stack(self.stack)
            .hoverable(true)
            .attr("aria-busy", self.loading.then_some("true"))
            .attr("data-loading", self.loading.then_some("true"));
        if let Some(height) = &self.max_height {
            table = table.max_height(height.clone());
        }
        if let Some(width) = &self.min_width {
            table = table.min_width(width.clone());
        }

        let to = size.map_or(total, |s| (from + s).min(total));
        let status = if total == 0 { m.no_results.to_string() } else { fill(m.range_of, &[("from", &(from + 1).to_string()), ("to", &to.to_string()), ("total", &total.to_string())]) };
        let pager = (size.is_some() && page_count > 1).then(|| {
            let pagination = Pagination::new(current as u32, page_count as u32);
            match (self.manual, self.page_href.as_deref()) {
                (true, Some(pattern)) => pagination.href(pattern),
                _ => pagination,
            }
        });
        el("div")
            .class("lg-datatable")
            .attr("data-lg-table", if self.manual { "manual" } else { "" })
            .attr("data-lg-page-size", size)
            .attr("data-lg-page", (current > 1).then_some(current))
            .attr("data-lg-total", self.manual.then_some(total))
            .attrs(&self.attrs)
            .child(toolbar)
            .child(sorter)
            .child(table)
            .child(
                el("div")
                    .class("lg-datatable__footer")
                    .child(el("p").class("lg-datatable__status").attr("role", "status").child(status))
                    .child((size.is_some() && !self.page_size_options.is_empty()).then(|| {
                        el("label").class("lg-datatable__size").child(el("span").child(m.rows_per_page)).child(
                            NativeSelect::new(self.page_size_options.iter().map(|n| (n.to_string(), n.to_string()))).size(ControlSize::Sm).value(size.unwrap_or(0).to_string()),
                        )
                    }))
                    .child(pager),
            )
            .render_to(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_read_out_of_markup() {
        assert_eq!(plain_text(&Markup::raw("<span class=\"lg-badge\">Open &amp; free</span>")), "Open & free");
    }

    #[test]
    fn a_stacked_table_offers_a_sort_control() {
        let table = |stack: bool| DataTable::new("Records", [DataTableColumn::new("title", "Title").sortable(true), DataTableColumn::new("pages", "Pages")]).rows([DataTableRow::new("a").cell("A").cell(3)]).sort("title", Sort::Descending).stack(stack);
        let html = table(true).render().into_string();
        assert!(html.contains("<label class=\"lg-datatable__sort\"><span>Sort by</span>"), "{html}");
        assert!(html.contains("<option value=\"title:ascending\">Title, ascending</option><option selected value=\"title:descending\">Title, descending</option>"), "{html}");
        // Only sortable columns are offered, and a table that scrolls sideways keeps its header row instead.
        assert!(!html.contains("Pages, ascending"));
        assert!(!table(false).render().as_str().contains("lg-datatable__sort"));
        // A server that sorts gets links.
        let manual = table(true).manual(true).sort_href("?sort={key}&dir={direction}").render().into_string();
        assert!(manual.contains("<option value=\"title:ascending\" data-lg-href=\"?sort=title&amp;dir=ascending\">"), "{manual}");
        // A server that searches gets a named field, and the count of all its rows is shown.
        let searched = table(false).manual(true).row_count(120).searchable(true).search_name("q").query("harbour").render().into_string();
        assert!(searched.contains("name=\"q\"") && searched.contains("value=\"harbour\""), "{searched}");
    }

    #[test]
    fn text_is_ordered_naturally() {
        assert_eq!(natural_cmp("file 9", "File 10"), Ordering::Less);
        assert_eq!(natural_cmp("b", "A"), Ordering::Greater);
        assert_eq!(natural_cmp("Ambon", "ambon"), Ordering::Equal);
        assert_eq!(natural_cmp("a", "ab"), Ordering::Less);
    }
}
