//! Sample data for the examples. Every record, name and number here is invented
//! for illustration; none of it describes a real collection.

#![allow(dead_code)]

pub struct Place {
    pub name: &'static str,
    /// Longitude, then latitude.
    pub position: (f64, f64),
}

pub const PLACES: &[Place] = &[
    Place { name: "Jakarta", position: (106.8456, -6.2088) },
    Place { name: "Bandung", position: (107.6191, -6.9175) },
    Place { name: "Yogyakarta", position: (110.3695, -7.7956) },
    Place { name: "Surabaya", position: (112.7521, -7.2575) },
    Place { name: "Semarang", position: (110.4203, -6.9932) },
    Place { name: "Medan", position: (98.6722, 3.5952) },
    Place { name: "Padang", position: (100.3543, -0.9471) },
    Place { name: "Palembang", position: (104.7458, -2.9761) },
    Place { name: "Pontianak", position: (109.3425, -0.0263) },
    Place { name: "Makassar", position: (119.4327, -5.1477) },
    Place { name: "Manado", position: (124.8421, 1.4748) },
    Place { name: "Denpasar", position: (115.2126, -8.6705) },
    Place { name: "Kupang", position: (123.6075, -10.1772) },
    Place { name: "Ambon", position: (128.1814, -3.6954) },
    Place { name: "Jayapura", position: (140.7181, -2.5916) },
    Place { name: "Banda Aceh", position: (95.3238, 5.5483) },
];

pub struct Record {
    pub id: &'static str,
    pub title: &'static str,
    pub kind: &'static str,
    pub year: i32,
    pub place: &'static str,
    pub creator: &'static str,
    pub pages: u32,
    pub access: &'static str,
    pub excerpt: &'static str,
}

pub const RECORDS: &[Record] = &[
    Record {
        id: "r01",
        title: "Minutes of the teachers' union congress",
        kind: "Document",
        year: 1952,
        place: "Yogyakarta",
        creator: "Congress secretariat",
        pages: 48,
        access: "Open",
        excerpt: "The congress opened with a report on village schools and the shortage of trained teachers outside Java.",
    },
    Record {
        id: "r02",
        title: "Harbour workers at the east quay",
        kind: "Photograph",
        year: 1954,
        place: "Surabaya",
        creator: "Unknown photographer",
        pages: 1,
        access: "Open",
        excerpt: "A group of harbour workers stands beside stacked sacks of sugar; a ship's funnel is visible behind them.",
    },
    Record {
        id: "r03",
        title: "Reading rooms for every village",
        kind: "Book",
        year: 1956,
        place: "Jakarta",
        creator: "S. Wiryono",
        pages: 132,
        access: "Members",
        excerpt: "A handbook on setting up reading rooms, with sample catalogues and advice on lending books to new readers.",
    },
    Record {
        id: "r04",
        title: "Market women's cooperative, annual report",
        kind: "Document",
        year: 1957,
        place: "Semarang",
        creator: "Cooperative board",
        pages: 24,
        access: "Open",
        excerpt: "Membership grew to four hundred traders; the cooperative opened a second rice store near the market.",
    },
    Record {
        id: "r05",
        title: "Interview with a batik workshop owner",
        kind: "Recording",
        year: 1961,
        place: "Yogyakarta",
        creator: "Oral history team",
        pages: 1,
        access: "Members",
        excerpt: "She describes learning wax-resist dyeing from her mother and the workshop's first export order.",
    },
    Record {
        id: "r06",
        title: "The Morning Star, harvest edition",
        kind: "Newspaper",
        year: 1961,
        place: "Medan",
        creator: "Editorial board",
        pages: 8,
        access: "Open",
        excerpt: "Front-page reports on the tobacco harvest and a strike vote at two plantation estates.",
    },
    Record {
        id: "r07",
        title: "Songs from the rice fields",
        kind: "Recording",
        year: 1963,
        place: "Bandung",
        creator: "Village choir",
        pages: 1,
        access: "Open",
        excerpt: "Twelve planting and harvest songs recorded in one afternoon, with spoken introductions.",
    },
    Record {
        id: "r08",
        title: "Literacy class at the fishing village",
        kind: "Photograph",
        year: 1963,
        place: "Makassar",
        creator: "R. Daeng",
        pages: 1,
        access: "Open",
        excerpt: "Adults sit on woven mats facing a blackboard; the lesson shows the letters of the village's name.",
    },
    Record {
        id: "r09",
        title: "A short history of the printers' guild",
        kind: "Book",
        year: 1964,
        place: "Jakarta",
        creator: "M. Harahap",
        pages: 210,
        access: "Members",
        excerpt: "From hand-set type to rotary presses: how the guild trained apprentices and negotiated working hours.",
    },
    Record {
        id: "r10",
        title: "Letters from the highlands",
        kind: "Document",
        year: 1965,
        place: "Jayapura",
        creator: "Mission school teacher",
        pages: 36,
        access: "Members",
        excerpt: "Letters describing the walk between valley schools, the price of salt, and a new airstrip.",
    },
    Record {
        id: "r11",
        title: "Students' wall newspaper",
        kind: "Newspaper",
        year: 1966,
        place: "Bandung",
        creator: "Student press club",
        pages: 4,
        access: "Open",
        excerpt: "Hand-lettered sheets posted outside the lecture hall, with cartoons and a timetable of meetings.",
    },
    Record {
        id: "r12",
        title: "Weavers of the eastern islands",
        kind: "Photograph",
        year: 1971,
        place: "Kupang",
        creator: "A. Nalle",
        pages: 1,
        access: "Open",
        excerpt: "Three weavers work at backstrap looms under a lontar-palm roof; finished cloths hang behind them.",
    },
    Record {
        id: "r13",
        title: "Harbour census and price lists",
        kind: "Document",
        year: 1974,
        place: "Ambon",
        creator: "Harbour office",
        pages: 64,
        access: "Open",
        excerpt: "Monthly tables of ships, cargo and the market price of cloves, nutmeg and dried fish.",
    },
    Record {
        id: "r14",
        title: "Notes on a river journey",
        kind: "Book",
        year: 1978,
        place: "Pontianak",
        creator: "L. Tan",
        pages: 96,
        access: "Open",
        excerpt: "A travel diary of six weeks upriver, with sketches of longhouses and notes on river trade.",
    },
    Record {
        id: "r15",
        title: "Women's radio hour, episode 12",
        kind: "Recording",
        year: 1983,
        place: "Padang",
        creator: "Community radio",
        pages: 1,
        access: "Members",
        excerpt: "A discussion of school fees and a recipe segment, followed by listeners' letters.",
    },
    Record {
        id: "r16",
        title: "Neighbourhood bulletin",
        kind: "Newspaper",
        year: 1991,
        place: "Denpasar",
        creator: "Neighbourhood council",
        pages: 6,
        access: "Open",
        excerpt: "Announcements for the temple festival, a new clinic schedule, and a report on the waste bank.",
    },
];

