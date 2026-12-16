use crate::site::*;
use crate::sample::{cover, CoverRatio, RECORDS};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Item and media card", "The two ways to show a record: a row for lists and search results, and a cover-led card for shelves of books, documents and classes.")
        .components(&["Item", "ItemGroup", "MediaCard"])
        .demo("results", "Search results", "A thumbnail, type, title with highlighted terms, source line, excerpt and tags. The title link covers the row; tags stay separately clickable.", results)
        .demo("rows", "Rows with actions", "", rows)
        .demo("covers", "Covers", "A 2:3 cover with the title beneath, in a grid that fits as many columns as the screen allows.", covers)
        .demo("videos", "Video cards", "", videos)
        .a11y(&[
            "Each row or card holds one main link, named by the title. Its hit area is stretched over the whole row with CSS, so pointer users get a large target and screen-reader users get one clear link.",
            "Covers that repeat the title take empty alt text; describe the image only when it adds something.",
            "Use `title_level` to make titles real headings when the list is the main content of the page.",
        ])
}

fn access_badge(access: &str) -> Badge {
    Badge::new(if access == "Open" { "Open access" } else { "Members" }).variant(if access == "Open" { BadgeVariant::Success } else { BadgeVariant::Neutral }).size(BadgeSize::Sm)
}

fn results() -> Markup {
    ItemGroup::new(fragment(RECORDS[..3].iter().enumerate().map(|(i, r)| {
        Item::new(Highlight::new(r.title, "harbour village"))
            .tag("li")
            .title_level(3)
            .href("./item.html")
            .media(el("img").attr("src", cover(r.title, i, CoverRatio::Cover)).attr("alt", ""))
            .eyebrow(r.kind)
            .meta(format!("{}, {}, {}", r.creator, r.place, r.year))
            .description(r.excerpt)
            .clamp(2)
            .tags((access_badge(r.access), Chip::new(r.place).size(ToggleSize::Sm).href("./item.html")))
    })))
    .divided(true)
    .render()
}

fn rows() -> Markup {
    ItemGroup::new((
        Item::new("Siti Rahayu").tag("li").variant(ItemVariant::Outline).media(Avatar::new().name("Siti Rahayu")).meta("Archivist, Yogyakarta").actions(Button::new("Message").size(ButtonSize::Sm).variant(ButtonVariant::Outline)),
        Item::new("Harbour census, 1974.pdf").tag("li").variant(ItemVariant::Outline).media(Icon::FILE.size(20)).meta("64 pages, 12.4 MB").actions(Button::new("Download").size(ButtonSize::Sm).variant(ButtonVariant::Ghost)),
        Item::new("Women's movement").tag("li").variant(ItemVariant::Outline).size(ItemSize::Sm).href("./item.html").actions("48 records"),
    ))
    .render()
}

fn covers() -> Markup {
    Grid::new(fragment(RECORDS[..4].iter().enumerate().map(|(i, r)| {
        let card = MediaCard::new(r.title).tag("li").href("./item.html").image(cover(r.title, i, CoverRatio::Cover)).meta(format!("{}, {}", r.creator, r.year)).badge(access_badge(r.access));
        if r.kind == "Recording" {
            card.kind(MediaKind::Audio)
        } else {
            card
        }
    })))
    .min("150px")
    .gap(5)
    .tag("ul")
    .attr("style", "list-style:none;padding:0;margin:0")
    .render()
}

fn videos() -> Markup {
    let class = |title: &str, index: usize, eyebrow: &str, meta: &str| {
        MediaCard::new(title).href("./item.html").ratio(MediaRatio::Video).kind(MediaKind::Video).image(cover(title, index, CoverRatio::Wide)).eyebrow(eyebrow).meta(meta)
    };
    Grid::new((class("Reading old handwriting", 1, "Class, 48 minutes", "Lesson 3 of 8"), class("Caring for photographs", 3, "Class, 35 minutes", "Lesson 1 of 5"))).min("220px").gap(5).render()
}
