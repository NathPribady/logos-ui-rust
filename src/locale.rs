//! Language and regional formats.
//!
//! Components speak English by default. To change the language for a whole
//! app call [`set_default`] once at start-up; to change it for one request
//! (a visitor's own choice) wrap the rendering in [`with`].
//!
//! ```
//! use logosid_ui::{locale, prelude::*};
//!
//! let html = locale::with(&locale::ID, || Spinner::new().render());
//! assert!(html.as_str().contains("Memuat"));
//! ```

use std::cell::Cell;
use std::sync::atomic::{AtomicPtr, Ordering};

use crate::dates::Date;

/// Every string the components can show or announce by themselves.
///
/// Texts with a value in them use placeholders such as `{n}`, `{total}` and `{label}`. Where
/// the wording changes for one item, write both forms with a bar between them: `"1 star|{n} stars"`.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Messages {
    pub close: &'static str,
    pub dismiss: &'static str,
    pub loading: &'static str,
    pub clear: &'static str,
    pub search: &'static str,
    pub no_results: &'static str,
    pub required: &'static str,
    pub optional: &'static str,
    pub more: &'static str,
    pub more_info: &'static str,
    pub previous: &'static str,
    pub next: &'static str,
    pub main_navigation: &'static str,
    pub menu: &'static str,
    pub skip_to_content: &'static str,
    pub breadcrumb: &'static str,
    pub pagination: &'static str,
    pub previous_page: &'static str,
    pub next_page: &'static str,
    pub page: &'static str,
    pub back_to_top: &'static str,
    pub toggle_sidebar: &'static str,
    pub on_this_page: &'static str,
    pub choose_date: &'static str,
    pub choose_date_range: &'static str,
    pub previous_month: &'static str,
    pub next_month: &'static str,
    pub month: &'static str,
    pub year: &'static str,
    pub today: &'static str,
    pub start_date: &'static str,
    pub end_date: &'static str,
    pub invalid_date: &'static str,
    pub select: &'static str,
    pub selected_count: &'static str,
    pub remove: &'static str,
    pub create: &'static str,
    pub show_password: &'static str,
    pub hide_password: &'static str,
    pub increase: &'static str,
    pub decrease: &'static str,
    pub minimum: &'static str,
    pub maximum: &'static str,
    pub rating: &'static str,
    pub stars: &'static str,
    pub upload_prompt: &'static str,
    pub upload_browse: &'static str,
    pub remove_file: &'static str,
    pub file_too_large: &'static str,
    pub file_type_not_allowed: &'static str,
    pub copy: &'static str,
    pub copied: &'static str,
    pub share: &'static str,
    pub copy_link: &'static str,
    pub link_copied: &'static str,
    pub show_more: &'static str,
    pub show_less: &'static str,
    pub show_all: &'static str,
    pub toggle_theme: &'static str,
    pub light_theme: &'static str,
    pub dark_theme: &'static str,
    pub system_theme: &'static str,
    pub previous_slide: &'static str,
    pub next_slide: &'static str,
    pub slide_of: &'static str,
    pub go_to_slide: &'static str,
    pub image_of: &'static str,
    pub open_image: &'static str,
    pub play: &'static str,
    pub pause: &'static str,
    pub mute: &'static str,
    pub unmute: &'static str,
    pub seek: &'static str,
    pub play_video: &'static str,
    pub map: &'static str,
    pub zoom_in: &'static str,
    pub zoom_out: &'static str,
    pub reset_view: &'static str,
    pub map_keyboard_help: &'static str,
    pub map_wheel_hint: &'static str,
    pub map_touch_hint: &'static str,
    pub map_region_help: &'static str,
    pub view_as_table: &'static str,
    pub view_as_chart: &'static str,
    pub no_data: &'static str,
    pub chart_keyboard_help: &'static str,
    pub sort_by: &'static str,
    pub select_all_rows: &'static str,
    pub select_row: &'static str,
    pub rows_selected: &'static str,
    pub rows_per_page: &'static str,
    /// The label of the sort control that a stacked table shows on narrow screens.
    pub sort_label: &'static str,
    /// Its first option: the order the rows were given in.
    pub sort_original: &'static str,
    /// An option that sorts a column from low to high. `{label}` is the column's heading.
    pub sort_ascending: &'static str,
    /// An option that sorts a column from high to low.
    pub sort_descending: &'static str,
    pub range_of: &'static str,
    pub step_of: &'static str,
    pub completed: &'static str,
    pub notifications: &'static str,
    pub announcement: &'static str,
    pub resize: &'static str,
    pub you: &'static str,
    pub send: &'static str,
    pub stop: &'static str,
    pub jump_to_latest: &'static str,
    pub download: &'static str,
    pub status_pending: &'static str,
    pub status_running: &'static str,
    pub status_done: &'static str,
    pub status_failed: &'static str,
    pub question_of: &'static str,
    pub back: &'static str,
    pub skip: &'static str,
    pub finish: &'static str,
    pub answer_required: &'static str,
    pub validation_value_missing: &'static str,
    pub validation_type_mismatch: &'static str,
    pub validation_pattern_mismatch: &'static str,
    pub validation_too_short: &'static str,
    pub validation_too_long: &'static str,
    pub validation_range_underflow: &'static str,
    pub validation_range_overflow: &'static str,
    pub validation_step_mismatch: &'static str,
    pub validation_bad_input: &'static str,
}

