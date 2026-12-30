//! The shared parts of the Logos ID sites, on top of [`logosid_ui`].
//!
//! Every Logos ID site (Ensiklopedia Gerwani, Pendidikan, Perempuan and those to come) is a Rust
//! Worker that renders its pages on the server. What they have in common lives here, so a change made
//! once reaches every site at its next build:
//!
//! - [`assets`]: the brand stylesheet, the document reader, the fonts, the logo and the icons, served from
//!   one directory whose address changes when they do.
//! - [`network`]: the Logos ID sites, the donation link and the contact address.
//! - [`shell`]: the page around a body: head, header, phone menu and footer.
//! - [`reader`]: the document reader's frame and toolbar.
//! - [`http`]: query strings, signed document addresses, security headers, reading the user agent.
//! - [`door`]: the rules for opening documents: the reader only, a limit per day.
//! - [`analytics`]: the reading statistics pages may send, with the same names on every site.
//! - `og`: share images (feature `og`).
//! - [`robots`]: who may crawl, and `robots.txt`.
//! - [`maze`]: decoy pages for robots that ignore it.
//! - [`search`]: what readers type into a search box, made fit for the database.
//! - [`text`]: escaping and shortening text.
//!
//! The crate reads no clock, file or network: the site passes in what it needs.

pub mod akun;
pub mod analytics;
pub mod assets;
#[cfg(feature = "cf")]
pub mod cf;
pub mod door;
pub mod home;
pub mod http;
pub mod maze;
pub mod mix;
pub mod network;
#[cfg(feature = "og")]
pub mod og;
pub mod pages;
pub mod reader;
pub mod robots;
pub mod search;
pub mod shell;
pub mod text;
pub mod today;

pub use shell::{lost, Link, Page, Site};
