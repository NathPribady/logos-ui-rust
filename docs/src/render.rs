//! Turns a page definition into a complete HTML document.

use std::collections::BTreeMap;

use crate::api::TypeDoc;
use crate::nav::{self, NavPage};
use crate::site::{extract, inline, Demo, Page, REPO, SITE_TITLE};
use logosid_ui::prelude::*;
use logosid_ui::{ids, locale};

pub type Api = BTreeMap<String, TypeDoc>;

/// The preview and source of one example.
fn example(page_source: &str, demo: &Demo) -> El {
    let code = extract(page_source, demo.id);
    let code_id = format!("{}-code", demo.id);
    let mut e = el("div").class("docs-example").child(el("div").class("docs-example__preview").attr("data-frame", if demo.plain { "plain" } else { "padded" }).child((demo.render)()));
    if !code.is_empty() {
        e = e
            .child(
                el("div")
                    .class("docs-example__bar")
                    .child(Button::new("Show code").variant(ButtonVariant::Ghost).size(ButtonSize::Sm).attr("aria-expanded", "false").attr("aria-controls", code_id.clone()).attr("data-docs-code", true))
                    .child(CopyButton::of(format!("#{code_id} code"))),
            )
            .child(CodeBlock::new(code).language("rust").not_copyable(true).class("docs-example__code").id(code_id).attr("hidden", true));
    }
    e
}

fn dash() -> El {
    el("span").attr("aria-hidden", "true").child("–")
}

/// The constructor, setters and values of one type, from the library's source.
fn api_table(name: &str, api: &Api) -> Option<El> {
    let info = api.get(name)?;
    let mut section = el("section").class("docs-props").child(el("h3").attr("id", format!("api-{name}")).child(name));
    if !info.doc.is_empty() {
        section = section.child(el("p").class("docs-note docs-api-doc").child(inline(&info.doc)));
    }
    if !info.variants.is_empty() {
        let values = fragment(info.variants.iter().enumerate().map(|(i, v)| ((i > 0).then_some(" "), el("code").class("docs-type").child(format!("{name}::{v}")))));
        return Some(section.child(el("p").class("docs-values").child(values)));
    }
    if !info.functions.is_empty() {
        section = section.child(el("ul").class("docs-list docs-functions").children(info.functions.iter().map(|f| el("li").child(el("code").class("docs-prop docs-fn").child(f.name.as_str())).child(" ").child(inline(&f.doc)))));
    }
    if !info.setters.is_empty() {
        let rows = info.setters.iter().map(|m| {
            TR::new((
                TH::row(el("code").class("docs-prop").child(format!(".{}()", m.name))).attr("data-label", "Method"),
                TD::new(el("code").class("docs-type").child(m.takes.as_str())).label("Takes"),
                TD::new(if m.default.is_empty() { dash().render() } else { el("code").class("docs-type").child(m.default.as_str()).render() }).label("Default"),
                TD::new(if m.doc.is_empty() { dash().render() } else { inline(&m.doc) }).label("Description"),
            ))
        });
        section = section.child(
            Table::new((THead::new(TR::new((TH::new("Method"), TH::new("Takes"), TH::new("Default"), TH::new("Description")))), TBody::new(fragment(rows))))
                .caption(format!("Methods of {name}"))
                .caption_hidden(true)
                .stack(true)
                .density(TableDensity::Compact),
        );
    }
    if info.component {
        section = section.child(el("p").class("docs-note").child(inline("Also has `.id()`, `.class()` and `.attr()` for any other attribute of its root element.")));
    }
    Some(section)
}

fn keys(combo: &str) -> Markup {
    fragment(combo.split(" / ").enumerate().map(|(i, alt)| ((i > 0).then(|| el("span").class("docs-keys__or").child(" or ")), fragment(alt.split(" + ").enumerate().map(|(j, part)| ((j > 0).then_some(" + "), Kbd::new(part)))))))
}

fn article(page: &Page, source: &str, api: &Api) -> Markup {
    let section = |id: &str, title: &str| el("section").class("docs-section").child(el("h2").attr("id", id.to_string()).child(title));
    let list = |items: &[&str]| el("ul").class("docs-list").children(items.iter().map(|i| el("li").child(inline(i))));
    let mut header = el("header").class("docs-header").child(el("h1").child(page.title)).child(Lead::new(inline(page.summary)));
    if !page.components.is_empty() {
        header = header.child(Snippet::new("use logosid_ui::prelude::*;").class("docs-import"));
    }
    let mut a = el("article").class("docs-article").child(header);
    if let Some(body) = page.body {
        a = a.child(body());
    }
    for demo in &page.demos {
        a = a.child(section(demo.id, demo.title).child((!demo.description.is_empty()).then(|| el("p").child(inline(demo.description)))).child(example(source, demo)));
    }
    if !page.usage.is_empty() {
        a = a.child(section("usage", "Usage").child(list(page.usage)));
    }
    let has_a11y = !page.a11y.is_empty() || !page.keyboard.is_empty();
    if has_a11y {
        let table = (!page.keyboard.is_empty()).then(|| {
            Table::new((THead::new(TR::new((TH::new("Key"), TH::new("What it does")))), TBody::new(fragment(page.keyboard.iter().map(|(combo, action)| TR::new((TH::row(keys(combo)).class("docs-keys"), TD::new(*action))))))))
                .caption("Keyboard")
                .caption_hidden(true)
                .variant(TableVariant::Plain)
                .density(TableDensity::Compact)
        });
        a = a.child(section("accessibility", "Accessibility").child((!page.a11y.is_empty()).then(|| list(page.a11y))).child(table));
    }
    let documented: Vec<El> = page.components.iter().filter_map(|name| api_table(name, api)).collect();
    if !documented.is_empty() {
        a = a.child(section("api", "API").children(documented));
    }
    let mut toc: Vec<TocItem> = page.demos.iter().map(|d| TocItem::new(d.id, d.title)).collect();
    if !page.usage.is_empty() {
        toc.push(TocItem::new("usage", "Usage"));
    }
    if has_a11y {
        toc.push(TocItem::new("accessibility", "Accessibility"));
    }
    if !page.components.is_empty() {
        toc.push(TocItem::new("api", "API"));
    }
    el("div").class("docs-page").child(a).child((toc.len() > 2).then(|| el("div").class("docs-toc").child(TableOfContents::new(toc).offset(84u32)))).render()
}

