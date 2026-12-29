//! The small HTML layer every component is built on.
//!
//! [`Markup`] is HTML that is already safe to send. [`Render`] turns a value
//! into HTML: text is escaped, [`Markup`] and components are written as they
//! are. [`el`] builds a single element when no component fits.

use std::borrow::Cow;
use std::fmt::{self, Write as _};

/// HTML that is ready to send to a browser.
///
/// Everything a component returns is `Markup`. It can be printed with
/// `{}`, turned into a `String`, or passed to another component as a child.
///
/// ```
/// use logosid_ui::prelude::*;
///
/// let html = Badge::new("New").render();
/// assert!(html.as_str().starts_with("<span class=\"lg-badge\""));
/// ```
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Markup(pub(crate) String);

impl Markup {
    /// Empty markup.
    pub const fn new() -> Self {
        Markup(String::new())
    }

    /// Wraps HTML you trust, without escaping it.
    ///
    /// Never pass text that came from a visitor: that is how cross-site
    /// scripting happens. Plain strings are escaped by default, so this is
    /// only for HTML your own code produced.
    pub fn raw(html: impl Into<String>) -> Self {
        Markup(html.into())
    }

    /// The HTML as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The HTML as an owned string.
    pub fn into_string(self) -> String {
        self.0
    }

    /// True when nothing has been written.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Appends another piece of content.
    pub fn push(&mut self, part: impl Render) {
        part.render_to(&mut self.0);
    }

    /// The same markup with attributes added to its first element.
    ///
    /// `class` adds to the element's classes; any other name replaces the attribute if it is
    /// already there. Components use this to mark the button that opens them, so a trigger
    /// can be any element. Markup that does not start with an element is wrapped in a `<span>`.
    ///
    /// ```
    /// use logosid_ui::prelude::*;
    /// use logosid_ui::Attrs;
    ///
    /// let mut extra = Attrs::new();
    /// extra.set("aria-expanded", "false");
    /// let button = Button::new("Filters").render().with_attrs(&extra);
    /// assert!(button.as_str().contains("aria-expanded=\"false\""));
    /// ```
    pub fn with_attrs(&self, extra: &Attrs) -> Markup {
        let html = self.0.as_str();
        let bytes = html.as_bytes();
        let starts_with_element = bytes.first() == Some(&b'<') && bytes.get(1).is_some_and(u8::is_ascii_alphabetic);
        if !starts_with_element {
            let mut out = String::from("<span");
            extra.write(&mut out);
            out.push('>');
            out.push_str(html);
            out.push_str("</span>");
            return Markup(out);
        }
        // The spans of the tag name and of each attribute of the opening tag.
        let mut i = 1;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/' {
            i += 1;
        }
        let name_end = i;
        let mut spans: Vec<(usize, usize, usize)> = Vec::new(); // start, end of name, end of attribute
        let tag_end = loop {
            while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
                i += 1;
            }
            if i >= bytes.len() || bytes[i] == b'>' {
                break i;
            }
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' && bytes[i] != b'>' {
                i += 1;
            }
            let attr_name_end = i;
            if i < bytes.len() && bytes[i] == b'=' {
                i += 1;
                match bytes.get(i) {
                    Some(&quote) if quote == b'"' || quote == b'\'' => {
                        i += 1;
                        while i < bytes.len() && bytes[i] != quote {
                            i += 1;
                        }
                        i = (i + 1).min(bytes.len());
                    }
                    _ => {
                        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                            i += 1;
                        }
                    }
                }
            }
            spans.push((start, attr_name_end, i));
        };
        let mut out = String::with_capacity(html.len() + 64);
        out.push_str(&html[..name_end]);
        let mut merged_class = false;
        for (start, attr_name_end, end) in spans {
            let name = &html[start..attr_name_end];
            if name == "class" && !extra.class.is_empty() && end > attr_name_end + 2 {
                out.push(' ');
                out.push_str(&html[start..end - 1]);
                out.push(' ');
                escape(&extra.class, &mut out);
                out.push_str(&html[end - 1..end]);
                merged_class = true;
            } else if name == "style" && !extra.style.is_empty() && end > attr_name_end + 2 {
                out.push(' ');
                out.push_str(&html[start..end - 1]);
                out.push(';');
                escape(&extra.style, &mut out);
                out.push_str(&html[end - 1..end]);
            } else if !extra.has(name) || name == "class" || name == "style" {
                out.push(' ');
                out.push_str(&html[start..end]);
            }
        }
        let has_style = html[..tag_end].contains(" style=");
        let mut rest = extra.clone();
        if merged_class {
            rest.class.clear();
        }
        if has_style {
            rest.style.clear();
        }
        rest.write(&mut out);
        out.push_str(&html[tag_end..]);
        Markup(out)
    }
}

