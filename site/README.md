# logosid-site

The shared parts of the Logos ID sites (Pustaka Langka, Ensiklopedia Gerwani, Pendidikan and Perempuan, Arsip Papua, Arsip Mei 1998, Toko Buku Langka, and those to come), on top of
[logosid-ui](../README.md). A change made here reaches every site at its next build, so the sites look and work alike.

| Module | What it holds |
| --- | --- |
| `assets` | `logos-site.css` (brand, header, footer, home, lists, document page, reader), `logos-reader.js`, `logos-track.js`, the fonts, the logo and the icons, and a check of the site (`logos-periksa.js`), served from `/site/<version>/` |
| `network` | the Logos ID sites, the donation link and the contact address |
| `shell` | the page around a body: head, header, phone menu and footer, from one `Site` description |
| `reader` | the document reader's frame and toolbar |
| `http` | query strings, signed document addresses (per visitor network), security headers, user agents |
| `robots` | who may crawl (search engines and link previews) and `robots.txt` |
| `maze` | decoy pages under `/rak/` for robots that ignore it: the shell links to them out of readers' sight, `cf::route` answers them |
| `search` | what readers type into a search box, made fit for the database: a few words, no single letters, patterns that D1 takes |
| `akun`, `cf` | one account and one support for every site (below) |
| `door` | the rules for handing out documents: who is asking, where a PDF lies, and what a signature covers |
| `mix` | mixes page pictures up on their way to the reader |
| `analytics` | the statistics a page may send, under the same names on every site |
| `og` | the 1200 × 630 picture shown when a page is shared (feature `og`) |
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
    ..Site::DEFAULT
};

// Every page:
let html = MY_SITE.render(Page { title: "Arsip", path: "/arsip", active: "/arsip", ..Page::default() }, body);

