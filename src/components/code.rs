use super::button::{Button, ButtonSize, ButtonVariant};
use super::card::heading_tag;
use super::menu::{Menu, MenuItem, MenuSeparator};
use super::popover::{FloatAlign, Side};
use super::tabs::Tabs;
use crate::html::{el, El, Length, Markup, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::{choices, component};

component! {
    /// Copies text to the clipboard and confirms it: the icon turns into a check and "Copied" is announced. Needs the script.
    ///
    /// Without children it is an icon button.
    pub struct CopyButton(children) {
        /// The text to copy.
        value: Option<String>,
        /// Or a CSS selector of the element whose text is copied when the button is pressed.
        target: Option<String>,
        /// Visual weight of the button.
        variant: ButtonVariant = ButtonVariant::Ghost,
        /// Size of the button. Small unless set.
        size: Option<ButtonSize>,
    }
}

impl CopyButton {
    /// An icon button that copies the given text.
    pub fn new(value: impl Into<String>) -> Self {
        CopyButton::default().value(value)
    }

    /// An icon button that copies the text of the element matching a CSS selector.
    pub fn of(target: impl Into<String>) -> Self {
        CopyButton::default().target(target)
    }
}

impl Render for CopyButton {
    fn render_to(&self, out: &mut String) {
        let icon_only = self.children.is_empty();
        let mut button = Button::new((Icon::COPY.size(16), &self.children))
            .variant(self.variant)
            .size(self.size.unwrap_or(if icon_only { ButtonSize::IconSm } else { ButtonSize::Sm }))
            .attr("data-lg-copy", self.value.as_deref().unwrap_or(""))
            .attr("data-lg-copy-target", self.target.as_deref());
        if icon_only {
            button = button.aria_label(t().copy);
        }
        button.attrs.merge(&self.attrs);
        button.render_to(out);
        out.push_str("<span role=\"status\" class=\"lg-sr-only\"></span>");
    }
}

component! {
    /// One line to copy: an install command, an embed code, a permalink.
    pub struct Snippet() {
        /// The command or value.
        text: String,
        /// A prompt shown before the text and left out of the copy, for example "$".
        prefix: Option<String>,
    }
}

impl Snippet {
    /// A copyable line with the given text.
    pub fn new(text: impl Into<String>) -> Self {
        Snippet::default().text(text)
    }
}

impl Render for Snippet {
    fn render_to(&self, out: &mut String) {
        el("div")
            .class("lg-snippet")
            .attrs(&self.attrs)
            .child(self.prefix.as_deref().map(|p| el("span").class("lg-snippet__prefix").attr("aria-hidden", "true").child(p)))
            .child(el("code").class("lg-snippet__code").child(self.text.as_str()))
            .child(CopyButton::default())
            .render_to(out);
    }
}

/* ---------- A small syntax highlighter ---------- */

#[derive(Clone, Copy, PartialEq)]
enum Grammar {
    Script,
    Markup,
    Style,
    Shell,
    Rust,
}

fn grammar(language: &str) -> Option<Grammar> {
    Some(match language {
        "js" | "jsx" | "ts" | "tsx" | "json" => Grammar::Script,
        "rust" | "rs" => Grammar::Rust,
        "html" | "xml" | "svg" => Grammar::Markup,
        "css" => Grammar::Style,
        "bash" | "sh" | "shell" => Grammar::Shell,
        _ => return None,
    })
}

const KEYWORDS: [&str; 52] = [
    "as", "async", "await", "break", "case", "catch", "class", "const", "continue", "default", "do", "else", "enum", "export", "extends", "false", "finally", "fn", "for", "from", "function", "if", "impl", "import", "in", "interface", "let",
    "match", "mod", "mut", "new", "null", "of", "pub", "return", "self", "static", "struct", "super", "switch", "this", "throw", "trait", "true", "try", "type", "typeof", "undefined", "use", "var", "void", "while",
];
const RUST_KEYWORDS: [&str; 40] = [
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self",
    "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "union", "macro_rules",
];
const SHELL_WORDS: [&str; 10] = ["npm", "npx", "pnpm", "yarn", "bun", "cargo", "git", "cd", "curl", "node"];
const UNITS: [&str; 10] = ["px", "rem", "em", "%", "ms", "s", "vh", "vw", "deg", "fr"];

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn starts_word(b: &[u8], i: usize) -> bool {
    i == 0 || !is_word(b[i - 1])
}

fn run(b: &[u8], from: usize, keep: impl Fn(u8) -> bool) -> usize {
    let mut j = from;
    while j < b.len() && keep(b[j]) {
        j += 1;
    }
    j
}

fn find(b: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from > b.len() {
        return None;
    }
    b[from..].windows(needle.len()).position(|w| w == needle).map(|p| from + p)
}

/// A quoted string starting at `i`, with backslash escapes, optionally spanning lines.
fn quoted(b: &[u8], i: usize, escapes: bool, multiline: bool) -> Option<usize> {
    let quote = b[i];
    let mut j = i + 1;
    while j < b.len() {
        match b[j] {
            b'\\' if escapes => {
                // A backslash takes the next character with it, but never a line break.
                match b.get(j + 1) {
                    Some(b'\n') | Some(b'\r') | None => return None,
                    Some(_) => j += 2,
                }
            }
            c if c == quote => return Some(j + 1 - i),
            b'\n' if !multiline => return None,
            _ => j += 1,
        }
    }
    None
}

/// The length and kind of the token that starts at byte `i`, if one does.
fn token_at(code: &str, i: usize, g: Grammar) -> Option<(usize, &'static str)> {
    let b = code.as_bytes();
    let c = b[i];
    let next = b.get(i + 1).copied();
    let word_at = |from: usize| run(b, from, is_word);
    match g {
        Grammar::Script => {
            if c == b'/' && next == Some(b'/') {
                return Some((run(b, i, |x| x != b'\n') - i, "comment"));
            }
            if c == b'/' && next == Some(b'*') {
                if let Some(end) = find(b, i + 2, b"*/") {
                    return Some((end + 2 - i, "comment"));
                }
            }
            if c == b'"' || c == b'\'' || c == b'`' {
                if let Some(len) = quoted(b, i, true, c == b'`') {
                    return Some((len, "string"));
                }
            }
            if starts_word(b, i) && c.is_ascii_alphabetic() {
                let end = word_at(i);
                if KEYWORDS.contains(&&code[i..end]) {
                    return Some((end - i, "keyword"));
                }
            }
            if starts_word(b, i) && c.is_ascii_digit() {
                let mut end = run(b, i, |x| is_word(x) || x == b'.');
                while b[end - 1] == b'.' {
                    end -= 1;
                }
                return Some((end - i, "number"));
            }
            if c == b'<' {
                let j = if next == Some(b'/') { i + 2 } else { i + 1 };
                if b.get(j).is_some_and(u8::is_ascii_alphabetic) {
                    return Some((run(b, j, |x| is_word(x) || x == b'.') - i, "tag"));
                }
            }
            if c == b'/' && next == Some(b'>') {
                return Some((2, "tag"));
            }
            if c == b'>' {
                return Some((1, "tag"));
            }
            let boundary = if c == b'$' { i > 0 && is_word(b[i - 1]) } else { starts_word(b, i) };
            if boundary && (c.is_ascii_alphabetic() || c == b'_' || c == b'$') {
                let end = run(b, i, |x| is_word(x) || x == b'$');
                let after = code[end..].trim_start_matches(|ch: char| ch.is_whitespace() || ch == '\u{feff}');
                if after.starts_with('(') {
                    return Some((end - i, "fn"));
                }
            }
            None
        }
        Grammar::Rust => {
            if c == b'/' && next == Some(b'/') {
                return Some((run(b, i, |x| x != b'\n') - i, "comment"));
            }
            if c == b'/' && next == Some(b'*') {
                if let Some(end) = find(b, i + 2, b"*/") {
                    return Some((end + 2 - i, "comment"));
                }
            }
            // Raw strings: r"…", r#"…"#, and the byte forms.
            if starts_word(b, i) && (c == b'r' || (c == b'b' && next == Some(b'r'))) {
                let from = if c == b'b' { i + 2 } else { i + 1 };
                let hashes = run(b, from, |x| x == b'#') - from;
                if b.get(from + hashes) == Some(&b'"') {
                    let mut close = vec![b'"'];
                    close.resize(1 + hashes, b'#');
                    if let Some(end) = find(b, from + hashes + 1, &close) {
                        return Some((end + close.len() - i, "string"));
                    }
                }
            }
            if c == b'"' || (c == b'b' && next == Some(b'"') && starts_word(b, i)) {
                let from = if c == b'b' { i + 1 } else { i };
                if let Some(len) = quoted(b, from, true, true) {
                    return Some((from - i + len, "string"));
                }
            }
            if c == b'\'' {
                // A character ('a', '\n', '\u{1F600}') has its closing quote nearby; a lifetime ('a) has none.
                let end = if next == Some(b'\\') { find(b, i + 2, b"'").filter(|e| e - i <= 12) } else { code[i + 1..].chars().next().map(|ch| i + 1 + ch.len_utf8()).filter(|e| b.get(*e) == Some(&b'\'')) };
                return match end {
                    Some(end) => Some((end + 1 - i, "string")),
                    None => {
                        let end = word_at(i + 1);
                        (end > i + 1).then_some((end - i, "attr"))
                    }
                };
            }
            if c == b'#' && (next == Some(b'[') || (next == Some(b'!') && b.get(i + 2) == Some(&b'['))) {
                if let Some(end) = find(b, i, b"]") {
                    return Some((end + 1 - i, "attr"));
                }
            }
            if starts_word(b, i) && c.is_ascii_digit() {
                let mut end = run(b, i, |x| is_word(x) || x == b'.');
                while b[end - 1] == b'.' {
                    end -= 1;
                }
                // `0..10` is two numbers around a range, not one number.
                if let Some(dots) = code[i..end].find("..") {
                    end = i + dots;
                }
                return Some((end - i, "number"));
            }
            if starts_word(b, i) && (c.is_ascii_alphabetic() || c == b'_') {
                let end = word_at(i);
                let word = &code[i..end];
                if RUST_KEYWORDS.contains(&word) {
                    return Some((end - i, "keyword"));
                }
                let after = &code[end..];
                // Macros keep their `!`.
                if after.starts_with('!') && !after.starts_with("!=") {
                    return Some((end + 1 - i, "fn"));
                }
                // Types, components and enum variants.
                if c.is_ascii_uppercase() && word.bytes().any(|x| x.is_ascii_lowercase()) {
                    return Some((end - i, "tag"));
                }
                if after.starts_with('(') || after.starts_with("::<") {
                    return Some((end - i, "fn"));
                }
            }
            None
        }
        Grammar::Markup => {
            if code[i..].starts_with("<!--") {
                if let Some(end) = find(b, i + 4, b"-->") {
                    return Some((end + 3 - i, "comment"));
                }
            }
            if c == b'"' || c == b'\'' {
                if let Some(len) = quoted(b, i, false, true) {
                    return Some((len, "string"));
                }
            }
            if c == b'<' {
                let j = if next == Some(b'/') { i + 2 } else { i + 1 };
                let end = run(b, j, |x| is_word(x) || x == b'-');
                if end > j {
                    return Some((end - i, "tag"));
                }
            }
            if c == b'/' && next == Some(b'>') {
                return Some((2, "tag"));
            }
            if c == b'>' {
                return Some((1, "tag"));
            }
            let end = run(b, i, |x| is_word(x) || x == b':' || x == b'-');
            if end > i && b.get(end) == Some(&b'=') {
                return Some((end - i, "attr"));
            }
            None
        }
        Grammar::Style => {
            if c == b'/' && next == Some(b'*') {
                if let Some(end) = find(b, i + 2, b"*/") {
                    return Some((end + 2 - i, "comment"));
                }
            }
            if c == b'"' || c == b'\'' {
                if let Some(len) = quoted(b, i, false, true) {
                    return Some((len, "string"));
                }
            }
            if c == b'@' {
                let end = run(b, i + 1, |x| is_word(x) || x == b'-');
                if end > i + 1 {
                    return Some((end - i, "keyword"));
                }
            }
            if c == b'#' {
                let end = run(b, i + 1, |x| x.is_ascii_hexdigit());
                if (3..=8).contains(&(end - i - 1)) && !b.get(end).is_some_and(|x| is_word(*x)) {
                    return Some((end - i, "number"));
                }
            }
            if starts_word(b, i) && c.is_ascii_digit() {
                let end = run(b, i, |x| x.is_ascii_digit() || x == b'.');
                let unit = UNITS.iter().find(|u| code[end..].starts_with(**u)).map_or(0, |u| u.len());
                return Some((end + unit - i, "number"));
            }
            if c == b'-' && next == Some(b'-') {
                let end = run(b, i + 2, |x| is_word(x) || x == b'-');
                if end > i + 2 {
                    return Some((end - i, "attr"));
                }
            }
            let end = run(b, i, |x| is_word(x) || x == b'-');
            if end > i {
                let after = code[end..].trim_start();
                if let Some(rest) = after.strip_prefix(':') {
                    // A property name: a colon follows, and a semicolon closes the declaration before any brace.
                    if rest.find([';', '{', '}']).is_some_and(|p| rest.as_bytes()[p] == b';') {
                        return Some((end - i, "attr"));
                    }
                }
            }
            None
        }
        Grammar::Shell => {
            if c == b'#' {
                return Some((run(b, i, |x| x != b'\n') - i, "comment"));
            }
            if c == b'"' || c == b'\'' {
                if let Some(len) = quoted(b, i, false, true) {
                    return Some((len, "string"));
                }
            }
            if starts_word(b, i) && c.is_ascii_alphabetic() {
                let end = word_at(i);
                if SHELL_WORDS.contains(&&code[i..end]) {
                    return Some((end - i, "keyword"));
                }
            }
            if c.is_ascii_whitespace() && next == Some(b'-') {
                let dashes = if b.get(i + 2) == Some(&b'-') { i + 3 } else { i + 2 };
                // One or two dashes, then at least one more name character (which may itself be a dash).
                let end = run(b, dashes, |x| is_word(x) || x == b'-');
                if end > dashes {
                    return Some((end - i, "attr"));
                }
                if dashes == i + 3 {
                    return Some((3, "attr"));
                }
            }
            None
        }
    }
}

/// Splits source into coloured tokens. Good enough for documentation, not a parser.
fn tokenize<'a>(code: &'a str, language: Option<&str>) -> Vec<(Option<&'static str>, &'a str)> {
    let Some(g) = language.and_then(grammar) else {
        return vec![(None, code)];
    };
    let mut out = Vec::new();
    let (mut i, mut plain) = (0, 0);
    while i < code.len() {
        match token_at(code, i, g) {
            Some((len, kind)) if len > 0 => {
                if i > plain {
                    out.push((None, &code[plain..i]));
                }
                out.push((Some(kind), &code[i..i + len]));
                i += len;
                plain = i;
            }
            _ => i += code[i..].chars().next().map_or(1, char::len_utf8),
        }
    }
    if plain < code.len() {
        out.push((None, &code[plain..]));
    }
    out
}

