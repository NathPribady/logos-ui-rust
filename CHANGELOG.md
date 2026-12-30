# Changelog

## Unreleased

### From 0.1 to 1.0

The names are settled: from 1.0 on they change only with a new major version. One word stands for one idea, and every name is that of the React library, written the Rust way. The compiler points out every place to change.

| Where | Before | Now |
| --- | --- | --- |
| `Dialog`, `Sheet`, `Drawer` | `not_dismissable` | `not_dismissible` |
| `Dialog`, `Sheet`, `Drawer`, `ChartFrame`, `BarChart`, `LineChart` | `hide_title` | `title_hidden` |
| `AlertDialog` | `destructive` | `danger` |
| `Alert` | `variant` | `tone` |
| `Toast` | `variant`, `ToastVariant` | `tone`, `ToastTone` |
| `Banner`, `SectionHeader` | `action` | `actions` |
| `PageHeader`, `SectionHeader` | `level` | `title_level` |
| `Accordion` | `heading_level` | `title_level` |
| `Slider`, `RangeSlider` | `format` | `value_format` |
| `MultiSelect` | `creatable` | `allow_custom_value` |
| `SegmentedBar` | `size`, `hide_percent` | `thickness`, `no_percent` |
| `BarChart` | `bar_size` | `max_bar_width` |
| `BarList` | `unsorted` | `not_sorted` |
| `BottomNav` | `always` | `always_visible` |
| `Tooltip` | `delay` | `open_delay` |
| `Rating` | `read_only` | `readonly` |
| `RangeCalendar` | `months` | `number_of_months` |
| `GalleryImage` | `thumb` | `thumbnail` |
| `Date` | `same_month` | `is_same_month` |
| `El` | `tf` | `state` |
| Types | `Crumb`, `Choice`, `Column`, `DataRow`, `Cell` | `BreadcrumbItem`, `ChoiceOption`, `DataTableColumn`, `DataTableRow`, `DataTableCell` |
| Types | `Series`, `ChartTable`, `SparkType` | `ChartSeries`, `ChartTableData`, `SparklineKind` |
| Script | `LogosUI.busy`, `.loading`, `.progress` | `.setBusy`, `.setLoading`, `.setProgress` |
| Script | `variant` in `LogosUI.toast()`, `data-lg-toast-variant` | `tone`, `data-lg-toast-tone` |

In HTML and CSS written by hand, `.lg-alert` and `.lg-toast` take `data-tone` instead of `data-variant`. Images given to `LogosUI.lightbox` are unchanged. Enums of options are `#[non_exhaustive]`, so they can gain a choice without a new major version. `LogosUI.version` is the crate's version.

### Everything else

