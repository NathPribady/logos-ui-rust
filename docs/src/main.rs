//! Builds the documentation site: one static HTML file per page, written to docs/dist.

mod api;
mod nav;
mod pages;
mod render;
mod sample;
mod site;

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out: PathBuf = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| root.join("dist"));
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).expect("create the output directory");

    let pages = pages::all();
    let api = api::read(&root.join("../src"));
    let mut count = 0;
    let mut missing = Vec::new();
    let mut unknown = Vec::new();
    for group in nav::NAV {
        for entry in group.pages {
            let Some((_, page, source)) = pages.iter().find(|(slug, _, _)| *slug == entry.slug) else {
                missing.push(entry.slug);
                continue;
            };
            // A page may only promise documentation for types the library has.
            unknown.extend(page.components.iter().filter(|name| !api.contains_key(**name)).map(|name| format!("{name} (on {})", page.title)));
            let html = render::document(entry, page, source, &api);
            let file = if entry.slug.is_empty() { "index.html".to_string() } else { format!("{}.html", entry.slug) };
            fs::write(out.join(file), html).expect("write a page");
            count += 1;
        }
    }
    fs::write(out.join("404.html"), render::not_found()).expect("write 404.html");

    for entry in fs::read_dir(root.join("../assets")).expect("read the assets directory").flatten() {
        fs::copy(entry.path(), out.join(entry.file_name())).expect("copy an asset");
    }
    for name in ["docs.css", "docs.js", "archive.js"] {
        fs::copy(root.join(name), out.join(name)).expect("copy a docs file");
    }
    if let Ok(entries) = fs::read_dir(root.join("public")) {
        for entry in entries.flatten() {
            fs::copy(entry.path(), out.join(entry.file_name())).expect("copy a public file");
        }
    }
    println!("{count} pages written to {}", out.display());
    if !unknown.is_empty() {
        eprintln!("NOT IN THE LIBRARY: {}", unknown.join(", "));
        std::process::exit(1);
    }
    if !missing.is_empty() {
        eprintln!("NOT WRITTEN YET ({}): {}", missing.len(), missing.join(" "));
        if std::env::var_os("DOCS_ALLOW_MISSING").is_none() {
            std::process::exit(1);
        }
    }
}
