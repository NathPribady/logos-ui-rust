use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Toolbar", "Groups a row of related controls into a single tab stop, so keyboard users do not have to tab through every button.")
        .components(&["Toolbar", "ToolbarSeparator"])
        .demo("basic", "A toolbar", "", basic)
        .usage(&[
            "Use it for three or more controls that act on the same thing. Two buttons do not need a toolbar.",
        ])
        .a11y(&[
            "role toolbar with a required label. Only one control is in the tab order at a time; the arrow keys move between them.",
            "Text fields inside a toolbar keep their own arrow keys.",
        ])
        .keyboard(&[("Tab", "Enters the toolbar, then leaves it"), ("← / →", "Moves to the previous or next control"), ("Home / End", "Jumps to the first or last control")])
}

fn basic() -> Markup {
    let tool = |label: &str, icon: Icon| Button::new(icon.size(16)).variant(ButtonVariant::Ghost).size(ButtonSize::IconSm).aria_label(label);
    Toolbar::new(
        "Document actions",
        (
            Toggle::new("Highlight").size(ToggleSize::Sm),
            ToolbarSeparator::new(),
            tool("Copy", Icon::COPY),
            tool("Download", Icon::DOWNLOAD),
            tool("Share", Icon::SHARE),
            ToolbarSeparator::new(),
            tool("Delete", Icon::TRASH),
        ),
    )
    .render()
}
