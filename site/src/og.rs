//! Share images: the 1200 × 630 picture shown with a link in chats and social media, the same design on
//! every Logos ID site (feature `og`).
//!
//! The left side shows the document (its cover, a drawn front page, or a few covers for a collection);
//! the right side the site's name, a short line and the page's title. The site draws a page's picture once,
//! keeps it in storage under [`Card::fingerprint`] and at the edge, and serves it at `/og/<path>.jpg`.

use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use image::{imageops, Rgb, RgbImage};

/// The picture's width and height in pixels.
pub const W: u32 = 1200;
pub const H: u32 = 630;

static SERIF: &[u8] = include_bytes!("../assets/og/serif-600.ttf");
static SANS: &[u8] = include_bytes!("../assets/og/sans-500.ttf");
static SANS_BOLD: &[u8] = include_bytes!("../assets/og/sans-700.ttf");
static LOGO: &[u8] = include_bytes!("../assets/brand/icon-180.png");

const INK: [u8; 3] = [0x18, 0x18, 0x1b];
const MUTED: [u8; 3] = [0x4b, 0x55, 0x63];
const PINK: [u8; 3] = [0xed, 0x16, 0x6b];
const TEAL: [u8; 3] = [0x0e, 0x6f, 0x80];
const PANEL: [u8; 3] = [0xfc, 0xe8, 0xf0];
const PAPER: [u8; 3] = [0xfb, 0xf8, 0xf1];

/// What the left side shows. Covers are the site's own storage keys; the site loads their bytes.
#[derive(Clone, Debug)]
pub enum Art {
    /// The Logos ID logo.
    None,
    /// One cover or scan.
    Cover(String),
    /// Up to three covers, fanned out.
    Covers(Vec<String>),
    /// A drawn front page, for a document without a picture.
    Paper { name: String, date: String },
}

/// One picture: the site, a small line, the title and what the left side shows.
#[derive(Clone, Debug)]
pub struct Card {
    /// The site's name, for example `Ensiklopedia Gerwani`.
    pub site: &'static str,
    /// Its host, for example `gerwani.logosid.app`.
    pub host: &'static str,
    /// Small line above the title, for example "Majalah · 1960".
    pub kicker: String,
    pub title: String,
    pub art: Art,
}

impl Card {
    /// The storage keys whose bytes [`render`] needs, in order.
    pub fn keys(&self) -> Vec<String> {
        match &self.art {
            Art::Cover(k) => vec![k.clone()],
            Art::Covers(ks) => ks.clone(),
            _ => Vec::new(),
        }
    }

    /// A short fingerprint of everything drawn, so a changed title or cover makes a new picture.
    pub fn fingerprint(&self) -> String {
        use sha2::{Digest, Sha256};
        let d = Sha256::digest(format!("v2|{}|{}|{}|{:?}", self.host, self.kicker, self.title, self.art).as_bytes());
        d.iter().take(10).map(|b| format!("{b:02x}")).collect()
    }
}

