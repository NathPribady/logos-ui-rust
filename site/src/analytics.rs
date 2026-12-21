//! Reading statistics: the names every site uses, and the check on what pages send.
//!
//! Pages report to `POST /e` on their own site (`logos-track.js`), and the site passes the events on to its
//! Mixpanel project from the server, so a reader's browser talks to no third party. The same names on every
//! site let one board design serve them all. Readers who ask not to be tracked send nothing.

use serde_json::{Map, Value};

/// Events a page may send.
pub const PAGE_EVENTS: &[&str] = &[
    "Session Start",
    "Page View",
    "Document Opened",
    "PDF Opened",
    "PDF Page Viewed",
    "PDF Error",
    "Document Locked",
    "PDF Zoom",
    "PDF Fullscreen",
    "Page Link Copied",
    "Reading Time",
    "Scroll Depth",
    "Engaged Time",
    "Outbound Click",
    "Citation Copied",
    "Quote Copied",
    "Search",
    "Search Result Clicked",
    "Search In Text",
    "Text Tab Viewed",
    "Support Click",
    "Share",
    "Download",
    "Click",
];

/// One event sent by a page, `{"event": …, "props": {…}}`: a known name and at most 16 short properties.
/// Property names are lowercase words; the site adds the rest (visitor, browser, place) itself.
///
/// ```
/// use logosid_site::analytics::page_event;
/// let (name, props) = page_event(r#"{"event":"PDF Opened","props":{"doc_id":"GA-1","pages":28}}"#).unwrap();
/// assert_eq!(name, "PDF Opened");
/// assert_eq!(props["pages"], 28);
/// assert!(page_event(r#"{"event":"Buy"}"#).is_none());
/// ```
pub fn page_event(body: &str) -> Option<(&'static str, Map<String, Value>)> {
    if body.len() > 4096 {
        return None;
    }
    let v: Value = serde_json::from_str(body).ok()?;
    let name = v.get("event")?.as_str()?;
    let name = PAGE_EVENTS.iter().find(|n| **n == name)?;
    let mut out = Map::new();
    if let Some(props) = v.get("props").and_then(Value::as_object) {
        for (k, val) in props.iter().take(16) {
            let named = !k.is_empty() && k.len() <= 32 && k.chars().all(|c| c.is_ascii_lowercase() || c == '_');
            let val = match val {
                Value::String(s) => Value::String(s.chars().take(200).collect()),
                Value::Number(_) | Value::Bool(_) => val.clone(),
                _ => continue,
            };
            if named {
                out.insert(k.clone(), val);
            }
        }
    }
    Some((name, out))
}

#[cfg(test)]
mod tests {
    use super::page_event;

    #[test]
    fn keeps_only_plain_properties() {
        let (_, p) = page_event(r#"{"event":"Click","props":{"label":"x","$city":"y","token":"t","deep":{"a":1},"Big":2}}"#).unwrap();
        assert!(p.contains_key("label") && !p.contains_key("$city") && !p.contains_key("deep") && !p.contains_key("Big"));
        assert!(page_event("nope").is_none());
        assert!(page_event(&format!("{{\"event\":\"Click\",\"props\":{{\"label\":\"{}\"}}}}", "x".repeat(5000))).is_none());
    }
}
