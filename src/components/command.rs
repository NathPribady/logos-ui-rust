use crate::html::{el, Markup, Render};
use crate::icons::Icon;
use crate::locale::t;
use crate::macros::component;

/// One entry of a [`Command`] list.
#[derive(Clone, Debug, Default)]
pub struct CommandItem {
    pub(crate) id: Option<String>,
    pub(crate) label: String,
    pub(crate) description: Option<String>,
    pub(crate) group: Option<String>,
    pub(crate) icon: Markup,
    pub(crate) shortcut: Option<String>,
    pub(crate) keywords: Option<String>,
    pub(crate) href: Option<String>,
    pub(crate) disabled: bool,
}

impl CommandItem {
    /// An entry with its text, which is also what the search matches.
    pub fn new(label: impl Into<String>) -> Self {
        CommandItem { label: label.into(), ..CommandItem::default() }
    }
    /// A key reported in the `lg:select` event. The label unless set.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
    /// A secondary line under the label.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }
    /// Items with the same group are listed under that heading.
    pub fn group(mut self, name: impl Into<String>) -> Self {
        self.group = Some(name.into());
        self
    }
    /// An icon before the label.
    pub fn icon(mut self, icon: impl Render) -> Self {
        self.icon = icon.render();
        self
    }
    /// A shortcut hint shown at the trailing edge.
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }
    /// Extra search terms, separated by spaces.
    pub fn keywords(mut self, words: impl Into<String>) -> Self {
        self.keywords = Some(words.into());
        self
    }
    /// Goes to this address when chosen.
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }
    /// The item is shown but cannot be chosen.
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
}

component! {
    /// A search field over a list of actions or destinations: the body of a command palette, also usable inline. Needs the script.
    ///
    /// Type to filter; arrows move; Enter runs. An item with an address is a link; any other sends an `lg:select` event.
    pub struct Command() {
        /// Accessible name, for example "Search components".
        label: String,
        /// Everything that can be searched and chosen.
        items: Vec<CommandItem>,
        /// Placeholder of the search field. "Search" unless set.
        placeholder: Option<String>,
        /// Shown when nothing matches. "No results" unless set.
        empty_text: Option<String>,
        /// The items are already filtered (a server-side search): the script shows them all and sends `lg:input` as the person types.
        prefiltered: bool,
        /// Focuses the search field when the page loads. A palette in a dialog is focused when it opens either way.
        autofocus: bool,
    }
}

impl Command {
    /// A command list with its accessible name and entries.
    pub fn new(label: impl Into<String>, items: impl IntoIterator<Item = CommandItem>) -> Self {
        Command::default().label(label).items(items)
    }
}

