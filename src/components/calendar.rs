use super::field::Wiring;
use super::input::ControlSize;
use crate::dates::{Date, DateRange};
use crate::html::{el, json_str, El, Markup, Render};
use crate::icons::Icon;
use crate::locale::{self, t};
use crate::macros::{choices, component};

choices! {
    /// How a calendar names the month on screen.
    pub enum CaptionLayout { Dropdown = "dropdown", Label = "label" }
}

/// What every calendar and date field shares: the limits on what can be chosen and how the months are shown.
#[derive(Clone, Debug, Default)]
pub(crate) struct CalendarOptions {
    pub(crate) min: Option<Date>,
    pub(crate) max: Option<Date>,
    pub(crate) off: Vec<Date>,
    pub(crate) off_days: Vec<u32>,
    pub(crate) week_start: Option<u32>,
    pub(crate) caption: Option<CaptionLayout>,
    pub(crate) from_year: Option<i32>,
    pub(crate) to_year: Option<i32>,
}

impl CalendarOptions {
    fn disabled(&self, d: Date) -> bool {
        self.min.is_some_and(|min| d < min) || self.max.is_some_and(|max| d > max) || self.off.contains(&d) || self.off_days.contains(&d.weekday())
    }
    /// The settings the script needs, as attributes.
    pub(crate) fn apply(&self, e: El) -> El {
        let list = |items: Vec<String>| (!items.is_empty()).then(|| items.join(" "));
        e.attr("data-lg-min", self.min)
            .attr("data-lg-max", self.max)
            .attr("data-lg-off", list(self.off.iter().map(|d| d.to_string()).collect()))
            .attr("data-lg-off-days", list(self.off_days.iter().map(|d| d.to_string()).collect()))
            .attr("data-lg-week-start", self.week_start)
            .attr("data-lg-caption", self.caption)
            .attr("data-lg-from-year", self.from_year)
            .attr("data-lg-to-year", self.to_year)
    }
}

/// The setters every calendar and date field offers.
macro_rules! calendar_options {
    ($name:ident) => {
        impl $name {
            /// Earliest date that can be chosen.
            pub fn min(mut self, date: Date) -> Self {
                self.options.min = Some(date);
                self
            }
            /// Latest date that can be chosen.
            pub fn max(mut self, date: Date) -> Self {
                self.options.max = Some(date);
                self
            }
            /// Dates that cannot be chosen: holidays, sold-out days.
            pub fn disabled_dates(mut self, dates: impl IntoIterator<Item = Date>) -> Self {
                self.options.off = dates.into_iter().collect();
                self
            }
            /// Days of the week that cannot be chosen, 0 for Sunday to 6 for Saturday.
            pub fn disabled_weekdays(mut self, days: impl IntoIterator<Item = u32>) -> Self {
                self.options.off_days = days.into_iter().collect();
                self
            }
            /// First day of the week, 0 for Sunday to 6 for Saturday. Defaults to the locale's convention.
            pub fn week_starts_on(mut self, day: u32) -> Self {
                self.options.week_start = Some(day % 7);
                self
            }
            /// `Dropdown` adds month and year selects for jumping across decades; `Label` shows plain text.
            pub fn caption_layout(mut self, layout: CaptionLayout) -> Self {
                self.options.caption = Some(layout);
                self
            }
            /// First year in the year select. Defaults to the earliest date, or 100 years back.
            pub fn from_year(mut self, year: i32) -> Self {
                self.options.from_year = Some(year);
                self
            }
            /// Last year in the year select. Defaults to the latest date, or 10 years ahead.
            pub fn to_year(mut self, year: i32) -> Self {
                self.options.to_year = Some(year);
                self
            }
        }
    };
}

/// What is chosen in a month view.
enum Chosen {
    Day(Option<Date>),
    Range(DateRange),
}

/// Month grid and navigation shared by [`Calendar`] and [`RangeCalendar`].
struct View<'a> {
    today: Date,
    month: Option<Date>,
    months: u32,
    options: &'a CalendarOptions,
    chosen: Chosen,
    names: [Option<&'a str>; 2],
    attrs: &'a crate::html::Attrs,
}

