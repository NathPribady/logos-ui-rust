use super::card::heading_tag;
use super::legend::{chart_color, Legend, LegendItem, LegendShape};
use super::mini_charts::{format_value, Formatter};
use crate::html::{el, json_str, num, El, Markup, Render};
use crate::locale::t;
use crate::macros::component;
use std::sync::Arc;

/// The numbers behind a chart: what its "View as table" switch shows and what screen readers get.
#[derive(Clone, Debug, Default)]
pub struct ChartTableData {
    columns: Vec<String>,
    rows: Vec<(Markup, Vec<Markup>)>,
}

impl ChartTableData {
    /// A table with its column headings. The first names the rows, the others the values.
    pub fn new<I>(columns: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<String>,
    {
        ChartTableData { columns: columns.into_iter().map(Into::into).collect(), rows: Vec::new() }
    }
    /// Adds a row: its heading, then one cell per value column. An empty cell is shown as a dash.
    pub fn row<I>(mut self, heading: impl Render, cells: I) -> Self
    where
        I: IntoIterator,
        I::Item: Render,
    {
        self.rows.push((heading.render(), cells.into_iter().map(|c| c.render()).collect()));
        self
    }

    fn parts(&self, caption: Option<&Markup>) -> impl Render {
        (
            caption.map(|c| el("caption").child(c)),
            el("thead").child(el("tr").children(self.columns.iter().enumerate().map(|(i, c)| el("th").attr("scope", "col").flag("data-numeric", i > 0).child(c.as_str())))),
            el("tbody").children(self.rows.iter().map(|(heading, cells)| {
                el("tr")
                    .child(el("th").attr("scope", "row").child(heading))
                    .children(cells.iter().map(|cell| el("td").attr("data-numeric", "true").child(if cell.is_empty() { "–".render() } else { cell.clone() })))
            })),
        )
    }
}

component! {
    /// The shell around every chart and map: title, description, legend, a switch to read the same numbers
    /// as a table, and a source line.
    ///
    /// The charts of this library write it themselves; use it directly around graphics of your own.
    /// The table switch needs the script; without it the table still reaches screen readers.
    pub struct ChartFrame(children) {
        /// The chart's heading. It also names the figure for assistive technology.
        title: Markup,
        /// One sentence on what the chart shows or how to read it.
        description: Markup,
        /// Heading level of the title, 2 to 5, to fit the page outline.
        title_level: u8 = 3,
        /// Keeps the title for screen readers only.
        title_hidden: bool,
        /// Usually a [`Legend`].
        legend: Markup,
        /// The numbers behind the chart. Adds a "View as table" switch and gives screen readers the data.
        table: Option<ChartTableData>,
        /// Controls shown beside the title: a period switch, a download button.
        actions: Markup,
        /// Source or method note under the chart.
        footer: Markup,
        // The axis charts keep the legend's place even with one series, which needs no legend.
        [legend_slot: bool = false],
    }
}

impl ChartFrame {
    /// A frame with its title around a graphic.
    pub fn new(title: impl Render, graphic: impl Render) -> Self {
        ChartFrame::default().title(title).child(graphic)
    }
}

impl Render for ChartFrame {
    fn render_to(&self, out: &mut String) {
        let id = crate::ids::next();
        let title_id = format!("{id}-title");
        let has_actions = !self.actions.is_empty() || self.table.is_some();
        el("figure")
            .class("lg-chart")
            .attr("aria-labelledby", title_id.as_str())
            .attrs(&self.attrs)
            .child(
                el("figcaption")
                    .class("lg-chart__header")
                    .flag("data-hidden", self.title_hidden && self.description.is_empty() && !has_actions)
                    .child(
                        el("div")
                            .class("lg-chart__heading")
                            .child(el(heading_tag(self.title_level, 2, 5)).attr("id", title_id.as_str()).class(if self.title_hidden { "lg-sr-only" } else { "lg-chart__title" }).child(&self.title))
                            .child((!self.description.is_empty()).then(|| el("p").class("lg-chart__desc").child(&self.description))),
                    )
                    .child(has_actions.then(|| {
                        el("div").class("lg-chart__actions").child(&self.actions).child(self.table.is_some().then(|| {
                            el("button").attr("type", "button").class("lg-btn").attr("data-variant", "ghost").attr("data-size", "sm").attr("data-lg-chart-table", true).child(t().view_as_table)
                        }))
                    })),
            )
            .child((!self.legend.is_empty() || self.legend_slot).then(|| el("div").class("lg-chart__legend").child(&self.legend)))
            .child(el("div").class("lg-chart__body").child(&self.children))
            // A table ignores the 1px size of the visually-hidden class, so the wrapper carries it.
            .child(self.table.as_ref().map(|table| el("div").class("lg-sr-only").child(el("table").child(table.parts(Some(&self.title))))))
            .child((!self.footer.is_empty()).then(|| el("p").class("lg-chart__footer").child(&self.footer)))
            .render_to(out);
    }
}

/// One measure plotted on a chart.
#[derive(Clone, Debug)]
pub struct ChartSeries {
    label: String,
    values: Vec<Option<f64>>,
    color: Option<String>,
}

impl ChartSeries {
    /// A series with the name shown in the legend, tooltip and table, and one value per position on the
    /// x axis. A value is a number, or `None` where there is no data.
    pub fn new<I>(label: impl Into<String>, values: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<Option<f64>>,
    {
        ChartSeries { label: label.into(), values: values.into_iter().map(|v| v.into().filter(|n| n.is_finite())).collect(), color: None }
    }
    /// Any CSS colour. Defaults to the categorical palette, by position.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// What the two axis charts share.
struct Cartesian<'a> {
    kind: &'static str,
    title: &'a Markup,
    name: &'a str,
    description: &'a Markup,
    title_level: u8,
    title_hidden: bool,
    actions: &'a Markup,
    footer: &'a Markup,
    categories: &'a [String],
    series: &'a [ChartSeries],
    x_label: &'a str,
    height: u32,
    y_ticks: u32,
    no_table: bool,
    format: &'a Option<Formatter>,
    legend_shape: LegendShape,
    /// Further settings for the script, as JSON members.
    extra: String,
    attrs: &'a crate::html::Attrs,
}

impl Cartesian<'_> {
    fn render_to(&self, out: &mut String) {
        let n = self.categories.len();
        let color = |i: usize| self.series[i].color.clone().unwrap_or_else(|| chart_color(i));
        let value = |s: &ChartSeries, i: usize| s.values.get(i).copied().flatten();
        let table = (!self.no_table).then(|| {
            let mut table = ChartTableData::new(std::iter::once(self.x_label.to_string()).chain(self.series.iter().map(|s| s.label.clone())));
            for (i, category) in self.categories.iter().enumerate() {
                table = table.row(category.as_str(), self.series.iter().map(|s| value(s, i).map(|v| format_value(self.format, v))));
            }
            table
        });
        let plot: El = if n == 0 {
            el("div").class("lg-chart__empty").style("height", format!("{}px", self.height)).child(t().no_data)
        } else {
            // The script draws the chart to the width it measures; this is what it draws from.
            let list = |items: Vec<String>| format!("[{}]", items.join(","));
            let series = list(
                self.series
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let values = list((0..n).map(|j| value(s, j).map_or("null".to_string(), num)).collect());
                        // Texts are sent only when they differ from what the script would print itself.
                        let texts = self.format.as_ref().map(|_| format!(",\"text\":{}", list((0..n).map(|j| value(s, j).map_or("null".to_string(), |v| json_str(&format_value(self.format, v)))).collect())));
                        format!("{{\"label\":{},\"color\":{},\"values\":{}{}}}", json_str(&s.label), json_str(&color(i)), values, texts.unwrap_or_default())
                    })
                    .collect(),
            );
            let data = format!(
                "{{\"kind\":\"{}\",\"cats\":{},\"series\":{},\"height\":{},\"yTicks\":{}{}}}",
                self.kind,
                list(self.categories.iter().map(|c| json_str(c)).collect()),
                series,
                self.height,
                self.y_ticks,
                self.extra
            );
            el("div")
                .class("lg-chart__plot")
                .style("height", format!("{}px", self.height))
                .attr("tabindex", "0")
                .attr("role", "group")
                .attr("aria-label", format!("{}. {}", self.name, t().chart_keyboard_help))
                .child(Markup::raw(format!("<script type=\"application/json\">{data}</script>")))
                .child(el("span").attr("role", "status").class("lg-sr-only"))
        };
        let legend = (self.series.len() > 1).then(|| Legend::new(self.series.iter().enumerate().map(|(i, s)| LegendItem::new(s.label.as_str()).color(color(i)).shape(self.legend_shape))));
        let mut frame = ChartFrame::new(self.title, plot).description(self.description).title_level(self.title_level).title_hidden(self.title_hidden).legend(legend).actions(self.actions).footer(self.footer);
        frame.table = table;
        frame.legend_slot = true;
        frame.attrs = self.attrs.clone();
        frame.render_to(out);
    }
}