/// Draws the card as a JPEG. `images` are the bytes for `card.keys()`; a missing or unreadable
/// image is left out.
pub fn render(card: &Card, images: &[Option<Vec<u8>>]) -> Vec<u8> {
    let mut img = RgbImage::from_pixel(W, H, Rgb([255, 255, 255]));
    fill(&mut img, 0, 0, 480, H as i32, PANEL);
    fill(&mut img, 0, H as i32 - 12, W as i32, 12, PINK);

    let decoded: Vec<RgbImage> = images.iter().flatten().filter_map(|b| image::load_from_memory(b).ok()).map(|i| i.to_rgb8()).collect();
    match (&card.art, decoded.as_slice()) {
        (Art::Cover(_), [c, ..]) => place(&mut img, c, 240, 309, 360, 500),
        (Art::Covers(_), cs) if !cs.is_empty() => {
            let n = cs.len().min(3);
            for (i, c) in cs.iter().take(3).enumerate() {
                let step = 64 * (n as i32 - 1);
                let cx = 240 - step / 2 + 64 * i as i32;
                let cy = 309 + 26 * (n as i32 - 1) / 2 - 26 * i as i32;
                place(&mut img, c, cx, cy, 270, 400);
            }
        }
        (Art::Paper { name, date }, _) => paper(&mut img, name, date),
        _ => logo(&mut img, 240 - 90, 309 - 90, 180),
    }

    let serif = FontRef::try_from_slice(SERIF).expect("serif font");
    let sans = FontRef::try_from_slice(SANS).expect("sans font");
    let bold = FontRef::try_from_slice(SANS_BOLD).expect("bold font");

    // Site name.
    logo(&mut img, 540, 54, 52);
    text(&mut img, &bold, 28.0, 608.0, 78.0, card.site, INK);
    text(&mut img, &sans, 21.0, 608.0, 104.0, "Logos ID", PINK);

    // Title, as large as fits in four lines (three at the largest sizes), with curly quotes.
    let mut open = true;
    let title: String = card
        .title
        .chars()
        .map(|c| {
            if c == '"' {
                open = !open;
                if open {
                    '”'
                } else {
                    '“'
                }
            } else {
                c
            }
        })
        .collect();
    let card = &Card { title, ..card.clone() };
    let width = 590.0;
    let (size, lines) = [72.0, 64.0, 56.0, 50.0, 44.0, 40.0, 36.0]
        .iter()
        .map(|&s| (s, wrap(&serif, s, &card.title, width)))
        .find(|(s, l)| l.len() <= if *s >= 64.0 { 3 } else { 4 })
        .unwrap_or_else(|| (36.0, wrap(&serif, 36.0, &card.title, width).into_iter().take(5).collect()));
    let line_h = size * 1.13;
    let block = line_h * lines.len() as f32 + if card.kicker.is_empty() { 0.0 } else { 48.0 };
    let mut y = 150.0 + (380.0 - block).max(0.0) / 2.0;
    if !card.kicker.is_empty() {
        // Catalogue values are often lower case: the line starts with a capital.
        let mut first = card.kicker.chars();
        let line: String = first.next().map(|c| c.to_uppercase().chain(first).collect()).unwrap_or_default();
        let k = fit(&sans, 25.0, &line, width);
        text(&mut img, &sans, 25.0, 540.0, y + 25.0, &k, MUTED);
        y += 48.0;
    }
    for l in &lines {
        y += line_h;
        text(&mut img, &serif, size, 538.0, y - line_h * 0.24, l, INK);
    }

    text(&mut img, &sans, 22.0, 540.0, 580.0, card.host, TEAL);

    let mut out = Vec::new();
    let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 86).encode_image(&img);
    out
}

fn fill(img: &mut RgbImage, x: i32, y: i32, w: i32, h: i32, c: [u8; 3]) {
    for yy in y.max(0)..(y + h).min(H as i32) {
        for xx in x.max(0)..(x + w).min(W as i32) {
            img.put_pixel(xx as u32, yy as u32, Rgb(c));
        }
    }
}

fn blend(img: &mut RgbImage, x: i32, y: i32, c: [u8; 3], a: f32) {
    if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 || a <= 0.0 {
        return;
    }
    let a = a.min(1.0);
    let p = img.get_pixel_mut(x as u32, y as u32);
    for (v, new) in p.0.iter_mut().zip(c) {
        *v = (*v as f32 * (1.0 - a) + new as f32 * a).round() as u8;
    }
}

/// A soft shadow under a rectangle.
fn shadow(img: &mut RgbImage, x: i32, y: i32, w: i32, h: i32) {
    for i in (1..=14).rev() {
        let a = 0.012;
        for yy in (y + 8 - i)..(y + 8 + h + i) {
            for xx in (x + 4 - i)..(x + 4 + w + i) {
                blend(img, xx, yy, [40, 20, 30], a);
            }
        }
    }
}

