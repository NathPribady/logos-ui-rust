//! Page pictures and texts on their way to the reader, mixed up: what a "network capture", a saved log of the
//! browser's traffic or a picture grabber catches is noise. The reader (`logos-reader.js`) puts it in order again.
//!
//! This is no secret from somebody who reads the script; it keeps tools out, and whoever builds their own is
//! seen by what they do (the readings that Langka keeps).

/// Mixes the bytes up, or puts mixed ones in order again: the same step both ways. `opening` is the reader's
/// ticket for the document ([`crate::cf::open_pages`]), `n` the page.
///
/// ```
/// use logosid_site::mix::mix;
/// let mut b = b"RIFF....WEBP and more".to_vec();
/// mix(&mut b, "0123456789abcdef", 7);
/// assert_ne!(&b[..4], b"RIFF");
/// mix(&mut b, "0123456789abcdef", 7);
/// assert_eq!(&b, b"RIFF....WEBP and more");
/// ```
pub fn mix(bytes: &mut [u8], opening: &str, n: u32) {
    let seed = opening.bytes().fold(2_166_136_261u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619));
    let mut s = seed ^ n.wrapping_mul(2_654_435_761);
    if s == 0 {
        s = 1;
    }
    for part in bytes.chunks_mut(4) {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        for (b, k) in part.iter_mut().zip(s.to_le_bytes()) {
            *b ^= k;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_does_the_same() {
        // The same bytes that `unmix` in logos-reader.js gives.
        let mut b = [0u8; 10];
        mix(&mut b, "a1b2c3d4", 3);
        assert_eq!(b, EXPECTED);
        let mut other = [0u8; 10];
        mix(&mut other, "a1b2c3d4", 4);
        assert_ne!(b, other);
    }

    const EXPECTED: [u8; 10] = [169, 64, 33, 18, 211, 203, 187, 124, 83, 143];
}
