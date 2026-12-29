//! Lightweight, accessible UI components for server-rendered Rust websites.
//!
//! Every component is a small builder that writes HTML. The markup, the class
//! names and the stylesheet are the same as in the React library
//! [`@logosid/ui`](https://github.com/NathPribady/logos-ui-react), so a site can
//! mix both and look like one product. One small script, with no dependencies,
//! adds the behaviour that HTML alone cannot give: menus, dialogs, date
//! pickers, maps.
//!
//! The crate itself has no dependencies and never touches the clock, the file
//! system or threads, so it builds for `wasm32-unknown-unknown` and runs on
//! Cloudflare Workers as well as on a native server.
//!
//! ```
//! use logosid_ui::prelude::*;
//!
//! let page = Document::new("Archive")
//!     .assets("/assets")
//!     .body(Container::new((
//!         Heading::new("Archive").level(1),
//!         Button::new("Save changes"),
//!     )))
//!     .render();
//! assert!(page.as_str().starts_with("<!doctype html>"));
//! ```
//!
//! # Safe by default
//!
//! Text is escaped wherever it is written. HTML is only passed through when it
//! is [`Markup`], which components produce and which [`raw`] creates from a
//! string you trust.
//!
//! # Names
//!
//! The names are those of the React library, written the Rust way: `valueFormat` there is `value_format` here.
//! What is on by default is switched off with `no_…` (a part left out: `no_dots`) or `not_…` (a quality:
//! `not_sticky`). `tone` is the meaning of a colour, `variant` the way a component is drawn.
//!
//! From 1.0 on, public names change only with a new major version. Enums of options may gain a choice in a minor
//! version, so a `match` on one needs a `_` arm.
//!
//! # Features
//!
//! - `maud`: every component can be written into an `html!` template of [maud](https://maud.lambda.xyz)
//!   0.28, and what `html!` returns can be given to any component.
//! - `axum`: [`Markup`] implements `IntoResponse`.

#![forbid(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]

mod macros;

pub mod assets;
pub mod dates;
pub mod geo;
pub mod html;
pub mod icons;
pub mod ids;
pub mod locale;
#[doc(hidden)]
pub mod scale;

mod document;
pub use document::*;

mod components;
pub use components::*;

pub use dates::{Date, DateRange};
pub use html::{el, escape, fragment, raw, AttrValue, Attrs, El, Length, Markup, Render};
pub use icons::Icon;
pub use locale::{Locale, Messages};

/// Everything most pages need, in one import.
pub mod prelude {
    pub use crate::components::*;
    pub use crate::dates::{Date, DateRange};
    pub use crate::document::*;
    pub use crate::html::{el, fragment, raw, El, Markup, Render};
    pub use crate::icons::Icon;
}

#[cfg(feature = "axum")]
impl axum_core::response::IntoResponse for Markup {
    fn into_response(self) -> axum_core::response::Response {
        let mut res = axum_core::response::Response::new(axum_core::body::Body::from(self.into_string()));
        res.headers_mut().insert(http::header::CONTENT_TYPE, http::HeaderValue::from_static("text/html; charset=utf-8"));
        res
    }
}

#[cfg(feature = "maud")]
impl maud::ToHtml for Markup {
    fn append_html_to(&self, output: &mut maud::Output) {
        // `Markup` is HTML already: components escape their text, and `raw` vouches for what it is given.
        output.push_already_escaped(self.as_str());
    }
}

#[cfg(feature = "maud")]
impl From<maud::Html> for Markup {
    fn from(html: maud::Html) -> Markup {
        Markup::raw(html.into_string())
    }
}

#[cfg(feature = "maud")]
impl Render for maud::Html {
    fn render_to(&self, out: &mut String) {
        out.push_str(&self.clone().into_string());
    }
}
