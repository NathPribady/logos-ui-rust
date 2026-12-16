use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Menu", "A list of actions behind a button, on right-click, or across a menu bar.")
        .components(&["Menu", "MenuItem", "MenuCheckboxItem", "MenuRadioGroup", "MenuLabel", "MenuSeparator", "ContextMenu", "Menubar", "MenubarMenu"])
        .demo("basic", "Dropdown menu", "", basic)
        .demo("choices", "Checkbox and radio items", "For view options. The menu stays open while you tick, so several options can be changed at once.", choices)
        .demo("context", "Context menu", "Everything in a context menu must also be reachable another way; many people never discover right-click.", context)
        .demo("bar", "Menu bar", "For application-style screens. Arrow keys move along the bar and into each menu.", bar)
        .usage(&[
            "A menu holds actions. To choose a value for a form field, use Select.",
            "Group with separators and labels once there are more than about seven items.",
            "Menus are one level deep on purpose: submenus are hard to use with a pointer, a keyboard or a screen reader.",
        ])
        .a11y(&[
            "The WAI-ARIA menu button pattern, with menuitem, menuitemcheckbox and menuitemradio roles.",
            "Typing a letter jumps to the item that starts with it; disabled items stay focusable so they are announced.",
            "Destructive items are marked by an icon and wording as well as the danger colour.",
        ])
        .keyboard(&[("Enter / Space / ↓", "Opens the menu on its first item"), ("↑", "Opens the menu on its last item"), ("↑ / ↓", "Moves between items"), ("Home / End", "Jumps to the first or last item"), ("A–Z", "Jumps to a matching item"), ("Escape", "Closes the menu and returns focus to the button"), ("← / →", "In a menu bar, moves to the previous or next menu"), ("Shift + F10", "Opens a context menu from the keyboard")])
}

fn basic() -> Markup {
    // A menu item is a button that sends `lg:select`, a link when it has `href`, or a submit button inside a form
    // (`.kind(ButtonType::Submit).name("action").value("delete")`). Here `data-lg-toast` shows a message instead.
    row((
        Menu::new(
            Button::new("Actions").variant(ButtonVariant::Outline),
            (
                MenuItem::new("Download").icon(Icon::DOWNLOAD.size(16)).shortcut("Ctrl D").attr("data-lg-toast", "Download started"),
                MenuItem::new("Copy citation").icon(Icon::COPY.size(16)).attr("data-lg-toast", "Citation copied"),
                MenuItem::new("Share").icon(Icon::SHARE.size(16)).href("./share.html"),
                MenuSeparator::new(),
                MenuItem::new("Remove from list").icon(Icon::TRASH.size(16)).danger(true).attr("data-lg-toast", "Removed from list"),
            ),
        ),
        Menu::new(
            Button::new(Icon::MORE_HORIZONTAL).variant(ButtonVariant::Ghost).size(ButtonSize::Icon).aria_label("More actions"),
            (MenuItem::new("Rename"), MenuItem::new("Duplicate"), MenuItem::new("Move (no other lists)").disabled(true)),
        )
        .align(FloatAlign::End),
    ))
    .render()
}

fn choices() -> Markup {
    // Choices send `lg:change`: a tick box keeps the menu open, a radio item closes it. With a `name` they also
    // travel with a form.
    Menu::new(
        Button::new("View options").variant(ButtonVariant::Outline),
        (
            MenuRadioGroup::new("relevance", [("relevance", "Relevance"), ("newest", "Newest first"), ("oldest", "Oldest first")]).label("Sort by"),
            MenuSeparator::new(),
            MenuLabel::new("Show"),
            MenuCheckboxItem::new("Covers").checked(true),
            MenuCheckboxItem::new("Exact dates"),
        ),
    )
    .render()
}

fn context() -> Markup {
    ContextMenu::new(
        el("div").class("demo-box").attr("tabindex", "0").style("min-height", "96px").child("Right-click here, long-press on a touch screen, or focus and press Shift + F10"),
        (
            MenuItem::new("Open").attr("data-lg-toast", "Opened"),
            MenuItem::new("Add to reading list").attr("data-lg-toast", "Added to your list"),
            MenuItem::new("Copy link").attr("data-lg-toast", "Link copied"),
        ),
    )
    .label("Record actions")
    .render()
}

fn bar() -> Markup {
    Menubar::new(
        "Document",
        [
            MenubarMenu::new("File", (MenuItem::new("New list").shortcut("Ctrl N"), MenuItem::new("Open").shortcut("Ctrl O"), MenuSeparator::new(), MenuItem::new("Export as PDF"))),
            MenubarMenu::new("Edit", (MenuItem::new("Undo").shortcut("Ctrl Z"), MenuItem::new("Redo").shortcut("Ctrl Y"))),
            MenubarMenu::new("View", (MenuItem::new("Zoom in"), MenuItem::new("Zoom out"))),
        ],
    )
    .render()
}