/// English.
pub const MESSAGES_EN: Messages = Messages {
    close: "Close",
    dismiss: "Dismiss",
    loading: "Loading",
    clear: "Clear",
    search: "Search",
    no_results: "No results",
    required: "required",
    optional: "optional",
    more: "More",
    more_info: "More information",
    previous: "Previous",
    next: "Next",
    main_navigation: "Main",
    menu: "Menu",
    skip_to_content: "Skip to content",
    breadcrumb: "Breadcrumb",
    pagination: "Pagination",
    previous_page: "Previous page",
    next_page: "Next page",
    page: "Page {n}",
    back_to_top: "Back to top",
    toggle_sidebar: "Toggle sidebar",
    on_this_page: "On this page",
    choose_date: "Choose date",
    choose_date_range: "Choose date range",
    previous_month: "Previous month",
    next_month: "Next month",
    month: "Month",
    year: "Year",
    today: "Today",
    start_date: "Start date",
    end_date: "End date",
    invalid_date: "Enter a valid date",
    select: "Select…",
    selected_count: "{n} selected",
    remove: "Remove {label}",
    create: "Add \"{label}\"",
    show_password: "Show password",
    hide_password: "Hide password",
    increase: "Increase",
    decrease: "Decrease",
    minimum: "Minimum",
    maximum: "Maximum",
    rating: "{value} out of {max}",
    stars: "1 star|{n} stars",
    upload_prompt: "Drag files here, or",
    upload_browse: "choose files",
    remove_file: "Remove {name}",
    file_too_large: "{name} is larger than {limit}",
    file_type_not_allowed: "{name} is not an accepted file type",
    copy: "Copy",
    copied: "Copied",
    share: "Share",
    copy_link: "Copy link",
    link_copied: "Link copied",
    show_more: "Show more",
    show_less: "Show less",
    show_all: "Show all ({n})",
    toggle_theme: "Switch between light and dark mode",
    light_theme: "Light",
    dark_theme: "Dark",
    system_theme: "System",
    previous_slide: "Previous slide",
    next_slide: "Next slide",
    slide_of: "{n} of {total}",
    go_to_slide: "Go to slide {n}",
    image_of: "Image {n} of {total}",
    open_image: "Open image: {label}",
    play: "Play",
    pause: "Pause",
    mute: "Mute",
    unmute: "Unmute",
    seek: "Seek",
    play_video: "Play video: {title}",
    map: "Map",
    zoom_in: "Zoom in",
    zoom_out: "Zoom out",
    reset_view: "Reset view",
    map_keyboard_help: "Use the arrow keys to move the map, plus and minus to zoom, and zero to reset the view.",
    map_wheel_hint: "Hold {key} and scroll to zoom the map",
    map_touch_hint: "Use two fingers to move the map",
    map_region_help: "Use the arrow keys to move between regions.",
    view_as_table: "View as table",
    view_as_chart: "View as chart",
    no_data: "No data",
    chart_keyboard_help: "Use the left and right arrow keys to read the values.",
    sort_by: "Sort by {column}",
    select_all_rows: "Select all rows",
    select_row: "Select row",
    rows_selected: "{n} of {total} selected",
    rows_per_page: "Rows per page",
    sort_label: "Sort by",
    sort_original: "Original order",
    sort_ascending: "{label}, ascending",
    sort_descending: "{label}, descending",
    range_of: "{from}–{to} of {total}",
    step_of: "Step {n} of {total}",
    completed: "Completed",
    notifications: "Notifications",
    announcement: "Announcement",
    resize: "Resize",
    you: "You",
    send: "Send",
    stop: "Stop",
    jump_to_latest: "Jump to latest",
    download: "Download",
    status_pending: "Waiting",
    status_running: "In progress",
    status_done: "Done",
    status_failed: "Failed",
    question_of: "Question {n} of {total}",
    back: "Back",
    skip: "Skip",
    finish: "Finish",
    answer_required: "Choose or write an answer to continue",
    validation_value_missing: "Fill in this field",
    validation_type_mismatch: "Enter a value in the right format",
    validation_pattern_mismatch: "Match the requested format",
    validation_too_short: "Use at least {min} characters",
    validation_too_long: "Use at most {max} characters",
    validation_range_underflow: "Enter {min} or more",
    validation_range_overflow: "Enter {max} or less",
    validation_step_mismatch: "Enter a valid value",
    validation_bad_input: "Enter a valid value",
};

