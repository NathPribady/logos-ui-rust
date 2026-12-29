use crate::html::{el, num, Markup, Render};
use crate::icons::Icon;
use crate::locale::{fill, t};
use crate::macros::{choices, component};

component! {
    /// The scrolling transcript of a conversation or comment thread.
    ///
    /// With the script it opens at the newest message, follows new ones while the reader is at the end,
    /// and leaves them where they are once they scroll up, with a button to jump back. Give it a height
    /// (or put it in a flex column) and fill it with [`Message`] and [`Marker`].
    pub struct MessageList(children) {
        /// Names the conversation for screen readers, for example "Conversation with the reading room".
        label: String,
        /// Stops the list from keeping the newest message in view as messages arrive or grow.
        no_follow: bool,
        /// Opens at the first message instead of the newest.
        start_at_top: bool,
        /// A reply is still being written. Screen readers then wait and announce it once, when it is complete.
        busy: bool,
    }
}

impl MessageList {
    /// A transcript with its name and messages.
    pub fn new(label: impl Into<String>, messages: impl Render) -> Self {
        MessageList::default().label(label).child(messages)
    }
}

impl Render for MessageList {
    fn render_to(&self, out: &mut String) {
        el("div")
            .class("lg-chat")
            .attr("data-lg-no-follow", self.no_follow)
            .attr("data-lg-start", self.start_at_top.then_some("top"))
            .attrs(&self.attrs)
            .child(
                el("div")
                    .class("lg-chat__viewport")
                    .attr("role", "log")
                    .attr("aria-label", self.label.as_str())
                    .attr("aria-busy", self.busy.then_some("true"))
                    .attr("tabindex", "0")
                    .child(el("div").class("lg-chat__content").child(&self.children)),
            )
            .child(el("button").attr("type", "button").class("lg-chat__jump").child(Icon::ARROW_DOWN.size(16)).child(t().jump_to_latest))
            .render_to(out);
    }
}

choices! {
    /// Whose message it is.
    pub enum Sender { Them = "them", Me = "me" }
}

/// What a bubble writes while it does not know whose message it is in.
const TONE_UNSET: &str = "data-tone=\"neutral\" data-lg-tone=\"auto\"";

component! {
    /// One message in a conversation or comment thread. Put [`Bubble`], [`Attachment`] or any content inside.
    pub struct Message(children) {
        /// Whose message it is. Yours sit on the other side and use the primary colour.
        from: Sender = Sender::Them,
        /// The sender's name. Screen readers hear "You" for your own messages when you leave it out.
        name: Markup,
        /// An [`Avatar`](super::Avatar), shown beside the message.
        avatar: Markup,
        /// When it was sent, already formatted.
        time: Markup,
        /// A short note under the message: "Sent", "Seen", "Could not send".
        status: Markup,
        /// Small buttons under the message, such as copy or retry.
        actions: Markup,
    }
}

impl Message {
    /// A message from someone else.
    pub fn new(content: impl Render) -> Self {
        Message::default().child(content)
    }
    /// A message of the person reading.
    pub fn mine(content: impl Render) -> Self {
        Message::default().from(Sender::Me).child(content)
    }
}

impl Render for Message {
    fn render_to(&self, out: &mut String) {
        let me = self.from == Sender::Me;
        // A bubble inside takes its colour from the sender unless it was given one.
        let content = Markup::raw(self.children.as_str().replace(TONE_UNSET, if me { "data-tone=\"primary\"" } else { "data-tone=\"neutral\"" }));
        let has_meta = !self.name.is_empty() || !self.time.is_empty();
        let has_foot = !self.status.is_empty() || !self.actions.is_empty();
        el("div")
            .class("lg-msg")
            .attr("data-from", self.from)
            .attrs(&self.attrs)
            .child((!self.avatar.is_empty()).then(|| el("div").class("lg-msg__avatar").child(&self.avatar)))
            .child(
                el("div")
                    .class("lg-msg__body")
                    .child((me && self.name.is_empty()).then(|| el("span").class("lg-sr-only").child(t().you)))
                    .child(has_meta.then(|| {
                        el("div")
                            .class("lg-msg__meta")
                            .child((!self.name.is_empty()).then(|| el("span").class("lg-msg__name").child(&self.name)))
                            .child((!self.time.is_empty()).then(|| el("span").class("lg-msg__time").child(&self.time)))
                    }))
                    .child(el("div").class("lg-msg__content").child(content))
                    .child(has_foot.then(|| el("div").class("lg-msg__foot").child((!self.status.is_empty()).then(|| el("span").class("lg-msg__status").child(&self.status))).child(&self.actions))),
            )
            .render_to(out);
    }
}

