# logosid-site

The shared parts of the Logos ID sites (Ensiklopedia Gerwani, Pendidikan, Perempuan and those to come), on top of
[logosid-ui](../README.md). A change made here reaches every site at its next build, so the sites look and work alike.

| Module | What it holds |
| --- | --- |
| `assets` | `logos-site.css` (brand, header, footer, home, document page, reader), `logos-reader.js`, the fonts and the icons, served from `/site/<version>/` |
| `network` | the Logos ID sites, the donation link and the contact address |
| `shell` | the page around a body: head, header, phone menu and footer, from one `Site` description |
| `reader` | the document reader's frame and toolbar |
| `http` | query strings, signed document addresses (per visitor network), security headers, user agents |
| `robots` | who may crawl (search engines and link previews) and `robots.txt` |
| `text` | escaping and shortening |

## Using it in a site

```toml
[dependencies]
logosid-ui = { git = "https://github.com/NathPribady/logos-ui-rust", rev = "<commit>" }
logosid-site = { git = "https://github.com/NathPribady/logos-ui-rust", rev = "<commit>" }
```

Both lines name the same commit. In the Worker:

```rust
use logosid_site::{assets, Link, Page, Site};

pub const MY_SITE: Site = Site {
    name: "Ensiklopedia Contoh",
    origin: "https://contoh.logosid.app",
    home_title: "Ensiklopedia Contoh: arsip contoh",
    description: "…",
    tagline: "… Gratis untuk semua.",
    nav: &[Link::new("/arsip", "Arsip"), Link::new("/tentang", "Tentang")],
    share_image: "/og/situs.png",
    pdfjs: "/static/pdfjs/",
    ..Site::DEFAULT
};

// Every page:
let html = MY_SITE.render(Page { title: "Arsip", path: "/arsip", active: "/arsip", ..Page::default() }, body);

// Routes:
//   /assets/<v>/<name> and /site/<v>/<name>  → assets::serve(path), cached for good
//   /favicon.ico, /apple-touch-icon.png      → assets::favicon(), assets::touch_icon()
//   /robots.txt                              → robots::robots_txt(origin, &["/admin", …])
// Before routing: refuse robots::refused(user_agent) with 403, except /robots.txt.
// Every answer: http::security_headers(is_html).
```

A site keeps its own stylesheet only for what is its own, with its own class prefix (`gw-`, `tp-`, `ep-`); the
shared pieces use `ls-`. It may set `--ls-print-note` to the notice shown when a page is printed.

The reader expects the site to answer documents only with the reader's header (`x-ls-reader: 1`, or the site's
own name given with `Reader::header`). With a door (`Reader::door("/izin/<id>")`) the door answers JSON: `{src}`
for a PDF at its signed address, or `{pages, sizes, base, t}` for page images.

## Updating every site

1. Change the kit here, run `cargo test -p logosid-site`, push.
2. In each site's `Cargo.toml`, set both `rev` values to the new commit and push. Each site rebuilds and deploys.

## Adding a site to the network

Add it to `network::SITES`. Every site lists it in its header and footer at its next build.
