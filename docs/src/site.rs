//! The page model of the documentation site and the HTML around every page.

use logosid_ui::prelude::*;

pub const REPO: &str = "https://github.com/NathPribady/logos-ui-rust";
pub const SITE_TITLE: &str = "Logos UI: Rust components for Logos ID";

/// One live example. Its source is the function `render` points at, read from the page's own file.
pub struct Demo {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub render: fn() -> Markup,
    /// Drops the padded frame, for examples that are full-width layouts.
    pub plain: bool,
}

/// One documentation page.
#[derive(Default)]
pub struct Page {
    pub title: &'static str,
    /// One or two sentences: what it is and when to reach for it.
    pub summary: &'static str,
    /// Types documented here; their tables are generated from the library's source.
    pub components: &'static [&'static str],
    pub demos: Vec<Demo>,
    pub usage: &'static [&'static str],
    pub a11y: &'static [&'static str],
    pub keyboard: &'static [(&'static str, &'static str)],
    /// Free-form content, for guides. Rendered after the summary.
    pub body: Option<fn() -> Markup>,
    /// Hands the whole main area to `body`, for the overview and other pages with their own layout.
    pub full: bool,
}

impl Page {
    pub fn new(title: &'static str, summary: &'static str) -> Page {
        Page { title, summary, ..Page::default() }
    }
    pub fn components(mut self, names: &'static [&'static str]) -> Page {
        self.components = names;
        self
    }
    pub fn demo(mut self, id: &'static str, title: &'static str, description: &'static str, render: fn() -> Markup) -> Page {
        self.demos.push(Demo { id, title, description, render, plain: false });
        self
    }
    /// An example without the padded frame.
    pub fn demo_plain(mut self, id: &'static str, title: &'static str, description: &'static str, render: fn() -> Markup) -> Page {
        self.demos.push(Demo { id, title, description, render, plain: true });
        self
    }
    pub fn usage(mut self, items: &'static [&'static str]) -> Page {
        self.usage = items;
        self
    }
    pub fn a11y(mut self, items: &'static [&'static str]) -> Page {
        self.a11y = items;
        self
    }
    pub fn keyboard(mut self, rows: &'static [(&'static str, &'static str)]) -> Page {
        self.keyboard = rows;
        self
    }
    pub fn body(mut self, body: fn() -> Markup) -> Page {
        self.body = Some(body);
        self
    }
    pub fn full(mut self, body: fn() -> Markup) -> Page {
        self.body = Some(body);
        self.full = true;
        self
    }
}

/// A wrapping row of things, for examples that show several variants side by side.
pub fn row(children: impl Render) -> El {
    el("div").style("display", "flex").style("flex-wrap", "wrap").style("align-items", "center").style("gap", "12px").child(children)
}

/// A row with another alignment (`flex-start`, `flex-end`, `stretch`) or gap.
pub fn row_with(align: &str, gap: u32, children: impl Render) -> El {
    el("div").style("display", "flex").style("flex-wrap", "wrap").style("align-items", align).style("gap", format!("{gap}px")).child(children)
}

/// Stacks example content with even spacing.
pub fn col(children: impl Render) -> El {
    col_with(16, None, children)
}

/// A column with another gap and an optional width limit in pixels.
pub fn col_with(gap: u32, max: Option<u32>, children: impl Render) -> El {
    el("div").style("display", "flex").style("flex-direction", "column").style("gap", format!("{gap}px")).style_opt("max-width", max.map(|m| format!("{m}px"))).style("min-width", "0").child(children)
}

/// Text with `code` between backticks.
pub fn inline(text: &str) -> Markup {
    let mut out = Markup::new();
    for (i, part) in text.split('`').enumerate() {
        if i % 2 == 1 {
            out.push(Code::new(part));
        } else {
            out.push(part);
        }
    }
    out
}

/// The source of one top-level function in a page file.
pub fn extract(source: &str, name: &str) -> String {
    let start = match source.find(&format!("\nfn {name}(")) {
        Some(i) => i + 1,
        None => return String::new(),
    };
    match source[start..].find("\n}\n") {
        Some(end) => source[start..start + end + 2].to_string(),
        None => source[start..].trim_end().to_string(),
    }
}

/// Today's date (UTC), for the examples that depend on it. The library itself has no clock: a server passes
/// the date of each request.
pub fn today() -> logosid_ui::dates::Date {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    logosid_ui::dates::Date::from_days((seconds / 86_400) as i64)
}

/// The frame of a guide: headings, paragraphs and code samples.
pub fn guide(parts: impl Render) -> Markup {
    el("div").class("docs-guide").child(parts).render()
}

/// A section heading of a guide, with the id the table of contents links to.
pub fn h2(id: &str, text: &str) -> El {
    el("h2").attr("id", id).child(text)
}

/// A paragraph. Text between backticks is set as code.
pub fn p(text: &str) -> El {
    el("p").child(inline(text))
}

/// A list. Text between backticks is set as code, text between double asterisks is set strong.
pub fn list(items: &[&str]) -> El {
    el("ul").class("docs-list").children(items.iter().map(|item| {
        let mut li = el("li");
        for (i, part) in item.split("**").enumerate() {
            li = if i % 2 == 1 { li.child(el("strong").child(part)) } else { li.child(inline(part)) };
        }
        li
    }))
}

/// A code sample. The indentation the sample has in this source is taken off.
pub fn code(language: &str, source: &str) -> CodeBlock {
    let lines: Vec<&str> = source.trim_matches('\n').trim_end().lines().collect();
    let indent = lines.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    let text: Vec<&str> = lines.iter().map(|l| l.get(indent..).unwrap_or("")).collect();
    CodeBlock::new(text.join("\n")).language(language)
}
