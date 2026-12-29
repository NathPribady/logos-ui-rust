use crate::site::*;
use crate::sample::{PERIODS, YEARS};
use logosid_ui::locale;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Bar chart", "Compares amounts across categories or years. Bars start at zero, stay thin and are rounded only at the value end.")
        .components(&["BarChart", "ChartSeries"])
        .demo("single", "One series", "With a single series there is no legend: the title says what the bars are. Hover, tap, or focus the chart and use the arrow keys to read values.", single)
        .demo("grouped", "Several series", "Colours follow the order of series. Keep that order the same in every chart so a colour always means the same thing.", grouped)
        .demo("stacked", "Stacked", "", stacked)
        .usage(&[
            "Bars need a zero baseline; the chart always includes it.",
            "More than about six series is too many to tell apart. Fold the small ones into “Other”, or split into several charts.",
            "To compare many named things (places, authors), a BarList reads better than vertical bars with slanted labels.",
            "Two measures with different units need two charts, not two axes.",
        ])
        .a11y(&[
            "Every chart offers “View as table” with the same numbers, and the table is always present for screen readers.",
            "The plot is one tab stop. The arrow keys move through the categories, and each value is announced.",
            "Series colours meet 3 to 1 against the surface and stay distinguishable for colour-blind readers; values and labels are always in text colour.",
            "Give the chart a title that states what it shows. It names the figure for assistive technology.",
        ])
        .keyboard(&[("← / →", "Moves to the previous or next category and reads its values"), ("Home / End", "Jumps to the first or last category"), ("Escape", "Hides the tooltip")])
}

fn by_type() -> [ChartSeries; 3] {
    [
        ChartSeries::new("Documents", PERIODS.iter().map(|p| p.1)),
        ChartSeries::new("Photographs", PERIODS.iter().map(|p| p.2)),
        ChartSeries::new("Recordings", PERIODS.iter().map(|p| p.3)),
    ]
}

fn single() -> Markup {
    BarChart::new("Records received per year", "Year", YEARS.iter().map(|y| y.0), [ChartSeries::new("Records", YEARS.iter().map(|y| y.1))])
        .description("Sample data, 1950 to 1994.")
        .footer("Source: sample data for this documentation.")
        .render()
}

fn grouped() -> Markup {
    BarChart::new("Records received by type", "Period", PERIODS.iter().map(|p| p.0), by_type()).render()
}

fn stacked() -> Markup {
    BarChart::new("Records received, all types", "Period", PERIODS.iter().map(|p| p.0), by_type())
        .description("Stacked to show the total; the parts are separated by a thin gap.")
        .stacked(true)
        .value_format(|v| format!("{} items", locale::EN.number(v)))
        .render()
}