/// Bahasa Indonesia.
pub const MESSAGES_ID: Messages = Messages {
    close: "Tutup",
    dismiss: "Tutup",
    loading: "Memuat",
    clear: "Hapus",
    search: "Cari",
    no_results: "Tidak ada hasil",
    required: "wajib",
    optional: "opsional",
    more: "Lainnya",
    more_info: "Informasi lebih lanjut",
    previous: "Sebelumnya",
    next: "Berikutnya",
    main_navigation: "Utama",
    menu: "Menu",
    skip_to_content: "Langsung ke konten",
    breadcrumb: "Jejak halaman",
    pagination: "Navigasi halaman",
    previous_page: "Halaman sebelumnya",
    next_page: "Halaman berikutnya",
    page: "Halaman {n}",
    back_to_top: "Kembali ke atas",
    toggle_sidebar: "Buka atau tutup bilah sisi",
    on_this_page: "Di halaman ini",
    choose_date: "Pilih tanggal",
    choose_date_range: "Pilih rentang tanggal",
    previous_month: "Bulan sebelumnya",
    next_month: "Bulan berikutnya",
    month: "Bulan",
    year: "Tahun",
    today: "Hari ini",
    start_date: "Tanggal mulai",
    end_date: "Tanggal selesai",
    invalid_date: "Masukkan tanggal yang benar",
    select: "Pilih…",
    selected_count: "{n} dipilih",
    remove: "Hapus {label}",
    create: "Tambah \"{label}\"",
    show_password: "Tampilkan kata sandi",
    hide_password: "Sembunyikan kata sandi",
    increase: "Tambah",
    decrease: "Kurangi",
    minimum: "Minimum",
    maximum: "Maksimum",
    rating: "{value} dari {max}",
    stars: "{n} bintang",
    upload_prompt: "Seret berkas ke sini, atau",
    upload_browse: "pilih berkas",
    remove_file: "Hapus {name}",
    file_too_large: "{name} lebih besar dari {limit}",
    file_type_not_allowed: "Jenis berkas {name} tidak diterima",
    copy: "Salin",
    copied: "Tersalin",
    share: "Bagikan",
    copy_link: "Salin tautan",
    link_copied: "Tautan tersalin",
    show_more: "Tampilkan lebih banyak",
    show_less: "Tampilkan lebih sedikit",
    show_all: "Tampilkan semua ({n})",
    toggle_theme: "Ganti mode gelap/terang",
    light_theme: "Terang",
    dark_theme: "Gelap",
    system_theme: "Sistem",
    previous_slide: "Slide sebelumnya",
    next_slide: "Slide berikutnya",
    slide_of: "{n} dari {total}",
    go_to_slide: "Ke slide {n}",
    image_of: "Gambar {n} dari {total}",
    open_image: "Buka gambar: {label}",
    play: "Putar",
    pause: "Jeda",
    mute: "Bisukan",
    unmute: "Bunyikan",
    seek: "Geser waktu",
    play_video: "Putar video: {title}",
    map: "Peta",
    zoom_in: "Perbesar",
    zoom_out: "Perkecil",
    reset_view: "Atur ulang tampilan",
    map_keyboard_help: "Gunakan tombol panah untuk menggeser peta, plus dan minus untuk memperbesar atau memperkecil, dan nol untuk mengatur ulang tampilan.",
    map_wheel_hint: "Tahan {key} sambil menggulir untuk memperbesar peta",
    map_touch_hint: "Gunakan dua jari untuk menggeser peta",
    map_region_help: "Gunakan tombol panah untuk berpindah antarwilayah.",
    view_as_table: "Lihat sebagai tabel",
    view_as_chart: "Lihat sebagai grafik",
    no_data: "Tidak ada data",
    chart_keyboard_help: "Gunakan tombol panah kiri dan kanan untuk membaca nilai.",
    sort_by: "Urutkan menurut {column}",
    select_all_rows: "Pilih semua baris",
    select_row: "Pilih baris",
    rows_selected: "{n} dari {total} dipilih",
    rows_per_page: "Baris per halaman",
    sort_label: "Urutkan menurut",
    sort_original: "Urutan asli",
    sort_ascending: "{label}, menaik",
    sort_descending: "{label}, menurun",
    range_of: "{from}–{to} dari {total}",
    step_of: "Langkah {n} dari {total}",
    completed: "Selesai",
    notifications: "Notifikasi",
    announcement: "Pengumuman",
    resize: "Ubah ukuran",
    you: "Anda",
    send: "Kirim",
    stop: "Hentikan",
    jump_to_latest: "Ke pesan terbaru",
    download: "Unduh",
    status_pending: "Menunggu",
    status_running: "Sedang berjalan",
    status_done: "Selesai",
    status_failed: "Gagal",
    question_of: "Pertanyaan {n} dari {total}",
    back: "Kembali",
    skip: "Lewati",
    finish: "Selesai",
    answer_required: "Pilih atau tulis jawaban untuk melanjutkan",
    validation_value_missing: "Isi kolom ini",
    validation_type_mismatch: "Masukkan nilai dengan format yang benar",
    validation_pattern_mismatch: "Sesuaikan dengan format yang diminta",
    validation_too_short: "Gunakan sedikitnya {min} karakter",
    validation_too_long: "Gunakan paling banyak {max} karakter",
    validation_range_underflow: "Masukkan {min} atau lebih",
    validation_range_overflow: "Masukkan {max} atau kurang",
    validation_step_mismatch: "Masukkan nilai yang benar",
    validation_bad_input: "Masukkan nilai yang benar",
};

