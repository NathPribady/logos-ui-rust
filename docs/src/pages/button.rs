use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Button", "Starts an action: saving, sending, opening a dialog. For going to another page, give it an address with `href` and it becomes a link that looks like a button.")
        .components(&["Button", "ButtonGroup"])
        .demo("variants", "Variants", "One primary button per view marks the main action. Everything else steps down in weight.", variants)
        .demo("sizes", "Sizes and icon buttons", "Icon-only buttons need an `aria_label`. On touch screens every size grows to a 44 pixel target.", sizes)
        .demo("states", "Loading, disabled, with an icon, as a link", "", states)
        .demo("group", "Button group", "", group)
        .usage(&[
            "Label buttons with what happens: “Save changes”, not “Submit”. Keep the same word in the confirmation that follows.",
            "Use danger only for actions that destroy data, and confirm them with an AlertDialog.",
            "A disabled button gives no reason. Where you can, leave it enabled and explain what is missing when it is pressed.",
        ])
        .a11y(&[
            "A native `<button>`, so Enter and Space, form submission and focus work without extra code.",
            "While loading it sets `aria-busy` and ignores clicks, keeping its label so screen readers still announce what it does.",
            "The focus ring is a 2 pixel outline in the brand colour, offset from the button, visible on every background.",
        ])
        .keyboard(&[("Enter / Space", "Activates the button"), ("Tab", "Moves to the next control")])
}

fn variants() -> Markup {
    row((
        Button::new("Save changes"),
        Button::new("Secondary").variant(ButtonVariant::Secondary),
        Button::new("Outline").variant(ButtonVariant::Outline),
        Button::new("Soft").variant(ButtonVariant::Soft),
        Button::new("Ghost").variant(ButtonVariant::Ghost),
        Button::new("Delete").variant(ButtonVariant::Danger),
        Button::new("Read more").variant(ButtonVariant::Link),
    ))
    .render()
}

fn sizes() -> Markup {
    row((
        Button::new("Small").size(ButtonSize::Sm),
        Button::new("Medium"),
        Button::new("Large").size(ButtonSize::Lg),
        Button::new("Pill").pill(true).variant(ButtonVariant::Outline),
        Button::new(Icon::PLUS).size(ButtonSize::Icon).variant(ButtonVariant::Outline).aria_label("Add record"),
        Button::new(Icon::TRASH.size(16)).size(ButtonSize::IconSm).variant(ButtonVariant::Ghost).aria_label("Delete record"),
    ))
    .render()
}

fn states() -> Markup {
    row((
        // The page's own script calls LogosUI.setLoading(button, true) for a moment when this is pressed.
        Button::new("Save changes").attr("data-docs-loading", "1600"),
        Button::new("Disabled").disabled(true),
        Button::new((Icon::DOWNLOAD.size(16), "Download PDF")).variant(ButtonVariant::Outline),
        Button::new("A link styled as a button").variant(ButtonVariant::Outline).href("https://logosid.app"),
    ))
    .render()
}

fn group() -> Markup {
    ButtonGroup::new((
        Button::new("Left").variant(ButtonVariant::Outline),
        Button::new("Centre").variant(ButtonVariant::Outline),
        Button::new("Right").variant(ButtonVariant::Outline),
    ))
    .label("Text alignment")
    .render()
}
