# Contributing

Thank you for helping. This library aims to stay small, accessible and easy to restyle, so changes are judged against those three things.

## How the parts fit together

| Where | What |
| --- | --- |
| `src/` | The crate. `html.rs` is the core (escaping, `Markup`, the `el` builder); `components/` has one module per family of components; `locale.rs` every built-in word. |
| `web/` | The script's source, as ES modules, and `server.css`, the few rules that only server-rendered markup needs. |
| `assets/` | What the crate embeds: the stylesheet and the built script. Written by `scripts/build-assets.mjs`; never edited by hand. |
| `docs/` | The documentation site: a small Rust program that writes one HTML page per entry of `src/nav.rs`. Its pages are also the test bench. |
| `scripts/` | The asset build and the checks that open the built docs in Chrome. |
| `tests/` | Tests of the crate as its users see it. |

## Setup

The crate needs only Rust. The scripts need Node 22 and Chrome.

```bash
npm ci
node scripts/build-assets.mjs     # after changing anything in web/
cargo run -p logosid-ui-docs      # writes docs/dist
```

Open `docs/dist/index.html` through any static file server.

## Adding or changing a component

1. **Markup first.** A component writes the same markup as its React counterpart: `lg-*` classes and `data-*`/`aria-*` state. `npm run check:parity` compares every example of the docs with the React docs; an intended difference goes into `scripts/parity-exceptions.json` with its reason.
2. **No dependencies, no clock.** The crate must build for `wasm32-unknown-unknown`. Whatever a component needs from the outside world, such as today's date, is passed in.
3. **Escape by default.** Text goes through `El::child` and `El::attr`, which escape it. Data for the script goes through `html::json_str`. Add the component to `tests/escaping.rs`.
4. **Builders.** Declare the struct with `component!` (see `src/macros.rs`): every field gets a setter and a line of documentation, which becomes the table of methods in the docs. `new` takes only what the component cannot do without.
5. **Words.** Any text a component shows or announces comes from the locale: add it to `Messages` in `src/locale.rs`, in English and Indonesian, and to `locale_script` if the script needs it too.
6. **Behaviour.** Prefer what HTML does by itself: a link, a form field, `<details>`. What needs script goes into the part of `web/` for its kind of component. The script finds components by class name, keeps its own hooks in `data-lg-*` attributes, and reports with bubbling `lg:*` events. A new part needs an entry in `PARTS` and `NEEDS` in `web/index.js`; the build does the rest.
7. **Accessibility.** Prefer a native element. A custom widget follows the matching WAI-ARIA Authoring Practices pattern, and its page lists its keys. On touch screens controls are at least 44 px tall and anything a pointer can press at least 24 px.
8. **Docs.** Add or update the page in `docs/src/pages`. The code of each example is shown to readers as it is written there. Document new events and functions on the “Script and events” page.
9. **A browser test** in `scripts/e2e` for anything interactive: operate it by mouse, by keyboard and, where it matters, by touch.

## Branches

`main` is always releasable: its checks are green and its documentation is live. Nothing is committed to it directly.

1. Start a branch from `main`, named after the change: `fix-…`, `design-…`, `docs-…`.
2. Commit all of the change there, then open one pull request. The checks run on it.
3. Merge when they are green, and delete the branch.

A release is a tag on `main` (`v1.0.0`), see `.github/workflows/release.yml`.

## Before opening a pull request

```bash
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build -p logosid-ui --target wasm32-unknown-unknown --all-features
node scripts/build-assets.mjs && cargo run -p logosid-ui-docs
npm run check
```

`npm run check` opens the built docs in Chrome. It compares the markup with the React library, runs axe on every page in light and dark themes, runs the keyboard, pointer and touch checks, and looks for overflow at four sizes, from a 320 px phone to a desktop. `check:parity` needs the React library next to this repository (`../logos-ui-react`, with `npm ci`, `npm run build`, `npm run size` and `node scripts/extract-props.mjs` run in it), or its path in `LOGOS_UI_REACT`.

Text is wider when Inter is missing and a system font takes over, as it is on the CI runner. If you have Inter installed, also run `node scripts/visual-check.mjs --font="DejaVu Sans"` (or another wide font you have, such as Verdana) to see what CI sees.

CI formats and lints with the Rust version named in `.github/workflows/ci.yml`. A newer toolchain may format or lint slightly differently.

## The stylesheet

`assets/logos-ui.css` is the React library's stylesheet followed by `web/server.css`. To take a new version of the React stylesheet, build the React library and run `node scripts/build-assets.mjs --react ../logos-ui-react`, then set `REACT_REF` in the workflow to the commit it was built from.

## Writing

Docs and messages are in plain English: say what a thing does and what happens next. Demo content must be clearly sample data.
