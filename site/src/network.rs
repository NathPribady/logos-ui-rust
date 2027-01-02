//! The Logos ID network: its sites, the donation link and the contact address.
//!
//! A new site is added here once; every site's header menu and footer list it at their next build.

/// One site of the network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    /// The site's address, without a trailing slash.
    pub url: &'static str,
    /// Its name as shown in menus.
    pub name: &'static str,
}

/// Every site of the network, in the order menus show them. The current site leaves itself out.
pub const SITES: &[Member] = &[
    Member { url: "https://logosid.app", name: "Logos ID" },
    Member { url: "https://langka.logosid.app", name: "Pustaka Langka" },
    Member { url: "https://perempuan.logosid.app", name: "Ensiklopedia Perempuan" },
    Member { url: "https://pendidikan.logosid.app", name: "Ensiklopedia Pendidikan" },
    Member { url: "https://gerwani.logosid.app", name: "Ensiklopedia Gerwani" },
    Member { url: "https://papua.logosid.app", name: "Arsip Papua" },
    Member { url: "https://1998.logosid.app", name: "Arsip Mei 1998" },
    Member { url: "https://buku.logosid.app", name: "Toko Buku Langka" },
    Member { url: "https://darurat.logosid.app", name: "Saling Jaga" },
];

/// The network without the site at `origin`.
pub fn others(origin: &str) -> impl Iterator<Item = &'static Member> + '_ {
    let origin = origin.trim_end_matches('/');
    SITES.iter().filter(move |m| m.url != origin)
}

/// Where readers support Logos ID.
pub const DONATE: &str = "https://lynk.id/logos_id/s/5g2jg6w8xnx2";

/// The contact address shown on every site.
pub const EMAIL: &str = "langka@logosid.app";

/// The year in the footer's copyright line: this year, by the clock in Jakarta.
pub fn year() -> i64 {
    year_at(seconds())
}

#[cfg(target_arch = "wasm32")]
fn seconds() -> i64 {
    (js_sys::Date::now() / 1000.0) as i64
}

#[cfg(not(target_arch = "wasm32"))]
fn seconds() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// The year in Jakarta at a moment, in seconds since 1970.
fn year_at(seconds: i64) -> i64 {
    // Days since 1 March of the year 0, whose years end with the leap day.
    let days = (seconds + 7 * 3600).div_euclid(86_400) + 719_468;
    let era = days.div_euclid(146_097);
    let day = days.rem_euclid(146_097);
    let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
    let day_of_year = day - (365 * year + year / 4 - year / 100);
    // January and February belong to the next year.
    era * 400 + year + i64::from(day_of_year >= 306)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_year_turns_in_jakarta() {
        // 31 December 2026, 23.59.59, and a second later.
        assert_eq!(super::year_at(1_798_736_399), 2026);
        assert_eq!(super::year_at(1_798_736_400), 2027);
        // 29 February and 31 December 2028, 1 January 2029.
        assert_eq!(super::year_at(1_835_402_400), 2028);
        assert_eq!(super::year_at(1_861_833_600), 2028);
        assert_eq!(super::year_at(1_861_894_800), 2029);
        assert!(super::year() >= 2027);
    }

    #[test]
    fn leaves_itself_out() {
        let names: Vec<&str> = super::others("https://gerwani.logosid.app/").map(|m| m.name).collect();
        assert!(!names.contains(&"Ensiklopedia Gerwani"));
        assert_eq!(names.len(), super::SITES.len() - 1);
    }
}
