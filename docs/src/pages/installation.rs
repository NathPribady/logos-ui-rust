use crate::site::*;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Installation", "Add the crate, serve its stylesheet and script, and write your first page.").body(body)
}

/// What each embedded file weighs gzipped, measured by the asset build.
fn sizes() -> Vec<(String, u32)> {
    include_str!("../../data/sizes.json")
        .lines()
        .filter_map(|line| {
            let (name, bytes) = line.trim().trim_end_matches(',').split_once(':')?;
            Some((name.trim().trim_matches('"').to_string(), bytes.trim().parse().ok()?))
        })
        .collect()
}

fn kb(bytes: u32) -> String {
    format!("{:.1} kB", f64::from(bytes) / 1024.0)
}

fn cost() -> Table {
    let sizes = sizes();
    let size = |file: &str| sizes.iter().find(|(name, _)| name == file).map_or(0, |(_, bytes)| *bytes);
    let parts = [
        ("forms", "Validation messages; search, password, number, code and rating inputs; file upload"),
        ("overlays", "Dialogs, sheets, drawers, popovers, tooltips, menus"),
        ("listbox", "Select, combobox, multi-select, command palette"),
        ("dates", "Calendars and date pickers"),
        ("table", "Data table"),
        ("charts", "Bar and line charts"),
        ("map", "Tile map and region map"),
        ("media", "Carousel, video, audio, gallery and the image viewer"),
        ("widgets", "Sliders, tree, facets, resizable panes"),
        ("chat", "Chat, message composer, questionnaire"),
        ("toast", "Toasts"),
    ];
    let line = |file: Markup, what: &str, bytes: u32| TR::new((TH::row(file), TD::new(what).label("Loaded for"), TD::new(kb(bytes)).numeric(true).label("Gzipped")));
    let file = |name: &str| Code::new(name).render();
    Table::new((
        THead::new(TR::new((TH::new("File"), TH::new("Loaded for"), TH::new("Gzipped").numeric(true)))),
        TBody::new((
            line(file("logos-ui.css"), "Every page: all components, light and dark", size("logos-ui.css")),
            line((file("logos-ui.js"), " with ", file("logos-ui-core.js")).render(), "Every page: tabs, accordions, toggles, copy buttons, the theme, and loading the parts below", size("logos-ui.js") + size("logos-ui-core.js")),
            fragment(parts.iter().map(|(part, what)| line(file(&format!("logos-ui-{part}.js")), what, size(&format!("logos-ui-{part}.js"))))),
        )),
    ))
    .caption("What a page loads")
    .caption_hidden(true)
    .density(TableDensity::Compact)
    .stack(true)
}