pub const RECORD_TYPES: &[&str] = &["Book", "Document", "Newspaper", "Photograph", "Recording"];

pub fn place_of(name: &str) -> &'static Place {
    PLACES.iter().find(|p| p.name == name).expect("a sample place")
}

/// Records per year, 1950–1994: (year, records, photographs).
pub const YEARS: &[(i32, f64, f64)] = &[
    (1950, 41.0, 25.0),
    (1951, 47.0, 27.0),
    (1952, 51.0, 28.0),
    (1953, 53.0, 23.0),
    (1954, 56.0, 24.0),
    (1955, 44.0, 25.0),
    (1956, 48.0, 19.0),
    (1957, 54.0, 20.0),
    (1958, 60.0, 20.0),
    (1959, 65.0, 14.0),
    (1960, 53.0, 14.0),
    (1961, 53.0, 15.0),
    (1962, 50.0, 9.0),
    (1963, 45.0, 10.0),
    (1964, 40.0, 12.0),
    (1965, 21.0, 7.0),
    (1966, 19.0, 9.0),
    (1967, 20.0, 11.0),
    (1968, 24.0, 8.0),
    (1969, 30.0, 11.0),
    (1970, 21.0, 14.0),
    (1971, 27.0, 12.0),
    (1972, 31.0, 15.0),
    (1973, 34.0, 19.0),
    (1974, 36.0, 17.0),
    (1975, 24.0, 21.0),
    (1976, 29.0, 24.0),
    (1977, 36.0, 22.0),
    (1978, 45.0, 25.0),
    (1979, 55.0, 28.0),
    (1980, 50.0, 25.0),
    (1981, 59.0, 27.0),
    (1982, 65.0, 29.0),
    (1983, 67.0, 25.0),
    (1984, 66.0, 26.0),
    (1985, 49.0, 27.0),
    (1986, 46.0, 21.0),
    (1987, 44.0, 22.0),
    (1988, 43.0, 22.0),
    (1989, 44.0, 16.0),
    (1990, 32.0, 17.0),
    (1991, 35.0, 17.0),
    (1992, 37.0, 11.0),
    (1993, 37.0, 12.0),
    (1994, 35.0, 13.0),
];

/// Records per five-year period, by type: (period, documents, photographs, recordings).
pub const PERIODS: &[(&str, f64, f64, f64)] = &[
    ("1950–54", 120.0, 42.0, 0.0),
    ("1955–59", 164.0, 78.0, 6.0),
    ("1960–64", 210.0, 131.0, 28.0),
    ("1965–69", 142.0, 97.0, 31.0),
    ("1970–74", 118.0, 104.0, 44.0),
    ("1975–79", 96.0, 122.0, 58.0),
    ("1980–84", 88.0, 140.0, 71.0),
    ("1985–89", 74.0, 156.0, 90.0),
];

