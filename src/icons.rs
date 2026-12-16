//! The icons the components themselves need, free to reuse.
//!
//! 24 by 24, drawn with `currentColor` and hidden from assistive technology:
//! pair an icon with a text label, or give the button an `aria-label`. Shapes
//! follow the Lucide and Feather conventions (ISC and MIT licences).

use crate::html::{el, Attrs, Markup, Render};

/// One icon. Use a constant such as [`Icon::CHECK`], then adjust it.
///
/// ```
/// use logosid_ui::prelude::*;
///
/// let html = Icon::SEARCH.size(18).render();
/// assert!(html.as_str().contains("width=\"18\""));
/// ```
#[derive(Clone, Debug)]
pub struct Icon {
    body: &'static str,
    size: f64,
    stroke_width: f64,
    attrs: Attrs,
}

impl Icon {
    /// An icon of your own: the SVG shapes that go inside a 24 by 24 view box.
    pub const fn custom(shapes: &'static str) -> Icon {
        Icon { body: shapes, size: 16.0, stroke_width: 2.0, attrs: Attrs::new() }
    }

    /// Width and height in pixels. 16 unless set.
    pub fn size(mut self, px: impl Into<f64>) -> Self {
        self.size = px.into();
        self
    }

    /// Line thickness. 2 unless set.
    pub fn stroke_width(mut self, width: impl Into<f64>) -> Self {
        self.stroke_width = width.into();
        self
    }

    /// Adds class names to the `<svg>`.
    pub fn class(mut self, names: &str) -> Self {
        self.attrs.add_class(names);
        self
    }

    /// Sets any other attribute on the `<svg>`. An `aria-label` also needs `role="img"` and `aria-hidden="false"`.
    pub fn attr(mut self, name: impl Into<std::borrow::Cow<'static, str>>, value: impl crate::html::AttrValue) -> Self {
        self.attrs.set(name, value);
        self
    }

    #[allow(missing_docs)]
    pub const X: Icon = Icon::custom("<path d=\"M18 6 6 18M6 6l12 12\"></path>");

    #[allow(missing_docs)]
    pub const CHECK: Icon = Icon::custom("<path d=\"M20 6 9 17l-5-5\"></path>");

    #[allow(missing_docs)]
    pub const PLUS: Icon = Icon::custom("<path d=\"M5 12h14M12 5v14\"></path>");

    #[allow(missing_docs)]
    pub const MINUS: Icon = Icon::custom("<path d=\"M5 12h14\"></path>");

    #[allow(missing_docs)]
    pub const CHEVRON_DOWN: Icon = Icon::custom("<path d=\"m6 9 6 6 6-6\"></path>");

    #[allow(missing_docs)]
    pub const CHEVRON_UP: Icon = Icon::custom("<path d=\"m18 15-6-6-6 6\"></path>");

    #[allow(missing_docs)]
    pub const CHEVRON_RIGHT: Icon = Icon::custom("<path d=\"m9 18 6-6-6-6\"></path>");

    #[allow(missing_docs)]
    pub const CHEVRON_LEFT: Icon = Icon::custom("<path d=\"m15 18-6-6 6-6\"></path>");

    #[allow(missing_docs)]
    pub const CHEVRONS_UP_DOWN: Icon = Icon::custom("<path d=\"m7 15 5 5 5-5M7 9l5-5 5 5\"></path>");

    #[allow(missing_docs)]
    pub const ARROW_UP: Icon = Icon::custom("<path d=\"M12 19V5M5 12l7-7 7 7\"></path>");

    #[allow(missing_docs)]
    pub const ARROW_DOWN: Icon = Icon::custom("<path d=\"M12 5v14M19 12l-7 7-7-7\"></path>");

    #[allow(missing_docs)]
    pub const ARROW_LEFT: Icon = Icon::custom("<path d=\"M19 12H5M12 19l-7-7 7-7\"></path>");

    #[allow(missing_docs)]
    pub const ARROW_RIGHT: Icon = Icon::custom("<path d=\"M5 12h14M12 5l7 7-7 7\"></path>");

    #[allow(missing_docs)]
    pub const ARROW_UP_DOWN: Icon = Icon::custom("<path d=\"m21 16-4 4-4-4M17 20V4M3 8l4-4 4 4M7 4v16\"></path>");

    #[allow(missing_docs)]
    pub const SEARCH: Icon = Icon::custom("<circle cx=\"11\" cy=\"11\" r=\"8\"></circle><path d=\"m21 21-4.3-4.3\"></path>");

    #[allow(missing_docs)]
    pub const CALENDAR: Icon = Icon::custom("<rect x=\"3\" y=\"4\" width=\"18\" height=\"18\" rx=\"2\"></rect><path d=\"M16 2v4M8 2v4M3 10h18\"></path>");

