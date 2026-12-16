use crate::html::{el, Length, Render};
use crate::icons::Icon;
use crate::macros::{choices, component, simple};

choices! {
    /// `Compact` tightens the rows of a table.
    pub enum TableDensity { Default = "default", Compact = "compact" }
    /// `Bordered` wraps the table in a card; `Plain` leaves only row rules, for tables inside prose.
    pub enum TableVariant { Bordered = "bordered", Plain = "plain" }
    /// The sort state of a column.
    pub enum Sort { None = "none", Ascending = "ascending", Descending = "descending" }
}

component! {
    /// A data table.
    ///
    /// Wide tables scroll sideways inside a focusable region rather than breaking the page (WCAG 1.4.10), and header cells carry their scope.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let table = Table::new((
    ///     THead::new(TR::new((TH::new("Title"), TH::new("Year").numeric(true)))),
    ///     TBody::new(TR::new((TD::new("Harbour census"), TD::new(1974).numeric(true)))),
    /// ))
    /// .caption("Records");
    /// assert!(table.render().as_str().contains("<caption"));
    /// ```
    pub struct Table(children) {
        /// Describes the table. Strongly recommended; hide it visually with `caption_hidden` if a heading already does the job.
        caption: Markup,
        /// Keeps the caption for screen readers but hides it visually.
        caption_hidden: bool,
        /// Shades every other row.
        striped: bool,
        /// Highlights the row under the pointer.
        hoverable: bool,
        /// `Compact` tightens the rows.
        density: TableDensity = TableDensity::Default,
        /// `Bordered` wraps the table in a card; `Plain` leaves only row rules, for tables inside prose.
        variant: TableVariant = TableVariant::Bordered,
        /// Keeps the header row visible while the body scrolls (needs `max_height`).
        sticky_header: bool,
        /// Scrolls the rows beyond this height.
        max_height: Option<Length>,
        /// On phones, turns each row into a stacked card. Each `TD` then needs a `label`.
        stack: bool,
        /// The narrowest the table may get, for example 560 or "36rem". Below that it scrolls sideways instead of squeezing its columns. Ignored while rows are stacked.
        min_width: Option<Length>,
        /// Names the scrolling region when there is no caption.
        label: Option<String>,
    }
}

impl Table {
    /// A table holding the given `THead`, `TBody` and `TFoot`.
    pub fn new(sections: impl Render) -> Self {
        Table::default().child(sections)
    }
}

impl Render for Table {
    fn render_to(&self, out: &mut String) {
        let id = (!self.caption.is_empty() && self.label.is_none()).then(crate::ids::next);
        el("div")
            .class("lg-table-wrap")
            .attr("data-variant", self.variant)
            .flag("data-stack", self.stack)
            .attr("role", "region")
            .attr("aria-label", self.label.as_deref())
            .attr("aria-labelledby", id.as_deref())
            .attr("tabindex", "0")
            .style_opt("max-height", self.max_height.as_ref())
            .child(
                el("table")
                    .class("lg-table")
                    .flag("data-striped", self.striped)
                    .flag("data-hover", self.hoverable)
                    .attr("data-density", self.density)
                    .flag("data-sticky", self.sticky_header)
                    .style_opt("--_min", self.min_width.as_ref())
                    .attrs(&self.attrs)
                    .child((!self.caption.is_empty()).then(|| el("caption").attr("id", id.as_deref()).class(if self.caption_hidden { "lg-sr-only" } else { "" }).child(&self.caption)))
                    .child(&self.children),
            )
            .render_to(out);
    }
}

simple! {
    /// The header rows of a table.
    pub struct THead = "thead" "";
    /// The body rows of a table.
    pub struct TBody = "tbody" "";
    /// The footer rows of a table.
    pub struct TFoot = "tfoot" "";
}

component! {
    /// A table row.
    pub struct TR(children) {
        /// Marks the row as selected.
        selected: bool,
    }
}

impl TR {
    /// A row holding the given cells.
    pub fn new(cells: impl Render) -> Self {
        TR::default().child(cells)
    }
}

impl Render for TR {
    fn render_to(&self, out: &mut String) {
        el("tr").flag("aria-selected", self.selected).flag("data-selected", self.selected).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

component! {
    /// A data cell.
    pub struct TD(children) {
        /// Right-aligns the cell and uses tabular figures.
        numeric: bool,
        /// The column name shown beside the value when the table is stacked on phones.
        label: Option<String>,
        /// How many columns the cell spans.
        colspan: Option<u32>,
    }
}

impl TD {
    /// A cell with the given content.
    pub fn new(content: impl Render) -> Self {
        TD::default().child(content)
    }
}

impl Render for TD {
    fn render_to(&self, out: &mut String) {
        el("td").flag("data-numeric", self.numeric).attr("data-label", self.label.as_deref()).attr("colspan", self.colspan).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

component! {
    /// A header cell. With [`sort`](TH::sort) it becomes a sort control.
    ///
    /// A sortable header is a button that sends an `lg:sort` event; with
    /// [`sort_href`](TH::sort_href) it is a plain link, so sorting works by
    /// loading the page again in the new order.
    pub struct TH(children) {
        /// Current sort of this column. Setting it makes the header a sort control.
        sort: Option<Sort>,
        /// The address that shows the table sorted by this column. Makes the control a link.
        sort_href: Option<String>,
        /// Right-aligns the heading, to sit over a column of numbers.
        numeric: bool,
        /// `col` unless set; `row` for a header at the start of a row.
        scope: &'static str = "col",
    }
}

impl TH {
    /// A column header with the given text.
    pub fn new(content: impl Render) -> Self {
        TH::default().child(content)
    }

    /// A header at the start of a row.
    pub fn row(content: impl Render) -> Self {
        TH::new(content).scope("row")
    }
}

impl Render for TH {
    fn render_to(&self, out: &mut String) {
        let th = el("th").attr("scope", self.scope).attr("aria-sort", self.sort).flag("data-numeric", self.numeric).attrs(&self.attrs);
        let Some(sort) = self.sort else {
            return th.child(&self.children).render_to(out);
        };
        let icon = match sort {
            Sort::Ascending => Icon::ARROW_UP,
            Sort::Descending => Icon::ARROW_DOWN,
            Sort::None => Icon::ARROW_UP_DOWN,
        };
        let control = match self.sort_href.as_deref() {
            Some(href) => el("a").attr("href", href),
            None => el("button").attr("type", "button"),
        };
        th.child(control.class("lg-table__sort").child(&self.children).child(icon.size(14))).render_to(out);
    }
}
