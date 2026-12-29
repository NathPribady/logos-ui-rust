//! "Bacaan menarik hari ini": one reading a day on every home page, another one each morning.
//!
//! A site gives the number of readings it has ([`turn`] says whose turn it is) and shows it with [`reading`]. The order
//! looks random and is the same for everybody; every reading has its day once before the first comes back. The day
//! begins at midnight in Jakarta. A site that keeps its home page at the edge for longer than a few minutes puts
//! [`day`] into the key of the copy, or yesterday's reading stays.
//!
//! Sites without readings of their own (the front page, the bookshop, the emergency fund) take one from [`SHARED`].

use crate::home::part;
use logosid_ui::prelude::*;

pub const TITLE: &str = "Bacaan menarik hari ini";

/// The number of today in Jakarta. `now` is in seconds since 1970.
///
/// ```
/// use logosid_site::today::day;
/// // 16:59:59 and 17:00:00 UTC: one second before and at midnight in Jakarta.
/// assert_eq!(day(1_798_563_599) + 1, day(1_798_563_600));
/// ```
pub fn day(now: i64) -> i64 {
    (now + 7 * 3600).div_euclid(86_400)
}

/// Which of `n` readings has its turn on this day: each once in `n` days, far from its neighbours in the list.
/// `salt` starts sites that share a list at different places. `None` when there is nothing.
pub fn turn(day: i64, n: usize, salt: i64) -> Option<usize> {
    let n = i64::try_from(n).ok().filter(|n| *n > 0)?;
    // The golden section spreads the days evenly; the step may share no divisor with n, or some would never come.
    let mut step = ((n as f64 * 0.618_034) as i64).max(1);
    while gcd(step, n) != 1 {
        step += 1;
    }
    Some(((day.rem_euclid(n) * step + salt).rem_euclid(n)) as usize)
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// What is read today.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub href: String,
    /// Who, where and when, in one line.
    pub about: String,
    pub title: String,
    /// Two or three sentences: the summary, or how the text begins.
    pub text: String,
    /// A cover, or empty.
    pub image: String,
}

/// The part of the home page, the first after the opening. `all`: where more of the kind stands.
///
/// ```
/// use logosid_site::today::{reading, Reading};
/// let html = reading(&Reading { href: "/teks/5".into(), title: "Kartini".into(), ..Default::default() }, None).into_string();
/// assert!(html.contains("Bacaan menarik hari ini</h2>") && html.contains("<a class=\"ls-today\" href=\"/teks/5\">"));
/// ```
pub fn reading(r: &Reading, all: Option<(&str, &str)>) -> Markup {
    let words = el("div").child(((!r.about.is_empty()).then(|| el("small").child(r.about.as_str())), el("strong").child(r.title.as_str()), (!r.text.is_empty()).then(|| el("p").child(r.text.as_str())), el("b").child("Baca sekarang")));
    let cover = (!r.image.is_empty()).then(|| el("img").attr("src", r.image.as_str()).attr("alt", "").attr("width", "300").attr("height", "400").attr("decoding", "async"));
    part(TITLE, all, el("a").class("ls-today").attr("href", r.href.as_str()).child((cover, words)))
}

/// The beginning of a text: whole words, at most `most` characters, with "…" when something is left out.
pub fn beginning(text: &str, most: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= most {
        return flat;
    }
    let cut: String = flat.chars().take(most).collect();
    let whole = cut.rsplit_once(' ').map_or(cut.as_str(), |x| x.0);
    format!("{}…", whole.trim_end_matches([',', ';', ':', '.', '-', '–']))
}

