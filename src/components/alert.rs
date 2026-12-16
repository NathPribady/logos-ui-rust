use crate::html::{el, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::{choices, component};

choices! {
    /// The kind of message, which sets the colour and the icon.
    pub enum Tone { Info = "info", Success = "success", Warning = "warning", Danger = "danger", Primary = "primary", Neutral = "neutral" }
}

impl Tone {
    pub(crate) fn icon(self) -> Icon {
        match self {
            Tone::Success => Icon::CIRCLE_CHECK,
            Tone::Warning => Icon::ALERT,
            Tone::Danger => Icon::CIRCLE_X,
            _ => Icon::INFO,
        }
    }
}

component! {
    /// A message about the state of the page or a task: saved, failed, needs attention.
    ///
    /// Announced to screen readers when it appears. For editorial asides that are part of the content, use [`Callout`].
    pub struct Alert(children) {
        /// Colour and icon for the kind of message. `Danger` and `Warning` are announced at once; the others wait their turn.
        variant: Tone = Tone::Info,
        /// A short heading above the message.
        title: Markup,
        /// Replaces the default icon.
        icon: Markup,
        /// Leaves the icon out.
        no_icon: bool,
        /// Adds a dismiss button. The script removes the alert when it is pressed.
        dismissible: bool,
        /// Buttons or links related to the message.
        actions: Markup,
    }
}

impl Alert {
    /// An alert with the given message. Use [`Alert::titled`] when a heading is all there is to say.
    pub fn new(message: impl Render) -> Self {
        Alert::default().child(message)
    }

    /// An alert with only a heading.
    pub fn titled(title: impl Render) -> Self {
        Alert::default().title(title)
    }
}

impl Render for Alert {
    fn render_to(&self, out: &mut String) {
        let urgent = matches!(self.variant, Tone::Danger | Tone::Warning);
        let icon = (!self.no_icon).then(|| {
            let e = el("span").class("lg-alert__icon");
            if self.icon.is_empty() {
                e.child(self.variant.icon().size(20))
            } else {
                e.child(&self.icon)
            }
        });
        el("div")
            .attr("role", if urgent { "alert" } else { "status" })
            .class("lg-alert")
            .attr("data-variant", self.variant)
            .attrs(&self.attrs)
            .child(icon)
            .child(
                el("div")
                    .class("lg-alert__body")
                    .child((!self.title.is_empty()).then(|| el("p").class("lg-alert__title").child(&self.title)))
                    .child((!self.children.is_empty()).then(|| el("div").class("lg-alert__desc").child(&self.children)))
                    .child((!self.actions.is_empty()).then(|| el("div").class("lg-alert__actions").child(&self.actions))),
            )
            .child(self.dismissible.then(|| {
                el("button").attr("type", "button").class("lg-btn lg-alert__close").attr("data-variant", "ghost").attr("data-size", "icon-sm").attr("aria-label", t().dismiss).child(Icon::X)
            }))
            .render_to(out);
    }
}

component! {
    /// An aside within the content: a caveat, a disputed point, a note on method.
    ///
    /// Static, so it is not announced as an alert; it is an `<aside>` with a heading.
    pub struct Callout(children) {
        /// Colour for the kind of note.
        tone: Tone = Tone::Neutral,
        /// A heading for the note.
        title: Markup,
        /// An icon before the text.
        icon: Markup,
    }
}

impl Callout {
    /// A note with the given content.
    pub fn new(content: impl Render) -> Self {
        Callout::default().child(content)
    }
}

impl Render for Callout {
    fn render_to(&self, out: &mut String) {
        el("aside")
            .class("lg-callout")
            .attr("data-tone", self.tone)
            .attrs(&self.attrs)
            .child((!self.icon.is_empty()).then(|| el("span").class("lg-callout__icon").child(&self.icon)))
            .child(el("div").class("lg-callout__body").child((!self.title.is_empty()).then(|| el("p").class("lg-callout__title").child(&self.title))).child(&self.children))
            .render_to(out);
    }
}

choices! {
    /// `Primary` is the solid brand colour, `Neutral` the dark inverse of the page, `Soft` a pink wash.
    pub enum BannerTone { Primary = "primary", Neutral = "neutral", Soft = "soft" }
}

component! {
    /// A page-wide announcement bar: a new feature, an event, a funding appeal.
    pub struct Banner(children) {
        /// `Primary` is the solid brand colour, `Neutral` the dark inverse of the page, `Soft` a pink wash.
        tone: BannerTone = BannerTone::Primary,
        /// A link or button shown after the message.
        action: Markup,
        /// Shows a dismiss button. The script hides the banner when it is pressed.
        dismissible: bool,
        /// Remembers the dismissal in this browser under this key, so the banner stays away on later visits.
        storage_key: Option<String>,
    }
}

impl Banner {
    /// A banner with the given message.
    pub fn new(message: impl Render) -> Self {
        Banner::default().child(message)
    }
}

impl Render for Banner {
    fn render_to(&self, out: &mut String) {
        el("div")
            .attr("role", "region")
            .attr("aria-label", t().announcement)
            .class("lg-banner")
            .attr("data-tone", self.tone)
            .attr("data-lg-storage-key", self.storage_key.as_deref())
            .attrs(&self.attrs)
            .child(
                el("div")
                    .class("lg-banner__inner")
                    .child(el("div").class("lg-banner__text").child(&self.children))
                    .child((!self.action.is_empty()).then(|| el("div").class("lg-banner__action").child(&self.action))),
            )
            .child(self.dismissible.then(|| el("button").attr("type", "button").class("lg-banner__close").attr("aria-label", t().dismiss).child(Icon::X)))
            .render_to(out);
    }
}
