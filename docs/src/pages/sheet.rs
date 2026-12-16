use crate::site::*;
use crate::sample::RECORD_TYPES;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Sheet and drawer", "Panels that slide in from an edge. A sheet holds navigation or details; a drawer is the bottom sheet for phones, which can be dragged away.")
        .components(&["Sheet", "Drawer"])
        .demo("sides", "Sheet", "", sides)
        .demo("filters", "Drawer", "Drag the grip down, press Escape, or tap outside to close. The usual home for filters on a phone.", filters)
        .a11y(&[
            "Both are modal dialogs with the same focus handling as Dialog.",
            "Dragging is a shortcut, never the only way: the close button and Escape always work (WCAG 2.5.7).",
        ])
        .keyboard(&[("Escape", "Closes the panel")])
}

fn sides() -> Markup {
    row([("right", SheetSide::Right), ("left", SheetSide::Left), ("top", SheetSide::Top), ("bottom", SheetSide::Bottom)].map(|(name, side)| {
        Sheet::new(format!("A sheet from the {name}"))
            .side(side)
            .trigger(Button::new(name).variant(ButtonVariant::Outline))
            .description("Use the long edges for navigation and detail, the short ones for brief notices.")
            .child("Content")
    }))
    .render()
}

fn filters() -> Markup {
    Drawer::new("Filters")
        .trigger(Button::new("Filters"))
        .footer(Button::new("Show results").full_width(true).closes_layer(true))
        .child(CheckboxGroup::new("Type", RECORD_TYPES.iter().map(|t| (*t, *t))).value(["Photograph"]))
        .render()
}