choices! {
    /// The colour of a bubble.
    pub enum BubbleTone { Neutral = "neutral", Primary = "primary" }
}

component! {
    /// The rounded box around a message's text. Long words and links wrap inside it.
    pub struct Bubble(children) {
        /// Defaults to primary inside your own messages and neutral inside everyone else's.
        tone: Option<BubbleTone>,
        /// Three moving dots in place of the content: someone is typing, or a reply has not started.
        pending: bool,
        /// What screen readers hear while pending, for example "Sari is typing".
        pending_label: Option<String>,
    }
}

impl Bubble {
    /// A bubble with its text.
    pub fn new(content: impl Render) -> Self {
        Bubble::default().child(content)
    }
}

impl Render for Bubble {
    fn render_to(&self, out: &mut String) {
        let bubble = match self.tone {
            Some(tone) => el("div").class("lg-bubble").attr("data-tone", tone),
            None => el("div").class("lg-bubble").attr("data-tone", "neutral").attr("data-lg-tone", "auto"),
        };
        if self.pending {
            let dots = el("span").class("lg-bubble__dots").attr("role", "status").attr("aria-label", self.pending_label.as_deref().unwrap_or(t().loading)).child((el("span"), el("span"), el("span")));
            bubble.attrs(&self.attrs).child(dots).render_to(out);
        } else {
            bubble.attrs(&self.attrs).child(&self.children).render_to(out);
        }
    }
}

choices! {
    /// Picks the icon of an attachment.
    pub enum AttachmentKind { File = "file", Image = "image", Audio = "audio" }
}

component! {
    /// A file in a message or waiting in the composer: icon or thumbnail, name, details, and an optional
    /// link or remove button.
    pub struct Attachment() {
        /// The file name.
        name: String,
        /// Type and size, for example "PDF, 2.4 MB".
        meta: Markup,
        /// Picks the icon.
        kind: AttachmentKind = AttachmentKind::File,
        /// A small preview image in place of the icon.
        thumbnail: Option<String>,
        /// Makes the name a link that opens the file.
        href: Option<String>,
        /// With `href`: downloads the file instead of opening it.
        download: bool,
        /// With `href`: downloads the file under this name.
        download_as: Option<String>,
        /// Upload progress from 0 to 100.
        progress: Option<f64>,
        /// Shows a remove button, for files that are not sent yet. With the script, a press removes the
        /// tile and sends `lg:remove`.
        removable: bool,
    }
}

impl Attachment {
    /// A file with its name.
    pub fn new(name: impl Into<String>) -> Self {
        Attachment::default().name(name)
    }
}

impl Render for Attachment {
    fn render_to(&self, out: &mut String) {
        let icon = match self.kind {
            AttachmentKind::Image => Icon::IMAGE,
            AttachmentKind::Audio => Icon::MUSIC,
            AttachmentKind::File => Icon::FILE,
        };
        let name = match self.href.as_deref() {
            Some(href) => el("a").attr("href", href).attr("download", self.download_as.as_deref().or(self.download.then_some(""))),
            None => el("span"),
        };
        el("div")
            .class("lg-attachment")
            .attr("data-kind", self.kind)
            .attrs(&self.attrs)
            .child(el("span").class("lg-attachment__icon").child(match self.thumbnail.as_deref() {
                Some(src) => el("img").attr("src", src).attr("alt", "").render(),
                None => icon.size(20).render(),
            }))
            .child(el("span").class("lg-attachment__text").child(name.class("lg-attachment__name").child(self.name.as_str())).child((!self.meta.is_empty()).then(|| el("span").class("lg-attachment__meta").child(&self.meta))))
            .child(self.removable.then(|| el("button").attr("type", "button").class("lg-attachment__remove").attr("aria-label", fill(t().remove_file, &[("name", &self.name)])).child(Icon::X.size(14))))
            .child(self.progress.map(|p| {
                el("span")
                    .class("lg-attachment__progress")
                    .attr("role", "progressbar")
                    .attr("aria-label", self.name.as_str())
                    .attr("aria-valuemin", "0")
                    .attr("aria-valuemax", "100")
                    .attr("aria-valuenow", num((p + 0.5).floor()))
                    .child(el("span").style("width", format!("{}%", num(p.clamp(0.0, 100.0)))))
            }))
            .render_to(out);
    }
}

