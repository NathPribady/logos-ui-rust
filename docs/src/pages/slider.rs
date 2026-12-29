use crate::site::*;
use crate::sample::YEARS;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Slider", "Picks a number, or a range between two numbers, by dragging. The range slider can show how the data is spread behind the track.")
        .components(&["Slider", "RangeSlider"])
        .demo("basic", "Slider", "", basic)
        .demo("range", "Range slider with a histogram", "The bars show records per year, so people can see where the data is before they filter. Bars outside the range fade.", range)
        .usage(&[
            "Use a slider when an approximate value is fine. For an exact number, offer a NumberInput as well.",
            "Always show the current value: the thumb's position alone is hard to read.",
        ])
        .a11y(&[
            "Both are native range inputs, so touch, keyboard and screen readers work as the platform intends; `value_format` sets what is shown and announced.",
            "RangeSlider is two labelled inputs (“Years, from” and “Years, to”) that cannot cross.",
            "On touch screens the thumb grows from 20 to 28 pixels and the track's touch area to 32.",
            "A press on the track moves the thumb there, the nearer one of two, so nothing has to be dragged (WCAG 2.5.7).",
        ])
        .keyboard(&[("← / → / ↑ / ↓", "Changes the value by one step"), ("Page Up / Page Down", "Changes the value by a larger step"), ("Home / End", "Jumps to the minimum or maximum")])
}

fn basic() -> Markup {
    col_with(
        16,
        Some(420),
        (
            // `value_format` is a template: the script fills it again as the thumb moves.
            Field::new("Volume", Slider::new().value(40).show_value(true).value_format("{value}%")),
            Field::new("Text size", Slider::new().min(14).max(22).step(2).value(16).show_value(true).value_format("{value} px")),
        ),
    )
    .render()
}

fn range() -> Markup {
    col_with(16, Some(520), RangeSlider::new("Years").min(1950).max(1994).value(1958, 1972).histogram(YEARS.iter().map(|y| y.1)).show_values(true).names("from", "to")).render()
}