/// An image scaled to fit a box centred at (cx, cy), with a thin border and a shadow.
fn place(img: &mut RgbImage, src: &RgbImage, cx: i32, cy: i32, max_w: u32, max_h: u32) {
    let (sw, sh) = (src.width().max(1) as f32, src.height().max(1) as f32);
    let scale = (max_w as f32 / sw).min(max_h as f32 / sh);
    let (w, h) = ((sw * scale).round().max(1.0) as u32, (sh * scale).round().max(1.0) as u32);
    let small = imageops::resize(src, w, h, imageops::FilterType::Triangle);
    let (x, y) = (cx - w as i32 / 2, cy - h as i32 / 2);
    shadow(img, x, y, w as i32, h as i32);
    fill(img, x - 1, y - 1, w as i32 + 2, h as i32 + 2, [220, 214, 206]);
    imageops::replace(img, &small, x as i64, y as i64);
}

fn logo(img: &mut RgbImage, x: i32, y: i32, size: u32) {
    let Ok(l) = image::load_from_memory(LOGO) else { return };
    let l = imageops::resize(&l.to_rgba8(), size, size, imageops::FilterType::Triangle);
    for (lx, ly, p) in l.enumerate_pixels() {
        blend(img, x + lx as i32, y + ly as i32, [p.0[0], p.0[1], p.0[2]], p.0[3] as f32 / 255.0);
    }
}

/// A newspaper front page, drawn: masthead, rules, date and columns of grey lines.
fn paper(img: &mut RgbImage, name: &str, date: &str) {
    let (x, y, w, h) = (70, 70, 340, 480);
    shadow(img, x, y, w, h);
    fill(img, x - 1, y - 1, w + 2, h + 2, [214, 208, 198]);
    fill(img, x, y, w, h, PAPER);
    let serif = FontRef::try_from_slice(SERIF).expect("serif font");
    let sans = FontRef::try_from_slice(SANS).expect("sans font");
    let (size, lines) = [46.0, 40.0, 34.0, 30.0, 26.0].iter().map(|&s| (s, wrap(&serif, s, name, 300.0))).find(|(_, l)| l.len() <= 2).unwrap_or((26.0, wrap(&serif, 26.0, name, 300.0)));
    let mut yy = y as f32 + 34.0;
    for l in lines.iter().take(3) {
        yy += size * 1.1;
        let lw = measure(&serif, size, l);
        text(img, &serif, size, x as f32 + (w as f32 - lw) / 2.0, yy - size * 0.2, l, INK);
    }
    yy += 14.0;
    fill(img, x + 20, yy as i32, w - 40, 3, INK);
    let dw = measure(&sans, 15.0, date);
    text(img, &sans, 15.0, x as f32 + (w as f32 - dw) / 2.0, yy + 26.0, date, MUTED);
    fill(img, x + 20, yy as i32 + 38, w - 40, 1, INK);
    let top = yy as i32 + 54;
    let col_w = (w - 40 - 3 * 12) / 4;
    for c in 0..4 {
        let cx = x + 20 + c * (col_w + 12);
        let mut ly = top;
        while ly < y + h - 24 {
            let short = (ly / 9 + c) % 7 == 0;
            fill(img, cx, ly, if short { col_w * 2 / 3 } else { col_w }, 3, [205, 200, 192]);
            ly += 10;
        }
    }
}

fn measure(font: &FontRef, px: f32, s: &str) -> f32 {
    let f = font.as_scaled(PxScale::from(px));
    let mut w = 0.0;
    let mut prev = None;
    for ch in s.chars().map(|c| if c == '\u{a0}' { ' ' } else { c }) {
        let id = f.glyph_id(ch);
        if let Some(p) = prev {
            w += f.kern(p, id);
        }
        w += f.h_advance(id);
        prev = Some(id);
    }
    w
}

