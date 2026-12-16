use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Copy and share", "A button that copies text and confirms it, and a share menu that needs no third-party scripts.")
        .components(&["CopyButton", "ShareButton"])
        .demo("copy", "Copy button", "The icon becomes a check mark for two seconds and “Copied” is announced.", copy)
        .demo("share", "Share button", "Copies the link, opens the device's share sheet where one exists, or opens a network's share page in a new tab.", share)
        .a11y(&[
            "The confirmation is announced through a polite live region; it does not move focus.",
            "The share menu is a Menu: arrow keys move, Enter opens the destination, Escape closes it.",
        ])
}

fn copy() -> Markup {
    row((
        CopyButton::new("https://logosid.app/records/r05"),
        CopyButton::new("https://logosid.app/records/r05").variant(ButtonVariant::Outline).child("Copy link"),
        // The text can change up to the moment of the press: the page's own script writes the time into
        // the button's `data-lg-copy` attribute just before.
        CopyButton::new("").variant(ButtonVariant::Soft).child("Copy the current time").attr("data-docs-now", true),
    ))
    .render()
}

fn share() -> Markup {
    row((
        ShareButton::new().url("https://logosid.app").title("Logos ID").align(FloatAlign::Start),
        ShareButton::new()
            .url("https://logosid.app")
            .title("Logos ID")
            .channels([ShareChannel::Copy, ShareChannel::Whatsapp, ShareChannel::Email])
            .variant(ButtonVariant::Ghost)
            .align(FloatAlign::Start)
            .child("Send to a friend"),
    ))
    .render()
}