impl fmt::Display for Markup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for Markup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl From<Markup> for String {
    fn from(m: Markup) -> String {
        m.0
    }
}

impl AsRef<str> for Markup {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Wraps HTML you trust, without escaping it. Short for [`Markup::raw`].
pub fn raw(html: impl Into<String>) -> Markup {
    Markup(html.into())
}

/// Renders several pieces of content one after another.
///
/// ```
/// use logosid_ui::prelude::*;
///
/// let names = ["Ada", "Grace"];
/// let html = fragment(names.iter().map(|n| Badge::new(*n)));
/// assert_eq!(html.as_str().matches("lg-badge").count(), 2);
/// ```
pub fn fragment<I>(items: I) -> Markup
where
    I: IntoIterator,
    I::Item: Render,
{
    let mut out = String::new();
    for item in items {
        item.render_to(&mut out);
    }
    Markup(out)
}

/// Escapes text for use in HTML content and in double-quoted attributes.
pub fn escape(text: &str, out: &mut String) {
    let mut last = 0;
    for (i, b) in text.bytes().enumerate() {
        let rep = match b {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' => "&quot;",
            _ => continue,
        };
        out.push_str(&text[last..i]);
        out.push_str(rep);
        last = i + 1;
    }
    out.push_str(&text[last..]);
}

/// Anything that can be written as HTML.
///
/// Strings and numbers are escaped. [`Markup`], components and elements are
/// written as they are. `Option`, `Vec`, arrays and tuples render each part
/// in order, so a tuple is the usual way to pass several children:
///
/// ```
/// use logosid_ui::prelude::*;
///
/// let card = Card::new((CardTitle::new("Archive"), "1,284 records"));
/// assert!(card.render().as_str().contains("1,284 records"));
/// ```
pub trait Render {
    /// Appends the HTML to `out`.
    fn render_to(&self, out: &mut String);

    /// The HTML as [`Markup`].
    fn render(&self) -> Markup {
        let mut out = String::new();
        self.render_to(&mut out);
        Markup(out)
    }
}

impl Render for Markup {
    fn render_to(&self, out: &mut String) {
        out.push_str(&self.0);
    }
}

impl Render for str {
    fn render_to(&self, out: &mut String) {
        escape(self, out);
    }
}

impl Render for String {
    fn render_to(&self, out: &mut String) {
        escape(self, out);
    }
}

impl Render for Cow<'_, str> {
    fn render_to(&self, out: &mut String) {
        escape(self, out);
    }
}

impl Render for char {
    fn render_to(&self, out: &mut String) {
        let mut buf = [0u8; 4];
        escape(self.encode_utf8(&mut buf), out);
    }
}

impl Render for fmt::Arguments<'_> {
    fn render_to(&self, out: &mut String) {
        match self.as_str() {
            Some(s) => escape(s, out),
            None => escape(&self.to_string(), out),
        }
    }
}

impl Render for () {
    fn render_to(&self, _: &mut String) {}
}

impl<T: Render + ?Sized> Render for &T {
    fn render_to(&self, out: &mut String) {
        (**self).render_to(out);
    }
}

impl<T: Render + ?Sized> Render for Box<T> {
    fn render_to(&self, out: &mut String) {
        (**self).render_to(out);
    }
}

impl<T: Render> Render for Option<T> {
    fn render_to(&self, out: &mut String) {
        if let Some(v) = self {
            v.render_to(out);
        }
    }
}

