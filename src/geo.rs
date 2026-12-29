//! Web-Mercator helpers and a small GeoJSON reader, shared by the tile map and the region map.
//! Positions are `(longitude, latitude)`, in the order GeoJSON uses.

use crate::html::fixed;

/// A position as `(longitude, latitude)`.
pub type LngLat = (f64, f64);

/// Width and height of a map tile, in pixels.
#[doc(hidden)]
pub const TILE_SIZE: f64 = 256.0;
const MAX_LAT: f64 = 85.0511;

/// Longitude and latitude to world pixel coordinates at a zoom level.
#[doc(hidden)]
pub fn project((lng, lat): LngLat, zoom: f64) -> (f64, f64) {
    let scale = TILE_SIZE * 2f64.powf(zoom);
    let sin = (lat.clamp(-MAX_LAT, MAX_LAT) * std::f64::consts::PI / 180.0).sin();
    (((lng + 180.0) / 360.0) * scale, (0.5 - ((1.0 + sin) / (1.0 - sin)).ln() / (4.0 * std::f64::consts::PI)) * scale)
}

/// World pixel coordinates to longitude and latitude.
#[doc(hidden)]
pub fn unproject((x, y): (f64, f64), zoom: f64) -> LngLat {
    let scale = TILE_SIZE * 2f64.powf(zoom);
    let n = std::f64::consts::PI - (2.0 * std::f64::consts::PI * y) / scale;
    ((x / scale) * 360.0 - 180.0, (180.0 / std::f64::consts::PI) * (0.5 * (n.exp() - (-n).exp())).atan())
}

/// One region: an id, a name and the rings of its polygons.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeoFeature {
    /// The feature's id: its `id`, or `properties.id`.
    pub id: Option<String>,
    /// The region's display name: `properties.name`.
    pub name: Option<String>,
    /// The other text and number properties, by name.
    pub properties: Vec<(String, String)>,
    /// Every polygon ring, each a list of `(longitude, latitude)`.
    pub rings: Vec<Vec<LngLat>>,
}

impl GeoFeature {
    /// A region with an id, a name and no shape yet.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        GeoFeature { id: Some(id.into()), name: Some(name.into()), ..GeoFeature::default() }
    }
    /// Adds a polygon ring.
    pub fn ring(mut self, ring: impl IntoIterator<Item = LngLat>) -> Self {
        self.rings.push(ring.into_iter().collect());
        self
    }
    /// A property by name.
    pub fn property(&self, name: &str) -> Option<&str> {
        self.properties.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

/// Why GeoJSON text could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeoError {
    /// What went wrong.
    pub message: &'static str,
    /// Byte offset in the text.
    pub at: usize,
}

impl std::fmt::Display for GeoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at byte {}", self.message, self.at)
    }
}

impl std::error::Error for GeoError {}