component! {
    /// A block of source code with optional syntax colours, line numbers and a copy button.
    ///
    /// The highlighting is done while rendering, so it costs the browser nothing. When the code
    /// scrolls, the script makes the block focusable so it can be scrolled from the keyboard.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    ///
    /// let block = CodeBlock::new("let total = items.len();").language("rust");
    /// assert!(block.render().as_str().contains("<span class=\"lg-tok-keyword\">let</span>"));
    /// ```
    pub struct CodeBlock() {
        /// The source text.
        code: String,
        /// Turns on syntax colours: `rust`, `ts`, `tsx`, `js`, `jsx`, `json`, `html`, `css` or `bash`.
        language: Option<String>,
        /// A file name or caption shown above the code.
        title: Markup,
        /// Numbers the lines.
        show_line_numbers: bool,
        /// Lines to emphasise, counted from 1.
        highlight_lines: Vec<usize>,
        /// Leaves out the copy button.
        not_copyable: bool,
        /// Wraps long lines instead of scrolling sideways.
        wrap: bool,
        /// Scrolls vertically beyond this height.
        max_height: Option<Length>,
    }
}

impl CodeBlock {
    /// A block showing the given source text.
    pub fn new(code: impl Into<String>) -> Self {
        CodeBlock::default().code(code)
    }
}

