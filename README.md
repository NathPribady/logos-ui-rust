# Logos UI for Rust

A lightweight and accessible Rust component library. Designed for Logos ID websites and mobile apps.

**[Documentation and live examples](https://nathpribady.github.io/logos-ui-rust/)**

```bash
cargo add logosid-ui
```

```rust
use logosid_ui::prelude::*;

let page = Document::new("Reading room")
    .assets("/assets")
    .body(Container::new((
        Heading::new("Book a seat").level(1),
        Form::new((
            Field::new("Date of visit", DatePicker::new().name("visit")),
            Button::new("Book a seat").kind(ButtonType::Submit),
        ))
        .action("/bookings"),
    )))
    .render();
```

The server writes finished HTML. The components are small builders, the markup and the stylesheet are those of the React library [`@logosid/ui`](https://github.com/NathPribady/logos-ui-react), and one script with no dependencies adds the behaviour that HTML alone cannot give: menus, dialogs, date pickers, charts, maps. No framework is sent to the browser.

## What is in it

The same components as the React library: about 190 builders and their parts in 41 modules, each documented with live examples, their source, a table of methods, keyboard tables and accessibility notes.

| Area | Components |
| --- | --- |
| Actions | Button, ButtonGroup, Toggle, SegmentedControl, ToggleGroup, Chip, Toolbar, CopyButton, ShareButton |
| Forms | Field, Fieldset, Form, Label, Input, Textarea, InputGroup, NativeSelect, SearchInput, PasswordInput, NumberInput, InputOTP, Checkbox, CheckboxGroup, Radio, RadioGroup, Switch, Select, Combobox, MultiSelect, Slider, RangeSlider, FileUpload, Rating, Questionnaire |
| Dates | Calendar, RangeCalendar, DatePicker, DateRangePicker |
| Data display | Card, Item, ItemGroup, MediaCard, Badge, Avatar, Stat, DescriptionList, Table, DataTable, Timeline, Stepper, Tree, FacetGroup, FacetList, Progress, ProgressRing, Meter, Spinner, Skeleton, Empty, Trace |
| Charts | BarChart, LineChart, Sparkline, BarList, SegmentedBar, Legend, LegendRamp, ChartFrame |
| Maps | Map with markers, points, bubbles and lines; GeoMap, with a GeoJSON reader |
| Feedback | Alert, Callout, Banner, Toast and Toaster |
| Overlays | Dialog, AlertDialog, Sheet, Drawer, Popover, Tooltip, InfoTip, HoverCard, Menu, ContextMenu, Menubar, Command, CommandDialog |
| Navigation | Navbar, NavLink, NavDropdown, Footer, BottomNav, SidebarLayout, TableOfContents, BackToTop, Tabs, Accordion, Collapsible, Details, ShowMore, Breadcrumb, Pagination, PageHeader, SectionHeader |
| Content and media | Prose, Highlight, CodeBlock, Snippet, Citation, Carousel, Gallery and its image viewer, VideoEmbed, AudioPlayer, Resizable |
| Conversation | MessageList, Message, Bubble, Attachment, Marker, MessageInput |
| Foundations | Heading, Text, Lead, Link, Kbd, Code, Blockquote, Container, Stack, Grid, Section, Separator, AspectRatio, ScrollArea, Icon, Document, ThemeToggle |

The documentation also has four worked patterns built only from these components: a search results page, a record page, a map explorer and a dashboard.

## Serving a page

The stylesheet and the script are inside the crate, so there are no files to copy and nothing to build with Node. Serve them from one directory of your site. With the crate version in the address, browsers can keep the files for good.

```rust
use axum::extract::Path;
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use logosid_ui::assets;
use logosid_ui::prelude::*;

async fn home() -> Markup {
    Document::new("Archive")
        .assets(format!("/assets/{}", assets::VERSION))
        .body(Container::new((
            Heading::new("Archive").level(1),
            Text::new("1,284 records, open to everyone."),
            Button::new("Browse the archive").href("/records"),
        )))
        .render()
}

async fn asset(Path((_version, name)): Path<(String, String)>) -> impl IntoResponse {
    match assets::find(&name) {
        Some(file) => Ok(([(header::CONTENT_TYPE, file.content_type), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], file.body)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

pub fn router() -> Router {
    Router::new().route("/", get(home)).route("/assets/{version}/{name}", get(asset))
}
```

Two optional features connect the crate to what you may already use:

- `axum`: a handler can return a component or a whole page, as `home` does above.
- `maud`: components can be written inside `html!` templates, and what `html!` returns can be given to any component.

Nothing requires `Document` or either feature. `render()` returns `Markup`, a string of HTML that knows it is safe, and a page of your own needs three things: the stylesheet, the script as a module, and the class `lg-app` on the body.

### Cloudflare Workers

The crate has no dependencies and builds for `wasm32-unknown-unknown`. It never reads the clock, the file system or the environment, which is why components that need today's date ask for it. With the `http` feature of the `worker` crate, the router above is the whole Worker:

```rust
use tower_service::Service;
use worker::{event, Context, Env, HttpRequest, Result};

#[event(fetch)]
async fn fetch(req: HttpRequest, _env: Env, _ctx: Context) -> Result<axum::http::Response<axum::body::Body>> {
    Ok(router().call(req).await?)
}
```

## How it is built

**Safe by default.** Text is escaped wherever a component writes it: in content, in attributes, and in the data that charts and maps hand to the script. HTML passes through only as `Markup`, which components produce and which `raw` creates from a string you vouch for.

**Light.** A page loads the stylesheet and the first two files of the script. Each other part is fetched only by pages that contain the components it serves. Gzipped, as measured when the files are built:

| File | Loaded for | Size |
| --- | --- | --- |
| `logos-ui.css` | Every page: all components, light and dark | 24.9 kB |
| `logos-ui.js` with `logos-ui-core.js` | Every page: tabs, accordions, toggles, copy buttons, the theme | 11.3 kB |
| `logos-ui-overlays.js` | Dialogs, sheets, drawers, popovers, tooltips, menus | 4.5 kB |
| `logos-ui-listbox.js` | Select, combobox, multi-select, command palette | 4.5 kB |
| `logos-ui-forms.js` | Validation messages; search, password, number, code and rating inputs; file upload | 3.3 kB |
| `logos-ui-dates.js` | Calendars and date pickers | 4.6 kB |
| `logos-ui-table.js` | Data table | 2.6 kB |
| `logos-ui-charts.js` | Bar and line charts | 3.4 kB |
| `logos-ui-map.js` | Tile map and region map | 7.1 kB |
| `logos-ui-media.js` | Carousel, video, audio, gallery and the image viewer | 2.5 kB |
| `logos-ui-widgets.js` | Sliders, tree, facets, resizable panes | 2.8 kB |
| `logos-ui-chat.js` | Chat, message composer, questionnaire | 1.9 kB |
| `logos-ui-toast.js` | Toasts | 1.3 kB |

The map and the charts are written from scratch for this library rather than wrapping a map or chart library.

**Accessible.** The target is WCAG 2.2 AA.

- Native elements first; custom widgets follow the WAI-ARIA Authoring Practices (dialog, menu, tabs, combobox, listbox, tree, calendar grid, toolbar, window splitter).
- Headings, labels, links and form controls are in the page before any script runs, and links and forms work without it.
- Everything works from the keyboard, focus is always visible, and overlays trap and return focus.
- Text meets 4.5:1 and control borders, focus rings and chart marks meet 3:1, in light and dark themes. Selected states never rely on colour alone.
- Every pointer target is at least 24 px (WCAG 2.5.8). On touch screens buttons and fields are 44 px tall, and fields use 16 px text so iOS does not zoom the page. Reduced motion is honoured.
- Charts come with a table of the same numbers and can be read with the arrow keys. The map is a named, keyboard-operable region whose markers are real buttons, and it leaves one finger to scroll the page.
- Every label a component shows or announces can be translated. English and Indonesian are included.

Automated checks cannot prove a page accessible, so test your own screens with a keyboard and a screen reader. The [accessibility guide](https://nathpribady.github.io/logos-ui-rust/accessibility.html) says what the components guarantee and what is left to you.

**Responsive.** Layouts work from 320 px wide. Tables stack or scroll inside their own region, dialogs and date pickers adapt to phones, the sidebar becomes a drawer, and the documentation is checked for overflow at four sizes, from a 320 px phone to a desktop.

**One design for every stack.** Components are styled with class names (`lg-*`) and `data-*`/`aria-*` state attributes. Every example in the documentation is compared with what the React library renders for the same example, so a site can move from React to Rust one page at a time and look the same throughout.

## Theming

Every colour, size, radius and shadow is a CSS variable starting with `--lg-`. Override them after the stylesheet:

```css
:root {
  --lg-primary: #0f766e;
  --lg-primary-hover: #115e59;
  --lg-ring: #0f766e;
  --lg-radius: 4px;
}
```

Light and dark themes are built in. `Document` sets `data-theme` on the root element and restores a visitor's choice before the first paint; `ThemeToggle` is a ready-made switch. The attribute also works on any element, to theme one section.

## Language

Built-in labels, month names, number and date formats come from a `Locale`. English is the default, British English and Indonesian are included, and a locale is a plain constant you can copy and change.

```rust
use logosid_ui::locale;
use logosid_ui::prelude::*;

let html = locale::with(&locale::ID, || Document::new("Arsip").assets("/assets").body(page).render());
```

## Your own script

The script finds components by their class names, also in markup that arrives after the page has loaded, so there is nothing to call. Components report what happens with events such as `lg:change`, `lg:select` and `lg:page`, and `window.LogosUI` offers the few functions a page needs: `open`, `close`, `toast`, `setTheme`, `map`, `lightbox` and others. [Script and events](https://nathpribady.github.io/logos-ui-rust/scripting.html) lists them all.

## Names

The same idea has the same name in every component, and in the [React library](https://github.com/NathPribady/logos-ui-react) (`value_format` here is `valueFormat` there):

- `tone` is the meaning of a colour (success, warning, danger), `variant` the way a component is drawn, `size` its size in steps.
- `actions` holds buttons and links, `title_level` sets the heading level, `title_hidden`, `label_hidden` and `legend_hidden` keep a text for screen readers only.
- What is on by default is switched off with `no_…` (a part left out: `no_dots`) or `not_…` (a quality: `not_sticky`).
- In a script, `LogosUI.set…` changes something on the page: `setTheme`, `setPage`, `setLoading`.

From 1.0 on these stay as they are until the next major version: component and method names, the `lg:…` events, `LogosUI`, the `data-lg-…` attributes in the documentation, the `--lg-*` variables, and the class of each component (`.lg-card`). The parts inside a component (`.lg-card__title`) and its markup may change in a minor version. The [changelog](CHANGELOG.md) lists what changed on the way to 1.0.

## Development

The crate needs only Rust. The scripts that build its embedded files and check the documentation in a browser need Node 22 and Chrome.

```bash
cargo test --all-features          # unit tests, doc tests, escaping tests
node scripts/build-assets.mjs      # web/*.js and web/server.css into assets/
cargo run -p logosid-ui-docs       # the documentation site, into docs/dist
npm run check                      # markup against React, axe, interaction and layout checks
```

`npm run check:parity` needs the React library checked out next to this repository, or at the path in `LOGOS_UI_REACT`. See [CONTRIBUTING.md](CONTRIBUTING.md) for how the parts fit together.

## The Logos ID sites

`site/` holds a second crate, `logosid-site`, with what the Logos ID sites share on top of this library: the brand,
the page shell, the document reader, signed addresses, security headers and crawler rules. See
[site/README.md](site/README.md).

## Licence

MIT. Icons are adapted from [Lucide](https://lucide.dev) (ISC). The map examples use tiles © OpenStreetMap contributors and country shapes from Natural Earth; neither is shipped with the crate.
