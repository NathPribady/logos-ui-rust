use crate::site::*;
use crate::sample::{cover, CoverRatio, RECORDS};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Record page", "The page for one item in an archive or library: what it is, how to use it, what it relates to, and how to cite it.")
        .demo_plain("recordpage", "A working example", "On narrow screens the metadata column moves under the main content.", record_page)
        .usage(&[
            "Lead with the title, the type and date, and the one action most people came for.",
            "Put stable facts (creator, date, place, shelf mark) in a description list, not in prose.",
            "State access conditions in a callout next to the media they apply to.",
            "End with onward journeys: related records and a ready-made citation.",
        ])
        .a11y(&[
            "One h1 from the page header, then sections in order. This demo starts at h2 because it sits inside a documentation page.",
            "The metadata column is a labelled <aside>, the main text is in the reading order first.",
            "Covers that only repeat the title take empty alt text.",
        ])
}

fn record_page() -> Markup {
    let record = &RECORDS[4];
    let main = el("div").attr("style", "display:grid;grid-template-columns:minmax(0, 1fr);gap:24px;min-width:0").child((
        AudioPlayer::new(tone(), record.title).description("Sample tone standing in for the recording"),
        Callout::new(("The first five minutes are open to everyone. ", Link::new("./pattern-record.html", "Become a member"), " to continue.")).tone(Tone::Primary).title("Members can listen to the full recording"),
        Prose::new(raw(concat!(
            "<h3>Summary</h3>",
            "<p>The speaker grew up in a dyeing household and took over the workshop in her twenties. She describes the craft in detail: drawing with wax, the order of the dye baths, and how patterns were traded between families.</p>",
            "<blockquote><p>My mother never wrote a pattern down. She said the hand remembers what the paper forgets.</p></blockquote>",
            "<p>The second half turns to the years when dyes were scarce and to the eleven women who worked beside her. All of this text is sample content.</p>",
        ))),
        el("section").attr("aria-labelledby", "chronology").child((
            SectionHeader::new("Chronology").title_level(3).heading_id("chronology"),
            Timeline::new((
                TimelineItem::new("Begins work in her mother's workshop").time("1931"),
                TimelineItem::new("Takes over the workshop").time("1948"),
                TimelineItem::new("First export order").time("1957").tone(TimelineTone::Primary),
                TimelineItem::new("Interview recorded").time("1961"),
            ))
            .density(TimelineDensity::Compact),
        )),
        Citation::new(
            "Cite this record",
            [
                ("APA", format!("{}. ({}). {} [Audio recording]. Logos ID.", record.creator, record.year, record.title)),
                ("Chicago", format!("{}. “{}.” Audio recording, {}. Logos ID.", record.creator, record.title, record.year)),
            ],
        ),
    ));
    let about = el("aside").attr("aria-label", "About this record").attr("style", "display:grid;grid-template-columns:minmax(0, 1fr);gap:20px").child((
        el("img").attr("src", cover(record.title, 4, CoverRatio::Square)).attr("alt", "").attr("style", "width:100%;max-width:280px;border-radius:10px;border:1px solid var(--lg-border-2)"),
        DescriptionList::new([
            ("Creator", record.creator.render()),
            ("Date", "14 March 1961".render()),
            ("Place", Link::new("./pattern-search.html", record.place).render()),
            ("Language", "Javanese, Indonesian".render()),
            ("Shelf mark", "OH-0612".render()),
        ])
        .divided(true),
    ));
    el("article")
        .attr("style", "padding:clamp(16px, 3vw, 28px);display:grid;grid-template-columns:minmax(0, 1fr);gap:32px")
        .child((
            PageHeader::new(record.title)
                .title_level(2)
                .breadcrumb(Breadcrumb::new([BreadcrumbItem::new("Archive", "./pattern-search.html"), BreadcrumbItem::new("Oral history", "./pattern-search.html"), BreadcrumbItem::current(record.title)]))
                .eyebrow(format!("{}, {}", record.kind, record.year))
                .lead(record.excerpt)
                .meta((Badge::new("Members").variant(BadgeVariant::Neutral), el("span").child("42 minutes"), el("span").child(record.place)))
                .actions((ShareButton::new().size(ButtonSize::Sm).url("https://logosid.app/records/r05").title(record.title), Button::new("Save").size(ButtonSize::Sm).variant(ButtonVariant::Outline))),
            // Two columns on wide screens, one below 900 pixels: a class of this site with a media query.
            el("div").class("docs-split").child((main, about)),
            el("section").attr("aria-labelledby", "related").child((
                SectionHeader::new("From the same collection").title_level(3).heading_id("related").actions(Button::new("See all").variant(ButtonVariant::Link)),
                Grid::new(fragment(RECORDS[6..10].iter().enumerate().map(|(i, r)| {
                    let card = MediaCard::new(r.title).tag("li").title_level(4).href("./pattern-record.html").image(cover(r.title, i + 2, CoverRatio::Cover)).meta(format!("{}, {}", r.kind, r.year));
                    if r.kind == "Recording" {
                        card.kind(MediaKind::Audio)
                    } else {
                        card
                    }
                })))
                .min("150px")
                .gap(5)
                .tag("ul")
                .attr("style", "list-style:none;padding:0;margin:16px 0 0"),
            )),
        ))
        .render()
}

/// Two seconds of a soft tone as a WAV file in a data: address, standing in for the recording.
fn tone() -> String {
    const RATE: u32 = 8000;
    let n = RATE * 2;
    let mut bytes = Vec::with_capacity(44 + n as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + n).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    for field in [16u32.to_le_bytes().to_vec(), 1u16.to_le_bytes().to_vec(), 1u16.to_le_bytes().to_vec(), RATE.to_le_bytes().to_vec(), RATE.to_le_bytes().to_vec(), 1u16.to_le_bytes().to_vec(), 8u16.to_le_bytes().to_vec()] {
        bytes.extend_from_slice(&field);
    }
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&n.to_le_bytes());
    for i in 0..n {
        let (i, n) = (f64::from(i), f64::from(n));
        let wave = 36.0 * ((i / f64::from(RATE)) * 2.0 * std::f64::consts::PI * 294.0).sin() * 1f64.min(i / 600.0).min((n - i) / 600.0);
        bytes.push((128.0 + (wave + 0.5).floor()) as u8);
    }
    format!("data:audio/wav;base64,{}", crate::sample::base64(&bytes))
}
