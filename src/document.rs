//! The page shell: `<html>`, `<head>`, the stylesheet, the script, and the theme.

use crate::html::{el, json_str, Markup, Render};
use crate::icons::Icon;
use crate::locale;
use crate::macros::{choices, component};

choices! {
    /// The colour theme. `Auto` follows the visitor's device.
    pub enum Theme { Auto = "auto", Light = "light", Dark = "dark" }
}

/// The key under which the visitor's theme choice is remembered in the browser.
pub const THEME_STORAGE_KEY: &str = "lg-theme";

/// An inline script for `<head>` that applies the remembered theme before first paint, so the page never flashes.
///
/// [`Document`] includes it for you.
pub fn theme_script(storage_key: &str, default_theme: Theme) -> Markup {
    Markup::raw(format!("<script>(function(){{try{{var t=localStorage.getItem({})||{};document.documentElement.setAttribute('data-theme',t)}}catch(e){{}}}})();</script>", json_str(storage_key), json_str(default_theme.as_str())))
}

/// The labels the script needs in the current language, as a `<script type="application/json">` element.
///
/// English is built into the script, so this is only needed for another
/// language. [`Document`] includes it for you.
pub fn locale_script() -> Markup {
    let l = locale::current();
    let m = &l.messages;
    let mut json = String::from("{");
    let mut field = |key: &str, value: &str| {
        if json.len() > 1 {
            json.push(',');
        }
        json.push_str(&json_str(key));
        json.push(':');
        json.push_str(&json_str(value));
    };
    field("tag", l.tag);
    for (key, value) in [
        ("close", m.close),
        ("dismiss", m.dismiss),
        ("notifications", m.notifications),
        ("loading", m.loading),
        ("clear", m.clear),
        ("noResults", m.no_results),
        ("remove", m.remove),
        ("create", m.create),
        ("selectedCount", m.selected_count),
        ("showPassword", m.show_password),
        ("hidePassword", m.hide_password),
        ("removeFile", m.remove_file),
        ("fileTooLarge", m.file_too_large),
        ("fileTypeNotAllowed", m.file_type_not_allowed),
        ("copy", m.copy),
        ("copied", m.copied),
        ("linkCopied", m.link_copied),
        ("showMore", m.show_more),
        ("showLess", m.show_less),
        ("slideOf", m.slide_of),
        ("previousSlide", m.previous_slide),
        ("nextSlide", m.next_slide),
        ("goToSlide", m.go_to_slide),
        ("previous", m.previous),
        ("imageOf", m.image_of),
        ("play", m.play),
        ("pause", m.pause),
        ("mute", m.mute),
        ("unmute", m.unmute),
        ("mapWheelHint", m.map_wheel_hint),
        ("mapTouchHint", m.map_touch_hint),
        ("viewAsTable", m.view_as_table),
        ("viewAsChart", m.view_as_chart),
        ("noData", m.no_data),
        ("rowsSelected", m.rows_selected),
        ("rangeOf", m.range_of),
        ("page", m.page),
        ("pagination", m.pagination),
        ("previousPage", m.previous_page),
        ("nextPage", m.next_page),
        ("invalidDate", m.invalid_date),
        ("chooseDate", m.choose_date),
        ("chooseDateRange", m.choose_date_range),
        ("previousMonth", m.previous_month),
        ("nextMonth", m.next_month),
        ("month", m.month),
        ("year", m.year),
        ("today", m.today),
        ("rating", m.rating),
        ("stars", m.stars),
        ("questionOf", m.question_of),
        ("answerRequired", m.answer_required),
        ("next", m.next),
        ("finish", m.finish),
        ("send", m.send),
        ("stop", m.stop),
        ("valueMissing", m.validation_value_missing),
        ("typeMismatch", m.validation_type_mismatch),
        ("patternMismatch", m.validation_pattern_mismatch),
        ("tooShort", m.validation_too_short),
        ("tooLong", m.validation_too_long),
        ("rangeUnderflow", m.validation_range_underflow),
        ("rangeOverflow", m.validation_range_overflow),
        ("stepMismatch", m.validation_step_mismatch),
        ("badInput", m.validation_bad_input),
        ("decimal", l.decimal),
        ("group", l.group),
        ("dateLong", l.date_long),
        ("monthYear", l.month_year),
        ("dateMedium", l.date_medium),
        ("dateSeparator", l.date_separator),
    ] {
        field(key, value);
    }
    let list = |items: &[&str]| format!("[{}]", items.iter().map(|s| json_str(s)).collect::<Vec<_>>().join(","));
    let order: Vec<&str> = l
        .date_order
        .iter()
        .map(|p| match p {
            locale::DatePart::Day => "d",
            locale::DatePart::Month => "m",
            locale::DatePart::Year => "y",
        })
        .collect();
    json.push_str(&format!(
        ",\"compact\":{},\"months\":{},\"monthsShort\":{},\"weekdays\":{},\"weekdaysShort\":{},\"weekdaysNarrow\":{},\"dateOrder\":{},\"weekStart\":{}}}",
        list(&l.compact),
        list(&l.months),
        list(&l.months_short),
        list(&l.weekdays),
        list(&l.weekdays_short),
        list(&l.weekdays_narrow),
        list(&order),
        l.week_start
    ));
    Markup::raw(format!("<script type=\"application/json\" id=\"lg-locale\">{json}</script>"))
}

