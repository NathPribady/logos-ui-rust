use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Dialog", "A window over the page for a short task or a decision. AlertDialog is the version that demands an answer.")
        .components(&["Dialog", "AlertDialog"])
        .demo("basic", "Dialog", "", basic)
        .demo("sizes", "Sizes", "", sizes)
        .demo("confirm", "Alert dialog", "It cannot be dismissed by clicking outside. Inside a form, confirming submits it. Here a script answers `lg:confirm` instead: the button shows a spinner while the work is done, then the dialog closes.", confirm)
        .usage(&[
            "A dialog interrupts. Use it for one short task; send longer ones to their own page.",
            "Write the question in the title and the outcome on the buttons: “Delete list” and “Keep list”, not “Yes” and “No”.",
            "Prefer Undo (see Toast) over a confirmation whenever the action can be reversed.",
        ])
        .a11y(&[
            "The WAI-ARIA dialog pattern: focus moves in and stays in, the page behind is inert to assistive technology and cannot scroll, and closing returns focus to the button that opened it.",
            "The title names the dialog and the description is read with it.",
            "In an alert dialog, focus starts on the safe choice (Cancel) so Enter cannot destroy anything by accident.",
            "On phones the buttons stack at full width with the main action on top, and long content scrolls inside the dialog.",
        ])
        .keyboard(&[("Escape", "Closes the dialog (not an alert dialog's question)"), ("Tab / Shift + Tab", "Cycles through the controls inside")])
}

fn basic() -> Markup {
    Dialog::new("Suggest a correction")
        .trigger(Button::new("Suggest a correction"))
        .description("Tell us what is wrong with this record. An archivist will review it.")
        .footer((
            Button::new("Cancel").variant(ButtonVariant::Ghost).closes_layer(true),
            // `data-lg-toast` shows a message when the button is pressed. In a real page this button would submit a form.
            Button::new("Send correction").closes_layer(true).attr("data-lg-toast", "Correction sent").attr("data-lg-toast-variant", "success"),
        ))
        .child(col((Field::new("What should change?", Textarea::new().rows(3)), Field::new("Your email", Input::new().kind("email").autocomplete("email")).optional(true))))
        .render()
}

fn sizes() -> Markup {
    row((
        fragment([("sm", DialogSize::Sm), ("md", DialogSize::Md), ("lg", DialogSize::Lg)].map(|(name, size)| {
            Dialog::new(format!("A {name} dialog"))
                .size(size)
                .trigger(Button::new(name).variant(ButtonVariant::Outline))
                .description("The width adapts. On phones every size takes nearly the full width and the buttons stack, main action first.")
                .child("Long content scrolls inside the dialog while the title and actions stay in place.")
        })),
        Dialog::new("A long form").full_screen_on_mobile(true).trigger(Button::new("Full screen on phones").variant(ButtonVariant::Outline)).description("Fills the screen on phones, for forms with many fields.").child("Content"),
    ))
    .render()
}

fn confirm() -> Markup {
    // The confirm button is a submit button: put the dialog in a form (or name one with `.form("id")`) and confirming
    // posts it. Here the page's own script listens for `lg:confirm` instead, waits a moment, then closes the dialog.
    AlertDialog::new("Delete “Harbour workers” and its 24 saved records?", "Delete list", "Keep list")
        .trigger(Button::new("Delete reading list").variant(ButtonVariant::Danger))
        .description("This cannot be undone.")
        .destructive(true)
        .render()
}