/// One field of a numeric date.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatePart {
    Day,
    Month,
    Year,
}

/// A language together with its formats for dates and numbers.
///
/// [`EN`], [`EN_GB`] and [`ID`] are built in. For another language, copy one
/// of them into a constant of your own and change what differs:
/// `const MINE: Locale = Locale { week_start: 1, ..locale::EN };`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Locale {
    /// BCP 47 tag such as `"id-ID"`: written to `lang`, and used by the script when it sorts text.
    pub tag: &'static str,
    /// The built-in labels.
    pub messages: Messages,
    /// Month names, January first.
    pub months: [&'static str; 12],
    /// Short month names, January first.
    pub months_short: [&'static str; 12],
    /// Weekday names, Sunday first.
    pub weekdays: [&'static str; 7],
    /// Short weekday names, Sunday first.
    pub weekdays_short: [&'static str; 7],
    /// One-letter weekday names, Sunday first.
    pub weekdays_narrow: [&'static str; 7],
    /// First day of the week: 0 is Sunday, 1 is Monday.
    pub week_start: u8,
    /// Field order of numeric dates such as 08/12/2026.
    pub date_order: [DatePart; 3],
    /// Separator of numeric dates.
    pub date_separator: &'static str,
    /// Pattern of a full date, with `{weekday}`, `{day}`, `{month}` and `{year}`.
    pub date_long: &'static str,
    /// Pattern of a medium date, with `{day}`, `{month_short}` and `{year}`.
    pub date_medium: &'static str,
    /// Pattern of a month heading, with `{month}` and `{year}`.
    pub month_year: &'static str,
    /// Decimal mark.
    pub decimal: &'static str,
    /// Thousands separator.
    pub group: &'static str,
    /// Suffixes for thousands, millions, billions and trillions in compact numbers.
    pub compact: [&'static str; 4],
    /// Pattern of a percentage, with `{n}`.
    pub percent: &'static str,
}

/// English, with United States conventions for dates.
pub const EN: Locale = Locale {
    tag: "en",
    messages: MESSAGES_EN,
    months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
    months_short: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
    weekdays: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
    weekdays_short: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
    weekdays_narrow: ["S", "M", "T", "W", "T", "F", "S"],
    week_start: 0,
    date_order: [DatePart::Month, DatePart::Day, DatePart::Year],
    date_separator: "/",
    date_long: "{weekday}, {month} {day}, {year}",
    date_medium: "{month_short} {day}, {year}",
    month_year: "{month} {year}",
    decimal: ".",
    group: ",",
    compact: ["K", "M", "B", "T"],
    percent: "{n}%",
};

/// English, with day-first dates and a week that starts on Monday.
pub const EN_GB: Locale = Locale {
    tag: "en-GB",
    messages: MESSAGES_EN,
    months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
    months_short: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"],
    weekdays: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
    weekdays_short: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
    weekdays_narrow: ["S", "M", "T", "W", "T", "F", "S"],
    week_start: 1,
    date_order: [DatePart::Day, DatePart::Month, DatePart::Year],
    date_separator: "/",
    date_long: "{weekday}, {day} {month} {year}",
    date_medium: "{day} {month_short} {year}",
    month_year: "{month} {year}",
    decimal: ".",
    group: ",",
    compact: ["k", "m", "bn", "tn"],
    percent: "{n}%",
};

/// Bahasa Indonesia.
pub const ID: Locale = Locale {
    tag: "id-ID",
    messages: MESSAGES_ID,
    months: ["Januari", "Februari", "Maret", "April", "Mei", "Juni", "Juli", "Agustus", "September", "Oktober", "November", "Desember"],
    months_short: ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"],
    weekdays: ["Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu"],
    weekdays_short: ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"],
    weekdays_narrow: ["M", "S", "S", "R", "K", "J", "S"],
    week_start: 0,
    date_order: [DatePart::Day, DatePart::Month, DatePart::Year],
    date_separator: "/",
    date_long: "{weekday}, {day} {month} {year}",
    date_medium: "{day} {month_short} {year}",
    month_year: "{month} {year}",
    decimal: ",",
    group: ".",
    compact: [" rb", " jt", " M", " T"],
    percent: "{n}%",
};

static DEFAULT: AtomicPtr<Locale> = AtomicPtr::new(&EN as *const Locale as *mut Locale);

thread_local! {
    static CURRENT: Cell<Option<&'static Locale>> = const { Cell::new(None) };
}

/// Sets the locale used wherever [`with`] is not in effect. Call it once at start-up.
pub fn set_default(locale: &'static Locale) {
    DEFAULT.store(locale as *const Locale as *mut Locale, Ordering::Relaxed);
}

/// The locale in effect right now.
pub fn current() -> &'static Locale {
    CURRENT.with(|c| c.get()).unwrap_or_else(|| {
        // SAFETY: the pointer always comes from a `&'static Locale` (see `set_default`).
        unsafe { &*DEFAULT.load(Ordering::Relaxed) }
    })
}

/// The built-in labels of the locale in effect.
pub fn t() -> &'static Messages {
    &current().messages
}

/// Renders with another locale: everything built inside `render` uses it.
pub fn with<R>(locale: &'static Locale, render: impl FnOnce() -> R) -> R {
    struct Restore(Option<&'static Locale>);
    impl Drop for Restore {
        fn drop(&mut self) {
            CURRENT.with(|c| c.set(self.0));
        }
    }
    let _restore = Restore(CURRENT.with(|c| c.replace(Some(locale))));
    render()
}

/// Fills the placeholders of a message: `fill("Page {n}", &[("n", "3")])` gives `"Page 3"`.
///
/// A message with two forms (`"1 star|{n} stars"`) uses the first when the value of `n` is `1`.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let template = match template.split_once('|') {
        Some((one, other)) => {
            if values.iter().any(|(k, v)| *k == "n" && *v == "1") {
                one
            } else {
                other
            }
        }
        None => template,
    };
    let mut out = String::with_capacity(template.len() + 8);
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) => {
                let key = &after[..end];
                match values.iter().find(|(k, _)| *k == key) {
                    Some((_, v)) => out.push_str(v),
                    None => {
                        out.push('{');
                        out.push_str(key);
                        out.push('}');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Fills a message that has the single placeholder `{n}`.
pub(crate) fn fill_n(template: &str, n: impl ToString) -> String {
    fill(template, &[("n", &n.to_string())])
}

fn round_half_up(value: f64, digits: i32) -> f64 {
    let m = 10f64.powi(digits);
    let scaled = value.abs() * m;
    // Guard against results such as 1.005 * 100 = 100.49999999999999.
    let rounded = (scaled + 1e-9).round() / m;
    if value < 0.0 {
        -rounded
    } else {
        rounded
    }
}

impl Locale {
    /// 1284 gives "1,284". At most two decimal places are kept.
    pub fn number(&self, n: f64) -> String {
        self.number_with(n, 2)
    }

    /// 12900 gives "12.9K": a short form for axis labels and tiles.
    pub fn number_compact(&self, n: f64) -> String {
        let abs = n.abs();
        if abs < 1000.0 || !abs.is_finite() {
            return self.number_with(n, 1);
        }
        let mut unit = 0usize;
        let mut scaled = abs / 1000.0;
        while unit < 3 && round_half_up(scaled, if scaled < 100.0 { 1 } else { 0 }) >= 1000.0 {
            scaled /= 1000.0;
            unit += 1;
        }
        // Like browsers do, one decimal place only below 100.
        let digits = if scaled < 100.0 { 1 } else { 0 };
        let text = self.number_with(round_half_up(scaled, digits), digits as usize);
        format!("{}{}{}", if n < 0.0 { "-" } else { "" }, text, self.compact[unit])
    }

    /// 0.42 gives "42%".
    pub fn percent(&self, fraction: f64) -> String {
        fill(self.percent, &[("n", &self.number_with(round_half_up(fraction * 100.0, 0), 0))])
    }

    fn number_with(&self, n: f64, max_decimals: usize) -> String {
        if !n.is_finite() {
            return if n.is_nan() {
                "NaN".into()
            } else if n > 0.0 {
                "∞".into()
            } else {
                "-∞".into()
            };
        }
        let rounded = round_half_up(n, max_decimals as i32);
        let fixed = format!("{:.*}", max_decimals, rounded.abs());
        let (int, frac) = match fixed.split_once('.') {
            Some((i, f)) => (i, f.trim_end_matches('0')),
            None => (fixed.as_str(), ""),
        };
        let mut out = String::new();
        if rounded < 0.0 && (int != "0" || !frac.is_empty()) {
            out.push('-');
        }
        for (i, ch) in int.chars().enumerate() {
            if i > 0 && (int.len() - i) % 3 == 0 {
                out.push_str(self.group);
            }
            out.push(ch);
        }
        if !frac.is_empty() {
            out.push_str(self.decimal);
            out.push_str(frac);
        }
        out
    }

    /// "Tuesday, 8 December 2026": unambiguous, for labels and screen readers.
    pub fn date_long(&self, d: Date) -> String {
        self.date_pattern(self.date_long, d)
    }

    /// "8 Dec 2026".
    pub fn date_medium(&self, d: Date) -> String {
        self.date_pattern(self.date_medium, d)
    }

    /// "December 2026".
    pub fn month_year(&self, d: Date) -> String {
        self.date_pattern(self.month_year, d)
    }

    fn date_pattern(&self, pattern: &str, d: Date) -> String {
        fill(
            pattern,
            &[("weekday", self.weekdays[d.weekday() as usize]), ("day", &d.day().to_string()), ("month", self.months[(d.month() - 1) as usize]), ("month_short", self.months_short[(d.month() - 1) as usize]), ("year", &d.year().to_string())],
        )
    }

    /// A short numeric date in the locale's own order: 08/12/2026.
    pub fn date_input(&self, d: Date) -> String {
        let mut out = String::new();
        for (i, part) in self.date_order.iter().enumerate() {
            if i > 0 {
                out.push_str(self.date_separator);
            }
            match part {
                DatePart::Day => out.push_str(&format!("{:02}", d.day())),
                DatePart::Month => out.push_str(&format!("{:02}", d.month())),
                DatePart::Year => out.push_str(&format!("{:04}", d.year())),
            }
        }
        out
    }

    /// The shape of a numeric date, for placeholders and hints: DD/MM/YYYY.
    pub fn date_input_pattern(&self) -> String {
        let parts: Vec<&str> = self
            .date_order
            .iter()
            .map(|p| match p {
                DatePart::Day => "DD",
                DatePart::Month => "MM",
                DatePart::Year => "YYYY",
            })
            .collect();
        parts.join(self.date_separator)
    }

    /// Reads what a person typed: the locale's numeric order, or YYYY-MM-DD.
    pub fn parse_date_input(&self, text: &str) -> Option<Date> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        if let Some(d) = Date::parse_iso(text) {
            return Some(d);
        }
        let nums: Vec<i32> = text.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).map(|s| s.parse().ok()).collect::<Option<_>>()?;
        if nums.len() != 3 {
            return None;
        }
        let (mut y, mut m, mut d) = (0, 0, 0);
        for (part, n) in self.date_order.iter().zip(nums) {
            match part {
                DatePart::Day => d = n,
                DatePart::Month => m = n,
                DatePart::Year => y = n,
            }
        }
        if y < 100 {
            y += if y < 50 { 2000 } else { 1900 };
        }
        Date::new(y, m as u32, d as u32)
    }

    /// Weekday names starting from the locale's first day of the week.
    pub fn weekdays_from_start(&self, names: &[&'static str; 7]) -> [&'static str; 7] {
        let mut out = [""; 7];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = names[(self.week_start as usize + i) % 7];
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders() {
        assert_eq!(fill("Page {n}", &[("n", "3")]), "Page 3");
        assert_eq!(fill(EN.messages.stars, &[("n", "1")]), "1 star");
        assert_eq!(fill(EN.messages.stars, &[("n", "4")]), "4 stars");
        assert_eq!(fill(ID.messages.range_of, &[("from", "1"), ("to", "10"), ("total", "42")]), "1–10 dari 42");
        assert_eq!(fill("{x} {", &[]), "{x} {");
    }

    #[test]
    fn numbers() {
        assert_eq!(EN.number(1284.0), "1,284");
        assert_eq!(EN.number(1234567.891), "1,234,567.89");
        assert_eq!(EN.number(-0.5), "-0.5");
        assert_eq!(EN.number(0.0), "0");
        assert_eq!(ID.number(1284.5), "1.284,5");
        assert_eq!(EN.number_compact(12900.0), "12.9K");
        assert_eq!(EN.number_compact(999.0), "999");
        assert_eq!(EN.number_compact(1000.0), "1K");
        assert_eq!(EN.number_compact(999_950.0), "1M");
        assert_eq!(EN.number_compact(123_456.0), "123K");
        assert_eq!(EN.number_compact(2_500_000.0), "2.5M");
        assert_eq!(ID.number_compact(12900.0), "12,9\u{a0}rb");
        assert_eq!(EN.percent(0.42), "42%");
    }

    #[test]
    fn dates() {
        let d = Date::new(2026, 12, 8).unwrap();
        assert_eq!(EN_GB.date_long(d), "Tuesday, 8 December 2026");
        assert_eq!(EN.date_long(d), "Tuesday, December 8, 2026");
        assert_eq!(ID.date_long(d), "Selasa, 8 Desember 2026");
        assert_eq!(EN_GB.date_medium(d), "8 Dec 2026");
        assert_eq!(EN_GB.date_input(d), "08/12/2026");
        assert_eq!(EN.date_input(d), "12/08/2026");
        assert_eq!(EN_GB.date_input_pattern(), "DD/MM/YYYY");
        assert_eq!(EN_GB.parse_date_input("8/12/26"), Some(d));
        assert_eq!(EN.parse_date_input("12/8/2026"), Some(d));
        assert_eq!(EN.parse_date_input("2026-12-08"), Some(d));
        assert_eq!(EN.parse_date_input("31/31/2026"), None);
        assert_eq!(EN_GB.weekdays_from_start(&EN_GB.weekdays_short)[0], "Mon");
    }

    #[test]
    fn scoped_locale() {
        assert_eq!(t().close, "Close");
        with(&ID, || assert_eq!(t().close, "Tutup"));
        assert_eq!(t().close, "Close");
    }
}
