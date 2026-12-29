use crate::html::{el, El, Markup, Render};
use crate::icons::Icon;
use crate::macros::component;

/// One row of a [`Tree`].
#[derive(Clone, Debug)]
pub struct TreeNode {
    id: String,
    label: String,
    icon: Markup,
    badge: Markup,
    href: Option<String>,
    disabled: bool,
    children: Vec<TreeNode>,
}

impl TreeNode {
    /// A node with an id that is unique in the tree, and its text.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        TreeNode { id: id.into(), label: label.into(), icon: Markup::default(), badge: Markup::default(), href: None, disabled: false, children: Vec::new() }
    }
    /// An icon before the label.
    pub fn icon(mut self, icon: impl Render) -> Self {
        self.icon = icon.render();
        self
    }
    /// A count or tag at the trailing edge.
    pub fn badge(mut self, badge: impl Render) -> Self {
        self.badge = badge.render();
        self
    }
    /// Makes the row a link.
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }
    /// The node is shown but cannot be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Nested nodes. A node with children can be opened and closed.
    pub fn children(mut self, children: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children = children.into_iter().collect();
        self
    }
}

component! {
    /// A hierarchy that opens and closes: collections and their series, a table of contents, a folder
    /// structure (the WAI-ARIA tree view). Needs the script.
    ///
    /// One tab stop; arrow keys move and open or close branches, typing jumps to a matching row. Choosing a
    /// row sends `lg:select` with its id; opening or closing a branch sends `lg:toggle`.
    pub struct Tree() {
        /// Accessible name, for example "Collections".
        label: String,
        /// The top-level nodes.
        items: Vec<TreeNode>,
        /// Ids of the branches open to begin with.
        expanded: Vec<String>,
        /// Id of the node selected to begin with.
        selected: Option<String>,
    }
}

impl Tree {
    /// A tree with its accessible name and top-level nodes.
    pub fn new(label: impl Into<String>, items: impl IntoIterator<Item = TreeNode>) -> Self {
        Tree::default().label(label).items(items)
    }

    /// Whether a node can be seen: all the branches above it are open.
    fn visible(&self, nodes: &[TreeNode], id: &str) -> bool {
        nodes.iter().any(|n| n.id == id || (self.expanded.contains(&n.id) && self.visible(&n.children, id)))
    }

    fn nodes(&self, nodes: &[TreeNode], level: usize, stop: Option<&str>) -> Vec<El> {
        nodes
            .iter()
            .enumerate()
            .map(|(i, node)| {
                let branch = !node.children.is_empty();
                let open = branch && self.expanded.contains(&node.id);
                let row = match &node.href {
                    Some(href) if !node.disabled => el("a").attr("href", href.as_str()).attr("tabindex", "-1"),
                    _ => el("div"),
                }
                .class("lg-tree__row")
                .style("--lg-tree-level", level.to_string())
                .child(el("span").class("lg-tree__toggle").attr("aria-hidden", "true").child(branch.then(|| Icon::CHEVRON_RIGHT.size(14))))
                .child((!node.icon.is_empty()).then(|| el("span").class("lg-tree__icon").child(&node.icon)))
                .child(el("span").class("lg-tree__label").child(node.label.as_str()))
                .child((!node.badge.is_empty()).then(|| el("span").class("lg-tree__badge").child(&node.badge)));
                el("li")
                    .attr("role", "treeitem")
                    .attr("data-id", node.id.as_str())
                    .attr("tabindex", if stop == Some(node.id.as_str()) { "0" } else { "-1" })
                    .attr("aria-level", level.to_string())
                    .attr("aria-posinset", (i + 1).to_string())
                    .attr("aria-setsize", nodes.len().to_string())
                    .attr("aria-expanded", branch.then_some(if open { "true" } else { "false" }))
                    .state("aria-selected", self.selected.as_deref() == Some(node.id.as_str()))
                    .attr("aria-disabled", node.disabled.then_some("true"))
                    .class("lg-tree__item")
                    .child(row)
                    // A closed branch keeps its rows in the page, hidden, so the script can open it.
                    .child(branch.then(|| el("ul").attr("role", "group").attr("hidden", !open).attr("data-lg-kept", !open).children(self.nodes(&node.children, level + 1, stop))))
            })
            .collect()
    }
}

impl Render for Tree {
    fn render_to(&self, out: &mut String) {
        // The one tab stop: the selected row if it can be seen, else the first.
        let stop = self.selected.as_deref().filter(|id| self.visible(&self.items, id)).or(self.items.first().map(|n| n.id.as_str()));
        el("ul")
            .attr("role", "tree")
            .attr("aria-label", self.label.as_str())
            .class("lg-tree")
            .flag("data-empty", self.items.is_empty())
            .attrs(&self.attrs)
            .children(self.nodes(&self.items, 1, stop))
            .render_to(out);
    }
}
