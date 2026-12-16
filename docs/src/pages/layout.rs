use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Layout", "Small building blocks for page structure: a centred container, one-direction stacks, responsive grids and sections.")
        .components(&["Container", "Stack", "Grid", "Section", "Separator", "AspectRatio", "ScrollArea"])
        .demo("stacks", "Stack", "Lays children out in one direction with even gaps. With `responsive`, a row becomes a column on phones.", stacks)
        .demo("grids", "Grid", "With `min`, the grid fits as many columns as there is room for, without media queries. With `columns`, the count is fixed on wide screens and drops on narrow ones.", grids)
        .demo("containers", "Container", "", containers)
        .demo_plain("sections", "Section", "", sections)
        .demo("separators", "Separator", "", separators)
        .demo("ratio", "Aspect ratio", "Reserves space for media so the page does not jump while it loads.", ratio)
        .demo("scroll", "Scroll area", "A scrolling box is a keyboard tab stop with a name, so it can be scrolled with the arrow keys.", scroll)
}

fn demo_box(content: impl Render) -> El {
    el("div").class("demo-box").child(content)
}

fn stacks() -> Markup {
    col((
        Stack::row((demo_box("One"), demo_box("Two"), demo_box("Three"))).gap(3).wrap(true),
        Stack::row((Text::new("A row that stacks on phones").weight(TextWeight::Semibold), demo_box("Action"))).gap(3).justify(Justify::Between).align(Align::Center).responsive(true),
    ))
    .render()
}

fn grids() -> Markup {
    col((
        Grid::new(["A", "B", "C", "D", "E"].map(demo_box)).min("160px").gap(3),
        Grid::new((demo_box("1 of 3"), demo_box("2 of 3"), demo_box("3 of 3"))).columns(3).gap(3),
    ))
    .render()
}

fn containers() -> Markup {
    let outline = "outline:1px dashed var(--lg-border-strong)";
    col((
        Container::new(demo_box("narrow: for reading")).size(ContainerSize::Narrow).attr("style", outline),
        Container::new(demo_box("default: 1120 px")).attr("style", outline),
    ))
    .render()
}

fn sections() -> Markup {
    el("div")
        .child(Section::new(Text::new("A plain section.")).padding(SectionPadding::Sm))
        .child(Section::new(Text::new("A tinted section, to separate bands of a landing page.")).tone(SectionTone::Alt).padding(SectionPadding::Sm))
        .render()
}

fn separators() -> Markup {
    col((
        Text::new("Above the line"),
        Separator::new(),
        Stack::row((el("span").child("Left"), Separator::new().orientation(Orientation::Vertical), el("span").child("Right"))).gap(3).align(Align::Center).attr("style", "height:24px"),
    ))
    .render()
}

fn ratio() -> Markup {
    el("div").style("max-width", "360px").child(AspectRatio::new(el("div").class("demo-box").style("height", "100%").child("16 : 9")).ratio(16.0 / 9.0)).render()
}

fn scroll() -> Markup {
    let cities = ["Jakarta", "Bandung", "Yogyakarta", "Surabaya", "Medan", "Makassar", "Jayapura", "Denpasar"];
    ScrollArea::new("Opening hours by branch", cities.map(|city| Text::new(format!("{city}: Tuesday to Saturday, 9:00 to 17:00")).attr("style", "padding:6px 0")))
        .max_height(140)
        .attr("style", "max-width:360px;border:1px solid var(--lg-border);border-radius:10px;padding:12px")
        .render()
}
