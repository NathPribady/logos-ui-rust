use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Code and citation", "Blocks of source code with light syntax colours, one-line snippets to copy, and a citation box with styles to choose from.")
        .components(&["CodeBlock", "Snippet", "Citation"])
        .demo("blocks", "Code block", "The built-in highlighter covers Rust, TypeScript and JavaScript, JSON, HTML, CSS and shell. It runs on the server, so it adds nothing to the script a page loads. Leave the language out for plain text.", blocks)
        .demo("snippets", "Snippet", "One line with a copy button. The prompt is not copied. Long values wrap.", snippets)
        .demo("cite", "Citation", "Tabs appear when there is more than one style. The copy button copies the style on show.", cite)
        .a11y(&[
            "A code block that scrolls becomes a named, focusable group so it can be scrolled from the keyboard; one that fits adds no tab stop.",
            "All syntax colours meet 4.5 to 1 on the code background in both themes, and comments are italic as well as grey.",
            "Line numbers are not read out or selected with the code.",
        ])
}

fn blocks() -> Markup {
    col((
        CodeBlock::new(
            r#"use logosid_ui::prelude::*;

pub fn save_button(id: &str) -> Markup {
    // Confirm with the same word as the button.
    let saved = "Saved to your reading list";
    Button::new("Save").name("record").value(id).attr("data-lg-toast", saved).render()
}"#,
        )
        .language("rust")
        .title("reading_list.rs")
        .show_line_numbers(true)
        .highlight_lines([5, 6]),
        CodeBlock::new(":root {\n  --lg-primary: #0f766e; /* your brand colour */\n  --lg-radius: 4px;\n}").language("css"),
        CodeBlock::new("# Add the library\ncargo add logosid-ui").language("bash"),
    ))
    .render()
}

fn snippets() -> Markup {
    col_with(
        16,
        Some(520),
        (
            Snippet::new("cargo add logosid-ui").prefix("$"),
            Snippet::new(r#"<iframe src="https://logosid.app/embed/r05" title="Interview with a batik workshop owner" loading="lazy"></iframe>"#),
        ),
    )
    .render()
}

fn cite() -> Markup {
    col_with(
        16,
        Some(620),
        Citation::new(
            "Cite this record",
            [
                ("APA", "Oral history team. (1961). Interview with a batik workshop owner [Audio recording]. Logos ID. https://logosid.app/records/r05"),
                ("Chicago", "Oral history team. “Interview with a Batik Workshop Owner.” Audio recording, 1961. Logos ID. https://logosid.app/records/r05."),
                ("BibTeX", "@misc{logos_r05,\n  title = {Interview with a batik workshop owner},\n  author = {{Oral history team}},\n  year = {1961},\n  url = {https://logosid.app/records/r05}\n}"),
            ],
        ),
    )
    .render()
}
