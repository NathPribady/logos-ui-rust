use crate::html::{el, Render};
use crate::locale::t;
use crate::macros::{choices, component, simple};

choices! {
    /// Visual sizes of a heading, independent of its level.
    pub enum HeadingSize { Md = "md", Display = "display", Xl = "xl", Lg = "lg", Sm = "sm", Xs = "xs" }
}

component! {
    /// A heading whose look is decoupled from its place in the outline.
    pub struct Heading(children) {
        /// Semantic level, 1 to 6. Pick it for document structure, not for looks.
        level: u8 = 2,
        /// Visual size, independent of the level. It follows the level unless set.
        size: Option<HeadingSize>,
        /// Brand pink, as on hero titles.
        accent: bool,
    }
}

impl Heading {
    /// A level-2 heading with the given text.
    pub fn new(content: impl Render) -> Self {
        Heading::default().child(content)
    }
}

impl Render for Heading {
    fn render_to(&self, out: &mut String) {
        let level = self.level.clamp(1, 6);
        let size = self.size.unwrap_or(match level {
            1 => HeadingSize::Lg,
            2 => HeadingSize::Md,
            3 => HeadingSize::Sm,
            _ => HeadingSize::Xs,
        });
        el(super::card::heading_tag(level, 1, 6)).class("lg-heading").attr("data-size", size).flag("data-accent", self.accent).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

choices! {
    /// Font sizes of running text, from `Xs` for captions to `Lg` for introductions.
    pub enum TextSize { Md = "md", Xs = "xs", Sm = "sm", Lg = "lg" }
    /// `Body` for running text, `Default` for emphasis, `Muted` and `Subtle` for secondary information.
    pub enum TextTone { Body = "body", Default = "default", Muted = "muted", Subtle = "subtle", Primary = "primary", Danger = "danger", Success = "success" }
    /// Font weights of running text.
    pub enum TextWeight { Regular = "regular", Medium = "medium", Semibold = "semibold" }
}

component! {
    /// Running text with the system's sizes and tones.
    pub struct Text(children) {
        /// Font size, from `Xs` for captions to `Lg` for introductions.
        size: TextSize = TextSize::Md,
        /// `Body` for running text, `Default` for emphasis, `Muted` and `Subtle` for secondary information.
        tone: TextTone = TextTone::Body,
        /// Font weight.
        weight: Option<TextWeight>,
        /// Cuts the text off after this many lines with an ellipsis.
        clamp: Option<u32>,
        /// The element to render: `p`, `span`, `div`, `label`, `small` or `strong`.
        tag: &'static str = "p",
    }
}

impl Text {
    /// A paragraph with the given text.
    pub fn new(content: impl Render) -> Self {
        Text::default().child(content)
    }
}

impl Render for Text {
    fn render_to(&self, out: &mut String) {
        let clamp = self.clamp.filter(|n| *n > 0);
        el(self.tag)
            .class("lg-text")
            .attr("data-size", self.size)
            .attr("data-tone", self.tone)
            .attr("data-weight", self.weight)
            .flag("data-clamp", clamp.is_some())
            .style_opt("--lg-clamp", clamp)
            .attrs(&self.attrs)
            .child(&self.children)
            .render_to(out);
    }
}

simple! {
    /// The larger opening paragraph under a page title.
    pub struct Lead = "p" "lg-lead";
    /// A keyboard key.
    pub struct Kbd = "kbd" "lg-kbd";
    /// Inline code.
    pub struct Code = "code" "lg-code";
}

choices! {
    /// `Quiet` drops the underline until hover; use it only where links are obvious from context, such as navigation lists.
    pub enum LinkVariant { Default = "default", Quiet = "quiet" }
}

component! {
    /// A text link. Underlined by default so it never relies on colour alone.
    pub struct Link(children) {
        /// Where the link goes.
        href: String,
        /// `Quiet` drops the underline until hover.
        variant: LinkVariant = LinkVariant::Default,
        /// Opens the link in a new tab, with `rel="noopener noreferrer"`. Say so in the link text.
        new_tab: bool,
    }
}

impl Link {
    /// A link to `href` with the given text.
    pub fn new(href: impl Into<String>, content: impl Render) -> Self {
        Link::default().href(href).child(content)
    }
}

impl Render for Link {
    fn render_to(&self, out: &mut String) {
        el("a")
            .class("lg-link")
            .attr("data-variant", self.variant)
            .attr("href", self.href.as_str())
            .attr("target", self.new_tab.then_some("_blank"))
            .attr("rel", self.new_tab.then_some("noopener noreferrer"))
            .attrs(&self.attrs)
            .child(&self.children)
            .render_to(out);
    }
}

component! {
    /// A quotation or excerpt, set off with the brand rule.
    pub struct Blockquote(children) {
        /// Who said it, shown beneath the quote.
        attribution: Markup,
        /// Address of the source, written to the `cite` attribute.
        cite: Option<String>,
    }
}

impl Blockquote {
    /// A quotation with the given text.
    pub fn new(content: impl Render) -> Self {
        Blockquote::default().child(content)
    }
}

impl Render for Blockquote {
    fn render_to(&self, out: &mut String) {
        // The class goes on the figure; every other attribute belongs to the quotation itself.
        el("figure")
            .class("lg-quote")
            .class(self.attrs.get("class").unwrap_or(""))
            .child(el("blockquote").attr("cite", self.cite.as_deref()).attrs(&self.attrs.clone().without_class()).child(&self.children))
            .child((!self.attribution.is_empty()).then(|| el("figcaption").child(&self.attribution)))
            .render_to(out);
    }
}

component! {
    /// "Skip to content": render it first in the page so keyboard users can jump past the navigation.
    pub struct SkipLink(children) {
        /// The id of the main content, as a fragment.
        href: String = "#main".to_string(),
    }
}

impl SkipLink {
    /// A link to `#main` with the built-in label.
    pub fn new() -> Self {
        SkipLink::default()
    }
}

impl Render for SkipLink {
    fn render_to(&self, out: &mut String) {
        let e = el("a").attr("href", self.href.as_str()).class("lg-skip").attrs(&self.attrs);
        if self.children.is_empty() { e.child(t().skip_to_content) } else { e.child(&self.children) }.render_to(out);
    }
}

component! {
    /// Content for screen readers only.
    pub struct VisuallyHidden(children) {
        /// The element to render: `span` or `div`.
        tag: &'static str = "span",
    }
}

impl VisuallyHidden {
    /// Hidden text for screen readers.
    pub fn new(content: impl Render) -> Self {
        VisuallyHidden::default().child(content)
    }
}

impl Render for VisuallyHidden {
    fn render_to(&self, out: &mut String) {
        el(self.tag).class("lg-sr-only").attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

impl Kbd {
    /// A shortcut that starts with the platform's command key: written as "Ctrl J", and shown as "⌘ J" on Apple
    /// devices once the script has run.
    pub fn with_mod(keys: impl Render) -> Self {
        Kbd::new(("Ctrl ", keys)).attr("data-lg-mod", true)
    }
}