impl View<'_> {
    fn state(&self, d: Date) -> Option<&'static str> {
        match self.chosen {
            Chosen::Day(day) => (day == Some(d)).then_some("selected"),
            Chosen::Range(DateRange { from, to }) => {
                let lo = from?;
                let hi = match to {
                    Some(hi) if hi != lo => hi,
                    _ => return (d == lo).then_some("selected"),
                };
                let (lo, hi) = if hi < lo { (hi, lo) } else { (lo, hi) };
                if d == lo {
                    Some("start")
                } else if d == hi {
                    Some("end")
                } else {
                    (d > lo && d < hi).then_some("middle")
                }
            }
        }
    }

    fn render_to(&self, out: &mut String) {
        let l = locale::current();
        let m = l.messages;
        let o = self.options;
        let count = self.months.clamp(1, 2);
        let week_start = o.week_start.unwrap_or(l.week_start as u32);
        let anchor = match self.chosen {
            Chosen::Day(day) => day,
            Chosen::Range(range) => range.from,
        };
        let initial = anchor.unwrap_or(self.today).clamp_to(o.min, o.max);
        let first = self.month.unwrap_or(initial).start_of_month();
        let in_view = |d: Date| (0..count).any(|i| first.add_months(i as i32).is_same_month(d));
        // The tab stop must be a day that is on screen.
        let tab_stop = if in_view(initial) { initial } else { first };
        let dropdown = o.caption.unwrap_or(CaptionLayout::Dropdown) == CaptionLayout::Dropdown;
        let y0 = o.from_year.or(o.min.map(|d| d.year())).unwrap_or(self.today.year() - 100);
        let y1 = o.to_year.or(o.max.map(|d| d.year())).unwrap_or(self.today.year() + 10);
        let id = crate::ids::next();
        let nav = |label: &str, icon: Icon, enabled: bool| el("button").attr("type", "button").class("lg-cal__navbtn").attr("aria-label", label).attr("disabled", !enabled).child(icon.size(18));
        let can_prev = o.min.is_none_or(|min| first > min.start_of_month());
        let can_next = o.max.is_none_or(|max| first.add_months(count as i32 - 1) < max.start_of_month());
        let weekday = |i: u32| ((week_start + i) % 7) as usize;
        let (kind, value) = match self.chosen {
            Chosen::Day(day) => ("single", day.map(|d| d.to_string())),
            Chosen::Range(DateRange { from, to }) => ("range", from.map(|f| format!("{f}/{}", to.map(|t| t.to_string()).unwrap_or_default()))),
        };
        let root = el("div")
            .class("lg-cal")
            .attr("data-months", count)
            .attr("data-lg-cal", kind)
            .attr("data-lg-value", value)
            .attr("data-lg-today", self.today)
            .attr("data-lg-wide", (count > 1).then_some(count));
        o.apply(root)
            .attrs(self.attrs)
            .child(el("div").class("lg-cal__nav").child(nav(m.previous_month, Icon::CHEVRON_LEFT, can_prev)).child(nav(m.next_month, Icon::CHEVRON_RIGHT, can_next)))
            .child(el("div").class("lg-cal__months").children((0..count).map(|mi| {
                let month = first.add_months(mi as i32);
                let caption_id = format!("{id}-m{mi}");
                let title = l.month_year(month);
                let caption = if dropdown && mi == 0 {
                    let mut years: Vec<i32> = (y0..=y1.max(y0)).collect();
                    if !years.contains(&month.year()) {
                        years.push(month.year());
                        years.sort_unstable();
                    }
                    el("div")
                        .class("lg-cal__caption")
                        .child(el("span").attr("id", caption_id.as_str()).class("lg-sr-only").attr("aria-live", "polite").child(title))
                        .child(el("select").class("lg-cal__select").attr("aria-label", m.month).children(l.months.iter().enumerate().map(|(i, name)| el("option").attr("value", i).attr("selected", i as u32 + 1 == month.month()).child(*name))))
                        .child(el("select").class("lg-cal__select").attr("aria-label", m.year).children(years.into_iter().map(|y| el("option").attr("value", y).attr("selected", y == month.year()).child(y))))
                } else {
                    el("div").class("lg-cal__caption").child(el("span").attr("id", caption_id.as_str()).class("lg-cal__title").attr("aria-live", "polite").child(title))
                };
                let head = el("thead").child(el("tr").children((0..7).map(|i| el("th").attr("scope", "col").attr("abbr", l.weekdays[weekday(i)]).child(l.weekdays_short[weekday(i)]))));
                let body = el("tbody").children(month.month_grid(week_start).into_iter().map(|week| {
                    el("tr").children(week.into_iter().map(|day| {
                        let outside = !day.is_same_month(month);
                        if outside && count > 1 {
                            return el("td").attr("role", "gridcell").attr("aria-hidden", "true");
                        }
                        let state = self.state(day);
                        el("td").attr("role", "gridcell").attr("aria-selected", state.map(|_| "true")).attr("data-range", state).child(
                            el("button")
                                .attr("type", "button")
                                .class("lg-cal__day")
                                .attr("tabindex", if !outside && day == tab_stop { "0" } else { "-1" })
                                .attr("data-date", day)
                                .attr("data-outside", outside.then_some(""))
                                .flag("data-today", day == self.today)
                                .attr("aria-label", l.date_long(day))
                                .attr("aria-current", (day == self.today).then_some("date"))
                                .attr("aria-disabled", o.disabled(day).then_some("true"))
                                .child(day.day()),
                        )
                    }))
                }));
                el("div").class("lg-cal__month").child(caption).child(el("table").attr("role", "grid").attr("aria-labelledby", caption_id.as_str()).class("lg-cal__grid").child(head).child(body))
            })))
            .render_to(out);
        // The chosen dates travel with a form as YYYY-MM-DD.
        let (from, to) = match self.chosen {
            Chosen::Day(day) => (day, None),
            Chosen::Range(range) => (range.from, range.to),
        };
        for (name, date) in self.names.iter().zip([from, to]) {
            if let Some(name) = name {
                el("input").attr("type", "hidden").attr("name", *name).attr("value", date.map(|d| d.to_string()).unwrap_or_default()).attr("data-lg-form", true).render_to(out);
            }
        }
    }
}

