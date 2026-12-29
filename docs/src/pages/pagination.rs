use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Breadcrumb and pagination", "Where you are in the site, and which page of a long list you are on.")
        .components(&["Breadcrumb", "BreadcrumbItem", "Pagination"])
        .demo("crumbs", "Breadcrumb", "The last item is the current page and is not a link. Long trails wrap.", crumbs)
        .demo("pages", "Pagination", "Fewer page numbers are shown on phones, so the row always fits.", pages)
        .demo("pagelinks", "Pagination with links", "With `href` the pages are real links: they can be opened in a new tab and followed by search engines, and they work without the script.", page_links)
        .a11y(&[
            "Both are <nav> landmarks with their own names.",
            "The current page has aria-current and an inverse fill; the previous and next buttons are named and disabled at the ends.",
            "Breadcrumb separators are decorative and hidden from assistive technology.",
        ])
}

fn crumbs() -> Markup {
    col((
        Breadcrumb::new([
            BreadcrumbItem::new("Home", "./pagination.html"),
            BreadcrumbItem::new("Oral history", "./pagination.html"),
            BreadcrumbItem::new("Weavers and dyers", "./pagination.html"),
            BreadcrumbItem::current("Interview with a batik workshop owner"),
        ]),
        Breadcrumb::new([BreadcrumbItem::new("Library", "./pagination.html"), BreadcrumbItem::new("Books", "./pagination.html"), BreadcrumbItem::current("Reading rooms for every village")]).label("Breadcrumb with a chevron").separator("›"),
    ))
    .render()
}

fn pages() -> Markup {
    // Without `href` the page numbers are buttons that send `lg:page`; the page's own script redraws nothing here,
    // it only reports the page. With `href` (below) each number is a link and the server renders the next page.
    col((Pagination::new(6, 24), Text::new("Page 6 of 24").size(TextSize::Sm).tone(TextTone::Muted).attr("role", "status"))).render()
}

fn page_links() -> Markup {
    Pagination::new(2, 5).label("Pages, as links").href("./pagination.html#page-{page}").render()
}