impl Render for CodeBlock {
    fn render_to(&self, out: &mut String) {
        let source = self.code.strip_suffix('\n').unwrap_or(&self.code);
        let mut lines: Vec<El> = vec![el("span")];
        for (kind, text) in tokenize(source, self.language.as_deref()) {
            for (n, part) in text.split('\n').enumerate() {
                if n > 0 {
                    lines.push(el("span"));
                }
                if !part.is_empty() {
                    let line = lines.pop().unwrap_or_else(|| el("span"));
                    lines.push(match kind {
                        Some(kind) => line.child(el("span").class(&format!("lg-tok-{kind}")).child(part)),
                        None => line.child(part),
                    });
                }
            }
        }
        let titled = !self.title.is_empty();
        let label = if titled && !self.title.as_str().contains('<') { Some(self.title.as_str().to_string()) } else { self.language.clone() };
        el("figure")
            .class("lg-codeblock")
            .flag("data-numbers", self.show_line_numbers)
            .flag("data-wrap", self.wrap)
            .flag("data-titled", titled)
            .attrs(&self.attrs)
            .child(titled.then(|| el("figcaption").class("lg-codeblock__title").child(&self.title)))
            .child((!self.not_copyable).then(|| CopyButton::default().class("lg-codeblock__copy")))
            .child(
                el("pre").class("lg-codeblock__pre").style_opt("max-height", self.max_height.as_ref()).attr("data-lg-label", label).child(
                    el("code").children(lines.into_iter().enumerate().map(|(i, line)| line.class("lg-codeblock__line").flag("data-highlight", self.highlight_lines.contains(&(i + 1))).child("\n"))),
                ),
            )
            .render_to(out);
    }
}

