use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Page header", "The top of a page (where am I, what is this, what can I do) and the heading of a section within it.")
        .components(&["PageHeader", "SectionHeader"])
        .demo("header", "Page header", "Every part is optional. Actions sit beside the title on wide screens and under it on phones.", header)
        .demo("sections", "Section header", "", sections)
        .a11y(&[
            "`PageHeader` writes the page's h1 by default. There should be exactly one; set `title_level` to 2 when you use it inside a page, as this demo does.",
            "`SectionHeader`'s `title_level` sets the heading element, so the outline stays in order.",
        ])
}

fn header() -> Markup {
    let here = "./page-header.html";
    PageHeader::new("Interview with a batik workshop owner")
        .title_level(2)
        .breadcrumb(Breadcrumb::new([BreadcrumbItem::new("Home", here), BreadcrumbItem::new("Oral history", here), BreadcrumbItem::current("Interview")]))
        .eyebrow("Recording, 1961")
        .lead("She describes learning wax-resist dyeing from her mother and the workshop's first export order.")
        .meta((Badge::new("Members").variant(BadgeVariant::Neutral), el("span").child("42 minutes"), el("span").child("Javanese and Indonesian")))
        .actions((ShareButton::new().size(ButtonSize::Sm).url("https://logosid.app"), Button::new("Listen").size(ButtonSize::Sm)))
        .render()
}

fn sections() -> Markup {
    col_with(
        24,
        None,
        (
            SectionHeader::new("Recently added").description("New in the library this month.").actions(Button::new("See all").variant(ButtonVariant::Link)),
            SectionHeader::new("From the same collection").title_level(3),
        ),
    )
    .render()
}
