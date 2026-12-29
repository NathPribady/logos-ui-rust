use crate::site::*;
use crate::sample::picture;
use logosid_ui::prelude::*;

pub fn page() -> Page {
    Page::new("Gallery and lightbox", "A grid of thumbnails that open in a full-screen viewer.")
        .components(&["Gallery", "GalleryImage"])
        .demo("basic", "Gallery", "Open an image, then use the arrow keys, the buttons or a swipe to move through the set.", basic)
        .demo("wide", "Wider thumbnails", "", wide)
        .usage(&[
            "Open the viewer by itself when your thumbnails are laid out some other way: `LogosUI.lightbox({ images, index, label })`.",
            "Serve a small `thumbnail` for the grid and the large `src` only in the viewer.",
        ])
        .a11y(&[
            "Each thumbnail is a button named “Open image:” followed by the image's alt text, which is required.",
            "The viewer is a modal dialog: focus is trapped, Escape closes it, and focus returns to the thumbnail.",
            "The position (“Image 3 of 8”) is announced when it changes, and captions are real text below the image.",
            "The viewer's controls are white on near-black with their own white focus ring, in both themes.",
        ])
        .keyboard(&[("Enter / Space", "Opens the focused thumbnail"), ("← / →", "Previous or next image"), ("Escape", "Closes the viewer")])
}

fn images() -> impl Iterator<Item = GalleryImage> {
    (0..8).map(|i| {
        GalleryImage::new(picture(i, 1280, 960), format!("Placeholder landscape {}: hills under a pale sun", i + 1))
            .thumbnail(picture(i, 320, 320))
            .caption(format!("Generated placeholder {}. In a real gallery this caption gives the photographer, place and year.", i + 1))
    })
}

fn basic() -> Markup {
    Gallery::new("Placeholder photographs", images()).render()
}

fn wide() -> Markup {
    Gallery::new("Placeholder photographs, wide thumbnails", images().take(4)).min_width(200).ratio(4.0 / 3.0).render()
}