/// A JSON value, as far as GeoJSON needs it.
#[derive(Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(members) => members.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn list(&self) -> &[Json] {
        match self {
            Json::List(items) => items,
            _ => &[],
        }
    }
    fn text(&self) -> Option<String> {
        match self {
            Json::Text(s) => Some(s.clone()),
            Json::Number(n) => Some(crate::html::num(*n)),
            Json::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    depth: usize,
}

impl Reader<'_> {
    fn fail<T>(&self, message: &'static str) -> Result<T, GeoError> {
        Err(GeoError { message, at: self.at })
    }
    fn space(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.at += 1;
        }
    }
    fn expect(&mut self, byte: u8, message: &'static str) -> Result<(), GeoError> {
        self.space();
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            Ok(())
        } else {
            self.fail(message)
        }
    }
    fn word(&mut self, word: &str, value: Json) -> Result<Json, GeoError> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(value)
        } else {
            self.fail("unexpected text")
        }
    }
    fn value(&mut self) -> Result<Json, GeoError> {
        self.space();
        match self.bytes.get(self.at) {
            None => self.fail("unexpected end"),
            Some(b'{') => self.nested(|r| {
                let mut members = Vec::new();
                loop {
                    r.space();
                    if r.bytes.get(r.at) == Some(&b'}') {
                        r.at += 1;
                        return Ok(Json::Object(members));
                    }
                    if !members.is_empty() {
                        r.expect(b',', "expected a comma")?;
                        r.space();
                    }
                    let key = r.string()?;
                    r.expect(b':', "expected a colon")?;
                    members.push((key, r.value()?));
                }
            }),
            Some(b'[') => self.nested(|r| {
                let mut items = Vec::new();
                loop {
                    r.space();
                    if r.bytes.get(r.at) == Some(&b']') {
                        r.at += 1;
                        return Ok(Json::List(items));
                    }
                    if !items.is_empty() {
                        r.expect(b',', "expected a comma")?;
                    }
                    items.push(r.value()?);
                }
            }),
            Some(b'"') => self.string().map(Json::Text),
            Some(b't') => self.word("true", Json::Bool(true)),
            Some(b'f') => self.word("false", Json::Bool(false)),
            Some(b'n') => self.word("null", Json::Null),
            Some(_) => {
                let start = self.at;
                while matches!(self.bytes.get(self.at), Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')) {
                    self.at += 1;
                }
                match std::str::from_utf8(&self.bytes[start..self.at]).ok().and_then(|s| s.parse().ok()) {
                    Some(n) => Ok(Json::Number(n)),
                    None => self.fail("expected a value"),
                }
            }
        }
    }
    /// Reads an object or array, refusing text nested deeply enough to exhaust the stack.
    fn nested(&mut self, read: impl FnOnce(&mut Self) -> Result<Json, GeoError>) -> Result<Json, GeoError> {
        if self.depth >= 64 {
            return self.fail("nested too deeply");
        }
        self.at += 1;
        self.depth += 1;
        let value = read(self);
        self.depth -= 1;
        value
    }
    fn string(&mut self) -> Result<String, GeoError> {
        if self.bytes.get(self.at) != Some(&b'"') {
            return self.fail("expected a string");
        }
        self.at += 1;
        let mut out = Vec::new();
        loop {
            match self.bytes.get(self.at) {
                None => return self.fail("unterminated string"),
                Some(b'"') => {
                    self.at += 1;
                    return String::from_utf8(out).or_else(|_| self.fail("invalid text"));
                }
                Some(b'\\') => {
                    self.at += 1;
                    let escaped = match self.bytes.get(self.at) {
                        Some(b'n') => '\n',
                        Some(b't') => '\t',
                        Some(b'r') => '\r',
                        Some(b'b') => '\u{8}',
                        Some(b'f') => '\u{c}',
                        Some(b'u') => {
                            let hex = |r: &Self, at: usize| r.bytes.get(at..at + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok());
                            let Some(mut code) = hex(self, self.at + 1) else {
                                return self.fail("invalid escape");
                            };
                            self.at += 4;
                            // Characters beyond the basic plane are written as two escapes.
                            if (0xD800..0xDC00).contains(&code) && self.bytes.get(self.at + 1..self.at + 3) == Some(b"\\u") {
                                if let Some(low) = hex(self, self.at + 3).filter(|low| (0xDC00..0xE000).contains(low)) {
                                    code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
                                    self.at += 6;
                                }
                            }
                            char::from_u32(code).unwrap_or('\u{fffd}')
                        }
                        Some(&other) => other as char,
                        None => return self.fail("unterminated string"),
                    };
                    self.at += 1;
                    out.extend_from_slice(escaped.encode_utf8(&mut [0; 4]).as_bytes());
                }
                Some(&byte) => {
                    out.push(byte);
                    self.at += 1;
                }
            }
        }
    }
}

fn rings_of(geometry: &Json, out: &mut Vec<Vec<LngLat>>) {
    let ring = |ring: &Json| -> Vec<LngLat> {
        ring.list()
            .iter()
            .filter_map(|point| match point.list() {
                [Json::Number(lng), Json::Number(lat), ..] => Some((*lng, *lat)),
                _ => None,
            })
            .collect()
    };
    match geometry.get("type") {
        Some(Json::Text(kind)) if kind == "Polygon" => out.extend(geometry.get("coordinates").map_or(&[][..], Json::list).iter().map(ring)),
        Some(Json::Text(kind)) if kind == "MultiPolygon" => {
            for polygon in geometry.get("coordinates").map_or(&[][..], Json::list) {
                out.extend(polygon.list().iter().map(ring));
            }
        }
        Some(Json::Text(kind)) if kind == "GeometryCollection" => {
            for part in geometry.get("geometries").map_or(&[][..], Json::list) {
                rings_of(part, out);
            }
        }
        _ => {}
    }
}

/// Reads the regions of GeoJSON text: a `FeatureCollection`, a list of features, or a single feature.
/// Polygons and multi-polygons are kept; other geometry is skipped.
pub fn parse_geojson(text: &str) -> Result<Vec<GeoFeature>, GeoError> {
    let mut reader = Reader { bytes: text.as_bytes(), at: 0, depth: 0 };
    let root = reader.value()?;
    reader.space();
    if reader.at != reader.bytes.len() {
        return reader.fail("unexpected text after the data");
    }
    let features = match &root {
        Json::List(items) => &items[..],
        _ => match root.get("features") {
            Some(Json::List(items)) => &items[..],
            _ => std::slice::from_ref(&root),
        },
    };
    Ok(features
        .iter()
        .map(|feature| {
            let properties = feature.get("properties");
            let own = |key: &str| properties.and_then(|p| p.get(key)).and_then(Json::text);
            let mut out = GeoFeature { id: feature.get("id").and_then(Json::text).or_else(|| own("id")), name: own("name"), ..GeoFeature::default() };
            if let Some(Json::Object(members)) = properties {
                out.properties = members.iter().filter_map(|(key, value)| value.text().map(|text| (key.clone(), text))).collect();
            }
            if let Some(geometry) = feature.get("geometry") {
                rings_of(geometry, &mut out.rings);
            }
            out
        })
        .collect())
}

