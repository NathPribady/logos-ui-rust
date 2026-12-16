use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Toast", "A brief message that appears, confirms, and leaves. Put one `Toaster` on the page, then call `LogosUI.toast()` from any script, or give a button `data-lg-toast` and write no script at all.")
        .components(&["Toaster", "Toast"])
        .demo("variants", "Variants", "", variants)
        .demo("withaction", "With an action, or following a promise", "A toast with an action stays for ten seconds instead of five.", with_action)
        .usage(&[
            "Use toasts for confirmations people can afford to miss. Anything they must read or act on belongs in the page, as an Alert or a Dialog.",
            "Keep it to a few words, and repeat the verb of the action: “Publish” leads to “Published”.",
            "Offer Undo instead of asking “Are you sure?” wherever an action can be reversed.",
        ])
        .a11y(&[
            "Toasts are announced through a live region: errors assertively, the rest politely. Focus does not move.",
            "The timer pauses while the pointer or keyboard focus is on a toast, so there is time to read it and reach its action (WCAG 2.2.1).",
            "The region is a landmark named “Notifications”, and every toast has a dismiss button.",
        ])
        .keyboard(&[("Escape", "Dismisses the focused toast")])
}

fn variants() -> Markup {
    // `data-lg-toast` on any button or link shows a message when it is pressed. From your own script,
    // call LogosUI.toast("Added to your reading list") or LogosUI.toast.success(title, description).
    let demo = |label: &str, title: &str| Button::new(label).variant(ButtonVariant::Outline).attr("data-lg-toast", title.to_string());
    row((
        demo("Plain", "Added to your reading list"),
        demo("Success", "Changes saved").attr("data-lg-toast-variant", "success").attr("data-lg-toast-description", "The record is now public."),
        demo("Error", "Could not upload").attr("data-lg-toast-variant", "danger").attr("data-lg-toast-description", "The file is larger than 10 MB."),
        demo("Warning", "You are offline").attr("data-lg-toast-variant", "warning").attr("data-lg-toast-description", "Changes will be saved when you reconnect."),
    ))
    .render()
}

fn with_action() -> Markup {
    // These three are wired up by the page's own script:
    //   LogosUI.toast({ title: "Record removed from the list", action: { label: "Undo", onClick: () => LogosUI.toast("Restored") } })
    //   LogosUI.toast.promise(request, { loading: "Preparing your download", success: "Download ready", error: "Could not prepare the download" })
    //   LogosUI.toast.dismiss()
    row((
        Button::new("With undo").variant(ButtonVariant::Outline).attr("data-docs-toast", "undo"),
        Button::new("Follow a promise").variant(ButtonVariant::Outline).attr("data-docs-toast", "promise"),
        Button::new("Dismiss all").variant(ButtonVariant::Ghost).attr("data-docs-toast", "dismiss"),
    ))
    .render()
}
