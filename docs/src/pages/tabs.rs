use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Tabs", "Switches between views of the same thing without leaving the page.")
        .components(&["Tabs"])
        .demo("line", "Line tabs", "", line)
        .demo("pills", "Pill tabs", "", pills)
        .demo("vertical", "Vertical", "Becomes a horizontal row on phones.", vertical)
        .usage(&[
            "Tabs are for parallel views of one subject. To move between pages, use links (NavLink, SidebarItem).",
            "Keep labels to one or two words, and do not hide essential content in the last tab.",
        ])
        .a11y(&[
            "The WAI-ARIA tabs pattern with automatic activation: one tab stop, arrow keys switch tabs, and Tab moves into the panel.",
            "The current tab is marked with an underline or a fill as well as a colour.",
            "A tab row that is too wide scrolls sideways instead of wrapping.",
        ])
        .keyboard(&[("← / →", "Selects the previous or next tab (↑ / ↓ when vertical)"), ("Home / End", "Selects the first or last tab"), ("Tab", "Moves from the tab into its panel")])
}

fn line() -> Markup {
    Tabs::new("Record sections")
        .value("about")
        .tab("about", "About", Text::new("Recorded in Yogyakarta in March 1961 by the oral history team."))
        .tab("transcript", "Transcript", Text::new("The transcript runs to twelve pages and is available to members."))
        .tab("related", "Related records", Text::new("Three interviews from the same workshop."))
        .tab_disabled("rights", "Rights")
        .render()
}

fn pills() -> Markup {
    let mut tabs = Tabs::new("Result type").variant(TabsVariant::Pills).value("all").tab("all", "All", Text::new("Everything. On a narrow screen the row of tabs scrolls sideways."));
    for (value, label) in [("books", "Books"), ("photos", "Photographs"), ("audio", "Recordings"), ("papers", "Newspapers"), ("docs", "Documents")] {
        tabs = tabs.tab(value, label, Text::new(format!("Only {value}.")));
    }
    tabs.render()
}

fn vertical() -> Markup {
    col_with(
        16,
        Some(560),
        Tabs::new("Settings")
            .orientation(Orientation::Vertical)
            .value("profile")
            .tab("profile", "Profile", Text::new("Your name and photo."))
            .tab("notifications", "Notifications", Text::new("What we email you about."))
            .tab("privacy", "Privacy", Text::new("Who can see your reading lists.")),
    )
    .render()
}
