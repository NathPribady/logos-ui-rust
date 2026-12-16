use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Popover and tooltip", "Small layers anchored to a control: a popover you open on purpose, a tooltip that names a control, an info tip for a short explanation, and a hover card that previews a link.")
        .components(&["Popover", "Tooltip", "InfoTip", "HoverCard"])
        .demo("popovers", "Popover", "Opens on click and may contain controls.", popovers)
        .demo("tooltips", "Tooltip", "Appears on hover and on keyboard focus. Text only, and never the only place a piece of information lives.", tooltips)
        .demo("infotips", "Info tip", "The ⓘ button beside a figure. It opens on click or tap, so it works on touch screens, where tooltips do not.", info_tips)
        .demo("hovercards", "Hover card", "A preview of what a link leads to. Everything in it must also be on the linked page.", hover_cards)
        .usage(&[
            "If people need the information to complete a task, put it on the page, not in a tooltip.",
            "Do not put a tooltip on a disabled button; explain nearby why it is disabled.",
        ])
        .a11y(&[
            "Tooltips follow WCAG 1.4.13: they stay while hovered, can be dismissed with Escape, and do not vanish on their own while focused.",
            "A popover is a dialog without a backdrop: focus moves in, Escape closes it and returns focus to its button.",
            "InfoTip announces its text through a status region when opened, so screen-reader users hear it without moving.",
            "HoverCard content is supplementary; it is shown to keyboard users on focus.",
        ])
        .keyboard(&[("Enter / Space", "Opens a popover or info tip"), ("Escape", "Closes the layer")])
}

fn popovers() -> Markup {
    row((
        Popover::new(
            "Display settings",
            Button::new("Display").variant(ButtonVariant::Outline),
            col_with(
                12,
                None,
                (Field::new("Rows per page", Input::new().kind("number").value("25").attr("min", "5").attr("max", "100")), Text::new("Applies to every list.").size(TextSize::Sm).tone(TextTone::Muted)),
            ),
        ),
        Popover::new("About this collection", Button::new("Opens above").variant(ButtonVariant::Ghost), "Flips to the other side when there is no room, and never leaves the screen.").side(Side::Top).align(FloatAlign::Center),
    ))
    .render()
}

fn tooltips() -> Markup {
    row((
        Tooltip::new("Download as PDF", Button::new("Download").variant(ButtonVariant::Outline)),
        Tooltip::new("More about access levels", Button::new(Icon::INFO).variant(ButtonVariant::Ghost).size(ButtonSize::Icon).aria_label("More about access levels")).side(Side::Right),
    ))
    .render()
}

fn info_tips() -> Markup {
    Text::new(("Estimated records: 3,400–4,100 ", InfoTip::new("A range, because two donated collections are still being counted.").label("About this estimate"))).render()
}

fn hover_cards() -> Markup {
    let card = row_with(
        "flex-start",
        12,
        (
            Avatar::new().name("Siti Rahayu"),
            el("div").child((
                Text::new("Siti Rahayu").weight(TextWeight::Semibold).tone(TextTone::Default),
                Text::new("Archivist in Yogyakarta. 128 interviews since 2019.").size(TextSize::Sm).tone(TextTone::Muted),
            )),
        ),
    );
    Text::new(("Interview recorded by ", HoverCard::new(Link::new("./popover.html", "Siti Rahayu"), card), " in March 1961.")).render()
}