    #[allow(missing_docs)]
    pub const CLOCK: Icon = Icon::custom("<circle cx=\"12\" cy=\"12\" r=\"10\"></circle><path d=\"M12 6v6l4 2\"></path>");

    #[allow(missing_docs)]
    pub const INFO: Icon = Icon::custom("<circle cx=\"12\" cy=\"12\" r=\"10\"></circle><path d=\"M12 16v-4M12 8h.01\"></path>");

    #[allow(missing_docs)]
    pub const ALERT: Icon = Icon::custom("<path d=\"m21.73 18-8-14a2 2 0 0 0-3.46 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z\"></path><path d=\"M12 9v4M12 17h.01\"></path>");

    #[allow(missing_docs)]
    pub const CIRCLE_CHECK: Icon = Icon::custom("<circle cx=\"12\" cy=\"12\" r=\"10\"></circle><path d=\"m9 12 2 2 4-4\"></path>");

    #[allow(missing_docs)]
    pub const CIRCLE_X: Icon = Icon::custom("<circle cx=\"12\" cy=\"12\" r=\"10\"></circle><path d=\"m15 9-6 6M9 9l6 6\"></path>");

    #[allow(missing_docs)]
    pub const INBOX: Icon = Icon::custom("<path d=\"M22 12h-6l-2 3h-4l-2-3H2\"></path><path d=\"M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z\"></path>");

    #[allow(missing_docs)]
    pub const MORE_HORIZONTAL: Icon = Icon::custom("<circle cx=\"12\" cy=\"12\" r=\"1\"></circle><circle cx=\"19\" cy=\"12\" r=\"1\"></circle><circle cx=\"5\" cy=\"12\" r=\"1\"></circle>");

    #[allow(missing_docs)]
    pub const MENU: Icon = Icon::custom("<path d=\"M4 6h16M4 12h16M4 18h16\"></path>");

    #[allow(missing_docs)]
    pub const EYE: Icon = Icon::custom("<path d=\"M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7Z\"></path><circle cx=\"12\" cy=\"12\" r=\"3\"></circle>");

    #[allow(missing_docs)]
    pub const EYE_OFF: Icon = Icon::custom("<path d=\"M9.9 4.2A10.9 10.9 0 0 1 12 4c6.5 0 10 8 10 8a17.6 17.6 0 0 1-2.2 3.2M6.6 6.6A17.3 17.3 0 0 0 2 12s3.5 8 10 8a10.7 10.7 0 0 0 5.4-1.6M2 2l20 20M9.9 9.9a3 3 0 0 0 4.2 4.2\"></path>");

    #[allow(missing_docs)]
    pub const UPLOAD: Icon = Icon::custom("<path d=\"M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M17 8l-5-5-5 5M12 3v12\"></path>");

    #[allow(missing_docs)]
    pub const DOWNLOAD: Icon = Icon::custom("<path d=\"M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3\"></path>");

    #[allow(missing_docs)]
    pub const COPY: Icon = Icon::custom("<rect x=\"9\" y=\"9\" width=\"13\" height=\"13\" rx=\"2\"></rect><path d=\"M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1\"></path>");

    #[allow(missing_docs)]
    pub const SHARE: Icon = Icon::custom("<path d=\"M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8M16 6l-4-4-4 4M12 2v13\"></path>");

    #[allow(missing_docs)]
    pub const LINK: Icon = Icon::custom("<path d=\"M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7\"></path>");

    #[allow(missing_docs)]
    pub const EXTERNAL_LINK: Icon = Icon::custom("<path d=\"M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6\"></path>");

    #[allow(missing_docs)]
    pub const SUN: Icon = Icon::custom("<circle cx=\"12\" cy=\"12\" r=\"4\"></circle><path d=\"M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4\"></path>");

    #[allow(missing_docs)]
    pub const MOON: Icon = Icon::custom("<path d=\"M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z\"></path>");

    #[allow(missing_docs)]
    pub const MONITOR: Icon = Icon::custom("<rect x=\"2\" y=\"3\" width=\"20\" height=\"14\" rx=\"2\"></rect><path d=\"M8 21h8M12 17v4\"></path>");

    #[allow(missing_docs)]
    pub const PLAY: Icon = Icon::custom("<path d=\"M7 4.5v15l12-7.5-12-7.5Z\" fill=\"currentColor\"></path>");

    #[allow(missing_docs)]
    pub const PAUSE: Icon = Icon::custom("<rect x=\"6\" y=\"5\" width=\"4\" height=\"14\" rx=\"1\" fill=\"currentColor\"></rect><rect x=\"14\" y=\"5\" width=\"4\" height=\"14\" rx=\"1\" fill=\"currentColor\"></rect>");

