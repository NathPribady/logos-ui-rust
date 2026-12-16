//! The optional features. Run with `cargo test --all-features`.

#[cfg(feature = "maud")]
mod maud {
    use logosid_ui::prelude::*;
    use maud::html;

    #[test]
    fn components_sit_inside_templates() {
        let name = "Sari & Co";
        let page = html! {
            main {
                h1 { "Hello, " (name) }
                (Button::new("Save changes"))
                (Alert::new("Your changes are saved.").variant(Tone::Success))
            }
        };
        let html = page.into_string();
        assert!(html.starts_with("<main><h1>Hello, Sari &amp; Co</h1><button class=\"lg-btn\""), "{html}");
        assert!(html.contains("class=\"lg-alert\""), "{html}");
    }

    #[test]
    fn templates_sit_inside_components() {
        let name = "Sari <3";
        let card = Card::new(html! { p { "Welcome back, " strong { (name) } "." } }).render();
        assert!(card.as_str().contains("<p>Welcome back, <strong>Sari &lt;3</strong>.</p>"), "{card}");
    }

    #[test]
    fn markup_converts_both_ways() {
        let from_maud: Markup = html! { em { "x" } }.into();
        assert_eq!(from_maud.as_str(), "<em>x</em>");
        let into_maud = html! { (Badge::new("New").render()) };
        assert!(into_maud.into_string().starts_with("<span class=\"lg-badge\""));
    }
}

#[cfg(feature = "axum")]
mod axum {
    use axum_core::response::IntoResponse;
    use logosid_ui::prelude::*;

    #[test]
    fn markup_is_an_html_response() {
        let response = Document::new("Archive").body(Heading::new("Archive").level(1)).render().into_response();
        assert_eq!(response.status(), http::StatusCode::OK);
        assert_eq!(response.headers()[http::header::CONTENT_TYPE], "text/html; charset=utf-8");
    }
}