impl<T: Render> Render for [T] {
    fn render_to(&self, out: &mut String) {
        for v in self {
            v.render_to(out);
        }
    }
}

impl<T: Render> Render for Vec<T> {
    fn render_to(&self, out: &mut String) {
        self.as_slice().render_to(out);
    }
}

impl<T: Render, const N: usize> Render for [T; N] {
    fn render_to(&self, out: &mut String) {
        self.as_slice().render_to(out);
    }
}

macro_rules! render_numbers {
    ($($t:ty)*) => {$(
        impl Render for $t {
            fn render_to(&self, out: &mut String) {
                let _ = write!(out, "{}", self);
            }
        }
    )*};
}
render_numbers!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64);

macro_rules! render_tuples {
    ($(($($n:ident)+))*) => {$(
        impl<$($n: Render),+> Render for ($($n,)+) {
            #[allow(non_snake_case)]
            fn render_to(&self, out: &mut String) {
                let ($($n,)+) = self;
                $($n.render_to(out);)+
            }
        }
    )*};
}
render_tuples! {
    (A) (A B) (A B C) (A B C D) (A B C D E) (A B C D E F) (A B C D E F G) (A B C D E F G H)
    (A B C D E F G H I) (A B C D E F G H I J) (A B C D E F G H I J K) (A B C D E F G H I J K L)
    (A B C D E F G H I J K L M) (A B C D E F G H I J K L M N) (A B C D E F G H I J K L M N O)
    (A B C D E F G H I J K L M N O P)
}

/// A value an attribute can take.
///
/// Strings and numbers are written as the value. `true` writes the bare
/// attribute (`disabled`), `false` and `None` leave it out.
pub trait AttrValue {
    #[doc(hidden)]
    fn attr_value(&self) -> AttrOut<'_>;
}

#[doc(hidden)]
pub enum AttrOut<'a> {
    Skip,
    Flag,
    Value(Cow<'a, str>),
}

impl AttrValue for str {
    fn attr_value(&self) -> AttrOut<'_> {
        AttrOut::Value(Cow::Borrowed(self))
    }
}
impl AttrValue for String {
    fn attr_value(&self) -> AttrOut<'_> {
        AttrOut::Value(Cow::Borrowed(self))
    }
}
impl AttrValue for Cow<'_, str> {
    fn attr_value(&self) -> AttrOut<'_> {
        AttrOut::Value(Cow::Borrowed(self))
    }
}
impl AttrValue for bool {
    fn attr_value(&self) -> AttrOut<'_> {
        if *self {
            AttrOut::Flag
        } else {
            AttrOut::Skip
        }
    }
}
impl<T: AttrValue + ?Sized> AttrValue for &T {
    fn attr_value(&self) -> AttrOut<'_> {
        (**self).attr_value()
    }
}
impl<T: AttrValue> AttrValue for Option<T> {
    fn attr_value(&self) -> AttrOut<'_> {
        match self {
            Some(v) => v.attr_value(),
            None => AttrOut::Skip,
        }
    }
}
macro_rules! attr_numbers {
    ($($t:ty)*) => {$(
        impl AttrValue for $t {
            fn attr_value(&self) -> AttrOut<'_> {
                AttrOut::Value(Cow::Owned(self.to_string()))
            }
        }
    )*};
}
attr_numbers!(i8 i16 i32 i64 isize u8 u16 u32 u64 usize f32 f64);

/// A set of attributes: the extra ones you add to a component, or the ones of an [`El`].
///
/// `class` and `style` add to what is already there; every other name replaces an earlier value.
#[derive(Clone, Default, Debug)]
pub struct Attrs {
    class: String,
    style: String,
    list: Vec<(Cow<'static, str>, Option<String>)>,
}

impl Attrs {
    /// No attributes.
    pub const fn new() -> Self {
        Attrs { class: String::new(), style: String::new(), list: Vec::new() }
    }

