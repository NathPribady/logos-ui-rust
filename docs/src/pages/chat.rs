use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Conversation", "Messages, bubbles, attachments and a composer: for a help desk, an enquiry, or a comment thread under a record.")
        .components(&["MessageList", "Message", "Bubble", "Attachment", "Marker", "MessageInput"])
        .demo("conversation", "A conversation", "The list opens at the newest message and follows new ones. Scroll up and it stays where you are, with a button to jump back.", conversation)
        .demo("parts", "Messages, attachments and markers", "A message holds bubbles, files or any content. Markers carry dates and events between messages.", parts)
        .demo("composer", "Composer with attachments", "Files wait above the text until the message is sent.", composer)
        .demo("comments", "Comment thread", "Without bubbles, the same Message lays out comments under a record.", comments)
        .usage(&[
            "Give `MessageList` a height, or put it in a flex column, so it scrolls inside its own area.",
            "Set `busy` on the list while a reply is still being written, so screen readers announce it once, complete.",
            "Format times yourself and pass them as text, so they match the rest of your page.",
            "On touch keyboards Enter always starts a new line and the button sends; with a hardware keyboard Enter sends.",
        ])
        .a11y(&[
            "The list is a log region with a name: new messages are announced politely without moving focus.",
            "Your own messages are announced as “You”; other senders by the name you give.",
            "The list is a tab stop, so it can be scrolled with the arrow keys.",
            "The composer never sends while an input method is composing a character, and its send button has a text label.",
        ])
        .keyboard(&[("Enter", "Sends the message (hardware keyboards)"), ("Shift + Enter", "Starts a new line"), ("↑ / ↓", "Scrolls the message list when it has focus")])
}

fn reading_room() -> Avatar {
    Avatar::new().name("Reading room").size(AvatarSize::Sm)
}

fn conversation() -> Markup {
    let theirs = |content: Markup, time: &str| Message::new(content).name("Reading room").avatar(reading_room()).time(time.to_string());
    col_with(
        12,
        Some(520),
        (
            MessageList::new(
                "Conversation with the reading room",
                (
                    Marker::new("Today"),
                    theirs(Bubble::new("Good morning. The reading room is open from 9 to 4 today. How can we help?").render(), "09:02"),
                    Message::mine(Bubble::new("I would like to see the 1957 annual report of the market women's cooperative.")).time("09:04"),
                    theirs(
                        (Bubble::new("We hold it in Semarang. It is fragile, so we can prepare a scan for you instead of the original."), Attachment::new("How to request a scan.pdf").meta("PDF, 180 kB").href("#request-a-scan")).render(),
                        "09:05",
                    ),
                ),
            )
            .attr("style", "height:360px;border:1px solid var(--lg-border);border-radius:var(--lg-radius-lg)"),
            // Without an `action` the composer sends `lg:submit` with the text. The page's own script adds the message
            // to the list, shows the stop button with LogosUI.setBusy(form, true), and answers after a moment.
            MessageInput::new("Message to the reading room").placeholder("Write a message").hint("Enter sends. Shift and Enter starts a new line."),
            // What that script adds: messages written here, so they are the library's own markup.
            el("template").attr("data-docs-chat", "mine").child(Message::mine(Bubble::new("")).time("09:06")),
            el("template").attr("data-docs-chat", "typing").child(Message::new(Bubble::new("").pending(true).pending_label("The reading room is typing")).avatar(reading_room())),
            el("template").attr("data-docs-chat", "reply").child(theirs(Bubble::new("Thank you. This is a sample reply; nothing was sent anywhere.").render(), "09:06")),
        ),
    )
    .render()
}

fn parts() -> Markup {
    col_with(
        16,
        Some(520),
        (
            Marker::new("New messages").tone(MarkerTone::Primary),
            Message::new((Bubble::new("The photographs arrived this morning."), Attachment::new("harbour-workers-1954.jpg").kind(AttachmentKind::Image).meta("JPEG, 2.4 MB").href("#photograph")))
                .name("Wiryono")
                .time("14:20")
                .avatar(Avatar::new().name("Wiryono").size(AvatarSize::Sm))
                .actions(CopyButton::new("The photographs arrived this morning.").size(ButtonSize::Sm).variant(ButtonVariant::Ghost)),
            Message::mine(Bubble::new("Thank you. I will catalogue them this week.")).time("14:22").status("Seen"),
            Marker::new("Wiryono left the conversation").variant(MarkerVariant::Note),
        ),
    )
    .render()
}

fn composer() -> Markup {
    col_with(
        12,
        Some(520),
        (
            MessageInput::new("Note for the archivist")
                .placeholder("Add a note for the archivist")
                .attachments((
                    Attachment::new("minutes-1952.pdf").meta("PDF, 1.1 MB").removable(true),
                    Attachment::new("congress-photo.jpg").kind(AttachmentKind::Image).meta("Uploading").progress(60).removable(true),
                ))
                .tools(Button::new((Icon::UPLOAD.size(16), "Attach")).variant(ButtonVariant::Ghost).size(ButtonSize::Sm).attr("data-docs-attach", true)),
            Text::new("Nothing sent yet").size(TextSize::Sm).tone(TextTone::Muted).attr("role", "status"),
            el("template").attr("data-docs-chat", "file").child(Attachment::new("letter.pdf").meta("Uploading").progress(60).removable(true)),
        ),
    )
    .render()
}

fn comments() -> Markup {
    let comment = |name: &str, date: &str, text: &str| Message::new(Text::new(text.to_string()).size(TextSize::Sm)).name(name.to_string()).time(date.to_string()).avatar(Avatar::new().name(name).size(AvatarSize::Sm));
    col_with(
        20,
        Some(560),
        (
            comment("Sari Wulandari", "3 December 2026", "The caption gives 1954, but the banner in the background belongs to the 1956 congress. Could the date be checked?"),
            comment("Archive team", "4 December 2026", "Thank you. We compared it with the congress programme and corrected the record to 1956."),
        ),
    )
    .render()
}