component! {
    /// A month view for picking one date (the WAI-ARIA grid). Needs the script to move between months.
    ///
    /// Arrow keys move by day and week, Home and End to the ends of the week, PageUp and PageDown by month
    /// (with Shift, by year). Month and day names follow the locale. Choosing a date sends `lg:change` with
    /// it as `YYYY-MM-DD`.
    pub struct Calendar() {
        /// The date selected to begin with.
        value: Option<Date>,
        /// The month shown first. Defaults to the selected date's month, or today's.
        month: Option<Date>,
        /// Submits the date with a form under this name, as `YYYY-MM-DD`.
        name: Option<String>,
        [today: Option<Date> = None],
        [options: CalendarOptions = CalendarOptions::default()],
    }
}
calendar_options!(Calendar);

impl Calendar {
    /// A calendar. `today` is the current date where your visitors are: the library has no clock of its own.
    pub fn new(today: Date) -> Self {
        Calendar { today: Some(today), ..Calendar::default() }
    }
}

impl Render for Calendar {
    fn render_to(&self, out: &mut String) {
        let today = self.today.or(self.value).unwrap_or(Date::from_days(0));
        View { today, month: self.month, months: 1, options: &self.options, chosen: Chosen::Day(self.value), names: [self.name.as_deref(), None], attrs: &self.attrs }.render_to(out);
    }
}

component! {
    /// A month view for picking a start and an end date. Needs the script.
    ///
    /// The first choice sets the start, the second completes the range. Each choice sends `lg:change` with
    /// `from` and `to` as `YYYY-MM-DD` (`to` is null until the range is complete).
    pub struct RangeCalendar() {
        /// The range selected to begin with.
        value: Option<DateRange>,
        /// The month shown first. Defaults to the month the range starts in, or today's.
        month: Option<Date>,
        /// Months shown side by side: 1 or 2. Two collapse to one on narrow screens.
        number_of_months: u32 = 1,
        [today: Option<Date> = None],
        [names: Option<(String, String)> = None],
        [options: CalendarOptions = CalendarOptions::default()],
    }
}
calendar_options!(RangeCalendar);

