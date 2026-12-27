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

/// The year in the footer's copyright line.
pub const YEAR: &str = "2026";

#[cfg(test)]
mod tests {
    #[test]
    fn leaves_itself_out() {
        let names: Vec<&str> = super::others("https://gerwani.logosid.app/").map(|m| m.name).collect();
        assert!(!names.contains(&"Ensiklopedia Gerwani"));
        assert_eq!(names.len(), super::SITES.len() - 1);
    }
}
