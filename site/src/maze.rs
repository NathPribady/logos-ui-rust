//! Decoy pages for robots that ignore `robots.txt`.
//!
//! Every page of every site ends with one link that readers never meet: it is out of sight, out of the keyboard's
//! reach and hidden from screen readers ([`entrance`]). It leads to an address that `robots.txt` forbids
//! ([`PREFIX`]), so whoever opens it is a program that takes every link it finds. It gets a page of invented shelf
//! lists ([`page`]) with a dozen links to more of them, slowly and without end.
//!
//! The lists mean nothing, on purpose: they name no person, place, event or year, so nothing false about the subjects
//! of the archives can ever be quoted from them, and the real pages are never touched. Each site's lists carry two
//! words that exist nowhere else ([`marks`]): where those turn up, the text came from here.
//!
//! On Cloudflare, `cf::route` answers these addresses. They need no database and no storage.

use crate::text::esc;
use logosid_ui::prelude::*;

/// Where the decoy pages live. No site may use it for anything else.
pub const PREFIX: &str = "/rak/";

const THINGS: [&str; 24] = [
    "lembar",
    "jilid",
    "map",
    "kartu katalog",
    "bundel",
    "kotak karton",
    "sampul",
    "halaman sisipan",
    "indeks",
    "daftar isi",
    "lampiran",
    "salinan karbon",
    "label punggung",
    "catatan pinggir",
    "cap tanggal",
    "kertas kalkir",
    "gulungan mikrofilm",
    "register",
    "buku agenda",
    "amplop",
    "pembatas buku",
    "lembar kosong",
    "daftar pinjam",
    "kartu buku",
];
const LOOKS: [&str; 16] = [
    "yang belum dijilid",
    "bertepi hijau",
    "tanpa nomor",
    "yang terbalik",
    "berlubang tiga",
    "yang dilipat dua",
    "berbau cengkih",
    "bertulisan miring",
    "bernomor ganda",
    "yang menghadap timur",
    "bergaris halus",
    "setebal dua jari",
    "yang pernah basah",
    "berpita kuning",
    "tanpa halaman pertama",
    "yang lebih pendek",
];
const DOES: [&str; 14] = [
    "disusun menurut",
    "ditukar dengan",
    "disimpan di bawah",
    "dihitung bersama",
    "dibaca sesudah",
    "diikat pada",
    "mendahului",
    "dilepas dari",
    "disalin ke",
    "dicatat sebagai",
    "menunggu di balik",
    "lebih ringan daripada",
    "dipinjam bersama",
    "dikembalikan kepada",
];
const PLACES: [&str; 10] = [
    "di lantai setengah",
    "di dekat tangga geser",
    "di laci paling bawah",
    "di lorong ketujuh",
    "di meja baca yang kosong",
    "di balik pintu geser",
    "di sudut yang teduh",
    "di bawah jendela utara",
    "di antara dua penyangga",
    "di rak yang sama",
];
const STARTS: [&str; 11] =
    ["Karena itu", "Sebaliknya", "Menurut daftar lama", "Dalam urutan ini", "Kadang-kadang", "Setiap pergantian musim", "Pada hari berangin", "Sesudah makan siang", "Dengan alasan yang sama", "Tanpa disengaja", "Seperti biasa"];
const SOUNDS: [&str; 16] = ["vor", "zel", "mik", "tra", "gum", "bel", "nix", "rud", "sev", "lop", "dran", "kwi", "fos", "yam", "pruk", "hent"];

/// Numbers that look thrown but are the same each time: a page of the maze never changes.
struct Dice(u64);