choices! {
    /// How a marker is drawn.
    pub enum MarkerVariant { Separator = "separator", Note = "note" }
}
choices! {
    /// How much a marker draws the eye.
    pub enum MarkerTone { Neutral = "neutral", Primary = "primary" }
}

component! {
    /// A line between messages that is not a message: a date, "New messages", or something that happened.
    pub struct Marker(children) {
        /// `Separator` draws a rule on both sides, for dates and "New messages". `Note` is a plain centred
        /// line, for events such as "Sari joined".
        variant: MarkerVariant = MarkerVariant::Separator,
        /// `Primary` draws the eye, for example for "New messages".
        tone: MarkerTone = MarkerTone::Neutral,
    }
}

impl Marker {
    /// A marker with its text.
    pub fn new(content: impl Render) -> Self {
        Marker::default().child(content)
    }
}

impl Render for Marker {
    fn render_to(&self, out: &mut String) {
        el("div").class("lg-marker").attr("data-variant", self.variant).attr("data-tone", self.tone).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

component! {
    /// The field a message is written in. Needs the script.
    ///
    /// It grows with the text, Enter sends and Shift+Enter starts a new line (on touch keyboards Enter
    /// always starts a new line and the button sends), and it never sends while an input method is still
    /// composing a character. It is a form: with an `action` it posts the text under `name`; without one
    /// it sends `lg:submit` with the text and clears itself.
    pub struct MessageInput() {
        /// Names the field for screen readers, for example "Message to the reading room".
        label: String,
        /// Text to begin with.
        value: String,
        /// The field's name in the form.
        name: Option<String>,
        /// Where the form posts to. Without it, listen for `lg:submit`.
        action: Option<String>,
        /// The form's method. Defaults to "post" when there is an `action`.
        method: Option<String>,
        /// Shown while the field is empty.
        placeholder: Option<String>,
        /// Sending is under way, or the other side is still answering: the send button becomes a stop
        /// button, which sends `lg:stop`. Change it later with `LogosUI.setBusy(form, true)`.
        busy: bool,
        /// The field cannot be used.
        disabled: bool,
        /// Rows the field may grow to before it scrolls.
        max_rows: u32 = 8,
        /// Shown above the field: [`Attachment`] tiles waiting to be sent.
        attachments: Markup,
        /// Controls at the start of the bottom row, such as an attach button.
        tools: Markup,
        /// A line of help under the field.
        hint: Markup,
    }
}

impl MessageInput {
    /// A composer with the name of its field.
    pub fn new(label: impl Into<String>) -> Self {
        MessageInput::default().label(label)
    }
}

impl Render for MessageInput {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let hint_id = (!self.hint.is_empty()).then(crate::ids::next);
        let (frame, rest) = self.attrs.split_box();
        let send = if self.busy {
            el("button").attr("type", "button").class("lg-btn lg-compose__send").attr("data-variant", "secondary").attr("data-size", "icon").attr("aria-label", m.stop).child(el("span").class("lg-compose__stop"))
        } else {
            el("button")
                .attr("type", "submit")
                .class("lg-btn lg-compose__send")
                .attr("data-variant", "primary")
                .attr("data-size", "icon")
                .attr("aria-label", m.send)
                .attr("disabled", self.value.trim().is_empty() || self.disabled)
                .child(Icon::ARROW_UP.size(18))
        };
        el("form")
            .class("lg-compose")
            .flag("data-disabled", self.disabled)
            .attr("action", self.action.as_deref())
            .attr("method", self.method.as_deref().or(self.action.as_ref().map(|_| "post")))
            .attr("data-lg-busy", self.busy)
            .attr("data-lg-max-rows", (self.max_rows != 8).then_some(self.max_rows))
            .attrs(&frame)
            .child((!self.attachments.is_empty()).then(|| el("div").class("lg-compose__attachments").child(&self.attachments)))
            .child(
                el("textarea")
                    .class("lg-compose__input")
                    .attr("rows", "1")
                    .attr("aria-label", self.label.as_str())
                    .attr("aria-describedby", hint_id.as_deref())
                    .attr("enterkeyhint", "enter")
                    .attr("disabled", self.disabled)
                    .attr("name", self.name.as_deref())
                    .attr("placeholder", self.placeholder.as_deref())
                    .attrs(&rest)
                    .child(self.value.as_str()),
            )
            .child(el("div").class("lg-compose__bar").child(el("div").class("lg-compose__tools").child(&self.tools)).child(send))
            .child(hint_id.as_deref().map(|id| el("p").attr("id", id).class("lg-compose__hint").child(&self.hint)))
            .render_to(out);
    }
}

component! {
    /// A compact log of steps: what an import, a search or a review did, is doing and has still to do.
    ///
    /// Each step shows its state with an icon and in words for screen readers, and can open to show its
    /// detail. Fill it with [`TraceStep`].
    pub struct Trace(children) {
        /// Names the list for screen readers, for example "Import steps".
        label: Option<String>,
    }
}

impl Trace {
    /// A log with its steps.
    pub fn new(steps: impl Render) -> Self {
        Trace::default().child(steps)
    }
}

impl Render for Trace {
    fn render_to(&self, out: &mut String) {
        el("ol").class("lg-trace").attr("aria-label", self.label.as_deref()).attrs(&self.attrs).child(&self.children).render_to(out);
    }
}

choices! {
    /// Where a step stands.
    pub enum TraceStatus { Done = "done", Running = "running", Pending = "pending", Failed = "failed" }
}

component! {
    /// One line of a [`Trace`]. Its content becomes detail the reader can open; another [`Trace`] inside nests.
    pub struct TraceStep(children) {
        /// What the step does or did.
        title: Markup,
        /// A short detail on the same line: a count, a source, how long it took.
        description: Markup,
        /// Where the step stands.
        status: TraceStatus = TraceStatus::Done,
        /// Replaces the status icon.
        icon: Markup,
        /// With content, the step can be opened to show it. This starts it open.
        open: bool,
    }
}

impl TraceStep {
    /// A step with its title.
    pub fn new(title: impl Render) -> Self {
        TraceStep::default().title(title)
    }
}

impl Render for TraceStep {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let state = match self.status {
            TraceStatus::Pending => m.status_pending,
            TraceStatus::Running => m.status_running,
            TraceStatus::Done => m.status_done,
            TraceStatus::Failed => m.status_failed,
        };
        let mark = if !self.icon.is_empty() {
            self.icon.clone()
        } else {
            match self.status {
                TraceStatus::Running => el("span").class("lg-trace__spin").render(),
                TraceStatus::Done => Icon::CHECK.size(16).render(),
                TraceStatus::Failed => Icon::X.size(16).render(),
                TraceStatus::Pending => Icon::CIRCLE.size(12).render(),
            }
        };
        let line = (
            el("span").class("lg-trace__title").child(&self.title),
            (!self.description.is_empty()).then(|| el("span").class("lg-trace__desc").child(&self.description)),
            el("span").class("lg-sr-only").child(format!(", {state}")),
        );
        el("li")
            .class("lg-trace__step")
            .attr("data-status", self.status)
            .attr("aria-busy", (self.status == TraceStatus::Running).then_some("true"))
            .attrs(&self.attrs)
            .child(el("span").class("lg-trace__icon").attr("aria-hidden", "true").child(mark))
            .child(if self.children.is_empty() {
                el("div").class("lg-trace__line").child(line)
            } else {
                el("details")
                    .class("lg-trace__details")
                    .attr("open", self.open)
                    .child(el("summary").class("lg-trace__line").child(line).child(Icon::CHEVRON_RIGHT.size(14).class("lg-trace__chevron")))
                    .child(el("div").class("lg-trace__content").child(&self.children))
            })
            .render_to(out);
    }
}