/// A reading of [`SHARED`]: which site, address there, who and when, title, a sentence or two.
pub type Shared = (&'static str, &'static str, &'static str, &'static str, &'static str);

/// Today's reading for a site without readings of its own. `sites`: only from these; empty for all.
pub fn shared(now: i64, salt: i64, sites: &[&str]) -> Option<Reading> {
    let list: Vec<&Shared> = SHARED.iter().filter(|r| sites.is_empty() || sites.contains(&r.0)).collect();
    let (site, path, about, title, text) = list[turn(day(now), list.len(), salt)?];
    let name = crate::network::SITES.iter().find(|s| s.url.trim_end_matches('/').ends_with(&format!("//{site}.logosid.app"))).map_or("Logos ID", |s| s.name);
    Some(Reading { href: format!("https://{site}.logosid.app{path}"), about: format!("{name}. {about}"), title: title.to_string(), text: text.to_string(), image: String::new() })
}

/// Chosen by hand from the archives. Add at the end; check the address first.
pub const SHARED: &[Shared] = &[
    ("gerwani", "/teks/5", "Suharti, 1955", "Working for Peace in Asia", "Wakil Ketua Gerwani menulis tentang Konferensi Bandung, senjata atom, dan peran perempuan dalam perdamaian."),
    ("perempuan", "/surat-kartini", "1899–1904", "Surat-surat Kartini, dari tangannya sendiri", "Kartini menulis kepada Rosa Abendanon-Mandri tentang sekolah, pernikahan, dan kebebasan. Setiap halaman aslinya bisa dibaca."),
    ("pendidikan", "/tema/ordonansi-sekolah-liar", "1932", "Ordonansi Sekolah Liar", "Pemerintah Hindia Belanda ingin mengawasi sekolah partikelir. Taman Siswa memimpin perlawanan yang membuat aturan itu dicabut."),
    ("papua", "/kasus/biak-1998", "Juli 1998", "Biak Berdarah", "Beberapa minggu setelah Soeharto mundur, warga mengibarkan Bintang Kejora di menara air dekat pelabuhan Biak."),
    ("1998", "/item/M98-00116", "Vanessa Johanson, 1998", "Day of no laws", "Catatan pribadi seorang penulis yang tinggal di Jakarta tentang 14 Mei 1998."),
    ("gerwani", "/teks/35", "Sulami, 1960", "Minah", "Tulisan Sulami di majalah Women of the Whole World."),
    ("perempuan", "/baca/buku/2", "R.A. Kartini, 1922", "Habis Gelap Terbitlah Terang", "Terbitan 1922 dari kumpulan surat Kartini, dipindai utuh."),
    ("papua", "/kasus/raja-ampat-nikel", "2018 sampai sekarang", "Tambang nikel di Raja Ampat", "Kepulauan yang dikenal karena terumbu karangnya sejak lama menjadi lokasi izin pertambangan nikel."),
    ("pendidikan", "/tema/taman-siswa", "Sejak 1922", "Taman Siswa dan Ki Hadjar Dewantara", "Tulisan dan surat, laporan koran, majalah, dan buku tentang sekolah yang didirikan di Yogyakarta pada 1922."),
    ("gerwani", "/teks/20", "Api Kartini, 1960", "Clara Zetkin, Pelopor Gerakan Wanita Sedunia", "Majalah Gerwani memperkenalkan tokoh di balik Hari Perempuan Internasional."),
    ("1998", "/item/M98-00193", "Catriona Croft-Cusworth, 2015", "Jakarta marks a forgotten anniversary", "Tentang peresmian Prasasti Mei '98 di makam massal Pondok Ranggon, Jakarta Timur."),
    ("perempuan", "/baca/buku/14", "Siti Rukiah, 1959", "Taman Sandjak Si Ketjil", "Sajak untuk anak-anak dari Siti Rukiah, dipindai utuh dari terbitan 1959."),
    ("papua", "/kasus/awyu-indo-asiana", "2017 sampai sekarang", "Suku Awyu melawan izin sawit", "Masyarakat adat di Boven Digoel menggugat izin perusahaan sawit di atas hutan mereka."),
    ("gerwani", "/teks/43", "Maasje Siwi, 1961", "The dream of an Indonesian peasant woman", "Tentang seorang perempuan tani Indonesia, ditulis untuk pembaca sedunia."),
    ("pendidikan", "/tema/pendidikan-perempuan", "Tema", "Pendidikan perempuan di Indonesia", "Sumber tentang sekolah untuk perempuan dan perdebatan di sekitarnya."),
    ("papua", "/kasus/freeport-mimika", "1967 sampai sekarang", "Freeport, tanah Amungme dan Kamoro", "Tambang Grasberg berdiri di atas tanah adat Amungme. Sengketa tanah dan kerusakan lingkungan tidak pernah selesai."),
    ("gerwani", "/teks/12", "Sulami, 1959", "The Birth and Growth of the Indonesian Women's Movement", "Sejarah gerakan perempuan Indonesia, ditulis oleh salah satu pelakunya, dalam tiga bagian."),
    ("1998", "/item/B98-014", "Abdullah Fahrizal Siddik, 2010", "Toward Integration", "Tesis tentang gerakan sosial warga Tionghoa sesudah Soeharto, yang lahir sebagai tanggapan atas Mei 1998."),
    ("perempuan", "/baca/buku/5", "Gerwis, 1954", "Kenang-kenangan Kongres Gerwis ke-2", "Buku kenangan kongres yang berlangsung 25 sampai 31 Maret 1954."),
    ("papua", "/kasus/rasisme-2019", "Agustus–Oktober 2019", "Gelombang protes antirasisme Papua", "Berawal dari pengepungan asrama mahasiswa Papua di Surabaya, protes meluas ke banyak kota."),
    ("gerwani", "/teks/39", "Api Kartini, 1960", "Bom atom meneruskan pembunuhan sesudah lima belas tahun", "Tentang korban bom atom, lima belas tahun sesudah bom dijatuhkan."),
    ("pendidikan", "/tema/universitas-dan-sekolah-kader", "Tema", "Universitas rakyat, akademi, dan sekolah kader", "Pendidikan tinggi dan pendidikan kader sesudah kemerdekaan."),
    ("1998", "/item/M98-00374", "Rully Kesuma dan AJI, 2018", "Dokumentasi Peristiwa Reformasi 1998", "Buku foto jurnalistik Rully Kesuma untuk Majalah D&R dan Tempo."),
    ("perempuan", "/baca/buku/15", "Siti Rukiah, 1958", "Tandus", "Kumpulan karya Siti Rukiah, dipindai utuh dari terbitan 1958."),
    ("gerwani", "/teks/36", "Sulami, 1960", "Kartini", "Sulami memperkenalkan Kartini kepada pembaca Women of the Whole World."),
    ("papua", "/kasus/mifee-2010", "Sejak 2010", "MIFEE, lumbung pangan di Merauke", "Program pangan dan energi yang membuka hutan sagu suku Malind."),
    ("pendidikan", "/tema/literasi", "Tema", "Literasi dan pendidikan orang dewasa", "Pemberantasan buta huruf dan bacaan untuk orang dewasa, dalam sumber sezaman."),
    ("gerwani", "/teks/50", "Api Kartini, 1961", "Harapan Djenab", "Dari majalah Api Kartini, nomor 2 tahun ketiga."),
    ("perempuan", "/baca/buku/12", "Sulami, 2001", "Perempuan dalam Arus Zaman", "Tulisan Sulami, pengurus Gerwani dan penyintas 1965, tentang perempuan dan zamannya."),
    ("gerwani", "/teks/15", "Kukilowarsi, 1959", "Menengok Sedjenak Kebelakang", "Melihat kembali perjalanan yang sudah ditempuh, di Api Kartini nomor 3."),
    ("pendidikan", "/tema/sastra-dan-budaya-jawa", "Tema", "Sastra dan budaya Jawa dari perpustakaan Taman Siswa", "Naskah dan buku, sebagian beraksara Jawa, dari rak Taman Siswa."),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_reading_has_its_day_before_the_first_comes_back() {
        for n in [1, 2, 3, 7, 12, 64, 138, 1000, 3615] {
            let seen: BTreeSet<usize> = (20_000..20_000 + n as i64).filter_map(|d| turn(d, n, 5)).collect();
            assert_eq!(seen.len(), n, "{n}");
        }
        assert_eq!(turn(20_000, 0, 0), None);
        // Not one after the other.
        let next = [turn(20_001, 64, 0).unwrap(), turn(20_002, 64, 0).unwrap()];
        assert!(next[0].abs_diff(next[1]) > 5, "{next:?}");
    }

    #[test]
    fn shared_readings_lead_to_a_known_site() {
        let mut addresses = BTreeSet::new();
        for (site, path, _, title, text) in SHARED {
            assert!(addresses.insert((site, path)), "twice: {title}");
            assert!(text.len() > 20 && text.ends_with('.'), "{title}");
        }
        for d in 0..SHARED.len() as i64 {
            let r = shared(d * 86_400, 0, &[]).unwrap();
            assert!(!r.about.starts_with("Logos ID."), "{r:?}");
        }
        assert!(shared(0, 0, &["gerwani"]).unwrap().href.starts_with("https://gerwani.logosid.app/teks/"));
        assert!(shared(0, 0, &["none"]).is_none());
    }

    #[test]
    fn a_beginning_ends_at_a_word() {
        assert_eq!(beginning("satu  dua\ntiga", 40), "satu dua tiga");
        assert_eq!(beginning("satu dua, tiga empat", 12), "satu dua…");
    }
}
