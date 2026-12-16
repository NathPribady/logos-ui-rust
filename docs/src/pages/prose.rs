use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Prose", "Typography for long text you do not control tag by tag: articles, encyclopedia entries, rendered Markdown.")
        .components(&["Prose", "Highlight"])
        .demo("article", "An article", "Headings, lists, quotes, tables, footnote markers and links are styled, and lines are kept to a readable length.", article)
        .demo("marks", "Highlighting search terms", "Highlight wraps matches in <mark>, for result snippets.", marks)
        .usage(&[
            "Wrap rendered content in Prose instead of styling its tags yourself.",
            "Use the lg size for long reads.",
        ])
        .a11y(&[
            "Links in prose are underlined.",
            "Line length is capped near 68 characters, and line height is 1.7.",
            "<mark> keeps its meaning in forced-colours mode through system colours; the highlight colour meets contrast against the text in both themes.",
        ])
}

fn article() -> Markup {
    // Prose styles plain HTML: the output of a Markdown converter or a rich-text editor. `raw` marks HTML you trust;
    // text from visitors must be sanitised before it gets here.
    Prose::new(raw(concat!(
        "<h2>The printers' strike of 1961</h2>",
        "<p>In March 1961 the typesetters at two presses stopped work over night-shift pay. Within three days <strong>four dailies</strong> had failed to appear, and the dispute had become the city's main story, told for once without its newspapers.<sup><a href=\"./prose.html#note-1\">1</a></sup></p>",
        "<blockquote><p>We set every word the city read, and nobody had ever read a word about us.</p></blockquote>",
        "<h3>What the workers asked for</h3>",
        "<ul><li>Night work paid at time and a half</li><li>A second meal break on the long shift</li><li>Lead-dust masks for the casting room</li></ul>",
        "<p>The agreement signed on 2 April granted the first two. See the <a href=\"./timeline.html\">chronology</a> for the full sequence.</p>",
        "<table><thead><tr><th>Press</th><th>Workers</th><th>Days out</th></tr></thead><tbody><tr><td>East quay press</td><td>84</td><td>21</td></tr><tr><td>Market street press</td><td>52</td><td>18</td></tr></tbody></table>",
        "<p><small id=\"note-1\">1. All names and figures on this page are sample content.</small></p>",
    )))
    .render()
}

fn marks() -> Markup {
    col_with(
        16,
        Some(620),
        (
            Text::new(Highlight::new("Monthly tables of ships, cargo and the market price of cloves, nutmeg and dried fish.", "price cloves")),
            Text::new(Highlight::new("Matching ignores case: Harbour census and price lists.", "harbour census")),
        ),
    )
    .render()
}
