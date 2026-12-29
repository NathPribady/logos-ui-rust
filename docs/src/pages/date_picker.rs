use crate::site::*;
use logosid_ui::dates::{Date, DateRange};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Date picker", "A date field you can type into or pick from, a range picker with presets, and the calendars they are built on.")
        .components(&["DatePicker", "DateRangePicker", "DateRangePreset", "Calendar", "RangeCalendar"])
        .demo("picker", "Date picker", "The typed format follows the locale (day first here). An impossible date is reported under the field when you leave it.", picker)
        .demo("birthday", "Far-away dates", "", birthday)
        .demo("rangepicker", "Date range with presets", "Two months side by side on wide screens, one on phones. It closes when the range is complete.", range_picker)
        .demo("inline", "Calendar", "Shown inline, with Sundays and Mondays unavailable.", inline)
        .demo("inlinerange", "Range calendar", "", inline_range)
        .usage(&[
            "For a date the person knows by heart, such as a birthday, typing is fastest: keep the field typeable.",
            "For a date of birth you may prefer three plain fields (day, month, year); a calendar helps most when weekdays matter.",
            "Offer presets on a range picker. Most people want “last 30 days”, not two exact dates.",
        ])
        .a11y(&[
            "The date can always be typed, so nobody is forced through the calendar grid.",
            "The calendar is a grid with one tab stop. Each day's accessible name is the full date, and today, the selection and unavailable days are announced.",
            "The popup is a dialog: focus moves to the selected day, Escape closes it and focus returns to the field.",
            "Week start, month names and the typed order of day, month and year follow the locale.",
        ])
        .keyboard(&[("Alt + ↓", "Opens the calendar from the field"), ("← / →", "Previous or next day"), ("↑ / ↓", "Same weekday in the previous or next week"), ("Home / End", "Start or end of the week"), ("Page Up / Page Down", "Previous or next month"), ("Shift + Page Up / Shift + Page Down", "Previous or next year"), ("Enter / Space", "Chooses the focused day"), ("Escape", "Closes the calendar")])
}

fn picker() -> Markup {
    // `today()` is this site's own helper: a server passes the date of the request, in the visitor's time zone if it
    // knows it. The field sends `lg:change` with the date as YYYY-MM-DD; the page's own script prints it below.
    col_with(
        16,
        Some(320),
        (
            Field::new("Date of visit", DatePicker::new().min(today()).name("visit")).hint("Type a date or choose one from the calendar."),
            Text::new("No date chosen").size(TextSize::Sm).tone(TextTone::Muted).attr("role", "status"),
        ),
    )
    .render()
}

fn birthday() -> Markup {
    let today = today();
    col_with(
        16,
        Some(320),
        Field::new("Date of birth", DatePicker::new().from_year(1920).to_year(today.year()).max(today).attr("autocomplete", "bday")).hint("The month and year menus make distant dates quick to reach."),
    )
    .render()
}

fn range_picker() -> Markup {
    let today = today();
    let this_year = Date::new(today.year(), 1, 1).unwrap_or(today);
    col_with(
        16,
        Some(360),
        Field::new(
            "Period",
            DateRangePicker::new().value(DateRange::new(today.add_days(-6), today)).max(today).presets([
                DateRangePreset::new("Last 7 days", today.add_days(-6), today),
                DateRangePreset::new("Last 30 days", today.add_days(-29), today),
                DateRangePreset::new("This year", this_year, today),
            ]),
        ),
    )
    .render()
}

fn inline() -> Markup {
    let day = |d| Date::new(2026, 8, d).expect("a day in August");
    // Sundays and Mondays cannot be chosen.
    Calendar::new(today()).value(day(19)).month(day(1)).disabled_weekdays([0, 1]).render()
}

fn inline_range() -> Markup {
    let day = |d| Date::new(2026, 8, d).expect("a day in August");
    RangeCalendar::new(today()).value(DateRange::new(day(10), day(21))).month(day(1)).number_of_months(2).caption_layout(CaptionLayout::Label).render()
}
