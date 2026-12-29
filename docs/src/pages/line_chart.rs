use crate::site::*;
use crate::sample::YEARS;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Line chart", "Shows change over time. A crosshair reads every series at one position, and missing values leave a gap instead of a guess.")
        .components(&["LineChart", "ChartSeries"])
        .demo("lines", "Two series", "", lines)
        .demo("area", "Area, with markers", "With twelve points or fewer, every point gets a marker.", area)
        .demo("gaps", "Missing values", "", gaps)
        .usage(&[
            "Use lines for a continuous measure over time; use bars for separate categories.",
            "Keep the zero baseline unless small changes around a large value are the whole point, and say so when you turn it off with `not_zero_based`.",
            "If the years in your data are unevenly spaced, give `x_values` so the spacing on screen matches.",
        ])
        .a11y(&[
            "The same table view, keyboard reading and live announcements as `BarChart`.",
            "Lines are 2 pixels and markers 8 pixels with a ring of the surface colour, so they stay visible where they cross.",
        ])
        .keyboard(&[("← / →", "Moves the crosshair and reads the values there"), ("Home / End", "Jumps to the first or last point")])
}

fn lines() -> Markup {
    LineChart::new(
        "Records and photographs received per year",
        "Year",
        YEARS.iter().map(|y| y.0),
        [ChartSeries::new("Records", YEARS.iter().map(|y| y.1)), ChartSeries::new("Photographs", YEARS.iter().map(|y| y.2))],
    )
    .description("Sample data.")
    .render()
}

fn area() -> Markup {
    let years = &YEARS[..12];
    LineChart::new("Records received per year", "Year", years.iter().map(|y| y.0), [ChartSeries::new("Records", years.iter().map(|y| y.1))]).area(true).height(220).render()
}

fn gaps() -> Markup {
    // `None` where there is no number: the line stops there instead of dropping to zero.
    let years = &YEARS[..20];
    let records = years.iter().enumerate().map(|(i, y)| if (8..=10).contains(&i) { None } else { Some(y.1) });
    LineChart::new("Records received per year, with missing years", "Year", years.iter().map(|y| y.0), [ChartSeries::new("Records", records)])
        .description("No counts survive for 1958 to 1960, so the line stops and starts again.")
        .height(220)
        .render()
}
