use crate::html::{el, num, Markup, Render};
use crate::icons::Icon;
use crate::locale::{fill, t};
use crate::macros::{choices, component};

component! {
    /// A row of slides that scrolls sideways with native scrolling and scroll-snap.
    ///
    /// Swipe, trackpad and the arrow keys work without the script, and nothing moves by itself. The script
    /// adds the previous and next buttons and the dots, and sends `lg:change` with the page now in view.
    pub struct Carousel() {
        /// Names the carousel, for example "Featured collections".
        label: String,
        /// Slides visible at once on wide screens. Phones always show one, with the next peeking in.
        per_view: u32 = 1,
        /// Space between slides, in pixels.
        gap: u32 = 16,
        /// Leaves out the previous and next buttons.
        no_arrows: bool,
        /// Leaves out the dots.
        no_dots: bool,
        [slides: Vec<Markup> = Vec::new()],
    }
}

impl Carousel {
    /// A carousel with its name and slides.
    pub fn new<I>(label: impl Into<String>, slides: I) -> Self
    where
        I: IntoIterator,
        I::Item: Render,
    {
        let mut carousel = Carousel::default().label(label);
        carousel.slides = slides.into_iter().map(|s| s.render()).collect();
        carousel
    }
    /// Adds a slide.
    pub fn slide(mut self, slide: impl Render) -> Self {
        self.slides.push(slide.render());
        self
    }
}

impl Render for Carousel {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let total = self.slides.len().to_string();
        el("section")
            .attr("aria-roledescription", "carousel")
            .attr("aria-label", self.label.as_str())
            .class("lg-carousel")
            .attr("data-per", self.per_view)
            .attr("data-lg-no-arrows", self.no_arrows)
            .attr("data-lg-no-dots", self.no_dots)
            .attrs(&self.attrs)
            .style("--lg-carousel-per", self.per_view.to_string())
            .style("--lg-carousel-gap", format!("{}px", self.gap))
            .child(el("div").class("lg-carousel__track").attr("tabindex", "0").attr("role", "group").attr("aria-label", self.label.as_str()).children(self.slides.iter().enumerate().map(|(i, slide)| {
                el("div").class("lg-carousel__slide").attr("role", "group").attr("aria-roledescription", "slide").attr("aria-label", fill(m.slide_of, &[("n", &(i + 1).to_string()), ("total", &total)])).child(slide)
            })))
            .render_to(out);
    }
}

choices! {
    /// Where a video is hosted.
    pub enum VideoProvider { Youtube = "youtube", Vimeo = "vimeo" }
}

component! {
    /// A video player that loads nothing from the provider until someone presses play. Needs the script.
    ///
    /// The page stays fast and no tracking cookies are set on arrival. YouTube embeds use the
    /// privacy-enhanced domain.
    pub struct VideoEmbed() {
        /// Names the video for the play button and the player frame.
        title: String,
        /// Where the video is hosted. Used with `video_id`.
        provider: VideoProvider = VideoProvider::Youtube,
        /// The video's id at the provider.
        video_id: Option<String>,
        /// Any embeddable player address, instead of `provider` and `video_id`.
        src: Option<String>,
        /// Image shown before playback. YouTube videos get their thumbnail by default; host your own to
        /// avoid the request.
        poster: Option<String>,
        /// Width divided by height.
        ratio: f64 = 16.0 / 9.0,
        /// Start position in seconds.
        start: Option<u32>,
    }
}

impl VideoEmbed {
    /// A video with its title. Give it a `video_id` or a `src`.
    pub fn new(title: impl Into<String>) -> Self {
        VideoEmbed::default().title(title)
    }
}