    #[allow(missing_docs)]
    pub const VOLUME: Icon = Icon::custom("<path d=\"M11 5 6 9H2v6h4l5 4V5ZM15.5 8.5a5 5 0 0 1 0 7M18.4 5.6a9 9 0 0 1 0 12.8\"></path>");

    #[allow(missing_docs)]
    pub const VOLUME_OFF: Icon = Icon::custom("<path d=\"M11 5 6 9H2v6h4l5 4V5ZM22 9l-6 6M16 9l6 6\"></path>");

    #[allow(missing_docs)]
    pub const STAR: Icon = Icon::custom("<path d=\"m12 2 3.1 6.3 6.9 1-5 4.9 1.2 6.8-6.2-3.2L5.8 21 7 14.2l-5-4.9 6.9-1L12 2Z\"></path>");

    #[allow(missing_docs)]
    pub const HEART: Icon = Icon::custom("<path d=\"M19 14c1.5-1.5 3-3.2 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.8 0-3 .5-4.5 2-1.5-1.5-2.7-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4 3 5.5l7 7 7-7Z\"></path>");

    #[allow(missing_docs)]
    pub const GRIP_VERTICAL: Icon = Icon::custom("<circle cx=\"9\" cy=\"5\" r=\"1\"></circle><circle cx=\"9\" cy=\"12\" r=\"1\"></circle><circle cx=\"9\" cy=\"19\" r=\"1\"></circle><circle cx=\"15\" cy=\"5\" r=\"1\"></circle><circle cx=\"15\" cy=\"12\" r=\"1\"></circle><circle cx=\"15\" cy=\"19\" r=\"1\"></circle>");

    #[allow(missing_docs)]
    pub const MAXIMIZE: Icon = Icon::custom("<path d=\"M8 3H5a2 2 0 0 0-2 2v3M21 8V5a2 2 0 0 0-2-2h-3M3 16v3a2 2 0 0 0 2 2h3M16 21h3a2 2 0 0 0 2-2v-3\"></path>");

    #[allow(missing_docs)]
    pub const ROTATE_CCW: Icon = Icon::custom("<path d=\"M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5\"></path>");

    #[allow(missing_docs)]
    pub const FILE: Icon = Icon::custom("<path d=\"M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8l-6-6ZM14 2v6h6\"></path>");

    #[allow(missing_docs)]
    pub const FOLDER: Icon = Icon::custom("<path d=\"M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.7-.9l-.8-1.2A2 2 0 0 0 7.9 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z\"></path>");

    #[allow(missing_docs)]
    pub const IMAGE: Icon = Icon::custom("<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\"></rect><circle cx=\"9\" cy=\"9\" r=\"2\"></circle><path d=\"m21 15-3.1-3.1a2 2 0 0 0-2.8 0L6 21\"></path>");

    #[allow(missing_docs)]
    pub const MUSIC: Icon = Icon::custom("<path d=\"M9 18V5l12-2v13\"></path><circle cx=\"6\" cy=\"18\" r=\"3\"></circle><circle cx=\"18\" cy=\"16\" r=\"3\"></circle>");

    #[allow(missing_docs)]
    pub const BOOK: Icon = Icon::custom("<path d=\"M4 19.5V5a2 2 0 0 1 2-2h14v14H6.5a2.5 2.5 0 0 0 0 5H20\"></path>");

    #[allow(missing_docs)]
    pub const MAP_PIN: Icon = Icon::custom("<path d=\"M20 10c0 6-8 12-8 12S4 16 4 10a8 8 0 0 1 16 0Z\"></path><circle cx=\"12\" cy=\"10\" r=\"3\"></circle>");

    #[allow(missing_docs)]
    pub const FILTER: Icon = Icon::custom("<path d=\"M22 3H2l8 9.5V19l4 2v-8.5L22 3Z\"></path>");

    #[allow(missing_docs)]
    pub const HOME: Icon = Icon::custom("<path d=\"M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1v-9.5Z\"></path>");

    #[allow(missing_docs)]
    pub const USER: Icon = Icon::custom("<circle cx=\"12\" cy=\"8\" r=\"4\"></circle><path d=\"M4 21a8 8 0 0 1 16 0\"></path>");

    #[allow(missing_docs)]
    pub const TRASH: Icon = Icon::custom("<path d=\"M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2\"></path>");

    #[allow(missing_docs)]
    pub const PANEL_LEFT: Icon = Icon::custom("<rect x=\"3\" y=\"3\" width=\"18\" height=\"18\" rx=\"2\"></rect><path d=\"M9 3v18\"></path>");

