use crate::html::{el, Render};
use crate::macros::{choices, component, simple};

choices! {
    /// Badge colours. Keep the status colours for what they mean, and say the status in the text too.
    pub enum BadgeVariant { Primary = "primary", Solid = "solid", Outline = "outline", Neutral = "neutral", Success = "success", Warning = "warning", Danger = "danger", Info = "info" }
    /// Badge sizes.
    pub enum BadgeSize { Md = "md", Sm = "sm" }
    /// `Pill` for statuses and counts, `Tag` (squarer) for categories and keywords.
    pub enum BadgeShape { Pill = "pill", Tag = "tag" }
}

component! {
    /// A short, static label: a status, a count, a category. Not interactive; for filters use [`Chip`](crate::Chip).
    pub struct Badge(children) {
        /// Colour. Keep the status colours for what they mean, and say the status in the text too.
        variant: BadgeVariant = BadgeVariant::Primary,
        /// `Sm` fits inside tables and dense lists.
        size: BadgeSize = BadgeSize::Md,
        /// `Pill` for statuses and counts, `Tag` (squarer) for categories and keywords.
        shape: BadgeShape = BadgeShape::Pill,
        /// A small dot before the text, for live or status badges.
        dot: bool,
    }
}

impl Badge {
    /// A badge with the given text.
    pub fn new(content: impl Render) -> Self {
        Badge::default().child(content)
    }
}

impl Render for Badge {
    fn render_to(&self, out: &mut String) {
        el("span")
            .class("lg-badge")
            .attr("data-variant", self.variant)
            .attr("data-size", self.size)
            .attr("data-shape", self.shape)
            .attrs(&self.attrs)
            .child(self.dot.then(|| el("span").class("lg-badge__dot").attr("aria-hidden", "true")))
            .child(&self.children)
            .render_to(out);
    }
}

choices! {
    /// Avatar sizes: 28, 40, 56 or 80 pixels across.
    pub enum AvatarSize { Md = "md", Sm = "sm", Lg = "lg", Xl = "xl" }
    /// `Circle` for people, `Square` for organisations and collections.
    pub enum AvatarShape { Circle = "circle", Square = "square" }
}

component! {
    /// A picture of a person or organisation, falling back to initials when the image is missing or fails to load.
    pub struct Avatar() {
        /// Address of the picture. Without one, or if it fails to load, the initials or `fallback` are shown.
        src: Option<String>,
        /// The person's or organisation's name: used as alt text and for the initials.
        name: Option<String>,
        /// 28, 40, 56 or 80 pixels across.
        size: AvatarSize = AvatarSize::Md,
        /// `Circle` for people, `Square` for organisations and collections.
        shape: AvatarShape = AvatarShape::Circle,
        /// Shown instead of the initials when there is no image.
        fallback: Markup,
    }
}

impl Avatar {
    /// An avatar. Give it a [`name`](Avatar::name) and, when there is one, a picture with [`src`](Avatar::src).
    pub fn new() -> Self {
        Avatar::default()
    }
}

/// The first letters of the first two words, upper-cased.
pub(crate) fn initials(name: &str) -> String {
    name.split_whitespace().take(2).filter_map(|w| w.chars().next()).flat_map(char::to_uppercase).collect()
}

impl Render for Avatar {
    fn render_to(&self, out: &mut String) {
        let img = self.src.is_some();
        let mut e = el("span").class("lg-avatar").attr("data-size", self.size).attr("data-shape", self.shape);
        if !img {
            e = e.attr("role", "img").attr("aria-label", self.name.as_deref());
        }
        e = e.attrs(&self.attrs);
        e = if img {
            e.child(el("img").class("lg-avatar__img").attr("src", self.src.as_deref()).attr("alt", self.name.as_deref().unwrap_or("")))
        } else if !self.fallback.is_empty() {
            e.child(&self.fallback)
        } else {
            e.child(el("span").attr("aria-hidden", "true").child(initials(self.name.as_deref().unwrap_or(""))))
        };
        e.render_to(out);
    }
}

simple! {
    /// Overlapping avatars.
    pub struct AvatarGroup = "div" "lg-avatar-group";
}