- **WCAG 2.2, checked criterion by criterion.** What takes focus is no longer hidden behind a sticky `Navbar` or a `BottomNav` (2.4.11). `RangeSlider` and `Resizable` work without dragging: a press on the track moves the nearer thumb, and a press on the divider moves it by 10% (2.5.7). Focus is visible on a chosen day in the dark theme and on `VideoEmbed` over any picture, and in high-contrast mode on the divider, the chosen day, a selected tree row and the search field of `Command` (2.4.7). `npm run check:wcag` tests this on every page.
- Large fields are 48 px high like large buttons. They were 52 px, so a search field and its button did not line up, on the sites too.
- **The look of the Logos ID sites is the default**, as in the React library: the pink of the logo, corners of 4, 6, 8 and 12 px, less empty space, no italics, and `Kbd` in the interface typeface. `NavBrand` shows a logo as it is and no longer cuts it to a circle.
- `logosid-site` 0.9.1: the header shows a person for the reader's account, on every site alike; its name is for screen readers, the tooltip and the menu on phones. A document page leaves nothing empty: the facts are compact, each name beside its value, and the document itself goes into the article beside them (`.ls-item`). `ls-fold` is a line that opens to say more. A long address breaks instead of pushing the page sideways, and small badges are 12 px. `Site::busy` is the page for somebody who opens too many pages at once.
- `logosid-site` 0.9: compact and upright. White space comes from one scale (`--lg-space-*` inside a part of a page, `--ls-space-top`, `--ls-space-part` and `--ls-space-column` around the parts), and pages are about a tenth shorter. Two typefaces, Inter and Newsreader, and no italics: the italic font file is gone, codes and numbers are set in Inter, and `em` is weight. Tests hold all of it, and `logos-periksa.js` lists other typefaces, italics and empty stretches of more than 128 px on a live site.
- `logosid-site` 0.10: calmer pages, one order for every home page. `home` builds it: the name and one search, three things to begin with, what only this site has (`figures`, `columns` for how much per period, `dates`, `names`), up to four `doors` further in, one last word. `today` puts three other readings on it every day. Long lists and wide tables have pages of their own. Lists show a title, one quiet line and at most two lines of summary, without labels in boxes. The account is a person in the bar. Document pages say each fact once, beside the document. On phones the footer leaves out what the menu already holds. `pages` puts every long list in numbered pages and says which entries are shown; nothing loads itself while somebody scrolls.
- `logosid-site` 0.8: one scale for text and corners. Everything the kit draws uses the library's six text sizes, five heading sizes (`--ls-h1`, `--ls-h1-long`, `--ls-h2`, `--ls-h3`, `--ls-lead`) and four corners; before, there were 36 sizes. A page title has the same size on every site on phones too. A test keeps other values out, and `logos-periksa.js` lists what a live site still has outside the scale (`scale`), pictures much larger than shown among them.
- `logosid-site` 0.7.6: a new icon shows at once. The addresses of the icons of browser tabs and home screens carry their version (`assets::icon_version`); before, a browser that had been on a site kept the old icon for days. `shell::lost` is what the page of an address that does not exist says, the same on every site, `--ls-h2` is the one size of the headings of a home page, and `http::PUBLIC_PAGE` says how long a page may be kept: browsers ask for it each time, so that a release shows at once. `logos-periksa.js` compares a live site with what all sites share (README, "After every change"); no page loads it.
- `logosid-site` 0.7.5: the name at the top of a home page stands on one line, upright, with the word that carries it in red (it was two lines, the second in italics). It is as large as its column allows, on phones too; a site with a name of more than about fourteen letters says how wide it is with `--ls-h1-em`. The words and the pictures of a home page share the width 7 to 5.
- `logosid-site` 0.7.4: the icon of browser tabs shows the logo's head and crown twice as large, without the word LOGOS, which could not be read there. Drawing and colours are the same. The footer, home screens and share pictures keep the icon with the word (0.7.3 had changed the footer too).
- `logosid-site` 0.7.2: the header shows the Logos logo (`brand/logos.svg`) and the site's name. The square icon and the small line "Logos ID" are gone from it, and the menu of the other sites is called "Jaringan". The icons of browser tabs and home screens stay as they were. Below 1024 pixels a long name may take two lines.
- `logosid-site`: Saling Jaga (`darurat.logosid.app`) joins the network and the shared account.
- `logosid-site` 0.7.1: a page of OCR text says how much of the day is used: it leaves the place with `akun::COUNT`, and `akun::with_count` fills it in after `cf::open` (this takes the place of `with_quota`).
- `logosid-site` 0.7: **PDFs never reach a browser.** The reader shows pictures of the pages, drawn on the server: a site gives a document's place (`door::Place`), `cf::open_pages` opens it and `cf::page` hands out one picture after another. Pustaka Langka checks and notes each of them for all sites. The pictures travel mixed up (`mix`), are drawn on canvases, are fetched only when a page stays near the screen, and the reader reports which pages were looked at (`POST /lihat`, answered by `cf::route`), so that copying shows. PDF.js, `Reader::file` and `Site::pdfjs` are gone, and pages no longer allow WebAssembly. A document's OCR text is opened by itself (`akun::TEXT` before its id): 20 a day, 200 with support.
- `logosid-site` 0.7: the reader's page number follows the scrolling on wide screens too, a page is at most 960 pixels wide before zooming, and a reader behind a tab opens its document when it is shown.
- `logosid-site` 0.6.1: `search`, the rules for what readers type into a search box: at most ten words, no single letters, no one- or two-letter word standing for longer ones, patterns no longer than D1 takes. One search made of single letters had kept a database busy for fourteen seconds.
- `logosid-site` 0.6: `maze`, decoy pages for robots that ignore `robots.txt`. Every page ends with one link that no reader sees, hears or reaches, into addresses that `robots.txt` forbids (`/rak/…`); `cf::route` answers them with invented shelf lists that mean nothing and link to more of the same. Whoever opens them is a program. `robots` refuses eight more networks, where break-in attempts came from. `Page::english` marks a page of the team's as English, for its numbers and its screen readers.
- `logosid-site` 0.5: `robots::Visit` holds the whole rule about who may read, and `cf::refused` asks it of a request, so sites need no copy of it. New in the rule: Chrome from 80 and Firefox from 90 must say where a request comes from, a browser must name its reader's languages, and nobody who asks for Markdown is a reader. Arsip Mei 1998 joins the network and the shared account.
- `logosid-site` 0.4: a day of reading. A signed-in reader opens 2 different PDFs a day and a supporter 20, on all sites together (`akun::DAILY_FREE`, `DAILY_SUPPORT`, `cf::open`). The reader opens a PDF on a press, says how much of the day is used, and shows why reading is limited. `door` no longer counts; Pustaka Langka does.
- `logosid-site` 0.3: `akun` and `cf` (feature `cf`), one account and one "dukung" for every site. Pustaka Langka keeps the accounts; the other sites sign readers in through it over a service binding. The reader shows how to support and sign in when a document is closed (`ls-lock`, event "Document Locked").
- `robots::refused_network` refuses the servers of the large cloud providers, unless they are search engines or link previews.
- `robots::refused_request` also refuses scripts that borrow a recent browser's name but leave out the headers it always sends.
- `logosid-site` 0.2: `door` (the rules for handing out documents, with a daily limit), `og` (share pictures, feature `og`), `analytics` and `logos-track.js` (the same statistics on every site), and list styles that use the width of the page (`ls-list`, `ls-cards`, small `ls-covers`). The reader reports the pages that were read, and its page count no longer runs under the buttons on phones.
- `logosid-site`: the library's files are served from `/assets/<version>-<fingerprint>`, so a site that takes a newer commit never meets an old copy kept by a browser.
- **Maps without tiles.** `Map::no_tiles` draws no tiles and asks nothing from outside, and `MapAreas` (from `MapArea`s or straight from `geo::parse_geojson`) draws provinces or districts as the base. Areas are named on hover and send `lg:area` when pressed.
- **Refilling a layer from script.** `id` on `MapPoints`, `MapBubbles`, `MapLines` and `MapAreas` names a layer; `LogosUI.map(element)` now also gives `setLayer(id, items, options)`, which takes the same item shapes as the React props. `lg:point`, `lg:bubble` and `lg:area` carry the layer's name as `layer`.
- **`logosid-site`**, a second crate in this repository (`site/`): the parts every Logos ID site shares on top of the library. The brand stylesheet and fonts, one page shell (header, phone menu, footer with the Logos ID network), the document reader, signed document addresses, security headers and crawler rules. See `site/README.md`. Sites take it from Git at the same commit as `logosid-ui`; it is not published to crates.io.

