use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Navbar and footer", "The frame of a site: a header that collapses to a menu on small screens, a footer of link columns, and a bottom bar for app-like phone layouts.")
        .components(&["Navbar", "NavBrand", "NavLink", "NavDropdown", "NavDropdownLink", "Footer", "FooterColumn", "FooterLink", "BottomNav", "BottomNavItem"])
        .demo_plain("header", "Navbar", "Narrow the window: below 1024 pixels the links move behind a menu button. `collapse_at` can lower that to 768.", header)
        .demo_plain("sitefooter", "Footer", "", site_footer)
        .demo("bottom", "Bottom navigation", "Three to five top-level destinations, each with an icon and a label. Shown on phones only unless `always_visible` is set.", bottom)
        .usage(&[
            "Keep the header to five or six links; the rest belongs in the footer or a dropdown.",
            "Mark the current section with `active`. It adds an underline, not just colour.",
            "Leave room for the bottom bar: pad the page by var(--lg-bottom-nav-height).",
        ])
        .a11y(&[
            "The header's links are in a <nav> landmark with a name; give each navigation on the page a different label.",
            "The menu button reports its state with aria-expanded, and Escape closes the menu and returns focus to the button.",
            "Dropdowns are disclosure buttons that reveal plain links, not ARIA menus, which is what screen-reader users expect from site navigation.",
            "The current page is marked with aria-current.",
        ])
        .keyboard(&[("Enter / Space", "Opens a dropdown or the mobile menu"), ("Escape", "Closes it and returns focus to its button")])
}

fn header() -> Markup {
    Navbar::new((
        NavLink::new("./navbar.html", "Library").active(true),
        NavLink::new("./navbar.html", "Classes"),
        NavDropdown::new(
            "Projects",
            (
                NavDropdownLink::new("./navbar.html", "Langka").icon(Icon::BOOK.size(18)).description("Rare books, read online"),
                NavDropdownLink::new("./navbar.html", "Gerwani").icon(Icon::SEARCH.size(18)).description("An encyclopedia of the women's movement"),
            ),
        ),
        NavLink::new("./navbar.html", "About"),
    ))
    .not_sticky(true)
    .label("Example site")
    .brand(NavBrand::new("./navbar.html", "Archive").logo(el("img").attr("src", "./logos.svg").attr("width", "55").attr("height", "24").attr("alt", "")))
    .end((ThemeToggle::new(), Button::new("Donate").size(ButtonSize::Sm)))
    .render()
}

fn site_footer() -> Markup {
    Footer::new((
        FooterColumn::new("Explore", (FooterLink::new("./navbar.html", "Library"), FooterLink::new("./navbar.html", "Classes"), FooterLink::new("./navbar.html", "Encyclopedia"))),
        FooterColumn::new("Organisation", (FooterLink::new("./navbar.html", "About"), FooterLink::new("./navbar.html", "Contact"))),
        FooterColumn::new("Legal", (FooterLink::new("./navbar.html", "Privacy"), FooterLink::new("./navbar.html", "Terms"))),
    ))
    .brand((Text::new("Logos ID").weight(TextWeight::Semibold).tone(TextTone::Default), Text::new("An open library and archive.").size(TextSize::Sm).tone(TextTone::Muted)))
    .bottom("Text is sample content for this demo.")
    .render()
}

fn bottom() -> Markup {
    // The transform makes this frame the reference for the bar's fixed position, as a phone screen would be.
    el("div")
        .class("demo-phone")
        .attr("style", "height:220px;position:relative;transform:translateZ(0);background:var(--lg-bg-alt)")
        .child(Text::new("On phones the bar sits at the bottom edge, inside the safe area.").size(TextSize::Sm).attr("style", "padding:16px"))
        .child(
            BottomNav::new(
                "Sections",
                [
                    BottomNavItem::new("Home", Icon::HOME, "./navbar.html").active(true),
                    BottomNavItem::new("Search", Icon::SEARCH, "./navbar.html"),
                    BottomNavItem::new("Library", Icon::BOOK, "./navbar.html").badge(3),
                    BottomNavItem::new("Account", Icon::USER, "./navbar.html"),
                ],
            )
            .always_visible(true),
        )
        .render()
}
