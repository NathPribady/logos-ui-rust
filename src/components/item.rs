use super::card::heading_tag;
use crate::html::{el, num, Render};
use crate::icons::Icon;
use crate::macros::{choices, component};

choices! {
    /// `Outline` draws a border around an item row.
    pub enum ItemVariant { Plain = "plain", Outline = "outline" }
    /// `Sm` tightens an item row for dense lists.
    pub enum ItemSize { Md = "md", Sm = "sm" }
}

component! {
    /// A row of content: a search result, a related document, a person, a topic with its count.
    ///
    /// One link covers the row, while tags and actions inside stay separately focusable.
    pub struct Item(children) {
        /// A thumbnail, avatar or icon at the leading edge.
        media: Markup,
        /// The row's main line.
        title: Markup,
        /// Makes the title a link whose hit area covers the whole row.
        href: Option<String>,
        /// A short line above the title: type, date.
        eyebrow: Markup,
        /// A short line under the title: author, year, place.
        meta: Markup,
        /// A longer excerpt or summary.
        description: Markup,
        /// Cuts the description off after this many lines.
        clamp: Option<u32>,
        /// Badges or chips under the text.
        tags: Markup,
        /// Buttons or a value at the trailing edge. They stay clickable above the row link.
        actions: Markup,
        /// `Outline` draws a border around the row.
        variant: ItemVariant = ItemVariant::Plain,
        /// `Sm` tightens the row for dense lists.
        size: ItemSize = ItemSize::Md,
        /// Renders the title as a heading of this level, 2 to 5.
        title_level: Option<u8>,
        /// The element to render: `div`, `li` inside a list, or `article`.
        tag: &'static str = "div",
    }
}

impl Item {
    /// A row with the given title.
    pub fn new(title: impl Render) -> Self {
        Item::default().title(title)
    }
}

impl Render for Item {
    fn render_to(&self, out: &mut String) {
        let clamp = self.clamp.filter(|n| *n > 0);
        let title = el(self.title_level.map_or("div", |l| heading_tag(l, 2, 5))).class("lg-item__title");
        let title = match self.href.as_deref() {
            Some(href) => title.child(el("a").attr("href", href).class("lg-item__link").child(&self.title)),
            None => title.child(&self.title),
        };
        el(self.tag)
            .class("lg-item")
            .attr("data-variant", self.variant)
            .attr("data-size", self.size)
            .flag("data-link", self.href.as_deref().is_some_and(|h| !h.is_empty()))
            .attrs(&self.attrs)
            .child((!self.media.is_empty()).then(|| el("div").class("lg-item__media").child(&self.media)))
            .child(
                el("div")
                    .class("lg-item__body")
                    .child((!self.eyebrow.is_empty()).then(|| el("div").class("lg-item__eyebrow").child(&self.eyebrow)))
                    .child(title)
                    .child((!self.meta.is_empty()).then(|| el("div").class("lg-item__meta").child(&self.meta)))
                    .child((!self.description.is_empty()).then(|| el("div").class("lg-item__desc").flag("data-clamp", clamp.is_some()).style_opt("--lg-clamp", clamp).child(&self.description)))
                    .child(&self.children)
                    .child((!self.tags.is_empty()).then(|| el("div").class("lg-item__tags").child(&self.tags))),
            )
            .child((!self.actions.is_empty()).then(|| el("div").class("lg-item__actions").child(&self.actions)))
            .render_to(out);
    }
}

component! {
    /// A list of [`Item`] rows rendered as `li`.
    pub struct ItemGroup(children) {
        /// Rule lines between rows.
        divided: bool,
        /// Lays the rows out in 1 to 3 columns when there is room.
        columns: u8 = 1,
    }
}

impl ItemGroup {
    /// A list holding the given items; give each `.tag("li")`.
    pub fn new(items: impl Render) -> Self {
        ItemGroup::default().child(items)
    }
}

impl Render for ItemGroup {
    fn render_to(&self, out: &mut String) {
        el("ul").class("lg-items").flag("data-divided", self.divided).attr("data-columns", self.columns.clamp(1, 3)).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

/// Shape of a media card's cover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MediaRatio {
    /// 2:3, for books and documents.
    Cover,
    /// 16:9.
    Video,
    /// 1:1.
    Square,
    /// Any width divided by height.
    Custom(f64),
}

choices! {
    /// The mark laid over a media card's cover.
    pub enum MediaKind { Video = "video", Audio = "audio" }
}

component! {
    /// A card led by a cover image: a book, a scanned document, a class video, a recording. The whole card is one link.
    pub struct MediaCard() {
        /// The card's title.
        title: Markup,
        /// Makes the title a link whose hit area covers the whole card.
        href: Option<String>,
        /// Address of the cover image.
        image: Option<String>,
        /// Alt text. Leave it empty when the title already says what the image shows.
        image_alt: String,
        /// Shape of the cover.
        ratio: MediaRatio = MediaRatio::Cover,
        /// Adds a play or audio mark over the cover.
        kind: Option<MediaKind>,
        /// A [`Badge`](crate::Badge) under the cover: access level, format.
        badge: Markup,
        /// A short line above the title: type, date.
        eyebrow: Markup,
        /// A short line under the title: author, year, place.
        meta: Markup,
        /// Shown instead of the image when there is none.
        fallback: Markup,
        /// Heading level of the title, 2 to 5, to fit the page outline.
        title_level: u8 = 3,
        /// The element to render: `div`, `li` inside a list, or `article`.
        tag: &'static str = "div",
    }
}

impl MediaCard {
    /// A card with the given title.
    pub fn new(title: impl Render) -> Self {
        MediaCard::default().title(title)
    }
}

impl Render for MediaCard {
    fn render_to(&self, out: &mut String) {
        let ratio = match self.ratio {
            MediaRatio::Cover => 2.0 / 3.0,
            MediaRatio::Video => 16.0 / 9.0,
            MediaRatio::Square => 1.0,
            MediaRatio::Custom(r) => r,
        };
        let cover = el("div").class("lg-media__cover").style("aspect-ratio", num(ratio));
        let cover = match self.image.as_deref() {
            Some(src) => cover.child(el("img").attr("src", src).attr("alt", self.image_alt.as_str()).attr("loading", "lazy").attr("decoding", "async")),
            None => cover.child(el("span").class("lg-media__fallback").child(&self.fallback)),
        };
        let cover = cover.child(self.kind.map(|k| el("span").class("lg-media__kind").attr("aria-hidden", "true").child(if k == MediaKind::Video { Icon::PLAY.size(14) } else { Icon::MUSIC.size(14) })));
        let title = el(heading_tag(self.title_level, 2, 5)).class("lg-media__title");
        let title = match self.href.as_deref() {
            Some(href) => title.child(el("a").attr("href", href).class("lg-item__link").child(&self.title)),
            None => title.child(&self.title),
        };
        el(self.tag)
            .class("lg-media")
            .flag("data-link", self.href.as_deref().is_some_and(|h| !h.is_empty()))
            .attrs(&self.attrs)
            .child(cover)
            .child((!self.badge.is_empty()).then(|| el("div").class("lg-media__badge").child(&self.badge)))
            .child((!self.eyebrow.is_empty()).then(|| el("div").class("lg-media__eyebrow").child(&self.eyebrow)))
            .child(title)
            .child((!self.meta.is_empty()).then(|| el("div").class("lg-media__meta").child(&self.meta)))
            .render_to(out);
    }
}