/// The box around features once they are projected to a flat plane (Mercator at zoom 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bounds {
    pub(crate) min_x: f64,
    pub(crate) min_y: f64,
    pub(crate) max_x: f64,
    pub(crate) max_y: f64,
}

pub(crate) fn projected_bounds(features: &[GeoFeature]) -> Bounds {
    let mut b = Bounds { min_x: f64::INFINITY, min_y: f64::INFINITY, max_x: f64::NEG_INFINITY, max_y: f64::NEG_INFINITY };
    for point in features.iter().flat_map(|f| f.rings.iter().flatten()) {
        let (x, y) = project(*point, 0.0);
        b.min_x = b.min_x.min(x);
        b.max_x = b.max_x.max(x);
        b.min_y = b.min_y.min(y);
        b.max_y = b.max_y.max(y);
    }
    b
}

/// SVG path data for a feature fitted into a box, and the centre of the feature's own bounding box.
pub(crate) fn feature_shape(feature: &GeoFeature, bounds: Bounds, width: f64, height: f64, padding: f64) -> (String, f64, f64) {
    let span = |d: f64| if d == 0.0 || !d.is_finite() { 1.0 } else { d };
    let (w, h) = (span(bounds.max_x - bounds.min_x), span(bounds.max_y - bounds.min_y));
    let k = ((width - padding * 2.0) / w).min((height - padding * 2.0) / h);
    let (ox, oy) = ((width - w * k) / 2.0, (height - h * k) / 2.0);
    let mut d = String::new();
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for ring in &feature.rings {
        for (i, point) in ring.iter().enumerate() {
            let (px, py) = project(*point, 0.0);
            let (x, y) = (ox + (px - bounds.min_x) * k, oy + (py - bounds.min_y) * k);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
            d.push(if i > 0 { 'L' } else { 'M' });
            d.push_str(&fixed(x, 1));
            d.push(' ');
            d.push_str(&fixed(y, 1));
        }
        d.push('Z');
    }
    (d, (x0 + x1) / 2.0, (y0 + y1) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_round_trips() {
        let (x, y) = project((106.8, -6.2), 5.0);
        let (lng, lat) = unproject((x, y), 5.0);
        assert!((lng - 106.8).abs() < 1e-9 && (lat + 6.2).abs() < 1e-9);
        assert_eq!(project((0.0, 0.0), 0.0), (128.0, 128.0));
    }

    #[test]
    fn geojson_is_read() {
        let text = r#"{"type":"FeatureCollection","features":[
            {"type":"Feature","id":360,"properties":{"name":"Indonesia","pop":270.5,"note":"a \"b\" é"},
             "geometry":{"type":"Polygon","coordinates":[[[95,5],[141,5],[141,-11],[95,5]]]}},
            {"type":"Feature","properties":{"id":"x","name":"Two"},
             "geometry":{"type":"MultiPolygon","coordinates":[[[[0,0],[1,0],[1,1]]],[[[2,2],[3,2],[3,3]]]]}},
            {"type":"Feature","properties":null,"geometry":null}]}"#;
        let features = parse_geojson(text).unwrap();
        assert_eq!(features.len(), 3);
        assert_eq!(features[0].id.as_deref(), Some("360"));
        assert_eq!(features[0].name.as_deref(), Some("Indonesia"));
        assert_eq!(features[0].property("pop"), Some("270.5"));
        assert_eq!(features[0].property("note"), Some("a \"b\" é"));
        assert_eq!(features[0].rings, vec![vec![(95.0, 5.0), (141.0, 5.0), (141.0, -11.0), (95.0, 5.0)]]);
        assert_eq!(features[1].id.as_deref(), Some("x"));
        assert_eq!(features[1].rings.len(), 2);
        assert!(features[2].rings.is_empty());
        assert_eq!(parse_geojson("[{\"geometry\":null}]").unwrap().len(), 1);
    }

    #[test]
    fn broken_geojson_is_refused() {
        assert!(parse_geojson("{\"features\":[").is_err());
        assert!(parse_geojson("{} extra").is_err());
        assert!(parse_geojson(&"[".repeat(100_000)).is_err());
    }
}
