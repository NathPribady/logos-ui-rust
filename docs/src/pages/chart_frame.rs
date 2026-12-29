use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Legend and chart frame", "The parts the charts are made of, for your own graphics: a colour key, a stepped colour scale, and the frame with a title, a table switch and a source line.")
        .components(&["Legend", "LegendItem", "LegendRamp", "ChartFrame", "ChartTableData"])
        .demo("legends", "Legend", "Match the swatch to the mark: a square for bars, a line for lines, a dot for points.", legends)
        .demo("ramps", "Colour ramp", "For maps and heatmaps. Give one tick per boundary, or just the two ends.", ramps)
        .demo("frame", "Chart frame", "Give it a `table` and the frame adds the “View as table” switch and a hidden table for screen readers.", frame)
        .a11y(&[
            "Legend labels are in text colour; only the swatch carries the series colour, so the legend is readable for everyone.",
            "ChartFrame is a figure named by its title.",
            "Charts never rely on a legend alone when one series would do: a single series is named by the title.",
        ])
}

fn legends() -> Markup {
    col((
        Legend::new([LegendItem::new("Documents"), LegendItem::new("Photographs"), LegendItem::new("Recordings")]),
        Legend::new([
            LegendItem::new("Railway").shape(LegendShape::Line).color("var(--lg-chart-2)"),
            LegendItem::new("Planned railway").shape(LegendShape::Dashed).color("var(--lg-chart-2)"),
            LegendItem::new("Station").shape(LegendShape::Dot).color("var(--lg-chart-1)"),
            LegendItem::new("Reading room").shape(LegendShape::Dot).color("var(--lg-chart-4)").value(12),
        ])
        .orientation(Orientation::Vertical),
    ))
    .render()
}

fn ramps() -> Markup {
    col((
        LegendRamp::new(["0", "50", "100", "150", "200", "250", "300"]).title("Records per regency").no_data("No data"),
        LegendRamp::new(["Low", "High"]).title("Share of open access"),
    ))
    .render()
}

fn frame() -> Markup {
    let visits = [("Tuesday", 42), ("Wednesday", 58), ("Thursday", 61), ("Friday", 77), ("Saturday", 93)];
    let graphic = el("svg")
        .attr("viewBox", "0 0 500 120")
        .attr("role", "img")
        .attr("aria-label", "Visits rise from Tuesday to Saturday")
        .attr("style", "width:100%;height:auto")
        .children(visits.iter().enumerate().map(|(i, (_, v))| el("rect").attr("x", 30 + i * 95).attr("y", 110 - v).attr("width", "56").attr("height", *v).attr("rx", "4").attr("style", "fill:var(--lg-chart-4)")))
        .child(el("line").attr("x1", "10").attr("x2", "490").attr("y1", "110").attr("y2", "110").attr("style", "stroke:var(--lg-chart-axis)"));
    let mut table = ChartTableData::new(["Day", "Visits"]);
    for (day, count) in visits {
        table = table.row(day, [count]);
    }
    ChartFrame::new("Reading room visits by weekday", graphic)
        .description("A custom graphic inside the standard frame.")
        .legend(Legend::new([LegendItem::new("Visits").color("var(--lg-chart-4)")]))
        .actions(SegmentedControl::new("Period", [("week", "Week"), ("month", "Month")]).size(ToggleSize::Sm).value("month"))
        .table(table)
        .footer("Source: sample data.")
        .render()
}
