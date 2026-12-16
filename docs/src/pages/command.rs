use crate::site::*;
use crate::sample::RECORDS;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Command palette", "A search box over a list of destinations and actions. Inline as a launcher, or as a dialog opened with a shortcut. The search in this site's header is one.")
        .components(&["Command", "CommandDialog", "CommandItem"])
        .demo("inline", "Inline", "Matches labels first, then descriptions, groups and keywords, ignoring case and accents.", inline)
        .demo("palette", "As a dialog", "This one listens for its own shortcut. The default is ⌘K or Ctrl K.", palette)
        .usage(&[
            "A palette is a shortcut for people who know the product. Everything in it must also be reachable through ordinary navigation.",
            "Show the shortcut on the button that opens it, so the keys can be discovered.",
        ])
        .a11y(&[
            "A combobox with a grouped listbox: focus stays in the search field while the arrow keys move the highlight.",
            "The dialog version traps focus and returns it on close.",
            "The empty state is announced.",
        ])
        .keyboard(&[("↑ / ↓", "Moves the highlight"), ("Enter", "Runs the highlighted item"), ("Escape", "Closes the dialog")])
}

fn inline() -> Markup {
    // Choosing an item sends `lg:select` with its id and label; an item with `.href(..)` is a link instead.
    // The page's own script shows the choice in a toast, and switches the theme for the fourth item.
    let mut items = vec![
        CommandItem::new("Go to the overview").group("Go to").icon(Icon::HOME.size(16)).shortcut("G H"),
        CommandItem::new("Browse the library").group("Go to").icon(Icon::BOOK.size(16)).keywords("books catalogue"),
        CommandItem::new("Search the archive").group("Go to").icon(Icon::SEARCH.size(16)).shortcut("/"),
        CommandItem::new("Switch to the dark theme").group("Settings").icon(Icon::MOON.size(16)),
    ];
    items.extend(RECORDS[..4].iter().map(|r| CommandItem::new(r.title).description(format!("{}, {}", r.kind, r.year)).group("Records").icon(Icon::FILE.size(16))));
    col_with(16, Some(520), Command::new("Quick actions", items).placeholder("Type a command or search").attr("style", "border:1px solid var(--lg-border);border-radius:12px")).render()
}

fn palette() -> Markup {
    (
        // Any element with `data-lg-open` opens the palette, and so does its hotkey.
        Button::new(("Open the palette ", Kbd::with_mod("J"))).variant(ButtonVariant::Outline).attr("data-lg-open", "record-palette"),
        CommandDialog::new("Jump to a record", RECORDS.iter().map(|r| CommandItem::new(r.title).id(r.id).description(format!("{}, {}, {}", r.kind, r.place, r.year)).group(r.kind)))
            .hotkey("mod+j")
            .placeholder("Search records")
            .id("record-palette"),
    )
        .render()
}