impl RangeCalendar {
    /// A calendar for ranges. `today` is the current date where your visitors are.
    pub fn new(today: Date) -> Self {
        RangeCalendar { today: Some(today), ..RangeCalendar::default() }
    }
    /// Form field names for the start and end date (`YYYY-MM-DD`).
    pub fn names(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.names = Some((from.into(), to.into()));
        self
    }
}

impl Render for RangeCalendar {
    fn render_to(&self, out: &mut String) {
        let range = self.value.unwrap_or_default();
        let today = self.today.or(range.from).unwrap_or(Date::from_days(0));
        let names = [self.names.as_ref().map(|n| n.0.as_str()), self.names.as_ref().map(|n| n.1.as_str())];
        View { today, month: self.month, months: self.number_of_months, options: &self.options, chosen: Chosen::Range(range), names, attrs: &self.attrs }.render_to(out);
    }
}

component! {
    /// A date field: type the date in the locale's order, or open the calendar with the button. Needs the script.
    ///
    /// Typing is checked when the field is left; the calendar is a dialog whose grid is fully
    /// keyboard-operable. Wrap it in [`Field`](super::Field) for its label and errors. A change sends
    /// `lg:change` with the date as `YYYY-MM-DD`, or null when the field is cleared.
    pub struct DatePicker() {
        /// The date selected to begin with.
        value: Option<Date>,
        /// Height of the field: 32, 40 or 48 pixels.
        size: ControlSize = ControlSize::Md,
        /// Marks the field as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// Submits the date with a form under this name, as `YYYY-MM-DD`.
        name: Option<String>,
        /// The field is shown but cannot be changed.
        disabled: bool,
        /// Makes the field required.
        required: bool,
        /// Shown while the field is empty. Defaults to the locale's pattern, such as DD/MM/YYYY.
        placeholder: Option<String>,
        [options: CalendarOptions = CalendarOptions::default()],
    }
}
calendar_options!(DatePicker);

impl DatePicker {
    /// An empty date field.
    pub fn new() -> Self {
        DatePicker::default()
    }

    pub(crate) fn build(&self, w: &Wiring) -> Markup {
        let l = locale::current();
        let m = l.messages;
        let (frame, rest) = self.attrs.split_box();
        let id = w.id.clone().or_else(|| rest.get("id").map(str::to_string)).unwrap_or_else(crate::ids::next);
        let invalid = self.invalid || w.invalid || rest.get("aria-invalid") == Some("true");
        let input = el("input")
            .attr("type", "text")
            .attr("inputmode", "numeric")
            .attr("autocomplete", "off")
            .attr("disabled", self.disabled)
            .attr("placeholder", self.placeholder.clone().unwrap_or_else(|| l.date_input_pattern()))
            .class("lg-control__input")
            .attr("value", self.value.map(|d| l.date_input(d)).unwrap_or_default())
            .attrs(&rest);
        let input = w.apply(input, self.required, false).attr("id", id).attr("aria-invalid", invalid.then_some("true"));
        let field = el("div").class("lg-control lg-datepicker").attr("data-size", self.size).flag("data-invalid", invalid).flag("data-disabled", self.disabled);
        let field = self.options.apply(field).attr("data-lg-value", self.value).attrs(&frame).child(input).child(
            el("button")
                .attr("type", "button")
                .class("lg-control__btn")
                .attr("aria-label", m.choose_date)
                .attr("aria-haspopup", "dialog")
                .attr("aria-expanded", "false")
                .attr("disabled", self.disabled)
                .child(Icon::CALENDAR.size(16)),
        );
        (field, self.name.as_deref().map(|name| el("input").attr("type", "hidden").attr("name", name).attr("value", self.value.map(|d| d.to_string()).unwrap_or_default()))).render()
    }
}

impl super::field::Control for DatePicker {
    fn control_id(&self) -> Option<&str> {
        self.attrs.get("id")
    }
    fn render_wired(&self, wiring: &Wiring, out: &mut String) {
        self.build(wiring).render_to(out);
    }
}

impl Render for DatePicker {
    fn render_to(&self, out: &mut String) {
        self.build(&Wiring::default()).render_to(out);
    }
}

