use crate::site::*;
use logosid_ui::locale::{self, Locale};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Localization", "Every built-in label, announcement and date format can follow your language.")
        .demo("switchlanguage", "English and Indonesian", "The date format, month names, upload prompt and pagination labels all change with the locale. This page holds both versions, written by the server, and the control shows one of them.", switch_language)
        .body(body)
}

fn switch_language() -> Markup {
    // On a real site the language comes with the request, and the whole response is rendered inside locale::with.
    // This page holds both versions, each with the labels its script needs, and the control shows one of them.
    let version = |l: &'static Locale, visit: &str, upload: &str, shown: bool| {
        locale::with(l, || {
            el("div")
                .class("docs-lang")
                .attr("lang", l.tag)
                .attr("hidden", !shown)
                .attr("data-lg-kept", !shown)
                .child((Field::new(visit, DatePicker::new().value(Date::new(2026, 8, 17).expect("a real date"))), FileUpload::new().attr("aria-label", upload).multiple(true), Pagination::new(3, 12)))
                .child(el("script").attr("type", "application/json").attr("data-docs-labels", true).child(raw(script_labels())))
                .render()
        })
    };
    col_with(
        16,
        Some(460),
        (
            SegmentedControl::new("Language", [("en", "English"), ("id", "Bahasa Indonesia")]).value("id").attr("data-docs-language", true),
            version(&locale::ID, "Tanggal kunjungan", "Unggah berkas", true),
            version(&locale::EN_GB, "Date of visit", "Upload files", false),
        ),
    )
    .render()
}

/// The labels of the locale in effect, as the JSON that `locale_script` writes for the script.
fn script_labels() -> String {
    let script = locale_script().into_string();
    script[script.find('{').unwrap_or(0)..script.rfind('}').map_or(script.len(), |end| end + 1)].to_string()
}

fn body() -> Markup {
    guide((
        h2("locale", "A locale for each response"),
        p("Components contain some words of their own: “Close”, “Next month”, “No results”, validation messages. They are English by default. To replace them, render the response inside `locale::with`; a complete Indonesian set ships with the crate."),
        code(
            "rust",
            r#"
use logosid_ui::locale;
use logosid_ui::prelude::*;

let html = locale::with(&locale::ID, || {
    Document::new("Arsip").assets("/assets").body(page).render()
});
"#,
        ),
        p("A `Locale` holds a BCP 47 tag, the labels, the names of months and days, how numbers are written, which day starts the week, and the order of day, month and year when a date is typed. `Document` writes the tag to `lang` and hands the script the labels it needs, so a calendar that opens later speaks the same language as the page around it."),
        p("`locale::EN` (the default), `locale::EN_GB` and `locale::ID` are built in. A locale is a plain constant, so making your own, or rewording a single label, is a struct update:"),
        code(
            "rust",
            r#"
use logosid_ui::locale::{Locale, Messages, EN, MESSAGES_EN};

static ARCHIVE: Locale = Locale {
    messages: Messages { no_results: "Nothing found in this collection", ..MESSAGES_EN },
    ..EN
};
"#,
        ),
        p("If every page of a site is in one language, set it once when the server starts with `locale::set_default(&locale::ID)` and forget about it. The library never guesses the language: take it from the route, the account or the `Accept-Language` header, and pass it in."),
        h2("page", "One language for each page"),
        p("The script reads its labels from the document once, so the built-in words of a page are in one language. `LogosUI.init()` reads them again, for sites that replace the page's content without a full load."),
        p("Text you pass in yourself (labels, titles, options) is yours to translate; the library never translates content."),
    ))
}
