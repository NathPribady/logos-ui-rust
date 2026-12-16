//! Reads the library's own source to document each type: its constructor, its setters and what they take.
//!
//! The components are declared with a few regular macros, so a line-by-line reading is enough.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct Method {
    pub name: String,
    /// What the method takes, in the words of a caller.
    pub takes: String,
    pub default: String,
    pub doc: String,
}

#[derive(Clone, Debug, Default)]
pub struct TypeDoc {
    pub doc: String,
    /// Constructors and other hand-written methods, as their signatures.
    pub functions: Vec<Method>,
    pub setters: Vec<Method>,
    /// For enums: the values as written in Rust.
    pub variants: Vec<String>,
    /// Built with the component macros, so it has `.id()`, `.class()` and `.attr()`.
    pub component: bool,
}

fn takes(kind: &str) -> (String, String) {
    let kind = kind.trim();
    match kind {
        "bool" => ("bool".into(), "false".into()),
        "String" | "Option<String>" => ("impl Into<String>".into(), String::new()),
        "Markup" => ("impl Render".into(), String::new()),
        _ => {
            if let Some(inner) = kind.strip_prefix("Option<").and_then(|k| k.strip_suffix('>')) {
                (inner.to_string(), String::new())
            } else if let Some(inner) = kind.strip_prefix("Vec<").and_then(|k| k.strip_suffix('>')) {
                (format!("iterator of {inner}"), String::new())
            } else {
                (kind.to_string(), String::new())
            }
        }
    }
}

fn tidy_default(value: &str) -> String {
    let v = value.trim().trim_end_matches(".to_string()");
    // `ButtonVariant::Primary` reads better as `Primary` beside its type.
    match v.rsplit_once("::") {
        Some((path, last)) if path.chars().all(|c| c.is_alphanumeric() || c == ':' || c == '_') && !v.contains('(') => last.to_string(),
        _ => v.to_string(),
    }
}

/// Every documented type in the library's source, by name.
pub fn read(src: &Path) -> BTreeMap<String, TypeDoc> {
    let mut types: BTreeMap<String, TypeDoc> = BTreeMap::new();
    let mut files: Vec<_> = fs::read_dir(src.join("components")).expect("read src/components").flatten().map(|e| e.path()).collect();
    files.extend(["document.rs", "icons.rs", "html.rs", "dates.rs"].iter().map(|f| src.join(f)));
    files.sort();
    for file in files {
        let text = fs::read_to_string(&file).expect("read a source file");
        let mut docs: Vec<String> = Vec::new();
        let mut current: Option<String> = None; // the struct whose fields we are reading
        let mut imp: Option<String> = None; // the type whose impl block we are in
        let mut in_macro = "";
        for line in text.lines() {
            let t = line.trim();
            if let Some(d) = t.strip_prefix("///") {
                docs.push(d.strip_prefix(' ').unwrap_or(d).to_string());
                continue;
            }
            let doc = || {
                // The first paragraph, without the code example.
                let joined: Vec<&str> = docs.iter().map(String::as_str).take_while(|l| !l.starts_with("```")).collect();
                joined.join(" ").split("  ").next().unwrap_or("").trim().to_string()
            };
            if t.starts_with("component! {") {
                in_macro = "component";
            } else if t.starts_with("simple! {") {
                in_macro = "simple";
            } else if t.starts_with("choices! {") {
                in_macro = "choices";
            } else if line == "}" {
                in_macro = "";
                imp = None;
                current = None;
            }
            if let Some(rest) = t.strip_prefix("pub struct ") {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                let entry = types.entry(name.clone()).or_default();
                entry.doc = doc();
                entry.component = !in_macro.is_empty();
                if in_macro == "component" {
                    current = Some(name.clone());
                    if rest.contains("(children)") {
                        entry.setters.push(Method { name: "child".into(), takes: "impl Render".into(), default: String::new(), doc: "Appends content. Text is escaped; pass a tuple for several children.".into() });
                    }
                } else if in_macro == "simple" {
                    entry.functions.push(Method { name: format!("{name}::new(content: impl Render)"), doc: "Creates it with its content. Text is escaped; pass a tuple for several children.".into(), ..Method::default() });
                }
            } else if let (Some(rest), "choices") = (t.strip_prefix("pub enum "), in_macro) {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
                let entry = types.entry(name).or_default();
                entry.doc = doc();
                if let (Some(a), Some(b)) = (rest.find('{'), rest.rfind('}')) {
                    entry.variants = rest[a + 1..b].split(',').filter_map(|v| v.split('=').next()).map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect();
                }
            } else if let Some(rest) = t.strip_prefix("impl ") {
                if !rest.contains(" for ") {
                    imp = Some(rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect());
                }
            } else if let (Some(name), true) = (&current, line.starts_with("        ") && !t.starts_with('[') && t.ends_with(',') && t.contains(':')) {
                let field = t.trim_end_matches(',');
                if let Some((fname, kind)) = field.split_once(':') {
                    let (kind, default) = match kind.split_once(" = ") {
                        Some((k, d)) => (k, tidy_default(d)),
                        None => (kind, String::new()),
                    };
                    let (takes, implied) = takes(kind);
                    types.entry(name.clone()).or_default().setters.push(Method { name: fname.trim().to_string(), takes, default: if default.is_empty() { implied } else { default }, doc: doc() });
                }
            } else if line.starts_with("    }") && current.is_some() && in_macro == "component" {
                current = None;
            } else if let (Some(name), true) = (&imp, line.starts_with("    pub fn ") || line.starts_with("    pub const fn ")) {
                let sig = t.trim_start_matches("pub ").trim_start_matches("const ").trim_start_matches("fn ").trim_end_matches('{').trim();
                let fname: String = sig.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                let d = doc();
                if !d.is_empty() && !["render_to", "build"].contains(&fname.as_str()) {
                    let args = sig.split_once('(').map_or("", |(_, r)| r.rsplit_once(')').map_or(r, |(a, _)| a));
                    let own = args.trim_start_matches("mut self").trim_start_matches("&mut self").trim_start_matches("&self").trim_start_matches("self").trim_start_matches(',').trim();
                    let entry = types.entry(name.clone()).or_default();
                    if sig.contains("self") && args.contains("self") {
                        if !entry.setters.iter().any(|m| m.name == fname) {
                            entry.setters.push(Method { name: fname, takes: own.split_once(':').map_or(own, |(_, k)| k.trim()).to_string(), default: String::new(), doc: d });
                        }
                    } else {
                        entry.functions.push(Method { name: format!("{name}::{fname}({own})"), doc: d, ..Method::default() });
                    }
                }
            }
            docs.clear();
        }
    }
    types
}
