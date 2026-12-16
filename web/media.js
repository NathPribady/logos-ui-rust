// Carousel, video, audio and the image viewer.
import { $, $$, D, L, W, attr, closeLayer, data, emit, escapeHtml as esc, fill, flag, has, hideOthers, html, icon, lockScroll, num, on, openLayer, setup, swapIcon, trapFocus } from "./core.js";

/* ---------- Carousel ---------- */

const trackOf = (carousel) => $(":scope > .lg-carousel__track", carousel);
const pageStep = (track) => (track.clientWidth || 1) + (parseFloat(getComputedStyle(track).columnGap) || 0);
function measure(carousel) {
  const track = trackOf(carousel);
  const left = Math.abs(track.scrollLeft);
  // One page is the visible width plus the gap that follows it, so four slides shown one at a time are four pages.
  const step = pageStep(track);
  const pages = Math.max(1, Math.ceil((track.scrollWidth + step - track.clientWidth - 2) / step));
  const index = left + track.clientWidth >= track.scrollWidth - 2 ? pages - 1 : Math.min(pages - 1, Math.round(left / step));
  const [arrows, dots] = [!has(carousel, "no-arrows"), !has(carousel, "no-dots")];
  let nav = $(":scope > .lg-carousel__nav", carousel);
  if ((!arrows && !dots) || pages < 2) nav?.remove();
  else {
    // The buttons are rebuilt only when the number of pages changes, so focus stays on them while they are used.
    if (!nav || num(nav, "pages") !== pages) {
      const arrow = (label, name, step) => (arrows ? `<button type="button" class="lg-btn" data-variant="outline" data-size="icon-sm" aria-label="${esc(label)}" data-lg-slide="${step}">${icon(name)}</button>` : "");
      const points = dots ? `<div class="lg-carousel__dots">${Array.from({ length: pages }, (_, i) => `<button type="button" class="lg-carousel__dot" aria-label="${esc(fill(L.goToSlide, { n: i + 1 }))}" data-lg-dot="${i}"></button>`).join("")}</div>` : "";
      const next = html(`<div class="lg-carousel__nav" data-lg-pages="${pages}">${arrow(L.previousSlide, "chevronLeft", -1)}${points}${arrow(L.nextSlide, "chevronRight", 1)}</div>`);
      if (nav) nav.replaceWith(next);
      else carousel.appendChild(next);
      nav = next;
    }
    for (const btn of $$("[data-lg-slide]", nav)) btn.disabled = data(btn, "slide") === "-1" ? index === 0 : index >= pages - 1;
    $$("[data-lg-dot]", nav).forEach((dot, i) => attr(dot, "aria-current", i === index ? "true" : null));
  }
  if (carousel.lgIndex !== index) {
    const first = carousel.lgIndex === undefined;
    carousel.lgIndex = index;
    if (!first) emit(carousel, "change", { index });
  }
}
function goToSlide(carousel, page) {
  const track = trackOf(carousel);
  const rtl = getComputedStyle(track).direction === "rtl";
  track.scrollTo({ left: page * pageStep(track) * (rtl ? -1 : 1), behavior: W.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
}
setup(".lg-carousel", (carousel) => {
  const track = trackOf(carousel);
  let frame = 0;
  track.addEventListener(
    "scroll",
    () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => measure(carousel));
    },
    { passive: true },
  );
  new ResizeObserver(() => measure(carousel)).observe(track);
  measure(carousel);
});
on("click", "[data-lg-slide]", (e, btn) => goToSlide(btn.closest(".lg-carousel"), btn.closest(".lg-carousel").lgIndex + num(btn, "slide")));
on("click", "[data-lg-dot]", (e, dot) => goToSlide(dot.closest(".lg-carousel"), num(dot, "dot")));

/* ---------- Video: nothing is fetched from the provider until play is pressed ---------- */

on("click", ".lg-video__button", (e, btn) => {
  const box = btn.parentElement;
  const frame = html(`<iframe src="${esc(data(box, "src"))}" title="${esc(data(box, "title", ""))}" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" allowfullscreen></iframe>`);
  btn.replaceWith(frame);
  frame.focus();
  emit(box, "play", null);
});

/* ---------- Audio ---------- */