    #[allow(missing_docs)]
    pub const CIRCLE: Icon = Icon::custom("<circle cx=\"12\" cy=\"12\" r=\"9\"></circle>");

    /// Every built-in icon with its constant name, for icon pickers and documentation.
    pub const ALL: &'static [(&'static str, Icon)] = &[
        ("X", Icon::X),
        ("CHECK", Icon::CHECK),
        ("PLUS", Icon::PLUS),
        ("MINUS", Icon::MINUS),
        ("CHEVRON_DOWN", Icon::CHEVRON_DOWN),
        ("CHEVRON_UP", Icon::CHEVRON_UP),
        ("CHEVRON_RIGHT", Icon::CHEVRON_RIGHT),
        ("CHEVRON_LEFT", Icon::CHEVRON_LEFT),
        ("CHEVRONS_UP_DOWN", Icon::CHEVRONS_UP_DOWN),
        ("ARROW_UP", Icon::ARROW_UP),
        ("ARROW_DOWN", Icon::ARROW_DOWN),
        ("ARROW_LEFT", Icon::ARROW_LEFT),
        ("ARROW_RIGHT", Icon::ARROW_RIGHT),
        ("ARROW_UP_DOWN", Icon::ARROW_UP_DOWN),
        ("SEARCH", Icon::SEARCH),
        ("CALENDAR", Icon::CALENDAR),
        ("CLOCK", Icon::CLOCK),
        ("INFO", Icon::INFO),
        ("ALERT", Icon::ALERT),
        ("CIRCLE_CHECK", Icon::CIRCLE_CHECK),
        ("CIRCLE_X", Icon::CIRCLE_X),
        ("INBOX", Icon::INBOX),
        ("MORE_HORIZONTAL", Icon::MORE_HORIZONTAL),
        ("MENU", Icon::MENU),
        ("EYE", Icon::EYE),
        ("EYE_OFF", Icon::EYE_OFF),
        ("UPLOAD", Icon::UPLOAD),
        ("DOWNLOAD", Icon::DOWNLOAD),
        ("COPY", Icon::COPY),
        ("SHARE", Icon::SHARE),
        ("LINK", Icon::LINK),
        ("EXTERNAL_LINK", Icon::EXTERNAL_LINK),
        ("SUN", Icon::SUN),
        ("MOON", Icon::MOON),
        ("MONITOR", Icon::MONITOR),
        ("PLAY", Icon::PLAY),
        ("PAUSE", Icon::PAUSE),
        ("VOLUME", Icon::VOLUME),
        ("VOLUME_OFF", Icon::VOLUME_OFF),
        ("STAR", Icon::STAR),
        ("HEART", Icon::HEART),
        ("GRIP_VERTICAL", Icon::GRIP_VERTICAL),
        ("MAXIMIZE", Icon::MAXIMIZE),
        ("ROTATE_CCW", Icon::ROTATE_CCW),
        ("FILE", Icon::FILE),
        ("FOLDER", Icon::FOLDER),
        ("IMAGE", Icon::IMAGE),
        ("MUSIC", Icon::MUSIC),
        ("BOOK", Icon::BOOK),
        ("MAP_PIN", Icon::MAP_PIN),
        ("FILTER", Icon::FILTER),
        ("HOME", Icon::HOME),
        ("USER", Icon::USER),
        ("TRASH", Icon::TRASH),
        ("PANEL_LEFT", Icon::PANEL_LEFT),
        ("CIRCLE", Icon::CIRCLE),
    ];
}

impl Render for Icon {
    fn render_to(&self, out: &mut String) {
        el("svg")
            .attr("xmlns", "http://www.w3.org/2000/svg")
            .attr("viewBox", "0 0 24 24")
            .attr("width", crate::html::num(self.size))
            .attr("height", crate::html::num(self.size))
            .attr("fill", "none")
            .attr("stroke", "currentColor")
            .attr("stroke-width", crate::html::num(self.stroke_width))
            .attr("stroke-linecap", "round")
            .attr("stroke-linejoin", "round")
            .attr("aria-hidden", "true")
            .attr("focusable", "false")
            .attrs(&self.attrs)
            .child(Markup::raw(self.body))
            .render_to(out);
    }
}

impl std::fmt::Display for Icon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.render().as_str())
    }
}

impl From<Icon> for Markup {
    fn from(icon: Icon) -> Markup {
        icon.render()
    }
}

#[cfg(feature = "maud")]
impl maud::ToHtml for Icon {
    fn append_html_to(&self, output: &mut maud::Output) {
        // The component has escaped its own text.
        output.push_already_escaped(self.render().as_str());
    }
}