// Routes:
//   /assets/<v>/<name> and /site/<v>/<name>  → assets::serve(path), cached for good
//   /favicon.ico, /apple-touch-icon.png      → assets::favicon(), assets::touch_icon()
//   /robots.txt                              → robots::robots_txt(origin, &["/admin", …])
// Before routing, for everything but /robots.txt: answer 403 when cf::refused(&req) says so
//   (without the feature `cf`: robots::Visit { … }.refused()).
// Every answer: http::security_headers(is_html).
```

The header of every site is the Logos logo (`brand/logos.svg`, 32 pixels high, 30 on phones) and the site's `name`, with
nothing else beside them. A name of up to 24 letters stays on one line on a computer, and a long one takes two lines on
a small phone. Browser tabs, and only they, have a square icon with the logo's head and crown, large enough to see at 16
pixels (`favicon.ico`, `icon-32.png`). The footer, home screens and share pictures have the square icon that also says
LOGOS (`icon-180.png`, `icon-512.png`). Pages ask for the first and the third with their version at the end
(`/favicon.ico?v=…`), so that a new icon shows at once, also to somebody whose browser has kept the old one.

A site keeps its own stylesheet only for what is its own, with its own class prefix (`gw-`, `tp-`, `ep-`); the
shared pieces use `ls-`. It may set `--ls-print-note` to the line that stands for the document when a page is printed.

The reader expects the site to answer its door only with the reader's header (`x-ls-reader: 1`, or the site's own name
given with `Reader::header`).

**The top of a home page:** `<section class="ls-hero">` with an `ls-eyebrow`, an `<h1>Ensiklopedia <span>Perempuan</span></h1>`
and an `ls-lead`. The name stands on one line, upright; the word in the `<span>` is red (leave the space between the two
words outside or inside it, but do write it). The name grows to the width of its column, up to 83 pixels. A name of more
than about fourteen letters needs its width in the site's own stylesheet, in ems: `.ls-hero h1 { --ls-h1-em: 10.8; }`.

The heading of each part of a home page has the size `--ls-h2` (`ls-section-title` uses it).

**An address that does not exist:** `logosid_site::lost(Some(("/cari", "Cari judul atau nama")), &[Link::new("/", "Beranda")])`
in the site's container, answered with 404 and `noindex`.

**A document page:** breadcrumb, `ls-item__head`, then `ls-item` with an `<article>` and an `<aside>` ("Keterangan", a
`DescriptionList`). A video, a picture or a short text goes into the article, so that the facts stand beside it from the
top and nothing stays empty; only the reader, which needs the whole width, stands above. A line that opens to say more
is `<details class="ls-fold">`.

**The reader's account:** `Page::account` is an address and a name. The bar shows a person, the phone menu the name.

**Too many pages at once:** answer 429 with `site.busy()` and `retry-after: 60`.

**Keeping pages:** browsers must ask for a page each time: `http::PUBLIC_PAGE` where the edge keeps it under the build's
name, `no-cache` elsewhere. Otherwise readers see the old page for a while after every release.

## After every change

Every site serves a check of itself, `logos-periksa.js`, which no page loads. Run it on **all** the sites, not only on the one that
changed; on any page of a site, in the browser's console:

```js
const at = document.querySelector('link[href*="/site/"]').getAttribute("href").split("/").slice(0, 3).join("/");
await (await import(at + "/logos-periksa.js")).default()
```

It opens the home page, the pages of the menu and one page deeper at six widths. `wrong` must be empty. `same` must read
alike on every site: the kit's version, the icons, the header, the footer, the search box, the headings. `scale` lists
typefaces, italics, text sizes, corners, white space and pictures outside the shared scale (`:root` in `logos-site.css`), page by page. `own` is what a site
may have for itself. The first sign of a site left behind is another `kit`.

## Documents

A PDF never reaches a browser. `Reader::door("/izin/<id>")` asks the site's door, and the site answers with

- `/izin/<id>`: after `door::from_reader`, `cf::open_pages(req, env, site, id, &Place::new(store, key))`. It counts the
  document against the reader's day and gives the reader a ticket and the number of pages;
- `/hal/<id>/<page>`: `cf::page(req, env, site, id, &place, n)`, the picture of one page;
- the PDF's old address, if there was one: 410, and `cf::file_wanted`, because no page of the site asks for it.

`store` is the name the drawing service (`halaman/` in langka-site) knows the site's bucket by. Langka checks every
page against the reader's ticket, notes it, and shows on its security page who reads in a way no reader does.

A document's OCR text is opened with `cf::open(…, &format!("{}{id}", akun::TEXT))`; texts have a daily limit of their
own. Text shown outside its own page (excerpts, passages in search results) is for signed-in readers only.

Photos, sound and film have addresses signed for one document and one network (`door::subject` with `http::sign`).

## Statistics

Add `assets/…/logos-track.js` to a page's scripts and route `POST /e` through `analytics::page_event`, which lets in
only the names in `PAGE_EVENTS`. The site sends the event on to its own Mixpanel project from the server. Readers who
ask not to be tracked send nothing. The names are the same everywhere, so a board made for one site can be copied to
another.

## Share pictures

```rust
use logosid_site::og::{render, Art, Card};
let card = Card {
    site: "Ensiklopedia Contoh",
    host: "contoh.logosid.app",
    kicker: "Koran · 1912".into(),
    title: "Soenting Melajoe".into(),
    art: Art::Paper { name: "Soenting Melajoe".into(), date: "10 Juli 1912".into() },
};
let jpeg = render(&card, &[]);
```

`Art::Cover` and `Art::Covers` take the names of stored images; read `card.keys()` and pass their bytes. Serve the
picture with `cross-origin-resource-policy: cross-origin` and keep it at the edge.

## Long lists

Every list that can grow comes in numbered pages: `pages::Pages::new(req.q("hal"), total, per)`, its `range()` and its `nav("/daftar?hal={page}")`. 20 rows with a summary, 24 covers or cards, 60 bare names. No "load more", and nothing that loads while somebody scrolls: a reader wants to see how much there is, come back to the same place, and reach the foot of the page.

## Home pages

A home page answers three questions: what is this, what is in it, and where do I begin? Every site answers them in the same order, so that a reader who knows one site knows them all:

1. `ls-hero`: the name, one sentence, one search or button, and one line of facts (`ls-hero__facts`);
2. `today::readings`: "Bacaan hari ini", three others each day (below);
3. `home::part`: three things to begin with, chosen by hand (`ls-three`);
4. two to four parts with what only this site has: a map, dates, numbers, who is named most. Each shows the whole at a glance and links to its own page. `home::figures`, `home::columns` (how much per period), `home::dates` and `home::names` draw the usual ones;
5. `home::doors`: up to four ways further in;
6. `home::last_word`: who makes this, and how to help.

They stand in `Container::new((begin, …, ways, end)).class("ls-home")`, which sets the space between them. Say a thing once: what has a part of its own needs no door. Wide tables, complete lists, forms and long explanations belong on their own pages.

### The readings of the day

`today::turns(today::day(now), n, salt)` says which three of `n` readings have their turn; `today::readings` draws them side by side, so that there is something to choose. The order looks random, is the same for everybody, and brings every reading once before the first comes back. The day begins at midnight in Jakarta. If a site keeps its home page at the edge for more than a few minutes, the key of that copy needs `today::day`. Take only what deserves it: with a summary or a readable beginning, and nothing with a warning label. Keep a text to about 160 characters (`today::beginning`). This part belongs to sites that people come to for reading; the Logos ID front page and Saling Jaga go without it. The bookshop, which has no archive, takes `today::shared`, a list chosen by hand.

## Lists

`ls-list` sets rows in two columns on wide screens (`data-cols="1"` keeps one), `ls-cards` sets small cards in as many
columns as fit, and `ls-covers ls-covers--sm` does so for covers. Use these before writing a list of your own.

## Updating every site

1. Change the kit here, run `cargo test -p logosid-site`, push.
2. In each site's `Cargo.toml`, set both `rev` values to the new commit and push. Each site rebuilds and deploys.

## Accounts and support

Pustaka Langka keeps the accounts and the payments of every site. Another site takes part like this:

1. Add it to `akun::SISTERS`, and take the new commit in Langka too.
2. In `Cargo.toml`: the feature `cf`. In `wrangler.toml`: `[[services]]`, `binding = "AKUN"`, `service = "langka"`.
3. In the fetch handler, after the crawler rules and rate limits: `cf::route(&req, &env, "<name>", false)` answers
   `/masuk`, `/keluar`, `/dukung` and `/akun`.
4. Where a PDF or its text is given out: refuse visitors without a session (`cf::session`, `Lock::sign_in`), and once
   everything else about the answer is right, `cf::open_pages` for a PDF or `cf::open` for a text (see "Documents").
   Langka counts the document against the reader's day; on `Err(lock)` answer `lock.json()` with `lock.status()`, or
   `lock.panel(path)` in a page. The limits and the notice are constants in `akun`.
5. Admin pages: `viewer.admin`, true only for addresses at `@logosid.app`.
6. `Site { donate: "/dukung", .. }`.

## Adding a site to the network

Add it to `network::SITES`. Every site lists it in its header and footer at its next build.
