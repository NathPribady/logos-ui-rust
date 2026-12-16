//! The stylesheet and the script, embedded so one crate is all a site needs.
//!
//! Serve them all from one directory of your site, for example `/assets/`:
//! the script is split into a small entry file and parts it fetches, from the
//! same directory, on the pages that use them. Or copy the files in the
//! crate's `assets` directory to wherever your static files live. Only the
//! constants you use end up in your binary.
//!
//! ```
//! use logosid_ui::assets;
//!
//! // In a request handler for `/assets/{name}`:
//! fn asset(name: &str) -> Option<(&'static str, &'static str)> {
//!     let file = assets::find(name)?;
//!     Some((file.content_type, file.body))
//! }
//! assert!(asset("logos-ui.css").is_some());
//! assert!(asset("logos-ui.js").is_some());
//! ```

/// One embedded file.
#[derive(Clone, Copy, Debug)]
pub struct Asset {
    /// File name, for example `logos-ui.css`.
    pub name: &'static str,
    /// Value for the `Content-Type` header.
    pub content_type: &'static str,
    /// The file's content.
    pub body: &'static str,
}

/// The stylesheet: design tokens and every component, light and dark.
pub const CSS: &str = include_str!("../assets/logos-ui.css");

/// The entry file of the script. It is an ES module: load it with `<script type="module">`.
pub const JS: &str = include_str!("../assets/logos-ui.js");

/// The crate version. Put it in the address the files are served from (`/assets/0.1.0/logos-ui.css`) and browsers
/// may keep them for good: the address changes with every release, for the script's parts as well.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const SCRIPT: &str = "text/javascript; charset=utf-8";

/// Every embedded file: the stylesheet, the script's entry file and its parts.
pub const ALL: &[Asset] = &[
    Asset { name: "logos-ui.css", content_type: "text/css; charset=utf-8", body: CSS },
    Asset { name: "logos-ui.js", content_type: SCRIPT, body: JS },
    // <parts>
    Asset { name: "logos-ui-charts.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-charts.js") },
    Asset { name: "logos-ui-chat.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-chat.js") },
    Asset { name: "logos-ui-core.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-core.js") },
    Asset { name: "logos-ui-dates.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-dates.js") },
    Asset { name: "logos-ui-forms.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-forms.js") },
    Asset { name: "logos-ui-listbox.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-listbox.js") },
    Asset { name: "logos-ui-map.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-map.js") },
    Asset { name: "logos-ui-media.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-media.js") },
    Asset { name: "logos-ui-overlays.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-overlays.js") },
    Asset { name: "logos-ui-table.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-table.js") },
    Asset { name: "logos-ui-toast.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-toast.js") },
    Asset { name: "logos-ui-widgets.js", content_type: SCRIPT, body: include_str!("../assets/logos-ui-widgets.js") },
    // </parts>
];

/// The embedded file with this name, if there is one.
pub fn find(name: &str) -> Option<&'static Asset> {
    ALL.iter().find(|a| a.name == name)
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_built_file_is_embedded() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets");
        let mut on_disk: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        on_disk.sort();
        let mut embedded: Vec<&str> = super::ALL.iter().map(|a| a.name).collect();
        embedded.sort();
        assert_eq!(on_disk, embedded, "assets.rs must list exactly the files in assets/");
    }
}