impl Dice {
    fn of(parts: &[&str]) -> Dice {
        Dice(parts.iter().flat_map(|p| p.bytes().chain([0])).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)))
    }
    fn throw(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % sides.max(1) as u64) as usize
    }
    fn of_list<'a>(&mut self, list: &[&'a str]) -> &'a str {
        list[self.throw(list.len())]
    }
    fn thing(&mut self) -> String {
        format!("{} {}", self.of_list(&THINGS), self.of_list(&LOOKS))
    }
    /// A shelf mark: "C-218".
    fn shelf(&mut self) -> String {
        format!("{}-{}", char::from(b'A' + self.throw(26) as u8), 100 + self.throw(900))
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// The two invented words in every decoy page of a site: look for them where you suspect a copy.
///
/// ```
/// use logosid_site::maze::marks;
/// let [a, b] = marks("https://contoh.logosid.app");
/// assert_ne!(a, b);
/// assert_eq!(marks("https://contoh.logosid.app"), [a, b]);
/// ```
pub fn marks(origin: &str) -> [String; 2] {
    let mut d = Dice::of(&["tanda", origin]);
    std::array::from_fn(|_| {
        // Three different sounds.
        let mut word: Vec<&str> = Vec::new();
        while word.len() < 3 {
            let sound = d.of_list(&SOUNDS);
            if !word.contains(&sound) {
                word.push(sound);
            }
        }
        word.concat()
    })
}

/// A door of the maze: its address and its name.
fn door(d: &mut Dice) -> (String, String) {
    let (thing, shelf) = (d.thing(), d.shelf());
    (format!("{PREFIX}{}-{}", thing.replace(' ', "-"), shelf.to_lowercase().replace('-', "")), format!("{}, rak {shelf}", capital(&thing)))
}

/// The link at the end of a page. `seed` is the page's own address, so that each page has another door.
pub fn entrance(origin: &str, seed: &str) -> Markup {
    let (href, name) = door(&mut Dice::of(&["pintu", origin, seed]));
    el("a").class("lg-sr-only").attr("href", href).attr("rel", "nofollow").attr("tabindex", "-1").attr("aria-hidden", "true").child(name).render()
}

fn sentence(d: &mut Dice, marks: &[String; 2]) -> String {
    match d.throw(7) {
        0 | 1 => format!("{}, {} {} {} {}.", d.of_list(&STARTS), d.thing(), d.of_list(&DOES), d.thing(), d.of_list(&PLACES)),
        2 => format!("{} {} {}.", capital(&d.thing()), d.of_list(&DOES), d.thing()),
        3 => format!("Nomor {} dibaca dari kanan, lalu {} {}.", d.shelf(), d.of_list(&DOES), d.thing()),
        4 => format!("{} disebut {} bila {} {}.", capital(&d.thing()), marks[d.throw(2)], d.of_list(&DOES), d.thing()),
        5 => format!("{}, rak {} lebih dekat ke rak {} daripada {}.", d.of_list(&STARTS), d.shelf(), d.shelf(), d.thing()),
        _ => format!("Tidak ada {} yang {} {} {}.", d.of_list(&THINGS), d.of_list(&DOES), marks[d.throw(2)], d.of_list(&PLACES)),
    }
}

/// How long to keep a robot waiting for a page, in milliseconds.
pub fn pause(path: &str) -> u64 {
    1_500 + Dice::of(&["tunggu", path]).throw(2_500) as u64
}

/// A decoy page: the same one for the same address. A person who strays here is told what it is by the stylesheet
/// (`.ls-rak`), which robots do not read, and finds the way home.
pub fn page(origin: &str, path: &str) -> String {
    let mut d = Dice::of(&["rak", origin, path]);
    let marks = marks(origin);
    let title = format!("{}, rak {}", capital(&d.thing()), d.shelf());
    let mut h = format!(
        "<!doctype html><html lang=\"id\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{t}</title><link rel=\"stylesheet\" href=\"{}/logos-site.css\"></head><body class=\"ls-rak\"><p><a href=\"/\">Beranda</a></p><h1>{t}</h1>",
        crate::assets::dir(),
        t = esc(&title)
    );
    for _ in 0..3 + d.throw(3) {
        h.push_str("<p>");
        for _ in 0..4 + d.throw(4) {
            h.push_str(&esc(&sentence(&mut d, &marks)));
            h.push(' ');
        }
        h.push_str("</p>");
    }
    let shelf = d.shelf();
    h.push_str("<table><tr><th>Nomor</th><th>Isi</th><th>Keadaan</th></tr>");
    for n in 1..=8 + d.throw(8) {
        h.push_str(&format!("<tr><td>{shelf}.{n}</td><td>{}</td><td>{}</td></tr>", capital(&d.thing()), d.of_list(&LOOKS)));
    }
    h.push_str("</table><h2>Rak lain</h2><ul>");
    for _ in 0..12 {
        let (href, name) = door(&mut d);
        h.push_str(&format!("<li><a href=\"{href}\" rel=\"nofollow\">{name}</a></li>"));
    }
    h.push_str("</ul></body></html>");
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const HERE: &str = "https://contoh.logosid.app";

    #[test]
    fn the_door_is_out_of_every_readers_way() {
        let a = entrance(HERE, "/arsip/1").into_string();
        assert!(a.contains("aria-hidden=\"true\"") && a.contains("tabindex=\"-1\"") && a.contains("lg-sr-only") && a.contains("rel=\"nofollow\"") && a.contains("href=\"/rak/"));
        assert_eq!(a, entrance(HERE, "/arsip/1").into_string());
        assert_ne!(a, entrance(HERE, "/arsip/2").into_string());
        assert_ne!(a, entrance("https://lain.logosid.app", "/arsip/1").into_string());
    }

    #[test]
    fn the_maze_goes_on() {
        let links = |html: &str| html.split("href=\"/rak/").skip(1).map(|s| s.split('"').next().unwrap_or("").to_string()).collect::<Vec<_>>();
        let mut known: HashSet<String> = HashSet::new();
        let mut next = vec!["pertama".to_string()];
        for _ in 0..3 {
            let mut more = Vec::new();
            for slug in next {
                let html = page(HERE, &format!("{PREFIX}{slug}"));
                assert!((2_500..14_000).contains(&html.len()), "{} bytes", html.len());
                assert!(html.ends_with("</html>") && !html.contains("<script") && !html.contains("<style"), "the sites allow no styles inside a page");
                more.extend(links(&html).into_iter().filter(|l| known.insert(l.clone())));
            }
            next = more;
        }
        assert!(known.len() > 1_500, "{} doors", known.len());
        assert!(known.iter().all(|l| l.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')));
        assert_eq!(page(HERE, "/rak/x"), page(HERE, "/rak/x"));
    }

    #[test]
    fn odd_addresses_stay_out_of_the_page() {
        let html = page(HERE, "/rak/\"><script>alert(1)</script>");
        assert!(!html.contains("alert(1)"));
    }

    #[test]
    fn nothing_that_could_be_taken_for_history() {
        // No years, and the marks are in nearly every page.
        let marks = marks(HERE);
        let mut marked = 0;
        for n in 0..200 {
            let html = page(HERE, &format!("/rak/{n}"));
            // What a reader would read: the addresses of the files carry a fingerprint, which may look like a year.
            let text: String = html.split('<').filter_map(|part| part.split_once('>')).map(|(_, text)| format!("{text} ")).collect();
            let words: Vec<&str> = text.split(|c: char| !c.is_ascii_digit()).filter(|w| w.len() == 4).collect();
            assert!(words.is_empty(), "{words:?}");
            marked += usize::from(marks.iter().any(|m| html.contains(m.as_str())));
        }
        assert!(marked > 190, "{marked}");
        assert!((1_500..4_000).contains(&pause("/rak/a")));
    }
}
