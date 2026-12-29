//! Macros that keep the component modules short and uniform.

/// Declares a component: the struct, its defaults and one setter per field.
///
/// Field kinds:
/// - `name: bool,` — off by default; the setter takes a `bool`.
/// - `name: String,` and `name: Option<String>,` — the setter takes anything that converts to a `String`.
/// - `name: Markup,` — a slot; the setter takes anything that renders.
/// - `name: Option<T>,` — the setter takes a `T`.
/// - `name: Vec<T>,` — the setter takes an iterator of `T`.
/// - `name: T = default,` — the setter takes a `T`.
/// - `[name: T = default],` — a field for the component's own use, without a setter.
///
/// `(children)` after the name adds `.child()`; every component gets `.id()`, `.class()` and `.attr()`.
macro_rules! component {
    (
        $(#[$meta:meta])*
        pub struct $name:ident($($child:ident)?) { $($body:tt)* }
    ) => {
        component!(@munch [$(#[$meta])*] $name [$($child)?] [] [] [] $($body)*);
    };

    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] [$field:ident : $t:ty = $def:expr], $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: $t,]
            [$($d)* $field: $def,]
            [$($s)*]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : bool, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: bool,]
            [$($d)* $field: false,]
            [$($s)* $(#[$fm])* pub fn $field(mut self, on: bool) -> Self { self.$field = on; self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : String, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: String,]
            [$($d)* $field: String::new(),]
            [$($s)* $(#[$fm])* pub fn $field(mut self, value: impl Into<String>) -> Self { self.$field = value.into(); self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : Option<String>, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: Option<String>,]
            [$($d)* $field: None,]
            [$($s)* $(#[$fm])* pub fn $field(mut self, value: impl Into<String>) -> Self { self.$field = Some(value.into()); self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : Markup, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: $crate::html::Markup,]
            [$($d)* $field: $crate::html::Markup::new(),]
            [$($s)* $(#[$fm])* pub fn $field(mut self, content: impl $crate::html::Render) -> Self { self.$field = content.render(); self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : Option<$t:tt>, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: Option<$t>,]
            [$($d)* $field: None,]
            [$($s)* $(#[$fm])* pub fn $field(mut self, value: $crate::macros::setter_arg!($t)) -> Self { self.$field = Some(value.into()); self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : Option<$t:ty>, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: Option<$t>,]
            [$($d)* $field: None,]
            [$($s)* $(#[$fm])* pub fn $field(mut self, value: impl Into<$t>) -> Self { self.$field = Some(value.into()); self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : Vec<usize>, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: Vec<usize>,]
            [$($d)* $field: Vec::new(),]
            [$($s)* $(#[$fm])* pub fn $field(mut self, items: impl IntoIterator<Item = usize>) -> Self { self.$field = items.into_iter().collect(); self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : Vec<u32>, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: Vec<u32>,]
            [$($d)* $field: Vec::new(),]
            [$($s)* $(#[$fm])* pub fn $field(mut self, items: impl IntoIterator<Item = u32>) -> Self { self.$field = items.into_iter().collect(); self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : Vec<$t:ty>, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: Vec<$t>,]
            [$($d)* $field: Vec::new(),]
            [$($s)* $(#[$fm])* pub fn $field<I>(mut self, items: I) -> Self where I: IntoIterator, I::Item: Into<$t> { self.$field = items.into_iter().map(Into::into).collect(); self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : $t:tt = $def:expr, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: $t,]
            [$($d)* $field: $def,]
            [$($s)* $(#[$fm])* pub fn $field(mut self, value: $crate::macros::setter_arg!($t)) -> Self { self.$field = value.into(); self }]
            $($rest)*);
    };
    (@munch $m:tt $n:ident $c:tt [$($f:tt)*] [$($d:tt)*] [$($s:tt)*] $(#[$fm:meta])* $field:ident : $t:ty = $def:expr, $($rest:tt)*) => {
        component!(@munch $m $n $c
            [$($f)* pub(crate) $field: $t,]
            [$($d)* $field: $def,]
            [$($s)* $(#[$fm])* pub fn $field(mut self, value: impl Into<$t>) -> Self { self.$field = value.into(); self }]
            $($rest)*);
    };

    (@munch [$(#[$meta:meta])*] $name:ident [$($child:ident)?] [$($f:tt)*] [$($d:tt)*] [$($s:tt)*]) => {
        $(#[$meta])*
        #[derive(Clone, Debug)]
        pub struct $name {
            $($f)*
            pub(crate) attrs: $crate::html::Attrs,
            #[allow(dead_code)]
            pub(crate) children: $crate::html::Markup,
        }
        impl Default for $name {
            fn default() -> Self {
                $name { $($d)* attrs: $crate::html::Attrs::new(), children: $crate::html::Markup::new() }
            }
        }
        impl $name {
            $($s)*
        }
        component!(@children $name $($child)?);
        $crate::macros::common!($name);
    };

    (@children $name:ident children) => {
        impl $name {
            /// Appends content. Text is escaped; pass a tuple for several children.
            pub fn child(mut self, content: impl $crate::html::Render) -> Self {
                content.render_to(&mut self.children.0);
                self
            }
        }
    };
    (@children $name:ident) => {};
}

/// `.id()`, `.class()`, `.attr()` and the conversions every component shares.
macro_rules! common {
    ($name:ident) => {
        impl $name {
            /// Sets the `id` of the root element.
            pub fn id(mut self, id: impl Into<String>) -> Self {
                self.attrs.set("id", id.into());
                self
            }
            /// Adds class names to the root element.
            pub fn class(mut self, names: &str) -> Self {
                self.attrs.add_class(names);
                self
            }
            /// Sets any other attribute on the root element: `data-*`, `aria-*`, `hx-*`, `style`…
            pub fn attr(mut self, name: impl Into<std::borrow::Cow<'static, str>>, value: impl $crate::html::AttrValue) -> Self {
                self.attrs.set(name, value);
                self
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str($crate::html::Render::render(self).as_str())
            }
        }
        impl From<$name> for $crate::html::Markup {
            fn from(c: $name) -> $crate::html::Markup {
                $crate::html::Render::render(&c)
            }
        }
        #[cfg(feature = "maud")]
        impl maud::ToHtml for $name {
            fn append_html_to(&self, output: &mut maud::Output) {
                // The component has escaped its own text.
                output.push_already_escaped($crate::html::Render::render(self).as_str());
            }
        }
    };
}

/// Declares components that are one element with a class and children.
macro_rules! simple {
    ($(
        $(#[$meta:meta])*
        pub struct $name:ident = $tag:literal $class:literal;
    )*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, Default)]
        pub struct $name {
            pub(crate) attrs: $crate::html::Attrs,
            pub(crate) children: $crate::html::Markup,
        }
        impl $name {
            /// Creates it with its content. Text is escaped; pass a tuple for several children.
            pub fn new(content: impl $crate::html::Render) -> Self {
                $name { attrs: $crate::html::Attrs::new(), children: content.render() }
            }
            /// Appends more content.
            pub fn child(mut self, content: impl $crate::html::Render) -> Self {
                content.render_to(&mut self.children.0);
                self
            }
        }
        impl $crate::html::Render for $name {
            fn render_to(&self, out: &mut String) {
                $crate::html::el($tag).class($class).attrs(&self.attrs).child(&self.children).render_to(out);
            }
        }
        $crate::macros::common!($name);
    )*};
}

/// Declares an enum whose variants are the values of a `data-*` attribute. The first variant is the default.
macro_rules! choices {
    ($(
        $(#[$meta:meta])*
        pub enum $name:ident { $(#[$fm:meta])* $first:ident = $ftext:literal $(, $(#[$vm:meta])* $variant:ident = $text:literal)* $(,)? }
    )*) => {$(
        $(#[$meta])*
        #[allow(missing_docs)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(#[$fm])*
            #[default]
            $first,
            $($(#[$vm])* $variant,)*
        }
        impl $name {
            /// The value as written in the markup.
            pub const fn as_str(self) -> &'static str {
                match self { $name::$first => $ftext, $($name::$variant => $text,)* }
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
        impl std::str::FromStr for $name {
            type Err = ();
            fn from_str(s: &str) -> Result<Self, ()> {
                match s { $ftext => Ok($name::$first), $($text => Ok($name::$variant),)* _ => Err(()) }
            }
        }
        impl $crate::html::AttrValue for $name {
            fn attr_value(&self) -> $crate::html::AttrOut<'_> {
                $crate::html::AttrOut::Value(std::borrow::Cow::Borrowed(self.as_str()))
            }
        }
    )*};
}

/// The type a setter accepts for a field of type `$t`: whole numbers are taken as they are, so a bare literal
/// such as `3` works; everything else accepts whatever converts into it.
macro_rules! setter_arg {
    (u8) => { u8 };
    (u16) => { u16 };
    (u32) => { u32 };
    (u64) => { u64 };
    (usize) => { usize };
    (i8) => { i8 };
    (i16) => { i16 };
    (i32) => { i32 };
    (i64) => { i64 };
    (isize) => { isize };
    ($t:ty) => { impl Into<$t> };
}

pub(crate) use {choices, common, component, setter_arg, simple};