    /// Sets an attribute. See [`AttrValue`] for how values are written.
    pub fn set(&mut self, name: impl Into<Cow<'static, str>>, value: impl AttrValue) {
        let name = name.into();
        let value = match value.attr_value() {
            AttrOut::Skip => return,
            AttrOut::Flag => None,
            AttrOut::Value(v) => Some(v.into_owned()),
        };
        match (&*name, value) {
            ("class", Some(v)) => self.add_class(&v),
            ("style", Some(v)) => self.add_style(&v),
            (_, value) => match self.list.iter_mut().find(|(n, _)| *n == name) {
                Some(slot) => slot.1 = value,
                None => self.list.push((name, value)),
            },
        }
    }

    /// Adds one or more space-separated class names.
    pub fn add_class(&mut self, names: &str) {
        let names = names.trim();
        if names.is_empty() {
            return;
        }
        if !self.class.is_empty() {
            self.class.push(' ');
        }
        self.class.push_str(names);
    }

    /// Adds declarations to the inline style, for example `"width:120px"`.
    pub fn add_style(&mut self, css: &str) {
        let css = css.trim().trim_end_matches(';');
        if css.is_empty() {
            return;
        }
        if !self.style.is_empty() {
            self.style.push(';');
        }
        self.style.push_str(css);
    }

    /// The value of an attribute, if it has one.
    pub fn get(&self, name: &str) -> Option<&str> {
        match name {
            "class" => (!self.class.is_empty()).then_some(self.class.as_str()),
            "style" => (!self.style.is_empty()).then_some(self.style.as_str()),
            _ => self.list.iter().find(|(n, _)| n == name).and_then(|(_, v)| v.as_deref()),
        }
    }

    /// True when the attribute is present, with or without a value.
    pub fn has(&self, name: &str) -> bool {
        match name {
            "class" => !self.class.is_empty(),
            "style" => !self.style.is_empty(),
            _ => self.list.iter().any(|(n, _)| n == name),
        }
    }

    /// Removes an attribute.
    pub fn remove(&mut self, name: &str) {
        self.list.retain(|(n, _)| n != name);
    }

    /// Copies every attribute of `other` over this set.
    pub fn merge(&mut self, other: &Attrs) {
        self.add_class(&other.class);
        self.add_style(&other.style);
        for (name, value) in &other.list {
            match self.list.iter_mut().find(|(n, _)| n == name) {
                Some(slot) => slot.1 = value.clone(),
                None => self.list.push((name.clone(), value.clone())),
            }
        }
    }

    /// Splits the set in two: `class` and `style`, which go on a component's outer box, and everything else, which goes on the control inside it.
    pub(crate) fn split_box(&self) -> (Attrs, Attrs) {
        let outer = Attrs { class: self.class.clone(), style: self.style.clone(), list: Vec::new() };
        let inner = Attrs { class: String::new(), style: String::new(), list: self.list.clone() };
        (outer, inner)
    }

    /// The same set without `class`, for components whose class goes on a wrapper.
    pub(crate) fn without_class(mut self) -> Attrs {
        self.class.clear();
        self
    }

    pub(crate) fn write(&self, out: &mut String) {
        if !self.class.is_empty() {
            out.push_str(" class=\"");
            escape(&self.class, out);
            out.push('"');
        }
        for (name, value) in &self.list {
            out.push(' ');
            out.push_str(name);
            if let Some(v) = value {
                out.push_str("=\"");
                escape(v, out);
                out.push('"');
            }
        }
        if !self.style.is_empty() {
            out.push_str(" style=\"");
            escape(&self.style, out);
            out.push('"');
        }
    }
}

const VOID: [&str; 13] = ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"];

/// One HTML element, built up with chained calls.
///
/// ```
/// use logosid_ui::prelude::*;
///
/// let html = el("p").class("lead").attr("lang", "id").child("Arsip & peta").render();
/// assert_eq!(html.as_str(), "<p class=\"lead\" lang=\"id\">Arsip &amp; peta</p>");
/// ```
#[derive(Clone, Debug)]
pub struct El {
    tag: Cow<'static, str>,
    attrs: Attrs,
    body: String,
}

/// Starts an element with the given tag name.
pub fn el(tag: impl Into<Cow<'static, str>>) -> El {
    El { tag: tag.into(), attrs: Attrs::new(), body: String::new() }
}

impl El {
    /// Adds one or more space-separated class names.
    pub fn class(mut self, names: &str) -> Self {
        self.attrs.add_class(names);
        self
    }