/// Draws one line of text with its baseline at y; returns its width.
fn text(img: &mut RgbImage, font: &FontRef, px: f32, x: f32, y: f32, s: &str, c: [u8; 3]) -> f32 {
    let scale = PxScale::from(px);
    let f = font.as_scaled(scale);
    let mut caret = x;
    let mut prev = None;
    for ch in s.chars().map(|c| if c == '\u{a0}' { ' ' } else { c }) {
        let id = f.glyph_id(ch);
        if let Some(p) = prev {
            caret += f.kern(p, id);
        }
        let g = id.with_scale_and_position(scale, point(caret, y));
        if let Some(o) = font.outline_glyph(g) {
            let b = o.px_bounds();
            o.draw(|gx, gy, cov| blend(img, b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, c, cov));
        }
        caret += f.h_advance(id);
        prev = Some(id);
    }
    caret - x
}

/// Breaks text into lines no wider than `width`. A word longer than a line is cut.
fn wrap(font: &FontRef, px: f32, s: &str, width: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    // "No. 2" stays on one line.
    let s = s.replace("No. ", "No.\u{a0}");
    for word in s.split(' ').filter(|w| !w.is_empty()) {
        let try_line = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if measure(font, px, &try_line) <= width || cur.is_empty() {
            cur = if measure(font, px, &try_line) <= width { try_line } else { fit(font, px, word, width) };
        } else {
            lines.push(std::mem::take(&mut cur));
            cur = if measure(font, px, word) <= width { word.to_string() } else { fit(font, px, word, width) };
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Shortens text with an ellipsis until it fits.
fn fit(font: &FontRef, px: f32, s: &str, width: f32) -> String {
    if measure(font, px, s) <= width {
        return s.to_string();
    }
    let mut chars: Vec<char> = s.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let t: String = chars.iter().collect::<String>().trim_end().to_string() + "…";
        if measure(font, px, &t) <= width {
            return t;
        }
    }
    "…".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_every_kind() {
        let cover = {
            let mut c = RgbImage::from_pixel(680, 960, Rgb([120, 90, 80]));
            for y in 0..200 {
                for x in 0..680 {
                    c.put_pixel(x, y, Rgb([200, 60, 90]));
                }
            }
            let mut b = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 80).encode_image(&c).unwrap();
            b
        };
        let cards = [
            ("cover", Card { site: "Ensiklopedia Contoh", host: "contoh.logosid.app", kicker: "Majalah · 1960 · No. 2".into(), title: "Api Kartini, No. 2, 1960".into(), art: Art::Cover("a".into()) }, vec![Some(cover.clone())]),
            (
                "paper",
                Card {
                    site: "Ensiklopedia Contoh",
                    host: "contoh.logosid.app",
                    kicker: "Koran · 12 Maret 1912".into(),
                    title: "Soenting Melajoe, No. 4".into(),
                    art: Art::Paper { name: "Soenting Melajoe".into(), date: "12 Maret 1912".into() },
                },
                vec![],
            ),
            (
                "covers",
                Card {
                    site: "Ensiklopedia Contoh",
                    host: "contoh.logosid.app",
                    kicker: "144 edisi dari 42 majalah".into(),
                    title: "Majalah perempuan Indonesia, 1920–1966".into(),
                    art: Art::Covers(vec!["a".into(), "b".into(), "c".into()]),
                },
                vec![Some(cover.clone()), Some(cover.clone()), Some(cover)],
            ),
            (
                "long",
                Card {
                    site: "Ensiklopedia Contoh",
                    host: "contoh.logosid.app",
                    kicker: "Artikel · Dunia Wanita, No. 14".into(),
                    title: "Timur dengan Barat: kedudukan kaum perempuan dalam masyarakat yang sedang berubah dan tantangan bagi pergerakan".into(),
                    art: Art::None,
                },
                vec![],
            ),
        ];
        for (name, card, imgs) in cards {
            let jpg = render(&card, &imgs);
            assert!(jpg.len() > 10_000, "{name}");
            if let Ok(dir) = std::env::var("OG_OUT") {
                std::fs::write(format!("{dir}/{name}.jpg"), jpg).unwrap();
            }
        }
    }
}