impl Render for Command {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let id = self.attrs.get("id").map(str::to_string).unwrap_or_else(crate::ids::next);
        // Items with the same group go under one heading, in order of first appearance.
        let mut groups: Vec<(Option<&str>, Vec<&CommandItem>)> = Vec::new();
        for item in &self.items {
            match groups.iter_mut().find(|(name, _)| *name == item.group.as_deref()) {
                Some((_, list)) => list.push(item),
                None => groups.push((item.group.as_deref(), vec![item])),
            }
        }
        let empty = self.items.is_empty();
        let mut list = el("div").attr("id", format!("{id}-list"));
        if !empty {
            list = list.attr("role", "listbox").attr("aria-label", self.label.as_str());
        }
        list = list.class("lg-command__list").attr("data-lg-empty", self.empty_text.as_deref());
        let mut n = 0;
        for (gi, (name, items)) in groups.iter().enumerate() {
            let rows: Vec<_> = items
                .iter()
                .map(|item| {
                    let row = match item.href.as_deref() {
                        Some(href) if !item.disabled => el("a").attr("href", href).attr("tabindex", "-1"),
                        _ => el("div"),
                    };
                    let row = row
                        .attr("id", format!("{id}-{n}"))
                        .attr("role", "option")
                        .attr("aria-selected", "false")
                        .flag("aria-disabled", item.disabled)
                        .class("lg-option")
                        .attr("data-lg-id", item.id.as_deref())
                        .attr("data-lg-keywords", item.keywords.as_deref())
                        .attr("data-lg-group", item.group.as_deref())
                        .child((!item.icon.is_empty()).then(|| el("span").class("lg-option__icon").child(&item.icon)))
                        .child(el("span").class("lg-option__text").child(el("span").class("lg-option__label").child(item.label.as_str())).child(item.description.as_deref().map(|d| el("span").class("lg-option__desc").child(d))))
                        .child(item.shortcut.as_deref().map(|s| el("span").class("lg-option__shortcut").child(s)));
                    n += 1;
                    row
                })
                .collect();
            list = match name {
                Some(name) => list.child(el("div").attr("role", "group").attr("aria-labelledby", format!("{id}-g{gi}")).class("lg-listbox__group").child(el("div").attr("id", format!("{id}-g{gi}")).attr("role", "presentation").class("lg-listbox__heading").child(*name)).children(rows)),
                None => list.children(rows),
            };
        }
        if empty {
            list = list.child(el("div").attr("role", "status").class("lg-listbox__empty").child(self.empty_text.as_deref().unwrap_or(m.no_results)));
        }
        let mut attrs = self.attrs.clone();
        attrs.remove("id");
        el("div")
            .class("lg-command")
            .attr("data-lg-prefiltered", self.prefiltered)
            .attrs(&attrs)
            .child(
                el("div").class("lg-command__search").child(Icon::SEARCH.size(18)).child(
                    el("input")
                        .attr("type", "text")
                        .attr("role", "combobox")
                        .attr("aria-label", self.label.as_str())
                        .attr("aria-autocomplete", "list")
                        .attr("aria-expanded", "true")
                        .attr("aria-controls", format!("{id}-list"))
                        .attr("autocomplete", "off")
                        .attr("autocapitalize", "none")
                        .attr("spellcheck", "false")
                        .attr("autofocus", self.autofocus)
                        .attr("placeholder", self.placeholder.as_deref().unwrap_or(m.search))
                        .attr("value", ""),
                ),
            )
            .child(list)
            .render_to(out);
    }
}

component! {
    /// A command palette: a [`Command`] in a modal, opened with ⌘K or Ctrl+K. Needs the script.
    ///
    /// Open it too with any element that has `data-lg-open="its-id"`.
    pub struct CommandDialog() {
        /// Accessible name, for example "Search the documentation".
        label: String,
        /// Everything that can be searched and chosen.
        items: Vec<CommandItem>,
        /// Placeholder of the search field. "Search" unless set.
        placeholder: Option<String>,
        /// Shown when nothing matches. "No results" unless set.
        empty_text: Option<String>,
        /// The items are already filtered (a server-side search).
        prefiltered: bool,
        /// Keyboard shortcut that opens it; `mod` is ⌘ on Apple devices and Ctrl elsewhere. An empty string for none.
        hotkey: String = "mod+k".to_string(),
        /// Keeps the palette open after a choice.
        keep_open: bool,
    }
}

impl CommandDialog {
    /// A command palette with its accessible name and entries.
    pub fn new(label: impl Into<String>, items: impl IntoIterator<Item = CommandItem>) -> Self {
        CommandDialog::default().label(label).items(items)
    }
}

impl Render for CommandDialog {
    fn render_to(&self, out: &mut String) {
        let mut command = Command::new(self.label.as_str(), self.items.clone()).prefiltered(self.prefiltered);
        command.placeholder = self.placeholder.clone();
        command.empty_text = self.empty_text.clone();
        el("div")
            .class("lg-root lg-portal")
            .attr("hidden", true)
            .attr("data-lg-layer", "modal")
            .child(el("div").class("lg-overlay").attr("aria-hidden", "true"))
            .child(
                el("div")
                    .attr("role", "dialog")
                    .attr("aria-modal", "true")
                    .attr("aria-label", self.label.as_str())
                    .attr("tabindex", "-1")
                    .class("lg-dialog lg-command-dialog")
                    .attr("data-lg-hotkey", (!self.hotkey.is_empty()).then_some(self.hotkey.as_str()))
                    .attr("data-lg-keep-open", self.keep_open)
                    .attrs(&self.attrs)
                    .child(command),
            )
            .render_to(out);
    }
}
