use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Accessibility", "What the library guarantees, what remains your job, and how it is tested.")
        .body(body)
}

fn body() -> Markup {
    guide((
        h2("target", "The target"),
        p("The library is built to meet WCAG 2.2 at level AA. That is a property of whole pages, not of components, so the components carry as much of it as they can and this page says what is left to you."),
        h2("built-in", "What the components do"),
        list(&[
            "**Native elements first.** Buttons are buttons, checkboxes are checkboxes, the slider is a range input. Custom widgets follow the WAI-ARIA Authoring Practices: dialog, menu, tabs, combobox, listbox, tree, calendar grid, toolbar, window splitter.",
            "**Keyboard.** Everything that works with a pointer works with the keyboard, focus is always visible as a 2 pixel ring, overlays trap focus and return it, and Escape closes them. Each page lists its keys.",
            "**Nothing hidden, nothing to drag.** What takes focus stays clear of a sticky header and a bottom bar (WCAG 2.4.11), and whatever can be dragged also answers a press: sliders, dividers, drawers, carousels and maps (2.5.7).",
            "**Contrast.** Text meets 4.5 to 1 and control borders, focus rings and chart marks meet 3 to 1, in light and dark. Selected and current states never rely on colour alone: they add a bar, an underline, a check mark or a fill.",
            "**Touch.** On touch screens, buttons, links in menus, tabs and form rows grow to 44 pixels (slider thumbs to 28, above the 24 pixel minimum), and inputs use 16 pixel text so iOS does not zoom the page.",
            "**Motion.** Animations are short and stop when the device asks for reduced motion. Nothing moves by itself: the carousel has no autoplay.",
            "**Reflow and zoom.** Layouts work from 320 pixels wide and at 200% zoom. Wide tables and code scroll inside their own focusable region instead of the page.",
            "**Announcements.** Toasts, result counts, copy confirmations and chart values are sent to screen readers through live regions, in the language you set.",
            "**Forced colours.** In Windows high-contrast mode, states that depend on fills get outlines or system colours.",
            "**Before the script.** What the server sends is already the finished markup: headings, labels, states and links are in place before any script runs, and forms, links, disclosure and scrolling work without it.",
        ]),
        h2("yours", "What is left to you"),
        list(&[
            "Give every field a label (use `Field`), every icon-only button an `aria_label`, and every image a text alternative.",
            "Use one `h1` per page and keep heading levels in order; components that write headings let you set the level.",
            "Charts and maps need a title that says what they show, and the same numbers as a table. The chart components include the table view; for `MapPoints` and `GeoMap` you supply it.",
            "When you override colour tokens, measure the contrast again.",
            "Write link and button text that makes sense out of context.",
            "Text you pass to a component is escaped. HTML you pass with `raw` is yours to check: never put a visitor's words there.",
        ]),
        h2("tested", "How it is checked"),
        p("Every page of this documentation is run through axe-core in a real browser, in light and dark themes, as part of the build, and widgets have keyboard tests. A second check covers what axe cannot see: that every control visibly changes when it takes focus, in high-contrast mode too, that none is hidden, that wider text spacing cuts nothing off, and the contrast of borders, focus rings and chart colours. The markup of every example is also compared with what the React library renders, so the two stay one design. Automated checks find perhaps a third of real problems, so the patterns were also written against the Authoring Practices and reviewed by hand with a keyboard. No library can promise conformance for your pages: test your own screens with a keyboard and a screen reader."),
    ))
}