    /// Sets an attribute. `true` writes a bare attribute; `false` and `None` leave it out.
    pub fn attr(mut self, name: impl Into<Cow<'static, str>>, value: impl AttrValue) -> Self {
        self.attrs.set(name, value);
        self
    }

    /// Sets the attribute to `"true"` when `on`, and leaves it out otherwise. For `data-*` state.
    pub fn flag(mut self, name: &'static str, on: bool) -> Self {
        if on {
            self.attrs.set(name, "true");
        }
        self
    }

    /// Sets the attribute to `"true"` or `"false"`. For ARIA states such as `aria-expanded`.
    pub fn state(mut self, name: &'static str, on: bool) -> Self {
        self.attrs.set(name, if on { "true" } else { "false" });
        self
    }

    /// Adds one inline style declaration.
    pub fn style(mut self, property: &str, value: impl fmt::Display) -> Self {
        self.attrs.add_style(&format!("{property}:{value}"));
        self
    }

    /// Adds one inline style declaration when there is a value.
    pub fn style_opt(self, property: &str, value: Option<impl fmt::Display>) -> Self {
        match value {
            Some(v) => self.style(property, v),
            None => self,
        }
    }

    /// Copies a set of attributes over this element's own.
    pub fn attrs(mut self, extra: &Attrs) -> Self {
        self.attrs.merge(extra);
        self
    }

    /// Appends a child. Text is escaped.
    pub fn child(mut self, content: impl Render) -> Self {
        content.render_to(&mut self.body);
        self
    }

    /// Appends every item of an iterator.
    pub fn children<I>(mut self, items: I) -> Self
    where
        I: IntoIterator,
        I::Item: Render,
    {
        for item in items {
            item.render_to(&mut self.body);
        }
        self
    }

    /// True when nothing has been appended yet.
    pub fn is_empty(&self) -> bool {
        self.body.is_empty()
    }

    /// The value of one of this element's attributes.
    pub fn get_attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name)
    }

    /// True when the attribute is present, with or without a value.
    pub fn has_attr(&self, name: &str) -> bool {
        self.attrs.has(name)
    }

    /// Removes an attribute.
    pub fn without_attr(mut self, name: &str) -> Self {
        self.attrs.remove(name);
        self
    }
}

impl Render for El {
    fn render_to(&self, out: &mut String) {
        out.push('<');
        out.push_str(&self.tag);
        self.attrs.write(out);
        out.push('>');
        if VOID.contains(&&*self.tag) {
            return;
        }
        out.push_str(&self.body);
        out.push_str("</");
        out.push_str(&self.tag);
        out.push('>');
    }
}

impl fmt::Display for El {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.render().as_str())
    }
}

impl From<El> for Markup {
    fn from(e: El) -> Markup {
        e.render()
    }
}

/// A CSS length: a number is pixels, a string is used as written.
#[derive(Clone, Debug, PartialEq)]
pub struct Length(pub(crate) String);

impl From<i32> for Length {
    fn from(px: i32) -> Self {
        Length(format!("{px}px"))
    }
}
impl From<u32> for Length {
    fn from(px: u32) -> Self {
        Length(format!("{px}px"))
    }
}
impl From<f64> for Length {
    fn from(px: f64) -> Self {
        Length(format!("{px}px"))
    }
}
impl From<&str> for Length {
    fn from(css: &str) -> Self {
        Length(css.to_string())
    }
}
impl From<String> for Length {
    fn from(css: String) -> Self {
        Length(css)
    }
}
impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A number with a fixed count of decimals, as JavaScript's `toFixed` prints it. The two differ on exact ties:
/// `0.25` is "0.3" here and in JavaScript, where Rust's own formatting gives "0.2".
pub(crate) fn fixed(x: f64, digits: usize) -> String {
    let scale = 10f64.powi(digits as i32);
    let scaled = x.abs() * scale;
    if scaled.fract() == 0.5 && x.abs().mul_add(scale, -scaled) == 0.0 {
        return format!("{}{:.*}", if x < 0.0 { "-" } else { "" }, digits, scaled.ceil() / scale);
    }
    format!("{x:.digits$}")
}