/// A shortcut listed beside the calendar of a [`DateRangePicker`]: "Last 30 days", "This year".
#[derive(Clone, Debug)]
pub struct DateRangePreset {
    label: String,
    range: DateRange,
}

impl DateRangePreset {
    /// A shortcut with its name and the range it selects.
    pub fn new(label: impl Into<String>, from: Date, to: Date) -> Self {
        DateRangePreset { label: label.into(), range: DateRange::new(from, to) }
    }
}

component! {
    /// Picks a start and end date from a two-month calendar, with optional preset ranges. Needs the script.
    ///
    /// The popup closes when the range is complete. A change sends `lg:change` with `from` and `to` as
    /// `YYYY-MM-DD`.
    pub struct DateRangePicker() {
        /// The range selected to begin with.
        value: Option<DateRange>,
        /// Shortcuts listed beside the calendar. People reach for these before the grid.
        presets: Vec<DateRangePreset>,
        /// Shown while no range is chosen.
        placeholder: Option<String>,
        /// Height of the button: 32, 40 or 48 pixels.
        size: ControlSize = ControlSize::Md,
        /// Marks the button as wrong: a red border and `aria-invalid`.
        invalid: bool,
        /// The button is shown but cannot be used.
        disabled: bool,
        [names: Option<(String, String)> = None],
        [options: CalendarOptions = CalendarOptions::default()],
    }
}
calendar_options!(DateRangePicker);

impl DateRangePicker {
    /// A range picker with nothing chosen.
    pub fn new() -> Self {
        DateRangePicker::default()
    }
    /// Form field names for the start and end date (`YYYY-MM-DD`).
    pub fn names(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.names = Some((from.into(), to.into()));
        self
    }

    pub(crate) fn build(&self, w: &Wiring) -> Markup {
        let l = locale::current();
        let range = self.value.unwrap_or_default();
        let text = range.from.map(|from| format!("{} – {}", l.date_medium(from), range.to.map(|to| l.date_medium(to)).unwrap_or_else(|| "…".to_string())));
        let invalid = self.invalid || w.invalid;
        let iso = |d: Option<Date>| d.map(|d| d.to_string()).unwrap_or_default();
        let presets = (!self.presets.is_empty()).then(|| {
            format!("[{}]", self.presets.iter().map(|p| format!("{{\"label\":{},\"from\":\"{}\",\"to\":\"{}\"}}", json_str(&p.label), iso(p.range.from), iso(p.range.to))).collect::<Vec<_>>().join(","))
        });
        let placeholder = self.placeholder.as_deref().unwrap_or(t().choose_date_range);
        let button = el("button")
            .attr("type", "button")
            .class("lg-control lg-select-trigger lg-daterange")
            .attr("data-size", self.size)
            .flag("data-invalid", invalid)
            .flag("data-disabled", self.disabled)
            .flag("data-placeholder", text.is_none())
            .attr("aria-haspopup", "dialog")
            .attr("aria-expanded", "false")
            .attr("disabled", self.disabled)
            .attr("data-lg-value", range.from.map(|from| format!("{from}/{}", iso(range.to))))
            .attr("data-lg-placeholder", placeholder)
            .attr("data-lg-presets", presets);
        let button = w.apply(self.options.apply(button).attrs(&self.attrs), false, false).attr("aria-invalid", invalid.then_some("true"));
        (
            button.child(Icon::CALENDAR.size(16).class("lg-select-trigger__icon")).child(el("span").class("lg-select-trigger__value").child(text.as_deref().unwrap_or(placeholder))),
            self.names.as_ref().map(|(from, to)| (el("input").attr("type", "hidden").attr("name", from.as_str()).attr("value", iso(range.from)), el("input").attr("type", "hidden").attr("name", to.as_str()).attr("value", iso(range.to)))),
        )
            .render()
    }
}

impl super::field::Control for DateRangePicker {
    fn control_id(&self) -> Option<&str> {
        self.attrs.get("id")
    }
    fn render_wired(&self, wiring: &Wiring, out: &mut String) {
        self.build(wiring).render_to(out);
    }
}

impl Render for DateRangePicker {
    fn render_to(&self, out: &mut String) {
        self.build(&Wiring::default()).render_to(out);
    }
}
