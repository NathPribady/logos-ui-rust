use super::legend::{LegendRamp, SEQUENTIAL_COLORS};
use super::mini_charts::{format_value, Formatter};
use crate::geo::{feature_shape, projected_bounds, GeoFeature, LngLat};
use crate::html::{el, json_str, num, Length, Markup, Render};
use crate::icons::Icon;
use crate::locale::{self, fill, t};
use crate::macros::{choices, component};
use crate::scale::nice_ticks;
use std::sync::Arc;

choices! {
    /// How a map answers scrolling and one-finger drags.
    pub enum MapGestures { Cooperative = "cooperative", Greedy = "greedy" }
}
choices! {
    /// How a marker is drawn.
    pub enum MapMarkerVariant { Pin = "pin", Dot = "dot" }
}

fn point((lng, lat): LngLat) -> String {
    format!("[{},{}]", num(lng), num(lat))
}
fn member(json: &mut String, key: &str, value: Option<String>) {
    if let Some(value) = value {
        json.push_str(&format!(",\"{key}\":{value}"));
    }
}

/// A layer of a map: its settings, each with a setter. Layers are not elements of their own, so they have
/// no `id`, `class` or `attr`.
macro_rules! layer {
    ($(#[$meta:meta])* pub struct $name:ident { $($(#[$fmeta:meta])* $field:ident : $t:ty = $default:expr,)* }) => {
        $(#[$meta])*
        #[derive(Clone, Debug)]
        pub struct $name {
            $($field: $t,)*
        }
        impl Default for $name {
            fn default() -> Self {
                $name { $($field: $default,)* }
            }
        }
    };
}
macro_rules! setter {
    ($(#[$meta:meta])* $name:ident : $t:ty) => {
        $(#[$meta])*
        pub fn $name(mut self, value: impl Into<$t>) -> Self {
            self.$name = value.into();
            self
        }
    };
    ($(#[$meta:meta])* $name:ident ? $t:ty) => {
        $(#[$meta])*
        pub fn $name(mut self, value: impl Into<$t>) -> Self {
            self.$name = Some(value.into());
            self
        }
    };
}

/// A place on a [`Map`]. Each marker is a real button in the tab order; with popup content it opens a
/// popup that takes focus, closes with Escape, and is brought fully into view. For hundreds of places
/// use [`MapPoints`] instead.
#[derive(Clone, Debug)]
pub struct MapMarker {
    position: LngLat,
    label: String,
    popup: Markup,
    color: Option<String>,
    variant: MapMarkerVariant,
    icon: Markup,
    selected: bool,
    id: Option<String>,
}

impl MapMarker {
    /// A marker at a longitude and latitude, with the name of the place. The name is the marker's
    /// accessible name and the popup's heading.
    pub fn new(longitude: f64, latitude: f64, label: impl Into<String>) -> Self {
        MapMarker { position: (longitude, latitude), label: label.into(), popup: Markup::default(), color: None, variant: MapMarkerVariant::Pin, icon: Markup::default(), selected: false, id: None }
    }
    /// Popup content. Without it the marker is a plain button that sends `lg:select`.
    pub fn popup(mut self, content: impl Render) -> Self {
        self.popup = content.render();
        self
    }
    /// Any CSS colour. Defaults to the brand colour.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
    /// `Pin` points at an exact spot; `Dot` is lighter, for many places at once.
    pub fn variant(mut self, variant: MapMarkerVariant) -> Self {
        self.variant = variant;
        self
    }
    /// An icon inside the pin, in place of its dot.
    pub fn icon(mut self, icon: impl Render) -> Self {
        self.icon = icon.render();
        self
    }
    /// Draws the marker as the current one: larger, with a ring.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// An id of your own, reported with `lg:select` when the marker is pressed.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    fn json(&self) -> String {
        let mut json = format!("{{\"p\":{},\"label\":{}", point(self.position), json_str(&self.label));
        member(&mut json, "popup", (!self.popup.is_empty()).then(|| json_str(self.popup.as_str())));
        member(&mut json, "color", self.color.as_deref().map(json_str));
        member(&mut json, "variant", (self.variant != MapMarkerVariant::Pin).then(|| json_str(self.variant.as_str())));
        member(&mut json, "icon", (!self.icon.is_empty()).then(|| json_str(self.icon.as_str())));
        member(&mut json, "selected", self.selected.then(|| "true".to_string()));
        member(&mut json, "id", self.id.as_deref().map(json_str));
        json.push('}');
        json
    }
}

/// One dot of a [`MapPoints`] layer.
#[derive(Clone, Debug)]
pub struct MapPoint {
    position: LngLat,
    label: Option<String>,
    color: Option<String>,
}

impl MapPoint {
    /// A point at a longitude and latitude.
    pub fn new(longitude: f64, latitude: f64) -> Self {
        MapPoint { position: (longitude, latitude), label: None, color: None }
    }
    /// Shown in a tooltip on hover.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Any CSS colour for this point.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

layer! {
    /// Thousands of dots drawn as a few SVG paths, for a [`Map`].
    ///
    /// The dots are not focusable and are hidden from assistive technology, so give the same records as a
    /// list or table next to the map.
    pub struct MapPoints {
        points: Vec<MapPoint> = Vec::new(),
        color: String = "var(--lg-chart-1)".to_string(),
        radius: f64 = 5.0,
        opacity: Option<f64> = None,
        clickable: bool = false,
        /// A name for the layer, so your own script can replace its points: `setLayer(id, points)`.
        id: Option<String> = None,
    }
}

impl MapPoints {
    /// A layer of points.
    pub fn new(points: impl IntoIterator<Item = MapPoint>) -> Self {
        MapPoints { points: points.into_iter().collect(), ..MapPoints::default() }
    }
    setter! {
        /// Colour for points without their own.
        color: String
    }
    setter! {
        /// Dot radius in pixels.
        radius: f64
    }
    setter! {
        /// Lower it when points pile up, so density shows.
        opacity ? f64
    }
    setter! {
        /// Makes the points clickable: a press sends `lg:point` with the point's index and label.
        /// Keyboards cannot reach them, so offer the same records as a list.
        clickable: bool
    }
    setter! {
        /// Names the layer for your own script: `LogosUI.map(element)` gives `setLayer(id, items)`.
        id ? String
    }
    fn json(&self) -> String {
        let items: Vec<String> = self
            .points
            .iter()
            .map(|p| {
                let mut item = format!("[{},{}", num(p.position.0), num(p.position.1));
                if p.label.is_some() || p.color.is_some() {
                    item.push_str(&format!(",{}", p.label.as_deref().map_or("null".to_string(), json_str)));
                }
                if let Some(color) = &p.color {
                    item.push_str(&format!(",{}", json_str(color)));
                }
                item.push(']');
                item
            })
            .collect();
        let mut json = format!("{{\"kind\":\"points\",\"color\":{},\"radius\":{}", json_str(&self.color), num(self.radius));
        member(&mut json, "opacity", self.opacity.map(num));
        member(&mut json, "press", self.clickable.then(|| "true".to_string()));
        member(&mut json, "id", self.id.as_deref().map(json_str));
        json.push_str(&format!(",\"items\":[{}]}}", items.join(",")));
        json
    }
}

/// One circle of a [`MapBubbles`] layer.
#[derive(Clone, Debug)]
pub struct MapBubble {
    position: LngLat,
    value: f64,
    label: Option<String>,
    color: Option<String>,
}

impl MapBubble {
    /// A circle centred on a longitude and latitude; the value sets its area.
    pub fn new(longitude: f64, latitude: f64, value: impl Into<f64>) -> Self {
        MapBubble { position: (longitude, latitude), value: value.into(), label: None, color: None }
    }
    /// Read out for a bubble that can be pressed, and shown on hover.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Any CSS colour for this circle.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

layer! {
    /// Circles sized by a number, for a [`Map`]: events per town, records per province.
    ///
    /// Larger circles are drawn first, so small ones stay on top and reachable. Unless they are `clickable`
    /// they are decoration for assistive technology, so give the same figures as a list or table next to
    /// the map.
    pub struct MapBubbles {
        bubbles: Vec<MapBubble> = Vec::new(),
        max_radius: f64 = 28.0,
        min_radius: f64 = 4.0,
        max: Option<f64> = None,
        color: Option<String> = None,
        show_values: bool = false,
        clickable: bool = false,
        format: Option<Formatter> = None,
        /// A name for the layer, so your own script can replace its circles: `setLayer(id, bubbles)`.
        id: Option<String> = None,
    }
}

impl MapBubbles {
    /// A layer of bubbles.
    pub fn new(bubbles: impl IntoIterator<Item = MapBubble>) -> Self {
        MapBubbles { bubbles: bubbles.into_iter().collect(), ..MapBubbles::default() }
    }
    setter! {
        /// Radius in pixels of the largest value. The others scale by area, which is how people read
        /// circle sizes.
        max_radius: f64
    }
    setter! {
        /// No circle gets smaller than this, so small values stay visible.
        min_radius: f64
    }
    setter! {
        /// The value drawn at `max_radius`. Fix it to keep sizes comparable while the data is filtered;
        /// defaults to the largest value.
        max ? f64
    }
    setter! {
        /// Colour for bubbles without their own.
        color ? String
    }
    setter! {
        /// Prints the value inside bubbles large enough to hold it.
        show_values: bool
    }
    setter! {
        /// Makes every bubble a button: a press sends `lg:bubble` with the bubble's index and label.
        clickable: bool
    }
    /// Formats the value printed in a circle, and read out for a circle without a label.
    pub fn value_format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(Formatter(Arc::new(format)));
        self
    }
    setter! {
        /// Names the layer for your own script: `LogosUI.map(element)` gives `setLayer(id, items)`.
        id ? String
    }
    fn json(&self) -> String {
        let items: Vec<String> = self
            .bubbles
            .iter()
            .map(|b| {
                let mut item = format!("{{\"p\":{},\"v\":{},\"text\":{}", point(b.position), num(b.value), json_str(&format_value(&self.format, b.value)));
                member(&mut item, "label", b.label.as_deref().map(json_str));
                member(&mut item, "color", b.color.as_deref().map(json_str));
                item.push('}');
                item
            })
            .collect();
        let mut json = format!("{{\"kind\":\"bubbles\",\"maxRadius\":{},\"minRadius\":{}", num(self.max_radius), num(self.min_radius));
        member(&mut json, "max", self.max.map(num));
        member(&mut json, "color", self.color.as_deref().map(json_str));
        member(&mut json, "showValues", self.show_values.then(|| "true".to_string()));
        member(&mut json, "press", self.clickable.then(|| "true".to_string()));
        member(&mut json, "id", self.id.as_deref().map(json_str));
        json.push_str(&format!(",\"items\":[{}]}}", items.join(",")));
        json
    }
}

/// One line of a [`MapLines`] layer.
#[derive(Clone, Debug)]
pub struct MapLine {
    path: Vec<LngLat>,
    color: Option<String>,
    dashed: bool,
}

impl MapLine {
    /// A line through places, each a `(longitude, latitude)`.
    pub fn new(path: impl IntoIterator<Item = LngLat>) -> Self {
        MapLine { path: path.into_iter().collect(), color: None, dashed: false }
    }
    /// Any CSS colour for this line.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
    /// Draws the line dashed, for a planned or uncertain route.
    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }
}

layer! {
    /// Routes, borders or connections between places, for a [`Map`]. Decorative for assistive technology:
    /// describe the relationship in text too.
    pub struct MapLines {
        lines: Vec<MapLine> = Vec::new(),
        color: String = "var(--lg-chart-2)".to_string(),
        width: f64 = 2.0,
        curved: bool = false,
        opacity: Option<f64> = None,
        /// A name for the layer, so your own script can replace its lines: `setLayer(id, lines)`.
        id: Option<String> = None,
    }
}

impl MapLines {
    /// A layer of lines.
    pub fn new(lines: impl IntoIterator<Item = MapLine>) -> Self {
        MapLines { lines: lines.into_iter().collect(), ..MapLines::default() }
    }
    setter! {
        /// Colour for lines without their own.
        color: String
    }
    setter! {
        /// Stroke width in pixels.
        width: f64
    }
    setter! {
        /// Bends each segment into an arc: clearer for connections between places than for routes.
        curved: bool
    }
    setter! {
        /// Lower it when lines pile up, so density shows.
        opacity ? f64
    }
    setter! {
        /// Names the layer for your own script: `LogosUI.map(element)` gives `setLayer(id, items)`.
        id ? String
    }
    fn json(&self) -> String {
        let items: Vec<String> = self
            .lines
            .iter()
            .map(|line| {
                let mut item = format!("{{\"path\":[{}]", line.path.iter().map(|p| point(*p)).collect::<Vec<_>>().join(","));
                member(&mut item, "color", line.color.as_deref().map(json_str));
                member(&mut item, "dashed", line.dashed.then(|| "true".to_string()));
                item.push('}');
                item
            })
            .collect();
        let mut json = format!("{{\"kind\":\"lines\",\"color\":{},\"width\":{}", json_str(&self.color), num(self.width));
        member(&mut json, "curved", self.curved.then(|| "true".to_string()));
        member(&mut json, "opacity", self.opacity.map(num));
        member(&mut json, "id", self.id.as_deref().map(json_str));
        json.push_str(&format!(",\"items\":[{}]}}", items.join(",")));
        json
    }
}

/// One shape on a [`Map`], such as a province or a district.
#[derive(Clone, Debug)]
pub struct MapArea {
    rings: Vec<Vec<LngLat>>,
    label: Option<String>,
    color: Option<String>,
}

impl MapArea {
    /// An area from its polygon rings, each a list of `(longitude, latitude)`.
    pub fn new(rings: impl IntoIterator<Item = Vec<LngLat>>) -> Self {
        MapArea { rings: rings.into_iter().collect(), label: None, color: None }
    }
    /// An area from a GeoJSON feature, named by its `name`.
    pub fn from_feature(feature: &GeoFeature) -> Self {
        MapArea { rings: feature.rings.clone(), label: feature.name.clone(), color: None }
    }
    /// Names the area. Shown on hover.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Any CSS colour for its fill.
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

layer! {
    /// Shapes on the map, such as provinces or districts. With [`Map::no_tiles`] they are the map's whole base:
    /// no tiles, no outside requests. Decorative for assistive technology: name the areas in text too.
    pub struct MapAreas {
        areas: Vec<MapArea> = Vec::new(),
        /// Fill for areas without their own colour. Defaults to the page background.
        color: Option<String> = None,
        /// Lower it to let what lies below show through.
        opacity: Option<f64> = None,
        /// A press on an area sends `lg:area` with its index and label.
        clickable: bool = false,
        /// A name for the layer, so your own script can tell its events apart.
        id: Option<String> = None,
        /// Decimal places kept in each coordinate: 4 is about 10 metres, 3 about 100.
        precision: usize = 4,
    }
}

impl MapAreas {
    /// A layer of areas.
    pub fn new(areas: impl IntoIterator<Item = MapArea>) -> Self {
        MapAreas { areas: areas.into_iter().collect(), ..MapAreas::default() }
    }
    /// A layer with one area per GeoJSON feature, each named by its `name`.
    pub fn from_features(features: &[GeoFeature]) -> Self {
        MapAreas::new(features.iter().map(MapArea::from_feature))
    }
    setter! {
        /// Fill for areas without their own colour.
        color ? String
    }
    setter! {
        /// Lower it to let what lies below show through.
        opacity ? f64
    }
    setter! {
        /// A press on an area sends `lg:area` with its index and label.
        clickable: bool
    }
    /// Decimal places kept in each coordinate (4 by default, about 10 metres). Fewer make the page lighter.
    pub fn precision(mut self, places: usize) -> Self {
        self.precision = places;
        self
    }
    setter! {
        /// Names the layer: `lg:area` carries it as `layer`.
        id ? String
    }
    fn json(&self) -> String {
        let k = 10f64.powi(self.precision.min(8) as i32);
        let round = |v: f64| num((v * k).round() / k);
        let items: Vec<String> = self
            .areas
            .iter()
            .map(|a| {
                let rings: Vec<String> = a.rings.iter().map(|ring| format!("[{}]", ring.iter().map(|&(x, y)| format!("{},{}", round(x), round(y))).collect::<Vec<_>>().join(","))).collect();
                let mut item = format!("{{\"r\":[{}]", rings.join(","));
                member(&mut item, "label", a.label.as_deref().map(json_str));
                member(&mut item, "color", a.color.as_deref().map(json_str));
                item.push('}');
                item
            })
            .collect();
        let mut json = "{\"kind\":\"areas\"".to_string();
        member(&mut json, "color", self.color.as_deref().map(json_str));
        member(&mut json, "opacity", self.opacity.map(num));
        member(&mut json, "press", self.clickable.then(|| "true".to_string()));
        member(&mut json, "id", self.id.as_deref().map(json_str));
        json.push_str(&format!(",\"items\":[{}]}}", items.join(",")));
        json
    }
}

component! {
    /// A pannable, zoomable tile map with no map library behind it. Needs the script, which draws it.
    ///
    /// Markers are real buttons, the map is one named, keyboard-operable region, and by default it never
    /// traps the page scroll. Add markers, points, bubbles and lines; they are drawn in the order given.
    /// The view is reported with `lg:view`, a press on the map with `lg:click`, and
    /// `LogosUI.map(element)` gives `flyTo`, `fitBounds`, `getView`, `setMarkers` and `setLayer` to your own script.
    pub struct Map() {
        /// What the map shows, for example "Recorded events in Papua". It names the region for assistive
        /// technology.
        label: String,
        /// Starting zoom level: 1 shows the world, 18 a street.
        zoom: f64 = 4.0,
        /// Furthest out people can zoom.
        min_zoom: f64 = 1.0,
        /// Closest in people can zoom.
        max_zoom: f64 = 18.0,
        /// Height of the map. Defaults to 400 pixels, less on phones.
        height: Option<Length>,
        /// Tile address with `{z}`, `{x}` and `{y}`. Defaults to OpenStreetMap's public tiles, which suit
        /// light use only: point this at your own tile provider in production.
        tile_url: Option<String>,
        /// Credit for the tiles. Required by every tile provider; defaults to OpenStreetMap's, and to none
        /// with `no_tiles`.
        attribution: Markup,
        /// Draws no tiles: a plain background with [`MapAreas`] as the base, and no outside requests.
        no_tiles: bool,
        /// `Cooperative` keeps the page scrollable: zooming needs Ctrl or ⌘ and scroll, or two fingers.
        /// `Greedy` gives every gesture to the map; use it only when the map fills the screen.
        gestures: MapGestures = MapGestures::Cooperative,
        /// Leaves out the zoom and reset buttons.
        no_controls: bool,
        [center: LngLat = (118.0, -2.5)],
        [bounds: Option<(LngLat, LngLat)> = None],
        [layers: Vec<String> = Vec::new()],
    }
}

impl Map {
    /// A map with the name of what it shows.
    pub fn new(label: impl Into<String>) -> Self {
        Map::default().label(label)
    }
    /// Starting centre.
    pub fn center(mut self, longitude: f64, latitude: f64) -> Self {
        self.center = (longitude, latitude);
        self
    }
    /// Fits this area instead of a centre and zoom.
    pub fn bounds(mut self, west: f64, south: f64, east: f64, north: f64) -> Self {
        self.bounds = Some(((west, south), (east, north)));
        self
    }
    /// Adds a marker.
    pub fn marker(mut self, marker: MapMarker) -> Self {
        self.layers.push(format!("{{\"kind\":\"marker\",\"m\":{}}}", marker.json()));
        self
    }
    /// Adds several markers.
    pub fn markers(self, markers: impl IntoIterator<Item = MapMarker>) -> Self {
        markers.into_iter().fold(self, Map::marker)
    }
    /// Adds a layer of points.
    pub fn points(mut self, points: MapPoints) -> Self {
        self.layers.push(points.json());
        self
    }
    /// Adds a layer of bubbles.
    pub fn bubbles(mut self, bubbles: MapBubbles) -> Self {
        self.layers.push(bubbles.json());
        self
    }
    /// Adds a layer of lines.
    pub fn lines(mut self, lines: MapLines) -> Self {
        self.layers.push(lines.json());
        self
    }
    /// Adds a layer of areas, such as provinces or districts. Add it first, so the other layers sit on top.
    pub fn areas(mut self, areas: MapAreas) -> Self {
        self.layers.push(areas.json());
        self
    }
}

impl Render for Map {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let help = crate::ids::next();
        let mut data = format!("{{\"center\":{},\"zoom\":{},\"minZoom\":{},\"maxZoom\":{}", point(self.center), num(self.zoom), num(self.min_zoom), num(self.max_zoom));
        member(&mut data, "bounds", self.bounds.map(|(a, b)| format!("[{},{}]", point(a), point(b))));
        member(&mut data, "tiles", if self.no_tiles { Some("false".to_string()) } else { self.tile_url.as_deref().map(json_str) });
        data.push_str(&format!(",\"layers\":[{}]}}", self.layers.join(",")));
        let control = |label: &str, icon: Icon, disabled: bool| el("button").attr("type", "button").attr("aria-label", label).attr("disabled", disabled).child(icon.size(16));
        el("div")
            .attr("role", "region")
            .attr("aria-roledescription", m.map)
            .attr("aria-label", self.label.as_str())
            .attr("aria-describedby", help.as_str())
            .attr("tabindex", "0")
            .class("lg-map")
            .attr("data-gestures", self.gestures)
            .attr("data-tiles", self.no_tiles.then_some("none"))
            .attrs(&self.attrs)
            .style_opt("height", self.height.as_ref())
            .child(el("div").class("lg-map__tiles").attr("aria-hidden", "true"))
            .child(el("div").class("lg-map__layer").style("transform", "translate3d(0px, 0px, 0)"))
            .child((!self.no_controls).then(|| {
                el("div")
                    .class("lg-map__controls")
                    .attr("data-map-ui", "")
                    .child(control(m.zoom_in, Icon::PLUS, self.zoom >= self.max_zoom))
                    .child(control(m.zoom_out, Icon::MINUS, self.zoom <= self.min_zoom))
                    .child(control(m.reset_view, Icon::ROTATE_CCW, false))
            }))
            .child((!self.no_tiles || !self.attribution.is_empty()).then(|| {
                el("div").class("lg-map__attribution").attr("data-map-ui", "").child(if self.attribution.is_empty() {
                    el("a").attr("href", "https://www.openstreetmap.org/copyright").attr("target", "_blank").attr("rel", "noopener noreferrer").child("© OpenStreetMap").render()
                } else {
                    self.attribution.clone()
                })
            }))
            .child(el("div").class("lg-map__hint").attr("aria-hidden", "true").child(fill(m.map_wheel_hint, &[("key", "Ctrl")])))
            .child(el("p").attr("id", help.as_str()).class("lg-sr-only").child(m.map_keyboard_help))
            // What the script draws from.
            .child(Markup::raw(format!("<script type=\"application/json\">{data}</script>")))
            .render_to(out);
    }
}

component! {
    /// A region map (choropleth) drawn from GeoJSON, with no tiles and no map library.
    ///
    /// Colour runs light to dark on one hue; regions without data are grey, not zero. With the script it
    /// is one tab stop: arrow keys move between neighbouring regions, each name and value is announced,
    /// and hovering shows them. Pair it with a table of the same numbers (see
    /// [`ChartFrame`](super::ChartFrame)).
    pub struct GeoMap() {
        /// What the map shows, for example "Events per regency, 2019–2024".
        label: String,
        /// The regions: see [`parse_geojson`](crate::geo::parse_geojson).
        features: Vec<GeoFeature>,
        /// Boundaries between colour steps, low to high. Defaults to round numbers across the data.
        thresholds: Vec<f64>,
        /// Colours from low to high. Defaults to the one-hue sequential ramp.
        colors: Vec<String>,
        /// Name of the measure, used in the legend and tooltip.
        value_label: Option<String>,
        /// Id of the selected region.
        selected: Option<String>,
        /// Makes regions selectable by click, tap or Enter. A choice sends `lg:select` with the region's
        /// id, or null when the selection is cleared.
        selectable: bool,
        /// Submits the selected region's id with a form under this name.
        name: Option<String>,
        /// Leaves out the colour scale under the map.
        no_legend: bool,
        [values: Vec<(String, f64)> = Vec::new()],
        [tips: Vec<(String, Markup)> = Vec::new()],
        [format: Option<Formatter> = None],
    }
}

impl GeoMap {
    /// A region map with the name of what it shows and its regions.
    pub fn new(label: impl Into<String>, features: impl IntoIterator<Item = GeoFeature>) -> Self {
        GeoMap::default().label(label).features(features)
    }
    /// The number to colour each region by, as `(region id, number)`. Regions without a number are drawn
    /// as "no data".
    pub fn values<I, K, V>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<f64>,
    {
        self.values = values.into_iter().map(|(id, value)| (id.into(), value.into())).filter(|(_, value)| value.is_finite()).collect();
        self
    }
    /// Formats the values wherever they are shown or read out.
    pub fn value_format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(Formatter(Arc::new(format)));
        self
    }
    /// An extra tooltip line for a region.
    pub fn tooltip(mut self, id: impl Into<String>, content: impl Render) -> Self {
        self.tips.push((id.into(), content.render()));
        self
    }
}

impl Render for GeoMap {
    fn render_to(&self, out: &mut String) {
        const W: f64 = 1000.0;
        let m = t();
        let bounds = projected_bounds(&self.features);
        let span = |d: f64| if d == 0.0 || !d.is_finite() { 1.0 } else { d };
        let height = ((W * span(bounds.max_y - bounds.min_y)) / span(bounds.max_x - bounds.min_x)).round().max(1.0);
        let ids: Vec<String> = self.features.iter().enumerate().map(|(i, f)| f.id.clone().unwrap_or_else(|| i.to_string())).collect();
        let value_of = |i: usize| self.values.iter().find(|(id, _)| *id == ids[i]).map(|(_, v)| *v);
        let nums: Vec<f64> = (0..ids.len()).filter_map(value_of).collect();
        let colors: Vec<&str> = if self.colors.is_empty() { SEQUENTIAL_COLORS.to_vec() } else { self.colors.iter().map(String::as_str).collect() };
        // Colour classes: explicit thresholds, or round steps across the data.
        let mut edges: Vec<f64> = Vec::new();
        if !nums.is_empty() {
            let (lo, hi) = (nums.iter().copied().fold(f64::INFINITY, f64::min), nums.iter().copied().fold(f64::NEG_INFINITY, f64::max));
            if let (Some(first), Some(last)) = (self.thresholds.first(), self.thresholds.last()) {
                edges.push(lo.min(*first));
                edges.extend(&self.thresholds);
                edges.push(hi.max(*last));
            } else {
                edges = nice_ticks(lo, hi, colors.len().min(5));
                while edges.len() - 1 > colors.len() {
                    let last = edges.len() - 1;
                    edges = edges.iter().enumerate().filter(|(i, _)| i % 2 == 0 || *i == last).map(|(_, v)| *v).collect();
                }
            }
        }
        let classes = edges.len().saturating_sub(1).max(1);
        let palette: Vec<&str> = (0..classes)
            .map(|i| {
                let at = if classes == 1 { colors.len().saturating_sub(2) } else { ((i as f64 / (classes - 1) as f64) * (colors.len() - 1) as f64).round() as usize };
                colors.get(at).copied().unwrap_or("currentColor")
            })
            .collect();
        let fill_of = |v: f64| {
            let mut c = 0;
            while c < classes - 1 && v >= edges[c + 1] {
                c += 1;
            }
            palette[c]
        };
        let shapes: Vec<(String, f64, f64)> = self.features.iter().map(|f| feature_shape(f, bounds, W, height, 2.0)).collect();
        let selected = self.selected.as_ref().and_then(|id| ids.iter().position(|other| other == id));
        let svg = el("svg")
            .attr("viewBox", format!("0 0 {} {}", num(W), num(height)))
            .attr("aria-hidden", "true")
            .attr("focusable", "false")
            .children(shapes.iter().enumerate().map(|(i, (d, cx, cy))| {
                let value = value_of(i);
                el("path")
                    .class("lg-geo__region")
                    .attr("d", d.as_str())
                    .flag("data-nodata", value.is_none())
                    .style_opt("fill", value.map(fill_of))
                    .attr("data-lg-id", ids[i].as_str())
                    .attr("data-lg-name", self.features[i].name.as_deref().unwrap_or(&ids[i]))
                    .attr("data-lg-text", value.map(|v| format_value(&self.format, v)))
                    .attr("data-lg-c", format!("{},{}", num(*cx), num(*cy)))
                    .attr("data-lg-tip", self.tips.iter().find(|(id, _)| *id == ids[i]).map(|(_, tip)| tip.as_str()))
            }))
            .child(selected.map(|i| el("path").class("lg-geo__outline").attr("data-kind", "selected").attr("d", shapes[i].0.as_str())));
        let legend = (!self.no_legend && !nums.is_empty()).then(|| {
            let mut ramp = LegendRamp::new(edges.iter().map(|v| locale::current().number_compact(*v))).colors(palette.iter().map(|c| c.to_string()));
            if let Some(label) = &self.value_label {
                ramp = ramp.title(label.as_str());
            }
            if nums.len() < ids.len() {
                ramp = ramp.no_data(m.no_data);
            }
            ramp
        });
        el("div")
            .class("lg-geo")
            .flag("data-interactive", self.selectable)
            .attr("data-lg-value-label", self.value_label.as_deref())
            .attr("data-lg-selected", self.selected.as_deref())
            .attrs(&self.attrs)
            .child(
                el("div")
                    .class("lg-geo__plot")
                    .attr("role", "group")
                    .attr("aria-label", format!("{}. {}", self.label, m.map_region_help))
                    .attr("tabindex", "0")
                    .child(svg)
                    .child(el("span").attr("role", "status").class("lg-sr-only")),
            )
            .child(legend)
            .child(self.name.as_deref().map(|name| el("input").attr("type", "hidden").attr("name", name).attr("value", self.selected.as_deref().unwrap_or("")).attr("data-lg-form", true)))
            .render_to(out);
    }
}
