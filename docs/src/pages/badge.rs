use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Badge and avatar", "Small labels for status, format and counts, and a picture or initials for a person.")
        .components(&["Badge", "Avatar", "AvatarGroup"])
        .demo("badges", "Badge", "Pills for status, square tags for formats and years, a dot for live state.", badges)
        .demo("avatars", "Avatar", "Falls back to initials when there is no image or it fails to load.", avatars)
        .usage(&["A badge states a fact; it is not a button. For something clickable or removable, use Chip.", "Keep badge text to one or two words."])
        .a11y(&[
            "Status colours always come with a word, so the meaning survives without colour.",
            "Every badge colour pair meets 4.5 to 1.",
            "An avatar without an image is exposed as an image named after the person.",
        ])
}

fn badges() -> Markup {
    col((
        row_with(
            "center",
            8,
            (
                Badge::new("Primary"),
                Badge::new("Solid").variant(BadgeVariant::Solid),
                Badge::new("Outline").variant(BadgeVariant::Outline),
                Badge::new("Neutral").variant(BadgeVariant::Neutral),
                Badge::new("Open access").variant(BadgeVariant::Success),
                Badge::new("Fragile").variant(BadgeVariant::Warning),
                Badge::new("Restricted").variant(BadgeVariant::Danger),
                Badge::new("New").variant(BadgeVariant::Info),
            ),
        ),
        row_with(
            "center",
            8,
            (
                Badge::new("PDF").shape(BadgeShape::Tag).variant(BadgeVariant::Neutral),
                Badge::new("1961").shape(BadgeShape::Tag).variant(BadgeVariant::Neutral).size(BadgeSize::Sm),
                Badge::new("Online").dot(true).variant(BadgeVariant::Success),
                Badge::new("Draft").dot(true).variant(BadgeVariant::Neutral),
            ),
        ),
    ))
    .render()
}

fn avatars() -> Markup {
    col((
        row((
            Avatar::new().name("Siti Rahayu").size(AvatarSize::Sm),
            Avatar::new().name("Budi Santoso"),
            Avatar::new().name("Maria Tan").size(AvatarSize::Lg),
            Avatar::new().name("Logos ID").size(AvatarSize::Xl).shape(AvatarShape::Square),
        )),
        AvatarGroup::new((
            Avatar::new().name("Siti Rahayu"),
            Avatar::new().name("Budi Santoso"),
            Avatar::new().name("Maria Tan"),
            Avatar::new().name("Three more people").fallback("+3"),
        )),
    ))
    .render()
}