const HUES: [u32; 6] = [338, 262, 32, 190, 222, 84];

/// Percent-encodes text the way browsers' `encodeURIComponent` does.
pub fn encode_uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The proportions of a generated cover.
#[derive(Clone, Copy, PartialEq)]
pub enum CoverRatio {
    Cover,
    Wide,
    Square,
}

/// A generated cover: a flat colour block with the title, as an inline SVG image. No external requests.
pub fn cover(title: &str, index: usize, ratio: CoverRatio) -> String {
    let (w, h) = match ratio {
        CoverRatio::Cover => (240, 360),
        CoverRatio::Wide => (480, 270),
        CoverRatio::Square => (320, 320),
    };
    let hue = HUES[index % HUES.len()];
    let limit = if ratio == CoverRatio::Wide { 26 } else { 13 };
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in title.split(' ') {
        let joined = format!("{line} {word}");
        if joined.trim().encode_utf16().count() > limit {
            lines.push(line.trim().to_string());
            line = word.to_string();
        } else {
            line = joined;
        }
    }
    lines.push(line.trim().to_string());
    let text: String = lines
        .iter()
        .take(5)
        .enumerate()
        .map(|(i, l)| format!("<text x=\"20\" y=\"{}\" font-family=\"Inter,system-ui,sans-serif\" font-size=\"20\" font-weight=\"700\" fill=\"hsl({hue} 45% 18%)\">{}</text>", 48 + i * 26, l.replace('&', "&amp;").replace('<', "&lt;")))
        .collect();
    let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\"><rect width=\"{w}\" height=\"{h}\" fill=\"hsl({hue} 60% 88%)\"/><rect y=\"{}\" width=\"{w}\" height=\"12\" fill=\"hsl({hue} 55% 42%)\"/>{text}</svg>", h - 12);
    format!("data:image/svg+xml;utf8,{}", encode_uri_component(&svg))
}

/// A generated "photograph": soft bands of colour, for galleries and carousels.
pub fn picture(index: usize, w: u32, h: u32) -> String {
    let hue = HUES[index % HUES.len()];
    let (wf, hf) = (f64::from(w), f64::from(h));
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\"><rect width=\"{w}\" height=\"{h}\" fill=\"hsl({hue} 45% 82%)\"/><circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"hsl({hue} 70% 94%)\"/><path d=\"M0 {} Q {} {} {} {} T {w} {} V {h} H0Z\" fill=\"hsl({hue} 40% 62%)\"/><path d=\"M0 {} Q {} {} {} {} T {w} {} V {h} H0Z\" fill=\"hsl({hue} 42% 44%)\"/></svg>",
        wf * (0.25 + (index % 3) as f64 * 0.2),
        hf * 0.3,
        hf * 0.14,
        hf * 0.62,
        wf * 0.3,
        hf * (0.42 + (index % 4) as f64 * 0.04),
        wf * 0.55,
        hf * 0.6,
        hf * 0.5,
        hf * 0.78,
        wf * 0.4,
        hf * 0.66,
        wf * 0.7,
        hf * 0.8,
        hf * 0.74,
    );
    format!("data:image/svg+xml;utf8,{}", encode_uri_component(&svg))
}

/// Base64, for data: addresses.
pub fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = u32::from(chunk[0]) << 16 | u32::from(*chunk.get(1).unwrap_or(&0)) << 8 | u32::from(*chunk.get(2).unwrap_or(&0));
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            out.push(if i <= chunk.len() { TABLE[(n >> shift & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// The sample records as JSON, for the page scripts that filter them in the browser.
pub fn records_json() -> logosid_ui::Markup {
    use logosid_ui::html::json_str;
    let rows: Vec<String> = RECORDS
        .iter()
        .map(|r| {
            let at = place_of(r.place).position;
            format!(
                "{{\"id\":{},\"title\":{},\"type\":{},\"year\":{},\"place\":{},\"creator\":{},\"excerpt\":{},\"position\":[{},{}]}}",
                json_str(r.id),
                json_str(r.title),
                json_str(r.kind),
                r.year,
                json_str(r.place),
                json_str(r.creator),
                json_str(r.excerpt),
                at.0,
                at.1
            )
        })
        .collect();
    logosid_ui::raw(format!("<script type=\"application/json\" data-docs-records>[{}]</script>", rows.join(",")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_images_match_the_react_docs() {
        let reference = include_str!("sample_ref.json");
        let expect = |text: String| assert!(reference.contains(&format!("\"{text}\"")), "not in the reference: {text}");
        expect(cover("Reading rooms for every village", 2, CoverRatio::Cover));
        expect(cover("A & B <c>", 0, CoverRatio::Wide));
        expect(cover("x", 7, CoverRatio::Square));
        expect(picture(2, 640, 360));
        expect(picture(0, 640, 480));
        expect(picture(5, 320, 320));
        expect(picture(7, 1200, 800));
    }
}
