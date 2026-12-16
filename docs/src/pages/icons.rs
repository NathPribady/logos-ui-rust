use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Icons", "A small set of line icons that take the colour and size of their surroundings.")
        .components(&["Icon"])
        .demo("allicons", "All icons", "", all_icons)
        .demo("using", "Using an icon", "Icons are hidden from assistive technology by default. Beside a label that is right; alone, name the button, or give the icon role img and an aria-label.", using)
        .body(guide)
}

fn all_icons() -> Markup {
    let mut icons = Icon::ALL.to_vec();
    icons.sort_by_key(|(name, _)| *name);
    el("div").class("icon-grid").children(icons.into_iter().map(|(name, icon)| el("div").child(icon.size(20)).child(format!("Icon::{name}")))).render()
}

fn using() -> Markup {
    row((
        Button::new((Icon::DOWNLOAD.size(16), "Download")).variant(ButtonVariant::Outline),
        Button::new(Icon::HEART).variant(ButtonVariant::Ghost).size(ButtonSize::Icon).aria_label("Add to favourites"),
        Icon::HEART.size(28).attr("style", "color:var(--lg-primary)").attr("role", "img").attr("aria-label", "Favourite"),
    ))
    .render()
}

fn guide() -> Markup {
    el("div")
        .class("docs-guide")
        .child(el("p").child((
            "The icons are the ones the components need, offered so your pages can match. They are plain SVG, drawn with ",
            Code::new("currentColor"),
            ", and each is a constant: the ones you never use are left out of your binary. They are adapted from Lucide (ISC licence). For a larger set, put any SVG next to these with ",
            Code::new("Icon::custom"),
            ".",
        )))
        .render()
}