impl Render for VideoEmbed {
    fn render_to(&self, out: &mut String) {
        let id = self.video_id.as_deref().unwrap_or("");
        let url = self.src.clone().unwrap_or_else(|| match self.provider {
            VideoProvider::Vimeo => format!("https://player.vimeo.com/video/{id}?autoplay=1{}", self.start.map(|s| format!("#t={s}s")).unwrap_or_default()),
            VideoProvider::Youtube => format!("https://www.youtube-nocookie.com/embed/{id}?autoplay=1&rel=0{}", self.start.map(|s| format!("&start={s}")).unwrap_or_default()),
        });
        let image = self.poster.clone().or_else(|| (self.provider == VideoProvider::Youtube && self.video_id.is_some() && self.src.is_none()).then(|| format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg")));
        el("div")
            .class("lg-video")
            .attr("data-lg-src", url)
            .attr("data-lg-title", self.title.as_str())
            .attrs(&self.attrs)
            .style("aspect-ratio", num(self.ratio))
            .child(
                el("button")
                    .attr("type", "button")
                    .class("lg-video__button")
                    .attr("aria-label", fill(t().play_video, &[("title", &self.title)]))
                    .child(image.map(|src| el("img").attr("src", src).attr("alt", "").attr("loading", "lazy").attr("decoding", "async")))
                    .child(el("span").class("lg-video__play").attr("aria-hidden", "true").child(Icon::PLAY.size(24))),
            )
            .render_to(out);
    }
}

component! {
    /// A compact audio player for recordings and oral histories. Needs the script.
    ///
    /// Play or pause, a seek slider that announces the position, elapsed and total time, and mute. It
    /// drives a real `<audio>` element, so media keys and background play work.
    pub struct AudioPlayer() {
        /// Address of the audio file.
        src: String,
        /// Names the recording.
        title: String,
        /// A line under the title: speaker, date, collection.
        description: Markup,
    }
}

impl AudioPlayer {
    /// A player for a file, with the name of the recording.
    pub fn new(src: impl Into<String>, title: impl Into<String>) -> Self {
        AudioPlayer::default().src(src).title(title)
    }
}

impl Render for AudioPlayer {
    fn render_to(&self, out: &mut String) {
        let m = t();
        let (frame, rest) = self.attrs.split_box();
        el("div")
            .class("lg-audio")
            .attr("data-lg-title", self.title.as_str())
            .attrs(&frame)
            .child(el("audio").attr("src", self.src.as_str()).attr("preload", "metadata").attrs(&rest))
            .child(el("button").attr("type", "button").class("lg-audio__play").attr("aria-label", format!("{}: {}", m.play, self.title)).child(Icon::PLAY.size(18)))
            .child(
                el("div")
                    .class("lg-audio__main")
                    .child(el("div").class("lg-audio__title").child(self.title.as_str()))
                    .child((!self.description.is_empty()).then(|| el("div").class("lg-audio__desc").child(&self.description)))
                    .child(
                        el("div")
                            .class("lg-audio__seek")
                            .child(
                                el("input")
                                    .attr("type", "range")
                                    .class("lg-slider")
                                    .attr("min", "0")
                                    .attr("max", "1")
                                    .attr("step", "1")
                                    .attr("value", "0")
                                    .attr("aria-label", format!("{}: {}", m.seek, self.title))
                                    .attr("aria-valuetext", "0:00 / 0:00")
                                    .style("--lg-slider-ratio", "0"),
                            )
                            .child(el("span").class("lg-audio__time").attr("aria-hidden", "true").child("0:00 / 0:00")),
                    ),
            )
            .child(el("button").attr("type", "button").class("lg-btn").attr("data-variant", "ghost").attr("data-size", "icon-sm").attr("aria-label", m.mute).attr("aria-pressed", "false").child(Icon::VOLUME.size(16)))
            .render_to(out);
    }
}

/// One picture of a [`Gallery`].
#[derive(Clone, Debug)]
pub struct GalleryImage {
    src: String,
    thumbnail: Option<String>,
    alt: String,
    caption: Markup,
}

impl GalleryImage {
    /// A picture: the address of the full-size image, and a description of what is in it. The description
    /// is required: a caption rarely says what the picture shows.
    pub fn new(src: impl Into<String>, alt: impl Into<String>) -> Self {
        GalleryImage { src: src.into(), thumbnail: None, alt: alt.into(), caption: Markup::default() }
    }
    /// A smaller file for the grid.
    pub fn thumbnail(mut self, thumbnail: impl Into<String>) -> Self {
        self.thumbnail = Some(thumbnail.into());
        self
    }
    /// Shown with the image in the viewer.
    pub fn caption(mut self, caption: impl Render) -> Self {
        self.caption = caption.render();
        self
    }
}

component! {
    /// A grid of thumbnails that open in a full-screen viewer. Needs the script.
    ///
    /// The viewer is a modal dialog with previous and next buttons, arrow-key and swipe navigation, a
    /// position counter that is announced, and Escape to close.
    pub struct Gallery() {
        /// The images, in order.
        images: Vec<GalleryImage>,
        /// Names the set, for example "Photographs".
        label: String,
        /// Smallest thumbnail width in pixels; the grid fits as many columns as there is room for.
        min_width: u32 = 140,
        /// Thumbnail shape, width divided by height.
        ratio: f64 = 1.0,
    }
}

impl Gallery {
    /// A gallery with its name and images.
    pub fn new(label: impl Into<String>, images: impl IntoIterator<Item = GalleryImage>) -> Self {
        Gallery::default().label(label).images(images)
    }
}

impl Render for Gallery {
    fn render_to(&self, out: &mut String) {
        el("ul")
            .attr("aria-label", self.label.as_str())
            .class("lg-gallery")
            .attrs(&self.attrs)
            .style("--lg-gallery-min", format!("{}px", self.min_width))
            .children(self.images.iter().map(|image| {
                el("li").child(
                    el("button")
                        .attr("type", "button")
                        .class("lg-gallery__item")
                        .style("aspect-ratio", num(self.ratio))
                        .attr("aria-label", fill(t().open_image, &[("label", &image.alt)]))
                        .attr("aria-haspopup", "dialog")
                        .attr("data-lg-src", image.src.as_str())
                        .attr("data-lg-alt", image.alt.as_str())
                        .attr("data-lg-caption", (!image.caption.is_empty()).then(|| image.caption.as_str()))
                        .child(el("img").attr("src", image.thumbnail.as_deref().unwrap_or(&image.src)).attr("alt", "").attr("loading", "lazy").attr("decoding", "async")),
                )
            }))
            .render_to(out);
    }
}