component! {
    /// Vertical bars for comparing amounts across categories or years. Needs the script, which draws it.
    ///
    /// Bars start at zero, stay thin, and are rounded only at the value end. Hover, tap or use the arrow
    /// keys to read exact values; the same numbers are offered as a table.
    pub struct BarChart() {
        /// The chart's heading.
        title: Markup,
        /// One sentence on what the chart shows or how to read it.
        description: Markup,
        /// Heading level of the title, 2 to 5.
        title_level: u8 = 3,
        /// Keeps the title for screen readers only.
        title_hidden: bool,
        /// Controls shown beside the title.
        actions: Markup,
        /// Source or method note under the chart.
        footer: Markup,
        /// The positions on the x axis: years, months, categories.
        categories: Vec<String>,
        /// What to plot. Colours follow this order, so keep it the same across charts.
        series: Vec<ChartSeries>,
        /// DataTableColumn heading for the x values in the table view.
        x_label: String,
        /// Height of the plot in pixels.
        height: u32 = 260,
        /// About how many gridlines to draw.
        y_ticks: u32 = 4,
        /// Plain-text name for assistive technology, if the title is not plain text.
        label: Option<String>,
        /// Leaves out the table of numbers. Do so only if the page shows them elsewhere.
        no_table: bool,
        /// Stacks the series instead of placing them side by side. Values must not be negative.
        stacked: bool,
        /// Thickest a bar may get, in pixels.
        max_bar_width: u32 = 24,
        [name: String = String::new()],
        [format: Option<Formatter> = None],
    }
}