/// A JSON string literal that is also safe inside a `<script>` element and an HTML attribute.
pub fn json_str(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `"true"` or `"false"`.
#[allow(dead_code)]
pub(crate) fn tf(on: bool) -> &'static str {
    if on {
        "true"
    } else {
        "false"
    }
}

/// A number the way JavaScript prints it for attributes: no trailing `.0`.
pub(crate) fn num(n: f64) -> String {
    if n == 0.0 {
        "0".to_string()
    } else {
        format!("{n}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_escaped() {
        assert_eq!("<b> & \"q\"".render().as_str(), "&lt;b&gt; &amp; &quot;q&quot;");
        assert_eq!(raw("<b>x</b>").render().as_str(), "<b>x</b>");
    }

    #[test]
    fn elements() {
        let e = el("input").attr("type", "checkbox").attr("checked", true).attr("disabled", false).attr("name", Some("a")).attr("value", None::<&str>);
        assert_eq!(e.render().as_str(), "<input type=\"checkbox\" checked name=\"a\">");
        let e = el("div").class("a").class("b c").style("width", "10px").style("height", 4).flag("data-on", true).flag("data-off", false).state("aria-expanded", false).child(("x", 1, Some('y'), None::<&str>));
        assert_eq!(e.render().as_str(), "<div class=\"a b c\" data-on=\"true\" aria-expanded=\"false\" style=\"width:10px;height:4\">x1y</div>");
    }

    #[test]
    fn attrs_merge() {
        let mut a = Attrs::new();
        a.set("class", "one");
        a.set("id", "x");
        let mut b = Attrs::new();
        b.set("class", "two");
        b.set("id", "y");
        b.set("hidden", true);
        a.merge(&b);
        assert_eq!(a.get("class"), Some("one two"));
        assert_eq!(a.get("id"), Some("y"));
        assert!(a.has("hidden"));
    }

    #[test]
    fn attributes_added_to_markup() {
        let mut extra = Attrs::new();
        extra.set("class", "more");
        extra.set("aria-expanded", "false");
        extra.set("id", "b");
        extra.set("hidden", true);
        let m = raw("<button class=\"lg-btn\" id=\"a\" disabled title=\"a > b\">Open <b>x</b></button>").with_attrs(&extra);
        assert_eq!(m.as_str(), "<button class=\"lg-btn more\" disabled title=\"a > b\" aria-expanded=\"false\" id=\"b\" hidden>Open <b>x</b></button>");
        assert_eq!(raw("<br>").with_attrs(&extra).as_str(), "<br class=\"more\" aria-expanded=\"false\" id=\"b\" hidden>");
        assert_eq!(raw("plain").with_attrs(&extra).as_str(), "<span class=\"more\" aria-expanded=\"false\" id=\"b\" hidden>plain</span>");
        let mut style = Attrs::new();
        style.set("style", "color:red");
        assert_eq!(raw("<i style=\"top:0\">x</i>").with_attrs(&style).as_str(), "<i style=\"top:0;color:red\">x</i>");
        assert_eq!(raw("<i>x</i>").with_attrs(&style).as_str(), "<i style=\"color:red\">x</i>");
    }

    #[test]
    fn json() {
        assert_eq!(json_str("a\"b\\c\n</script>&"), "\"a\\\"b\\\\c\\n\\u003c/script\\u003e\\u0026\"");
    }

    #[test]
    fn fixed_decimals_follow_javascript() {
        assert_eq!(fixed(0.25, 1), "0.3");
        assert_eq!(fixed(0.15, 1), "0.1");
        assert_eq!(fixed(-1.25, 1), "-1.3");
        assert_eq!(fixed(12.0, 1), "12.0");
        assert_eq!(fixed(2.449, 2), "2.45");
        assert_eq!(fixed(1.005, 2), "1.00");
    }

    #[test]
    fn numbers() {
        assert_eq!(num(3.0), "3");
        assert_eq!(num(3.25), "3.25");
        assert_eq!(1.5f64.render().as_str(), "1.5");
    }
}
