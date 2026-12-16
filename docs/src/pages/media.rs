use crate::site::*;
use crate::sample::{cover, encode_uri_component, CoverRatio};
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Video and audio", "A video embed that loads nothing from the provider until someone presses play, and a compact player for recordings.")
        .components(&["VideoEmbed", "AudioPlayer"])
        .demo("video", "Video embed", "Until play is pressed this is one image and a button. For YouTube give `video_id`: the embed then uses the privacy-enhanced domain and the video's own thumbnail. This demo uses a stand-in player.", video)
        .demo("audio", "Audio player", "Play or pause, seek, see the time, mute. It drives a real <audio> element, so media keys and background playback keep working.", audio)
        .usage(&[
            "Videos with speech need captions, and recordings need a transcript nearby (WCAG 1.2). The players cannot supply those for you.",
            "Host the poster image yourself to avoid any request to the provider before play.",
        ])
        .a11y(&[
            "The play button is named after the video (“Play video: Reading old handwriting”); the frame that replaces it has the same title and receives focus.",
            "The seek slider is a native range input that announces the position as “0:42 / 3:10”.",
            "The play and mute buttons are 44 pixels on touch screens.",
        ])
        .keyboard(&[("Enter / Space", "Plays or pauses"), ("← / →", "Seeks, when the slider is focused")])
}

fn video() -> Markup {
    // A stand-in for a provider's player, so this example makes no third-party request. With a real video, give
    // `.video_id("…")` instead of `.src(..)`.
    let player = format!(
        "data:text/html;charset=utf-8,{}",
        encode_uri_component("<body style=\"margin:0;display:grid;place-items:center;height:100vh;background:#111114;color:#fff;font:16px system-ui\">The provider's player loads here.</body>")
    );
    col_with(16, Some(560), VideoEmbed::new("Reading old handwriting, lesson 3").poster(cover("Reading old handwriting", 1, CoverRatio::Wide)).src(player)).render()
}

fn audio() -> Markup {
    col_with(16, Some(520), AudioPlayer::new(tone(), "Interview with a batik workshop owner").description("Sample tone, three seconds")).render()
}

/// Three seconds of a soft tone as a WAV file in a data: address, generated so the example needs no audio file.
fn tone() -> String {
    const RATE: u32 = 8000;
    let samples = RATE * 3;
    let mut bytes = Vec::with_capacity(44 + samples as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + samples).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&8u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&samples.to_le_bytes());
    for i in 0..samples {
        let (i, n) = (f64::from(i), f64::from(samples));
        let fade = 1f64.min(i / 800.0).min((n - i) / 800.0);
        let wave = 40.0 * ((i / f64::from(RATE)) * 2.0 * std::f64::consts::PI * 330.0).sin() * fade;
        bytes.push((128.0 + (wave + 0.5).floor()) as u8);
    }
    format!("data:audio/wav;base64,{}", crate::sample::base64(&bytes))
}