component! {
    /// Lines for change over time. Needs the script, which draws it.
    ///
    /// Missing values break the line instead of being drawn as zero. Hover, tap or use the arrow keys to
    /// read exact values; the same numbers are offered as a table.
    pub struct LineChart() {
        /// The chart's heading.
        title: Markup,
        /// One sentence on what the chart shows or how to read it.
        description: Markup,
        /// Heading level of the title, 2 to 5.
        title_level: u8 = 3,
        /// Keeps the title for screen readers only.
        title_hidden: bool,
        /// Controls shown beside the title.
        actions: Markup,
        /// Source or method note under the chart.
        footer: Markup,
        /// The positions on the x axis: years, months, categories.
        categories: Vec<String>,
        /// What to plot. Colours follow this order, so keep it the same across charts.
        series: Vec<ChartSeries>,
        /// DataTableColumn heading for the x values in the table view.
        x_label: String,
        /// Height of the plot in pixels.
        height: u32 = 260,
        /// About how many gridlines to draw.
        y_ticks: u32 = 4,
        /// Plain-text name for assistive technology, if the title is not plain text.
        label: Option<String>,
        /// Leaves out the table of numbers. Do so only if the page shows them elsewhere.
        no_table: bool,
        /// Tints the area under the line. Best with a single series.
        area: bool,
        /// Places the rows by these numbers instead of spacing them evenly, so gaps in the data stay visible.
        x_values: Vec<f64>,
        /// Lets the value axis start above zero. Do so only when small changes around a large value are the story.
        not_zero_based: bool,
        [name: String = String::new()],
        [format: Option<Formatter> = None],
    }
}

macro_rules! cartesian {
    ($name:ident) => {
        impl $name {
            /// A chart with its title, the heading of its x values, the positions on the x axis, and what to plot.
            pub fn new<C, S>(title: impl Into<String>, x_label: impl Into<String>, categories: C, series: S) -> Self
            where
                C: IntoIterator,
                C::Item: ToString,
                S: IntoIterator<Item = ChartSeries>,
            {
                let title = title.into();
                let mut chart = $name::default().title(title.as_str()).x_label(x_label).categories(categories.into_iter().map(|c| c.to_string())).series(series);
                chart.name = title;
                chart
            }
            /// Formats values in the tooltip and table, for example to add a unit.
            pub fn value_format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
                self.format = Some(Formatter(Arc::new(format)));
                self
            }
        }
    };
}
cartesian!(BarChart);
cartesian!(LineChart);

impl Render for BarChart {
    fn render_to(&self, out: &mut String) {
        Cartesian {
            kind: "bar",
            title: &self.title,
            name: self.label.as_deref().unwrap_or(&self.name),
            description: &self.description,
            title_level: self.title_level,
            title_hidden: self.title_hidden,
            actions: &self.actions,
            footer: &self.footer,
            categories: &self.categories,
            series: &self.series,
            x_label: &self.x_label,
            height: self.height,
            y_ticks: self.y_ticks,
            no_table: self.no_table,
            format: &self.format,
            legend_shape: LegendShape::Square,
            extra: format!("{},\"maxBarWidth\":{}", if self.stacked { ",\"stacked\":true" } else { "" }, self.max_bar_width),
            attrs: &self.attrs,
        }
        .render_to(out);
    }
}

impl Render for LineChart {
    fn render_to(&self, out: &mut String) {
        let mut extra = String::new();
        if self.area {
            extra.push_str(",\"area\":true");
        }
        if self.not_zero_based {
            extra.push_str(",\"zeroBased\":false");
        }
        if !self.x_values.is_empty() {
            extra.push_str(&format!(",\"xs\":[{}]", self.x_values.iter().map(|v| num(*v)).collect::<Vec<_>>().join(",")));
        }
        Cartesian {
            kind: "line",
            title: &self.title,
            name: self.label.as_deref().unwrap_or(&self.name),
            description: &self.description,
            title_level: self.title_level,
            title_hidden: self.title_hidden,
            actions: &self.actions,
            footer: &self.footer,
            categories: &self.categories,
            series: &self.series,
            x_label: &self.x_label,
            height: self.height,
            y_ticks: self.y_ticks,
            no_table: self.no_table,
            format: &self.format,
            legend_shape: LegendShape::Line,
            extra,
            attrs: &self.attrs,
        }
        .render_to(out);
    }
}
