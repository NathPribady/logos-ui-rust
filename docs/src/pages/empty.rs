use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Empty state", "What to show when there is nothing to show: say why, and offer the next step.")
        .components(&["Empty"])
        .demo("basic", "Empty states", "With a dashed frame for an area inside a page, or plain inside a card.", basic)
        .usage(&[
            "Tell first-time emptiness (“nothing here yet”) apart from no results (“nothing matches”): the next step differs.",
            "Repeat the search words in the title, so people can see what was actually searched.",
        ])
        .a11y(&[
            "The icon is decorative. When results change without a page load, announce it with a status region, as the Data table does.",
        ])
}

fn basic() -> Markup {
    col((
        Empty::new("No records match “harbor census 1874”")
            .icon(Icon::SEARCH)
            .description("Check the spelling, try fewer words, or remove a filter.")
            .actions(Button::new("Clear filters").variant(ButtonVariant::Outline)),
        Empty::new("Your reading list is empty").plain(true).icon(Icon::INBOX).description("Save records here to come back to them.").actions(Button::new("Browse the catalogue")),
    ))
    .render()
}
