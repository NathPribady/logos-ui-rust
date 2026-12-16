use crate::html::{el, Render};
use crate::macros::{choices, component, simple};

choices! {
    /// Card surfaces. `Tinted` uses the pink border, `Soft` a pink wash, `Muted` the grey band colour, and `Accent` adds the bar on the leading edge used for case and event cards.
    pub enum CardVariant { Default = "default", Tinted = "tinted", Soft = "soft", Muted = "muted", Accent = "accent" }
    /// Inner spacing of a card.
    pub enum CardPadding { Md = "md", Sm = "sm", None = "none" }
}

component! {
    /// A flat, bordered surface that groups related content. It pads itself and spaces its children evenly.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let card = Card::new((
    ///     CardHeader::new((CardTitle::new("Tanjung Priok, 1984"), CardDescription::new("Case file"))),
    ///     CardContent::new("412 documents"),
    /// ));
    /// assert!(card.render().as_str().contains("lg-card__title"));
    /// ```
    pub struct Card(children) {
        /// `Default` is a bordered surface; see [`CardVariant`] for the others.
        variant: CardVariant = CardVariant::Default,
        /// Inner spacing. `None` leaves the layout to you; `CardMedia` bleeds to the edges at any setting.
        padding: CardPadding = CardPadding::Md,
        /// Makes the whole card clickable: put a link in its `CardTitle` and the link's hit area is stretched over the card.
        interactive: bool,
        /// The element to render: `div`, `article` for a self-contained item, `section`, or `li` inside a list.
        tag: &'static str = "div",
    }
}

impl Card {
    /// A card holding the given content.
    pub fn new(content: impl Render) -> Self {
        Card::default().child(content)
    }
}

impl Render for Card {
    fn render_to(&self, out: &mut String) {
        el(self.tag)
            .class("lg-card")
            .attr("data-variant", self.variant)
            .attr("data-padding", self.padding)
            .flag("data-interactive", self.interactive)
            .attrs(&self.attrs)
            .child(&self.children)
            .render_to(out);
    }
}

simple! {
    /// The top of a card: its title and description.
    pub struct CardHeader = "div" "lg-card__header";
    /// A sentence under a card's title.
    pub struct CardDescription = "p" "lg-card__description";
    /// The main content of a card.
    pub struct CardContent = "div" "lg-card__content";
    /// The bottom row of a card, for actions and metadata.
    pub struct CardFooter = "div" "lg-card__footer";
}

component! {
    /// A card's title. Put a link inside it to make an `interactive` card clickable.
    pub struct CardTitle(children) {
        /// Heading level, 2 to 5, to fit the page outline.
        level: u8 = 3,
    }
}

impl CardTitle {
    /// A title with the given text.
    pub fn new(content: impl Render) -> Self {
        CardTitle::default().child(content)
    }
}

impl Render for CardTitle {
    fn render_to(&self, out: &mut String) {
        el(heading_tag(self.level, 2, 5)).class("lg-card__title").attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

/// `h1`…`h6`, kept within the levels a component allows.
pub(crate) fn heading_tag(level: u8, min: u8, max: u8) -> &'static str {
    ["h1", "h2", "h3", "h4", "h5", "h6"][(level.clamp(min, max) - 1) as usize]
}

component! {
    /// An image flush with the card's edge.
    pub struct CardMedia() {
        /// Address of the image.
        src: String,
        /// Text alternative. Leave it empty for a decorative image.
        alt: String,
        /// Lets the browser wait to load the image until it is near the viewport.
        lazy: bool,
    }
}

impl CardMedia {
    /// An image with the given address and text alternative (empty if decorative).
    pub fn new(src: impl Into<String>, alt: impl Into<String>) -> Self {
        CardMedia { src: src.into(), alt: alt.into(), ..CardMedia::default() }
    }
}

impl Render for CardMedia {
    fn render_to(&self, out: &mut String) {
        el("img").attr("alt", self.alt.as_str()).class("lg-card__media").attr("src", self.src.as_str()).attr("loading", self.lazy.then_some("lazy")).attrs(&self.attrs).render_to(out);
    }
}