component! {
    /// A ready-to-copy citation in one or more styles (APA, Chicago, BibTeX…).
    pub struct Citation() {
        /// Heading of the box, for example "Cite this page".
        title: String,
        /// One entry per style: its name and the citation. With several, people switch between them with tabs.
        formats: Vec<(String, String)>,
        /// Heading level of the title, 2 to 4, to fit the page outline.
        title_level: u8 = 3,
    }
}

impl Citation {
    /// A citation box with its heading and one `(style, text)` pair per citation style.
    pub fn new<I, L, T>(title: impl Into<String>, formats: I) -> Self
    where
        I: IntoIterator<Item = (L, T)>,
        L: Into<String>,
        T: Into<String>,
    {
        let mut c = Citation::default().title(title);
        c.formats = formats.into_iter().map(|(l, t)| (l.into(), t.into())).collect();
        c
    }
}

impl Render for Citation {
    fn render_to(&self, out: &mut String) {
        let body = |text: &str| {
            let trimmed = text.trim_start();
            // A BibTeX entry (`@article{…`) is set in the monospace face.
            let mono = trimmed.strip_prefix('@').is_some_and(|rest| {
                let name = rest.bytes().take_while(|b| is_word(*b)).count();
                name > 0 && rest.as_bytes().get(name) == Some(&b'{')
            });
            el("p").class("lg-cite__text").flag("data-mono", mono).child(text)
        };
        let content = match self.formats.as_slice() {
            [] => Markup::new(),
            [(_, text)] => body(text).render(),
            many => many.iter().fold(Tabs::new(self.title.as_str()), |tabs, (label, text)| tabs.tab(label.as_str(), label.as_str(), body(text))).render(),
        };
        el("div")
            .class("lg-cite")
            .attrs(&self.attrs)
            .child(
                el("div")
                    .class("lg-cite__head")
                    .child(el(heading_tag(self.title_level, 2, 4)).class("lg-cite__title").child(self.title.as_str()))
                    .child((!self.formats.is_empty()).then(|| CopyButton::default().variant(ButtonVariant::Outline).child(t().copy))),
            )
            .child(content)
            .render_to(out);
    }
}