## 0.1.0

The first release: the components of the React library [`@logosid/ui`](https://github.com/NathPribady/logos-ui-react) 0.2, written for servers.

### What is in it

- **Builders for every component.** About 190 builders and their parts in 41 modules. Each writes the markup the React component renders, so both share one stylesheet, which is embedded in the crate.
- **No dependencies.** The crate builds for `wasm32-unknown-unknown` and never reads the clock, the file system or the environment, so it runs on Cloudflare Workers as well as on a native server.
- **One script.** A small entry file and eleven parts that pages fetch only when they hold the components that need them. It has no dependencies, finds components by their class names, and sets up markup that arrives later.
- **A `Document`** that writes the page around the components: the head, the stylesheet and the script, the language and the theme.
- **Locales.** English, British English and Indonesian, as plain constants that can be copied and changed. `locale::with` sets the language of one response.
- **Dates, scales and GeoJSON** helpers (`dates`, `scale`, `geo`) for the calendars, the charts and the region map.
- **Optional features:** `axum`, to return a component or a page from a handler, and `maud`, to use components inside `html!` templates and templates inside components.
- **A documentation site** with live examples, their source, tables of methods, keyboard tables, accessibility notes, a reference of the script's events and functions, and four worked patterns.

### Different from the React library, on purpose

- Layers, tooltips and the parts of a list that are folded away are in the page from the start, hidden, where React adds them when they are needed.
- Charts and tile maps carry their data as JSON and are drawn by the script once it knows their width; small charts and the region map are drawn on the server.
- Sorting, paging and filtering can be links (`sort_href`, `page_href`, `FacetList::href`) and form fields (`search_name`, `select_name`), so a server can do the work and a page needs no script for it.

### Checked

- Unit tests, doc tests, and tests that hostile text never becomes markup, in content, attributes or the data handed to the script.
- Every example compared with what the React library renders for the same example.
- In a real browser: axe on every page in both themes at two sizes; keyboard, pointer and touch checks of every interactive component; overflow checks at four sizes, from a 320 px phone to a desktop.
