use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Sidebar", "A page shell with a navigation sidebar that becomes a drawer on small screens, plus the table of contents and back-to-top button that go with long pages.")
        .components(&["SidebarLayout", "SidebarTrigger", "SidebarGroup", "SidebarItem", "TableOfContents", "TocItem", "BackToTop"])
        .demo("groups", "Groups and items", "Groups can have a heading and can fold. Items take an icon and a count.", groups)
        .demo("toc", "Table of contents", "Follows the section being read and marks it with aria-current. The links here point at this page's own sections.", toc)
        .a11y(&[
            "The sidebar is a <nav> landmark with a required label. On small screens it opens in a Sheet, with focus trapped and returned on close.",
            "SidebarTrigger reports whether the sidebar is open with aria-expanded.",
            "The current page is marked with aria-current and shown with a bar and a tint.",
            "BackToTop can move focus to the top of the content as well as scrolling, so keyboard users continue from there.",
        ])
        .body(guide)
}

fn groups() -> Markup {
    el("nav")
        .attr("aria-label", "Example sidebar")
        .attr("style", "width:256px;border:1px solid var(--lg-border);border-radius:12px;padding:12px")
        .child((
            SidebarGroup::new(SidebarItem::new("./sidebar.html", "Overview").icon(Icon::HOME.size(16))),
            SidebarGroup::new((
                SidebarItem::new("./sidebar.html", "Press and periodicals").icon(Icon::BOOK.size(16)).active(true).badge(214),
                SidebarItem::new("./sidebar.html", "Oral history").icon(Icon::MUSIC.size(16)).badge(128),
                SidebarItem::new("./sidebar.html", "Maps and plans").icon(Icon::FOLDER.size(16)).badge(19),
            ))
            .label("Collections"),
            SidebarGroup::new((SidebarItem::new("./sidebar.html", "Members"), SidebarItem::new("./sidebar.html", "Settings"))).label("Administration").collapsible(true).closed(true),
        ))
        .render()
}

fn toc() -> Markup {
    row_with(
        "flex-start",
        32,
        TableOfContents::new([TocItem::new("groups", "Groups and items"), TocItem::new("toc", "Table of contents"), TocItem::new("accessibility", "Accessibility"), TocItem::new("api", "API").level(2)])
            .label("In this guide")
            .attr("style", "width:220px"),
    )
    .render()
}

fn guide() -> Markup {
    el("div")
        .class("docs-guide")
        .child(el("p").child(
            "This site is the live example: the sidebar on the left is a SidebarLayout, the button beside the logo is its SidebarTrigger, the list on the right of wide screens is a TableOfContents, and the arrow that appears as you scroll is BackToTop.",
        ))
        .child(
            CodeBlock::new(
                r#"SidebarLayout::new(
    "Documentation",
    SidebarGroup::new((
        SidebarItem::new("/press", "Press and periodicals").active(true),
        SidebarItem::new("/oral-history", "Oral history"),
    ))
    .label("Collections"),
    (
        el("header").child(SidebarTrigger::new()),
        el("main").attr("id", "main").child(content),
        BackToTop::new().focus_id("main"),
    ),
)"#,
            )
            .language("rust"),
        )
        .render()
}