choices! {
    /// A destination a [`ShareButton`] can offer. `Native` opens the device's share sheet where there is one.
    pub enum ShareChannel { Copy = "copy", Native = "native", Whatsapp = "whatsapp", X = "x", Facebook = "facebook", Telegram = "telegram", Linkedin = "linkedin", Email = "email" }
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn share_href(channel: ShareChannel, url: &str, title: &str) -> String {
    let (u, t) = (encode(url), encode(title));
    let text = |sep: &str| if title.is_empty() { String::new() } else { format!("{sep}text={t}") };
    match channel {
        ShareChannel::Whatsapp => format!("https://wa.me/?text={}{u}", if title.is_empty() { String::new() } else { format!("{t}%20") }),
        ShareChannel::X => format!("https://x.com/intent/post?url={u}{}", text("&")),
        ShareChannel::Facebook => format!("https://www.facebook.com/sharer/sharer.php?u={u}"),
        ShareChannel::Telegram => format!("https://t.me/share/url?url={u}{}", text("&")),
        ShareChannel::Linkedin => format!("https://www.linkedin.com/sharing/share-offsite/?url={u}"),
        _ => format!("mailto:?subject={t}&body={u}"),
    }
}

component! {
    /// A share menu: copy the link, open the device's share sheet, or post to a network. Needs the script.
    ///
    /// Share links are plain addresses, so no third-party script is loaded.
    pub struct ShareButton(children) {
        /// The address to share. The current page unless set.
        url: Option<String>,
        /// A title or short message sent along with the link.
        title: String,
        /// Which destinations to offer, in order.
        channels: Vec<ShareChannel>,
        /// Side of the button the menu opens on.
        side: Side = Side::Bottom,
        /// How the menu lines up with the button.
        align: FloatAlign = FloatAlign::End,
        /// Visual weight of the button.
        variant: ButtonVariant = ButtonVariant::Outline,
        /// Size of the button.
        size: ButtonSize = ButtonSize::Md,
    }
}

impl ShareButton {
    /// A share button for the current page.
    pub fn new() -> Self {
        ShareButton::default()
    }
}

impl Render for ShareButton {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let default = [ShareChannel::Copy, ShareChannel::Native, ShareChannel::Whatsapp, ShareChannel::X, ShareChannel::Facebook, ShareChannel::Telegram, ShareChannel::Email];
        let channels: &[ShareChannel] = if self.channels.is_empty() { &default } else { &self.channels };
        let links: Vec<ShareChannel> = channels.iter().copied().filter(|c| !matches!(c, ShareChannel::Copy | ShareChannel::Native)).collect();
        let (copy, native) = (channels.contains(&ShareChannel::Copy), channels.contains(&ShareChannel::Native));
        let name = |c: ShareChannel| match c {
            ShareChannel::Whatsapp => "WhatsApp",
            ShareChannel::X => "X",
            ShareChannel::Facebook => "Facebook",
            ShareChannel::Telegram => "Telegram",
            ShareChannel::Linkedin => "LinkedIn",
            _ => "Email",
        };
        let label = if self.children.is_empty() { m.share.render() } else { self.children.clone() };
        let mut trigger = Button::new((Icon::SHARE.size(16), label)).variant(self.variant).size(self.size);
        trigger.attrs.merge(&self.attrs);
        let items = (
            copy.then(|| MenuItem::new(m.copy_link).icon(Icon::LINK.size(16)).attr("data-lg-share", "copy")),
            // Shown by the script on devices that have a share sheet.
            native.then(|| MenuItem::new(format!("{}…", m.more)).icon(Icon::SHARE.size(16)).attr("data-lg-share", "native").attr("hidden", true)),
            (!links.is_empty() && (copy || native)).then(MenuSeparator::new),
            links
                .iter()
                .map(|c| {
                    let item = MenuItem::new(name(*c)).href(self.url.as_deref().map_or_else(|| "#".to_string(), |url| share_href(*c, url, &self.title))).new_tab(*c != ShareChannel::Email).attr("data-lg-share", *c);
                    item
                })
                .collect::<Vec<_>>(),
        );
        Menu::new(trigger, items).side(self.side).align(self.align).label(m.share).attr("data-lg-share-url", self.url.as_deref()).attr("data-lg-share-title", (!self.title.is_empty()).then_some(self.title.as_str())).render_to(out);
        out.push_str("<span role=\"status\" class=\"lg-sr-only\"></span>");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(code: &str, language: &str) -> String {
        tokenize(code, Some(language)).iter().map(|(k, t)| match k {
            Some(k) => format!("[{k}:{t}]"),
            None => t.to_string(),
        }).collect()
    }

    #[test]
    fn script() {
        assert_eq!(show("let n = items.len(); // count", "rust"), "[keyword:let] n = items.[fn:len](); [comment:// count]");
        assert_eq!(show("fn f<'a>(x: &'a str) -> Vec<String> { vec![] }", "rust"), "[keyword:fn] f<[attr:'a]>(x: &[attr:'a] str) -> [tag:Vec]<[tag:String]> { [fn:vec!][] }");
        assert_eq!(show(r##"let s = r#"a "b""#; let c = '\n'; let d = 'x';"##, "rust"), r##"[keyword:let] s = [string:r#"a "b""#]; [keyword:let] c = [string:'\n']; [keyword:let] d = [string:'x'];"##);
        assert_eq!(show("Button::new(\"Save\").size(ButtonSize::Sm) /* x */", "rust"), "[tag:Button]::[fn:new]([string:\"Save\"]).[fn:size]([tag:ButtonSize]::[tag:Sm]) [comment:/* x */]");
        assert_eq!(show("#[derive(Clone)] for i in 0..10 { a != b; MAX }", "rust"), "[attr:#[derive(Clone)]] [keyword:for] i [keyword:in] [number:0]..[number:10] { a != b; MAX }");
        assert_eq!(show("const s = \"a\\\"b\" + 'c' + 1.5.", "ts"), "[keyword:const] s = [string:\"a\\\"b\"] + [string:'c'] + [number:1.5].");
        assert_eq!(show("<Button size=\"sm\" />", "tsx"), "[tag:<Button] size=[string:\"sm\"] [tag:/>]");
        assert_eq!(show("/* a\nb */ async", "js"), "[comment:/* a\nb */] [keyword:async]");
        assert_eq!(show("asyncx as", "js"), "asyncx [keyword:as]");
    }

    #[test]
    fn markup_style_shell() {
        assert_eq!(show("<a href=\"/x\">y</a><!-- c -->", "html"), "[tag:<a] [attr:href]=[string:\"/x\"][tag:>]y[tag:</a][tag:>][comment:<!-- c -->]");
        assert_eq!(show(".a:hover { color: #fff; margin: 0 12px; --x: 2s; }", "css"), ".a:hover { [attr:color]: [number:#fff]; [attr:margin]: [number:0] [number:12px]; [attr:--x]: [number:2s]; }");
        assert_eq!(show("@media (min-width: 40rem) {", "css"), "[keyword:@media] (min-width: [number:40rem]) {");
        assert_eq!(show("npm install --save-dev x # dev", "bash"), "[keyword:npm] install[attr: --save-dev] x [comment:# dev]");
        assert_eq!(show("plain", "text"), "plain");
    }
}
