use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Alert, callout, banner", "Three ways to say something important. An alert reports what just happened, a callout is a note that belongs to the content, a banner speaks for the whole site.")
        .components(&["Alert", "Callout", "Banner"])
        .demo("alerts", "Alert", "For the result of an action or a change in state. It can carry actions and a close button.", alerts)
        .demo("callouts", "Callout", "A static aside inside an article: a method note, an access notice, a content warning.", callouts)
        .demo_plain("banners", "Banner", "A full-width strip at the top of the page. With `storage_key`, a dismissed banner stays dismissed.", banners)
        .usage(&[
            "Say what happened and what to do next, in that order.",
            "For a brief confirmation that needs no action (“Saved”), use a toast.",
            "One banner at a time. Two banners is a sign that neither is important enough.",
        ])
        .a11y(&[
            "Danger and warning alerts are announced immediately (role alert); the others politely (role status). Because of that, render an Alert when the event happens, not on page load. For notes that are always there, use Callout, which is not a live region.",
            "Every tone has an icon and a title, so the meaning does not rest on colour.",
            "Text on each tinted background meets 4.5 to 1 in both themes.",
        ])
}

fn alerts() -> Markup {
    col((
        Alert::new("We will email you when the items are ready, usually within two working days.").title("Your request was sent"),
        Alert::new("Thank you. A receipt is on its way to your inbox.").variant(Tone::Success).title("Payment received"),
        Alert::new("Last entry is at 14:00 because of maintenance.")
            .variant(Tone::Warning)
            .title("The reading room closes early on Friday")
            .actions(Button::new("See opening hours").size(ButtonSize::Sm).variant(ButtonVariant::Outline)),
        Alert::new("The connection dropped. Your text is still here: try saving again.").variant(Tone::Danger).title("We could not save your changes").dismissible(true),
    ))
    .render()
}

fn callouts() -> Markup {
    col_with(
        16,
        Some(620),
        (
            Callout::new("Counts cover material catalogued up to December. Two donated collections are still being processed.").title("About these figures"),
            Callout::new(("The first chapter is open to everyone. ", el("a").class("lg-link").attr("href", "./alert.html").child("Become a member"), " to continue.")).tone(Tone::Primary).title("Members can read the full text"),
            Callout::new("This file includes first-hand accounts of violence.").tone(Tone::Warning).title("Contains distressing material"),
        ),
    )
    .render()
}

fn banners() -> Markup {
    el("div")
        .child(Banner::new("Help us digitise 2,000 more photographs this year.").action(Button::new("Donate").size(ButtonSize::Sm).variant(ButtonVariant::Secondary)))
        .child(Banner::new("The catalogue will be read-only on Sunday from 02:00 to 04:00.").tone(BannerTone::Neutral).dismissible(true).attr("aria-label", "Maintenance notice"))
        .render()
}