/// The navigation, header and footer around a page.
fn shell(current: &str, main: Markup) -> Markup {
    let sidebar = fragment(nav::NAV.iter().map(|group| SidebarGroup::new(fragment(group.pages.iter().map(|p| SidebarItem::new(nav::href(p.slug), p.title).active(p.slug == current)))).label(group.label)));
    let search = Button::new((Icon::SEARCH.size(16), el("span").class("docs-search__text").child("Search"), Kbd::new("Ctrl K").class("docs-search__kbd").attr("aria-hidden", "true").attr("data-lg-mod", true)))
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .class("docs-search")
        .attr("aria-keyshortcuts", "Control+K Meta+K")
        .opens("docs-search");
    let navbar = Navbar::new(())
        .label("Site")
        .brand((SidebarTrigger::new(), NavBrand::new(nav::href(""), "").logo(el("img").class("docs-logo").attr("src", "./logos.svg").attr("width", "55").attr("height", "24").attr("alt", "Logos UI"))))
        .end((search, el("a").class("lg-btn docs-github").attr("data-variant", "ghost").attr("data-size", "sm").attr("href", REPO).child("GitHub"), ThemeToggle::new()));
    let footer = el("footer")
        .class("docs-footer")
        .child(el("p").child(("Logos UI is open source under the MIT licence. Used for Logos ID websites. ", Link::new(REPO, "Source on GitHub"), ".")))
        .child(el("p").child("Demo content is sample data. Map tiles © OpenStreetMap contributors; country shapes from Natural Earth; icons adapted from Lucide (ISC)."));
    let commands = nav::NAV.iter().flat_map(|g| g.pages.iter().map(move |p| CommandItem::new(p.title).id(if p.slug.is_empty() { "home" } else { p.slug }).group(g.label).keywords(p.keywords).href(nav::href(p.slug))));
    (
        SkipLink::new().child("Skip to content"),
        SidebarLayout::new("Documentation", sidebar, (navbar, el("main").attr("id", "main").attr("tabindex", "-1").class("docs-main").child(main), footer)).width(256u32),
        CommandDialog::new("Search the documentation", commands).placeholder("Search components and guides").id("docs-search"),
        BackToTop::new().focus_id("main"),
        Toaster::new(),
    )
        .render()
}

fn head() -> Markup {
    (
        el("meta").attr("name", "theme-color").attr("content", "#ed166b"),
        el("link").attr("rel", "icon").attr("href", "./favicon.ico?v=2").attr("sizes", "any"),
        el("link").attr("rel", "icon").attr("type", "image/png").attr("sizes", "32x32").attr("href", "./icon-32.png?v=2"),
        el("link").attr("rel", "apple-touch-icon").attr("href", "./icon-180.png"),
        el("link").attr("rel", "preconnect").attr("href", "https://fonts.googleapis.com"),
        el("link").attr("rel", "preconnect").attr("href", "https://fonts.gstatic.com").attr("crossorigin", true),
        el("link").attr("rel", "stylesheet").attr("href", "https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap"),
    )
        .render()
}

fn document_with(title: String, description: &str, current: &str, main: Markup) -> String {
    Document::new(title).lang("en").description(description).head(head()).assets(".").stylesheet("./docs.css").script("./docs.js").body_class("docs-shell").body(shell(current, main)).render().into_string()
}

/// A complete page of the site.
pub fn document(entry: &NavPage, page: &Page, source: &str, api: &Api) -> String {
    ids::scope(|| {
        locale::with(&locale::EN_GB, || {
            let main = if page.full { page.body.map(|b| b()).unwrap_or_default() } else { article(page, source, api) };
            let title = if entry.slug.is_empty() { SITE_TITLE.to_string() } else { format!("{} · Logos UI", page.title) };
            document_with(title, page.summary, entry.slug, main)
        })
    })
}

pub fn not_found() -> String {
    ids::scope(|| {
        let main =
            el("div").class("docs-page").child(el("div").class("docs-article").child(el("h1").child("Page not found")).child(el("p").child(("There is no page at this address. ", Link::new(nav::href(""), "Go to the overview"), "."))));
        document_with("Page not found · Logos UI".to_string(), "There is no page at this address.", "404", main.render())
    })
}
