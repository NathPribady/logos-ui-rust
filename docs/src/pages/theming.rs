use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Theming", "Restyle the library by overriding CSS variables. Light and dark themes are built in, and both can be scoped to part of a page.")
        .components(&["Document", "Theme", "ThemeToggle"])
        .demo("themeswitch", "Switching the theme", "This control changes the theme of this site, by calling `LogosUI.setTheme` when it changes.", theme_switch)
        .demo("scopedtheme", "Two themes on one page", "", scoped_theme)
        .demo("rebrand", "A different brand", "Nine token overrides turn the pink, rounded default into a teal, squarer one.", rebrand)
        .body(body)
}

fn sample() -> Card {
    Card::new((
        CardTitle::new("Reading room"),
        CardDescription::new("Open Tuesday to Saturday, nine to five."),
        row((Input::new().attr("aria-label", "Your email").placeholder("you@example.org").attr("style", "flex:1 1 160px"), Button::new("Book a seat"))),
        row((Badge::new("New"), Switch::new("Remind me").checked(true))),
    ))
    .attr("style", "max-width:360px")
}

fn theme_switch() -> Markup {
    // The page's script selects the visitor's current choice and calls LogosUI.setTheme(value) on every change.
    SegmentedControl::new("Colour theme", [("light", "Light"), ("dark", "Dark"), ("auto", "Match the device")]).value("auto").attr("data-docs-theme", true).render()
}

fn scoped_theme() -> Markup {
    let frame = |theme: &str| el("div").attr("data-theme", theme).class("lg-app").attr("style", "padding:16px;border-radius:12px;border:1px solid var(--lg-border);flex:1 1 280px").child(sample());
    row_with("stretch", 16, (frame("light"), frame("dark"))).render()
}

fn rebrand() -> Markup {
    // Any element can redefine tokens for everything inside it.
    let teal = [
        ("--lg-primary", "#0f766e"),
        ("--lg-primary-hover", "#115e59"),
        ("--lg-primary-active", "#134e4a"),
        ("--lg-primary-soft", "#f0fdfa"),
        ("--lg-primary-soft-hover", "#ccfbf1"),
        ("--lg-primary-border", "#99f6e4"),
        ("--lg-ring", "#0f766e"),
        ("--lg-radius", "4px"),
        ("--lg-radius-lg", "6px"),
    ];
    let tokens: String = teal.iter().map(|(name, value)| format!("{name}:{value};")).collect();
    el("div")
        .attr("data-theme", "light")
        .class("lg-app")
        .attr("style", format!("{tokens}padding:16px;border-radius:12px;border:1px solid var(--lg-border);max-width:420px"))
        .child(sample())
        .render()
}

fn body() -> Markup {
    guide((
        h2("tokens", "Everything is a token"),
        p("Colours, type sizes, spacing, radii and shadows are CSS custom properties that start with `--lg-`. Components read them in the browser, so changing a token changes every component, with nothing to rebuild or redeploy but your own stylesheet. Override them after the library's:"),
        code(
            "css",
            r#"
:root {
  --lg-primary: #0f766e;
  --lg-primary-hover: #115e59;
  --lg-primary-soft: #f0fdfa;
  --lg-ring: #0f766e;
  --lg-radius: 4px;
  --lg-font-sans: "Source Sans 3", system-ui, sans-serif;
}
"#,
        ),
        p("When you change a colour, check it again: text and icons need a contrast of 4.5 to 1 against their background, and control borders and focus rings need 3 to 1. The Colours page shows the measured ratios for the built-in palette."),
        h2("dark", "Dark mode"),
        p("Set `data-theme` on the root element to `light`, `dark` or `auto` (follow the device). `Document` writes it for you: `.theme(Theme::Dark)` sets what a first-time visitor gets, and a few bytes of inline script in the head restore a remembered choice before the first paint, so the page never flashes. `ThemeToggle` is a ready-made switch; from your own script, `LogosUI.setTheme(\"dark\")` does the same and remembers it."),
        code(
            "rust",
            r#"
let page = Document::new("Archive")
    .theme(Theme::Auto)
    .assets("/assets")
    .body((Navbar::new(()).actions(ThemeToggle::new()), content));
"#,
        ),
        p("The attribute also works on any element, to theme one section differently from the page. A site with a single fixed theme can call `.fixed_theme(true)` and leave the inline script out."),
    ))
}
