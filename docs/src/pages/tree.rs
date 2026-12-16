use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Tree", "A hierarchy that opens and closes: collections and their series, the contents of a finding aid, a folder structure.")
        .components(&["Tree", "TreeNode"])
        .demo("basic", "A tree of collections", "", basic)
        .usage(&[
            "Use a tree when the nesting matters to the reader. For two levels, a sidebar with groups is simpler.",
            "Give a node an `href` to make it a link; otherwise listen for `lg:select`.",
        ])
        .a11y(&[
            "The WAI-ARIA tree view pattern: one tab stop, with level, position and expanded state announced for each row.",
            "The selected row is marked with a brand bar and bold text.",
        ])
        .keyboard(&[("↑ / ↓", "Moves between visible rows"), ("→", "Opens a closed branch, or moves to its first child"), ("←", "Closes an open branch, or moves to its parent"), ("Home / End", "Jumps to the first or last row"), ("Enter / Space", "Selects the row and toggles a branch"), ("A–Z", "Jumps to the next row starting with the typed letters")])
}

fn collections() -> Vec<TreeNode> {
    let folder = || Icon::FOLDER.size(16);
    vec![
        TreeNode::new("press", "Press and periodicals").icon(folder()).badge(214).children([
            TreeNode::new("dailies", "Daily newspapers").badge(96),
            TreeNode::new("wall", "Wall newspapers").badge(31),
            TreeNode::new("bulletins", "Neighbourhood bulletins").badge(87),
        ]),
        TreeNode::new("oral", "Oral history").icon(folder()).badge(128).children([
            TreeNode::new("weavers", "Weavers and dyers").badge(44),
            TreeNode::new("harbour", "Harbour workers").badge(84).children([TreeNode::new("surabaya", "Surabaya").badge(52), TreeNode::new("ambon", "Ambon").badge(32)]),
        ]),
        TreeNode::new("maps", "Maps and plans").icon(folder()).badge(19),
    ]
}

fn basic() -> Markup {
    col_with(
        16,
        Some(360),
        (
            Tree::new("Collections", collections()).expanded(["press"]).selected("dailies"),
            // The tree sends `lg:select` with the id of the chosen row; the page's own script prints it here.
            Text::new("Selected: dailies").size(TextSize::Sm).tone(TextTone::Muted),
        ),
    )
    .render()
}