component! {
    /// A whole HTML page: the shell every response needs, with the theme and language set up.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let html = Document::new("Archive")
    ///     .description("Search 1,284 records.")
    ///     .assets("/assets")
    ///     .body(Container::new(Heading::new("Archive").level(1)))
    ///     .render();
    /// assert!(html.as_str().contains("<body class=\"lg-app\">"));
    /// ```
    pub struct Document() {
        /// The page title, shown in the browser tab and in search results.
        title: String,
        /// The page's language as a BCP 47 tag. The current locale's tag unless set.
        lang: Option<String>,
        /// A sentence for search results and link previews.
        description: Option<String>,
        /// The theme until the visitor chooses one. `Auto` follows the device.
        theme: Theme = Theme::Auto,
        /// Does not look up a remembered theme choice: the page always uses `theme`.
        fixed_theme: bool,
        /// Extra elements for `<head>`: icons, fonts, social cards.
        head: Markup,
        /// The page content.
        body: Markup,
        /// Class names for `<body>`, after `lg-app`.
        body_class: Option<String>,
    }
}

impl Document {
    /// A page with the given title.
    pub fn new(title: impl Into<String>) -> Self {
        Document::default().title(title)
    }

    /// Links a stylesheet. Call it once for `logos-ui.css` and once more for each file of your own.
    pub fn stylesheet(mut self, href: impl AsRef<str>) -> Self {
        self.children.push(el("link").attr("rel", "stylesheet").attr("href", href.as_ref()));
        self
    }

    /// Loads a script of your own without holding up the page (`defer`).
    pub fn script(mut self, src: impl AsRef<str>) -> Self {
        self.children.push(el("script").attr("src", src.as_ref()).attr("defer", true));
        self
    }

    /// Loads an ES module. The library's own script is one: `.module("/assets/logos-ui.js")`.
    pub fn module(mut self, src: impl AsRef<str>) -> Self {
        self.children.push(el("script").attr("type", "module").attr("src", src.as_ref()));
        self
    }

    /// Links the library's stylesheet and script from the directory they are served from, for example `"/assets"`.
    pub fn assets(self, directory: impl AsRef<str>) -> Self {
        let dir = directory.as_ref().trim_end_matches('/');
        self.stylesheet(format!("{dir}/logos-ui.css")).module(format!("{dir}/logos-ui.js"))
    }
}

impl Render for Document {
    fn render_to(&self, out: &mut String) {
        let l = locale::current();
        out.push_str("<!doctype html>");
        let mut head = el("head")
            .child(el("meta").attr("charset", "utf-8"))
            .child(el("meta").attr("name", "viewport").attr("content", "width=device-width, initial-scale=1"))
            .child(el("title").child(self.title.as_str()))
            .child(self.description.as_deref().map(|d| el("meta").attr("name", "description").attr("content", d)));
        if !self.fixed_theme {
            head = head.child(theme_script(THEME_STORAGE_KEY, self.theme));
        }
        head = head.child(&self.children).child(&self.head);
        let mut body = el("body").class("lg-app").class(self.body_class.as_deref().unwrap_or("")).child(&self.body);
        if l.messages != locale::MESSAGES_EN || l.tag != "en" {
            body = body.child(locale_script());
        }
        el("html").attr("lang", self.lang.as_deref().unwrap_or(l.tag)).attr("data-theme", self.theme).attrs(&self.attrs).child(head).child(body).render_to(out);
    }
}

component! {
    /// A sun or moon button that flips between light and dark, and remembers the choice. Needs the script.
    pub struct ThemeToggle() {
        /// Does not remember the choice between visits.
        forget: bool,
    }
}

impl ThemeToggle {
    /// A theme toggle button.
    pub fn new() -> Self {
        ThemeToggle::default()
    }
}

impl Render for ThemeToggle {
    fn render_to(&self, out: &mut String) {
        el("button")
            .attr("type", "button")
            .class("lg-btn")
            .attr("data-variant", "ghost")
            .attr("data-size", "icon")
            .attr("aria-label", locale::t().toggle_theme)
            .attr("data-lg-theme-toggle", if self.forget { "" } else { THEME_STORAGE_KEY })
            .attrs(&self.attrs)
            .child(Icon::MOON.size(18))
            .render_to(out);
    }
}