fn body() -> Markup {
    guide((
        (
            h2("install", "Install"),
            p("The crate has no dependencies, and no build step of its own: no Node, no bundler, no macros to expand."),
            code("bash", "cargo add logosid-ui"),
            p("Two optional features connect it to what you may already use. `axum` lets a handler return a component or a whole page; `maud` lets components sit inside `html!` templates, and templates inside components."),
            code("bash", "cargo add logosid-ui --features axum,maud"),
        ),
        (
            h2("page", "Write a page"),
            p("Every component is a small builder: `new` takes what it cannot do without, methods set the rest, and `render` writes the HTML. `Document` is the page around them. It writes the head, links the stylesheet and the script, sets the language and the theme, and puts the class `lg-app` on the body, which sets the font, the text colour and the background."),
            code(
                "rust",
                r#"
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
    "#,
            ),
            p("Content is anything that renders: text, a component, a tuple of them, an `Option`, or what an iterator yields. Text is always escaped. `raw` passes HTML through untouched, so keep it for markup you wrote yourself."),
            code(
                "rust",
                r#"
    let card = Card::new((
        CardTitle::new("Reading room"),
        CardDescription::new("Open Tuesday to Saturday, nine to five."),
        // Options are chained; anything left out keeps its default.
        Button::new("Book a seat").variant(ButtonVariant::Outline).size(ButtonSize::Sm),
        // An Option is content too, and so is an iterator of elements.
        is_member.then(|| Badge::new("Member")),
        el("ul").children(records.iter().map(|(title, year)| el("li").child(format!("{title}, {year}")))),
    ));
    "#,
            ),
            Callout::new((
                "The components use Inter when it is available and fall back to the system font. Load Inter yourself, from your own server or a font service, or set ",
                Code::new("--lg-font-sans"),
                " to the typeface you already use.",
            ))
            .tone(Tone::Info)
            .title("Fonts"),
        ),
        (
            h2("assets", "Serve the stylesheet and the script"),
            p("Both are inside the crate, in `logosid_ui::assets`, so there are no files to copy. Serve them from one directory of your site. The script is a small entry file and a few parts that it fetches from the same directory, only on pages that use them. With the crate version in the address, browsers can keep the files for good: every release has a new address."),
            code(
                "rust",
                r#"
    use axum::extract::Path;
    use axum::http::{header, StatusCode};
    use axum::response::IntoResponse;
    use axum::routing::get;
    use axum::Router;
    use logosid_ui::assets;

    async fn asset(Path((_version, name)): Path<(String, String)>) -> impl IntoResponse {
        match assets::find(&name) {
            Some(file) => Ok(([(header::CONTENT_TYPE, file.content_type), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], file.body)),
            None => Err(StatusCode::NOT_FOUND),
        }
    }

    pub fn router() -> Router {
        Router::new().route("/", get(home)).route("/assets/{version}/{name}", get(asset))
    }
    "#,
            ),
            p("If your static files live somewhere else (a bucket, a CDN, the static assets of a Worker), copy the files of the crate's `assets` directory there instead, and give `Document::assets` that address."),
        ),
        (
            h2("workers", "Cloudflare Workers"),
            p("The crate builds for `wasm32-unknown-unknown`. It never reads the clock, the file system or the environment, which is why components that need today's date ask for it. With the `http` feature of the `worker` crate, the router above is the whole Worker:"),
            code(
                "rust",
                r#"
    use tower_service::Service;
    use worker::{event, Context, Env, HttpRequest, Result};

    #[event(fetch)]
    async fn fetch(
        req: HttpRequest,
        _env: Env,
        _ctx: Context,
    ) -> Result<axum::http::Response<axum::body::Body>> {
        Ok(router().call(req).await?)
    }
    "#,
            ),
            p("Today's date comes from the platform. On a Worker that is one line:"),
            code("rust", "let today = Date::from_days((worker::Date::now().as_millis() / 86_400_000) as i64);"),
        ),
        (
            h2("templates", "With templates of your own"),
            p("Nothing requires `Document`. A page needs three things: the stylesheet, the script as a module, and `lg-app` on the body. Components then go wherever your templates put them: `render` returns `Markup`, which is a string of HTML that knows it is safe. With the `maud` feature they can be written straight into `html!`."),
            code(
                "rust",
                r#"
    use logosid_ui::prelude::*;
    use maud::{html, DOCTYPE};

    let page = html! {
        (DOCTYPE)
        html lang="en" data-theme="auto" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "Archive" }
                link rel="stylesheet" href="/assets/logos-ui.css";
                script type="module" src="/assets/logos-ui.js" {}
            }
            body class="lg-app" {
                h1 { "Hello, " (name) }
                (Button::new("Save changes"))
                (Alert::new("Your changes are saved.").variant(Tone::Success))
                (Toaster::new())
            }
        }
    };
    "#,
            ),
            p("Add one `Toaster` to pages that show toasts, `theme_script` to the head if visitors can choose a theme, and `locale_script` when the page is not in English. `Document` does the last two for you."),
        ),
        (
            h2("script", "What the script does"),
            p("The server sends finished HTML: headings, labels, links and form controls are in place before any script runs, and links and forms work without it. The script adds what HTML alone cannot do: opening menus and dialogs, date pickers, drawing charts and maps, toasts. It finds components by their class names, also in markup that arrives later, so there is nothing to call. Where your own code needs to take part, components report what happens with events such as `lg:change`, and `window.LogosUI` has a few functions, among them `open`, `close`, `toast` and `setTheme`."),
        ),
        (
            h2("size", "What it costs"),
            p("No framework is sent to the browser. Every page loads the stylesheet and the first two files of the script; each of the others is fetched only by pages that contain the components named beside it. The sizes are measured from the files in the crate when they are built."),
            cost(),
        ),
    ))
}