const clock = (s) => {
  if (!isFinite(s) || s < 0) s = 0;
  const m = Math.floor(s / 60);
  return `${m >= 60 ? `${Math.floor(m / 60)}:${String(m % 60).padStart(2, "0")}` : m}:${String(Math.floor(s % 60)).padStart(2, "0")}`;
};
/** Draws a player from its audio element. */
function syncAudio(box, moved) {
  const audio = $("audio", box);
  const playing = !audio.paused && !audio.ended;
  const duration = isFinite(audio.duration) ? audio.duration : 0;
  const time = moved ?? audio.currentTime;
  const play = $(".lg-audio__play", box);
  if ((box.getAttribute("data-playing") === "true") !== playing) {
    flag(box, "data-playing", playing);
    play.setAttribute("aria-label", `${playing ? L.pause : L.play}: ${data(box, "title", "")}`);
    swapIcon(play, playing ? "pause" : "play", 18);
  }
  const seek = $(".lg-slider", box);
  const text = `${clock(time)} / ${clock(duration)}`;
  seek.max = Math.max(1, Math.floor(duration));
  seek.value = Math.floor(time);
  seek.setAttribute("aria-valuetext", text);
  seek.style.setProperty("--lg-slider-ratio", duration > 0 ? time / duration : 0);
  $(".lg-audio__time", box).textContent = text;
  const mute = $(":scope > .lg-btn", box);
  if ((mute.getAttribute("aria-pressed") === "true") !== audio.muted) {
    mute.setAttribute("aria-pressed", String(audio.muted));
    mute.setAttribute("aria-label", audio.muted ? L.unmute : L.mute);
    swapIcon(mute, audio.muted ? "volumeOff" : "volume", 16);
  }
}
// Media events do not bubble, so they are caught on the way down.
for (const type of ["play", "pause", "ended", "timeupdate", "durationchange", "volumechange"]) {
  D.addEventListener(type, (e) => e.target instanceof HTMLAudioElement && e.target.parentElement.matches(".lg-audio") && syncAudio(e.target.parentElement), true);
}
setup(".lg-audio", (box) => syncAudio(box));
on("click", ".lg-audio__play", (e, btn) => {
  const audio = $("audio", btn.parentElement);
  if (audio.paused) audio.play();
  else audio.pause();
});
on("input", ".lg-audio__seek > .lg-slider", (e, seek) => {
  const box = seek.closest(".lg-audio");
  $("audio", box).currentTime = Number(seek.value);
  syncAudio(box, Number(seek.value));
});
on("click", ".lg-audio > .lg-btn", (e, btn) => {
  const audio = $("audio", btn.parentElement);
  audio.muted = !audio.muted;
});

/* ---------- Gallery and the image viewer ---------- */

/**
 * Opens the full-screen viewer, as `LogosUI.lightbox({ images, index, label })` does.
 * `images` are `{ src, alt, caption? }`; a caption is HTML you trust.
 */
export function lightbox({ images, index = 0, label = "", beside = D.body.lastElementChild }) {
  const many = images.length > 1;
  const nav = (side, text, name) => `<button type="button" class="lg-lightbox__btn lg-lightbox__nav" data-side="${side}" aria-label="${esc(text)}">${icon(name, 24)}</button>`;
  const box = html(
    `<div role="dialog" aria-modal="true" aria-label="${esc(label)}" tabindex="-1" class="lg-lightbox" data-lg-layer="lightbox"><div class="lg-lightbox__bar"><span class="lg-lightbox__count" role="status"></span><button type="button" class="lg-lightbox__btn" aria-label="${esc(L.close)}" data-lg-lightbox-close>${icon("x", 20)}</button></div><figure class="lg-lightbox__stage"></figure>${many ? nav("previous", L.previous, "chevronLeft") + nav("next", L.next, "chevronRight") : ""}</div>`,
  );
  const stage = $(".lg-lightbox__stage", box);
  const show = (to) => {
    index = (to + images.length) % images.length;
    const image = images[index];
    $(".lg-lightbox__count", box).textContent = fill(L.imageOf, { n: index + 1, total: images.length });
    stage.innerHTML = `<img class="lg-lightbox__img" src="${esc(image.src)}" alt="${esc(image.alt)}" draggable="false">${image.caption ? `<figcaption class="lg-lightbox__caption">${image.caption}</figcaption>` : ""}`;
    emit(box, "change", { index });
  };
  beside.after(box);
  const undo = [];
  openLayer(box, {
    onClose() {
      undo.forEach((fn) => fn());
      box.remove();
    },
  });
  show(index);
  // The viewer is modal, so the arrow keys belong to it wherever focus happens to be.
  const onKey = (e) => many && (e.key === "ArrowLeft" ? show(index - 1) : e.key === "ArrowRight" ? show(index + 1) : null);
  D.addEventListener("keydown", onKey);
  undo.push(() => D.removeEventListener("keydown", onKey), trapFocus(box), lockScroll(), hideOthers(box));
  let swipe = null;
  stage.addEventListener("pointerdown", (e) => (swipe = e.clientX));
  stage.addEventListener("pointerup", (e) => {
    const dx = swipe === null ? 0 : e.clientX - swipe;
    swipe = null;
    if (many && Math.abs(dx) > 48) show(index + (dx < 0 ? 1 : -1));
  });
  // A press on the dark area around the picture closes the viewer.
  stage.addEventListener("click", (e) => e.target === stage && closeLayer(box));
  box.addEventListener("click", (e) => {
    const btn = e.target.closest("button");
    if (!btn) return;
    if (has(btn, "lightbox-close")) closeLayer(box);
    else show(index + (btn.getAttribute("data-side") === "next" ? 1 : -1));
  });
  return box;
}
on("click", ".lg-gallery__item", (e, item) => {
  const gallery = item.closest(".lg-gallery");
  const items = $$(".lg-gallery__item", gallery);
  lightbox({
    images: items.map((el) => ({ src: data(el, "src"), alt: data(el, "alt", ""), caption: data(el, "caption") })),
    index: items.indexOf(item),
    label: gallery.getAttribute("aria-label") || "",
    beside: gallery,
  });
});
