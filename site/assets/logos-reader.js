// The document reader of the Logos ID sites: pages inside a frame, with page buttons, a link to the page being
// read, zoom and full screen. Documents come as pictures of their pages, drawn on the server: a PDF never reaches
// the browser. Scans kept elsewhere are a list of images.
//
// The page carries one `.ls-pdf` element (built by `logosid_site::reader`):
//   data-src     the document's door, a same-origin address that answers JSON: {pages, base, b}. A page's picture
//                is at base + its number; b is the ticket for this reading.
//   data-images  JSON list of image addresses, one per page (scans).
//   data-cover   an image shown as page 1 at once, while the document loads.
//   data-doc     the document's id, for analytics and for "continue reading".
//   data-header  the header the site requires at the door (x-ls-reader unless set).
// Analytics: window.lsTrack(event, properties), when the site defines it.

const track = (e, p) => (window.lsTrack || window.gwTrack)?.(e, p);
const LIMIT = /^(Batas|Dokumen)/;
// A page is shown no wider than this before zooming: comfortable to read, and sharp on screens with fine pixels.
const WIDEST = 960;

async function reader(el) {
  await shown(el);
  const pages = el.querySelector(".ls-pdf__pages");
  const count = el.querySelector(".ls-pdf__count");
  const doc = el.dataset.doc || "";
  const started = performance.now();
  const cover = el.dataset.cover;
  if (cover && !pages.querySelector(".ls-pdf__cover")) {
    const holder = document.createElement("div");
    holder.className = "ls-pdf__page ls-pdf__cover";
    const img = new Image();
    img.alt = "";
    img.src = cover;
    holder.append(img);
    holder.style.width = `${Math.min(pages.clientWidth - 24, WIDEST)}px`;
    pages.append(holder);
  }

  if (el.dataset.ask === "true") await pressed(el, pages, count);
  else if (el.dataset.src && !early.has(el)) begin(el);

  let source;
  try {
    source = el.dataset.images ? await scans(JSON.parse(el.dataset.images)) : pictures(el, await early.get(el));
  } catch (err) {
    if (err?.lock) return locked(el, pages, count, err.lock);
    const msg = String(err?.message || "");
    count.textContent = LIMIT.test(msg) ? msg : "Dokumen gagal dimuat. Muat ulang halaman ini.";
    track("PDF Error", { doc_id: doc, message: String(err?.message || err).slice(0, 120) });
    return;
  }
  const n = source.pages;
  track("PDF Opened", { doc_id: doc, pages: n, load_ms: Math.round(performance.now() - started) });

  let zoom = 1;
  const slots = [];
  for (let i = 1; i <= n; i++) {
    const d = document.createElement("div");
    d.className = "ls-pdf__page";
    d.dataset.n = String(i);
    d.style.aspectRatio = source.ratio;
    d.setAttribute("role", "img");
    d.setAttribute("aria-label", `Halaman ${i}`);
    slots.push(d);
  }
  pages.replaceChildren(...slots);
  if (cover) {
    // Until page 1 is drawn, it keeps showing the cover.
    const img = new Image();
    img.alt = "";
    img.src = cover;
    img.style.objectFit = "cover";
    slots[0].append(img);
  }
  const width = () => Math.max(200, Math.min(pages.clientWidth - 24, WIDEST) * zoom);
  const size = () => slots.forEach((d) => (d.style.width = `${width()}px`));
  size();

  const drawn = new Map();
  let shape = source.scales ? source.ratio : "";
  async function draw(d) {
    const i = Number(d.dataset.n);
    const w = width();
    if (drawn.has(i) && (source.scales || drawn.get(i).w === w)) return;
    const before = drawn.get(i);
    before?.cancel?.();
    const job = source.draw(i, w, d);
    drawn.set(i, { w, cancel: job.cancel, free: job.free });
    try {
      const node = await job.done;
      if (drawn.get(i)?.cancel !== job.cancel) return void job.free?.();
      d.replaceChildren(node);
      before?.free?.();
      if (shape) return;
      // The first page tells the shape of those not seen yet.
      shape = d.style.aspectRatio;
      const here = current;
      for (const x of slots) if (!drawn.has(Number(x.dataset.n))) x.style.aspectRatio = shape;
      if (here > 1) go(here);
    } catch (err) {
      // Cancelled: the page left the screen or the zoom changed. Anything else is said in its place.
      if (drawn.get(i)?.cancel !== job.cancel) return;
      drawn.delete(i);
      if (err?.name === "AbortError") return;
      wanted.delete(d);
      if (!d.querySelector("img, canvas")) d.replaceChildren(make("p", "ls-pdf__note", "Halaman ini belum bisa ditampilkan. Gulir kembali ke sini untuk mencoba lagi."));
    }
  }
  function release(d) {
    const i = Number(d.dataset.n);
    const x = drawn.get(i);
    if (!x) return;
    x.cancel?.();
    x.free?.();
    drawn.delete(i);
    d.replaceChildren();
  }
  // A few pages at a time, the ones nearest the page being read first, so the page on screen never waits
  // behind the ones below it.
  const wanted = new Set();
  let busy = 0;
  function next() {
    while (busy < source.together) {
      const w = width();
      let pick = null;
      for (const d of wanted) {
        const i = Number(d.dataset.n);
        if (drawn.has(i) && (source.scales || drawn.get(i).w === w)) continue;
        if (!pick || Math.abs(i - current) < Math.abs(Number(pick.dataset.n) - current)) pick = d;
      }
      if (!pick) return;
      busy++;
      draw(pick).finally(() => {
        busy--;
        next();
      });
    }
  }

  // A link can open a given page: ?hal=12 (or #hal=12). While reading, the address follows the page,
  // so the address bar, the copy button and the browser's own share point at the page being read.
  const asked = Number(new URLSearchParams(location.search).get("hal") || (location.hash.match(/^#hal=(\d+)/) || [])[1] || 1);
  const start = Number.isFinite(asked) ? Math.max(1, Math.min(n, Math.floor(asked))) : 1;
  const pageUrl = (i) => {
    const u = new URL(location.href);
    u.hash = "";
    if (i > 1) u.searchParams.set("hal", String(i));
    else u.searchParams.delete("hal");
    return u.toString();
  };
  // The last page read, kept in this browser only, offered next time as "continue reading".
  const key = doc ? `ls:hal:${location.host}:${doc}` : "";
  const stored = () => {
    try {
      return key ? Number(localStorage.getItem(key) || 0) : 0;
    } catch (_) {
      return 0;
    }
  };
  const store = (i) => {
    try {
      if (!key) return;
      if (i > 1 && i < n) localStorage.setItem(key, String(i));
      else localStorage.removeItem(key);
    } catch (_) {}
  };
  let follow = false;
  let addrTimer;
  let saveTimer;
  const followAddress = (i) => {
    if (!follow) return;
    clearTimeout(addrTimer);
    addrTimer = setTimeout(() => history.replaceState(history.state, "", pageUrl(i)), 300);
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => store(i), 800);
  };

  const narrow = matchMedia("(max-width: 560px)");
  let current = 1;
  let furthest = 1;
  const read = new Set();
  const show = () => (count.textContent = narrow.matches ? `${current} / ${n}` : `Halaman ${current} dari ${n}`);
  narrow.addEventListener?.("change", show);
  // Flying past is not reading: once the reader scrolls, a page is fetched when it stays near for a moment.
  const staying = new Map();
  const near = new IntersectionObserver(
    (es) => {
      es.forEach((e) => {
        const d = e.target;
        clearTimeout(staying.get(d));
        if (!e.isIntersecting) return void (wanted.delete(d), release(d));
        if (!follow) return void wanted.add(d);
        staying.set(
          d,
          setTimeout(() => (wanted.add(d), next()), 160),
        );
      });
      next();
    },
    { root: pages, rootMargin: "1500px 0px" },
  );
  slots.forEach((d) => near.observe(d));
  if (source.ticket) watch(pages, slots, source.ticket);

  // The page being read is the one that lies across the upper third of the frame; at the very end, the last.
  const here = () => {
    if (pages.scrollTop + pages.clientHeight >= pages.scrollHeight - 4) return n;
    const line = pages.getBoundingClientRect().top + pages.clientHeight * 0.3;
    let a = 0;
    let z = n - 1;
    while (a < z) {
      const m = (a + z + 1) >> 1;
      if (slots[m].getBoundingClientRect().top <= line) a = m;
      else z = m - 1;
    }
    return a + 1;
  };
  const at = (i) => {
    current = i;
    if (i > furthest) furthest = i;
    // Counted as read after a moment on screen, once per visit.
    if (!read.has(i)) setTimeout(() => current === i && !read.has(i) && (read.add(i), track("PDF Page Viewed", { doc_id: doc, page: i, pages: n })), 1500);
    show();
    followAddress(i);
  };
  // Where a button led to stands, even if the page cannot come up as far as that.
  let led = 0;
  let looking = false;
  pages.addEventListener(
    "scroll",
    () => {
      if (looking) return;
      looking = true;
      requestAnimationFrame(() => {
        looking = false;
        if (!pages.clientHeight || performance.now() - led < 300) return;
        const i = here();
        if (i !== current) at(i);
      });
    },
    { passive: true },
  );
  at(1);

  // Moves inside the frame only, so the toolbar and the page around it stay where they are.
  const go = (i) => {
    const k = Math.max(0, Math.min(n - 1, i - 1));
    led = performance.now();
    pages.scrollTop += slots[k].getBoundingClientRect().top - pages.getBoundingClientRect().top - 12;
    at(k + 1);
  };
  if (start > 1) requestAnimationFrame(() => go(start));
  setTimeout(() => (follow = true), 600);
  const last = start > 1 ? 0 : stored();
  if (last > 1 && last <= n) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "lg-btn ls-pdf__resume";
    b.dataset.size = "sm";
    b.dataset.variant = "outline";
    b.dataset.act = "resume";
    b.dataset.page = String(last);
    b.textContent = narrow.matches ? `Lanjut hal. ${last}` : `Lanjutkan dari halaman ${last}`;
    el.querySelector(".ls-pdf__gap")?.after(b);
  }

  const full = el.querySelector('[data-act="full"]');
  const fullLabel = (on) => {
    if (!full) return;
    const wide = full.querySelector(".ls-wide");
    if (wide) wide.textContent = on ? "Tutup" : "Layar penuh";
    else full.textContent = on ? "Tutup" : "Layar penuh";
  };
  const setFull = (on) => {
    el.dataset.full = on ? "true" : "";
    document.documentElement.style.overflow = on ? "hidden" : "";
    fullLabel(on);
    setTimeout(() => (size(), next(), go(current)), 50);
  };
  const link = el.querySelector('[data-act="link"]');
  const copied = (text) => {
    if (!link) return;
    const before = link.innerHTML;
    link.textContent = text;
    setTimeout(() => (link.innerHTML = before), 1600);
  };
  el.addEventListener("click", (ev) => {
    const b = ev.target.closest("[data-act]");
    if (!b) return;
    const act = b.dataset.act;
    if (act === "prev") go(current - 1);
    else if (act === "next") go(current + 1);
    else if (act === "resume") {
      go(Number(b.dataset.page));
      b.remove();
    } else if (act === "in" || act === "out") {
      zoom = Math.max(0.5, Math.min(3, zoom * (act === "in" ? 1.25 : 0.8)));
      size();
      next();
      go(current);
      track("PDF Zoom", { doc_id: doc, zoom: Math.round(zoom * 100) });
    } else if (act === "link") {
      const url = pageUrl(current);
      const done = () => copied(narrow.matches ? "Disalin" : "Tautan disalin");
      if (navigator.clipboard?.writeText) navigator.clipboard.writeText(url).then(done, () => prompt("Salin tautan halaman ini:", url));
      else prompt("Salin tautan halaman ini:", url);
      track("Page Link Copied", { doc_id: doc, page: current });
    } else if (act === "full") {
      if (document.fullscreenElement) document.exitFullscreen();
      else if (el.dataset.full === "true") setFull(false);
      else {
        track("PDF Fullscreen", { doc_id: doc });
        if (el.requestFullscreen) el.requestFullscreen().catch(() => setFull(true));
        else setFull(true);
      }
    }
  });
  pages.addEventListener("keydown", (ev) => {
    if (ev.key === "ArrowRight" || ev.key === "PageDown") (ev.preventDefault(), go(current + 1));
    if (ev.key === "ArrowLeft" || ev.key === "PageUp") (ev.preventDefault(), go(current - 1));
  });
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && el.dataset.full === "true") setFull(false);
  });
  document.addEventListener("fullscreenchange", () => {
    fullLabel(document.fullscreenElement === el);
    setTimeout(() => (size(), next()), 100);
  });
  let t;
  addEventListener("resize", () => {
    clearTimeout(t);
    t = setTimeout(() => (size(), next()), 200);
  });
  // How far and how long the document was read, once, when the reader leaves.
  let sent = false;
  const report = () => {
    if (sent) return;
    sent = true;
    store(current);
    track("Reading Time", { doc_id: doc, seconds: Math.round((performance.now() - started) / 1000), furthest_page: furthest, pages: n });
  };
  document.addEventListener("visibilitychange", () => document.visibilityState === "hidden" && report());
  addEventListener("pagehide", report);
  // The reader is for reading here: no saving the pages through the browser's own menus.
  el.addEventListener("contextmenu", (e) => e.preventDefault());
  el.addEventListener("dragstart", (e) => e.preventDefault());
}

const make = (tag, cls, text) => Object.assign(document.createElement(tag), { className: cls, textContent: text || "" });

// A reader behind a tab opens its document when it is shown, not before: opening counts against the day.
const onPage = (el) => el.getClientRects().length > 0;
const shown = (el) =>
  onPage(el)
    ? Promise.resolve()
    : new Promise((ok) => {
        const sees = new ResizeObserver(() => onPage(el) && (sees.disconnect(), ok()));
        sees.observe(el);
      });

// A document counts against the reader's day (all sites together), so it opens on a press. One that was
// opened today opens by itself: it does not count again.
const today = () => `ls-buka:${Math.floor((Date.now() + 7 * 3600e3) / 864e5)}`;
const opened = () => {
  try {
    return JSON.parse(localStorage.getItem(today()) || "[]");
  } catch {
    return [];
  }
};
function remember(doc) {
  try {
    for (const k of Object.keys(localStorage)) if (k.startsWith("ls-buka:") && k !== today()) localStorage.removeItem(k);
    localStorage.setItem(today(), JSON.stringify([...new Set([...opened(), doc])]));
  } catch {}
}
// Whoever pressed, had to sign in and came back does not press a second time.
const WANTED = "ls-mau";
function want(el) {
  try {
    sessionStorage.setItem(WANTED, el.dataset.src);
  } catch {}
}
function wanted(doc) {
  try {
    const was = sessionStorage.getItem(WANTED);
    sessionStorage.removeItem(WANTED);
    return was === doc;
  } catch {
    return false;
  }
}
// Whether this browser is signed in, as far as the page can see (`akun::MARK`; the session itself is out of reach).
const signedIn = () => document.cookie.split("; ").includes("ls-masuk=1");
function pressed(el, pages, count) {
  if (opened().includes(el.dataset.src) || wanted(el.dataset.src)) return Promise.resolve(begin(el));
  if (!signedIn()) {
    // Nothing to open yet: the ways to sign in and to support, and no button that promises more.
    locked(el, pages, count, { kunci: "masuk", error: "Masuk untuk membaca PDF ini", teks: "Akun gratis dan dibuat dengan email." }, true);
    addEventListener("pageshow", (e) => e.persisted && signedIn() && location.reload());
    return new Promise(() => {});
  }
  return new Promise((ok) => {
    const box = make("div", "ls-lock");
    const act = make("p", "ls-lock__do");
    const b = make("button", "lg-btn", "Buka PDF");
    b.type = "button";
    b.dataset.variant = "primary";
    b.dataset.size = "md";
    act.append(b);
    // What it costs of the day stands below the reader (`akun::TERMS`), so it is not said here too.
    box.append(make("p", "ls-lock__title", "Baca PDF ini"), act);
    pages.querySelectorAll(".ls-pdf__note").forEach((n) => n.remove());
    pages.prepend(box);
    count.textContent = "";
    el.dataset.locked = "true";
    b.addEventListener("click", () => {
      el.dataset.pressed = "true";
      begin(el);
      box.remove();
      delete el.dataset.locked;
      count.textContent = "Memuat…";
      ok();
    });
  });
}

// The document is closed to this reader for now: the frame says why, with the ways to sign in and to
// support, and the reader comes back to this page (and this page number) afterwards. `quiet`: nobody has asked for the
// document yet, so there is nothing to count.
function locked(el, pages, count, j, quiet) {
  const next = encodeURIComponent(location.pathname + location.search);
  // One panel is enough: a press by somebody who is not signed in goes straight to signing in.
  if (j.kunci === "masuk" && el.dataset.pressed) {
    track("Document Locked", { doc_id: el.dataset.doc || "", need: j.kunci });
    want(el);
    // Coming back with the browser's own button finds the page as it was before the press.
    addEventListener("pageshow", (e) => e.persisted && location.reload());
    location.href = `/masuk?next=${next}`;
    return;
  }
  const link = (path, label, variant) => {
    const a = make("a", "lg-btn", label);
    a.href = `${path}?next=${next}`;
    a.dataset.variant = variant;
    a.dataset.size = "md";
    return a;
  };
  const box = make("div", "ls-lock");
  const act = make("p", "ls-lock__do");
  if (j.kunci === "masuk") {
    const go = link("/masuk", "Masuk", "primary");
    go.addEventListener("click", () => want(el));
    act.append(go);
  }
  if (j.kunci !== "besok") act.append(link("/dukung", "Dukung", j.kunci === "masuk" ? "outline" : "primary"));
  box.append(make("p", "ls-lock__title", j.error), make("p", "", j.teks), act);
  pages.querySelectorAll(".ls-pdf__note, noscript").forEach((n) => n.remove());
  pages.prepend(box);
  count.textContent = "";
  el.dataset.locked = "true";
  if (!quiet) track("Document Locked", { doc_id: el.dataset.doc || "", need: j.kunci });
}

// ── Fetching ────────────────────────────────────────────────────────────────
const header = (el) => el.dataset.header || "x-ls-reader";
const wait = (ms, signal) =>
  new Promise((ok, no) => {
    const t = setTimeout(ok, ms);
    signal?.addEventListener("abort", () => (clearTimeout(t), no(signal.reason)), { once: true });
  });
// The door says how many pages there are and gives a ticket for this reading, or why the document stays closed.
const ask = (el) =>
  fetch(el.dataset.src, { headers: { [header(el)]: "1" }, credentials: "same-origin", cache: "no-store" }).then(async (r) => {
    const j = await r.json().catch(() => ({}));
    if (!r.ok || !j.pages) throw Object.assign(new Error(j.error || `izin ${r.status}`), { lock: j.kunci ? j : null });
    return j;
  });
const early = new Map();
function begin(el) {
  const info = ask(el).then((j) => {
    if (el.dataset.ask) remember(el.dataset.src);
    const left = j.jatah;
    const why = el.nextElementSibling;
    if (left?.limit && why?.classList.contains("ls-why")) why.prepend(make("b", "", `Hari ini kamu sudah membuka ${left.used} dari ${left.limit} PDF. `));
    return j;
  });
  info.catch(() => {});
  early.set(el, info);
}
// The pictures come mixed up (logosid_site::mix); this puts one in order again.
function unmix(bytes, ticket, page) {
  let h = 2166136261;
  for (let i = 0; i < ticket.length; i++) h = Math.imul(h ^ ticket.charCodeAt(i), 16777619);
  let s = h ^ Math.imul(page, 2654435761) || 1;
  const step = () => ((s ^= s << 13), (s ^= s >>> 17), (s ^= s << 5));
  const words = new Uint32Array(bytes, 0, bytes.byteLength >> 2);
  for (let i = 0; i < words.length; i++) words[i] ^= step();
  const rest = new Uint8Array(bytes, words.length * 4);
  if (rest.length) {
    step();
    for (let i = 0; i < rest.length; i++) rest[i] ^= s >>> (8 * i);
  }
  return bytes;
}

const ours = new WeakSet();
async function picture(blob) {
  if (window.createImageBitmap) return createImageBitmap(blob);
  const img = new Image();
  img.src = URL.createObjectURL(blob);
  await img.decode();
  URL.revokeObjectURL(img.src);
  return img;
}

// A document as pictures of its pages: each fetched when it comes near the screen, drawn on a canvas, and kept
// for a while, so scrolling back and zooming ask for nothing again.
const KEEP = 40 << 20;
function pictures(el, j) {
  let ticket = j.b;
  let step = 0;
  let renewing = null;
  let weight = 0;
  const kept = new Map();
  // A ticket lasts a day: ask for a new one, once for all the pages that are waiting.
  const renew = () => (renewing ||= ask(el).then((x) => ((ticket = x.b), (step = 0))).finally(() => setTimeout(() => (renewing = null), 5000)));
  async function get(i, signal) {
    if (kept.has(i)) {
      const b = kept.get(i);
      kept.delete(i);
      kept.set(i, b);
      return b;
    }
    let asked = false;
    for (let tries = 0; tries < 20; tries++) {
      const mine = ticket;
      const r = await fetch(j.base + i, { headers: { "x-ls-reader": "1", "x-ls-langkah": `${mine}.${++step}` }, credentials: "same-origin", cache: "no-store", signal });
      if (r.status === 429 || r.status === 503) {
        await wait(1000 * Number(r.headers.get("retry-after") || 2), signal);
        continue;
      }
      if ((r.status === 401 || r.status === 403) && !asked) {
        asked = true;
        await renew();
        continue;
      }
      if (!r.ok) throw new Error(`hal ${r.status}`);
      const b = new Blob([unmix(await r.arrayBuffer(), mine, i)], { type: "image/webp" });
      kept.set(i, b);
      weight += b.size;
      for (const [k, old] of kept) {
        if (weight <= KEEP || k === i) break;
        kept.delete(k);
        weight -= old.size;
      }
      return b;
    }
    throw new Error("hal 429");
  }
  return {
    pages: j.pages,
    together: 3,
    ratio: "1000 / 1414",
    ticket: () => ticket,
    draw(i, w, slot) {
      const stop = new AbortController();
      let canvas = null;
      const done = (async () => {
        const pic = await picture(await get(i, stop.signal));
        stop.signal.throwIfAborted?.();
        slot.style.aspectRatio = `${pic.width} / ${pic.height}`;
        canvas = document.createElement("canvas");
        ours.add(canvas);
        canvas.width = Math.min(pic.width, Math.ceil(w * Math.min(devicePixelRatio || 1, 2)));
        canvas.height = Math.round((canvas.width * pic.height) / pic.width);
        const c = canvas.getContext("2d", { alpha: false });
        c.imageSmoothingQuality = "high";
        c.drawImage(pic, 0, 0, canvas.width, canvas.height);
        pic.close?.();
        return canvas;
      })();
      return { done, cancel: () => stop.abort(), free: () => canvas && (canvas.width = canvas.height = 0) };
    },
  };
}

// ── What was read ───────────────────────────────────────────────────────────
// Which pages were on screen, and what was tried with them, for the site's security page: whoever fetches pages
// with a script of their own fetches pages that were never looked at.
let strange = () => {};
function watch(pages, slots, ticket) {
  const seen = new Set();
  const fresh = [];
  const tried = new Set();
  const send = () => {
    if (!fresh.length && !tried.size) return;
    const body = JSON.stringify({ b: ticket(), s: fresh.splice(0), x: [...tried] });
    tried.clear();
    if (!navigator.sendBeacon?.("/lihat", body)) fetch("/lihat", { method: "POST", body, keepalive: true, credentials: "same-origin" }).catch(() => {});
  };
  strange = (what) => {
    const first = !tried.size;
    tried.add(what);
    if (first) setTimeout(send, 300);
  };
  const on = new IntersectionObserver(
    (es) =>
      es.forEach((e) => {
        const i = Number(e.target.dataset.n);
        // However short: whoever flies through a document has had these pages on screen.
        if (e.isIntersecting && !seen.has(i)) (seen.add(i), fresh.push(i));
      }),
    { root: pages },
  );
  slots.forEach((d) => on.observe(d));
  setInterval(send, 8000);
  document.addEventListener("visibilitychange", () => document.visibilityState === "hidden" && send());
  addEventListener("pagehide", send);
  addEventListener("beforeprint", () => strange("cetak"));
  if (navigator.webdriver) strange("otomatis");
}
// The pages are for reading here: taking a picture out of the reader gives nothing, and is noted.
(() => {
  const canvas = HTMLCanvasElement.prototype;
  const pen = CanvasRenderingContext2D.prototype;
  const guard = (on, name, empty, source = (self) => self.canvas || self) => {
    const real = on[name];
    if (!real) return;
    on[name] = function (...a) {
      if (!ours.has(source(this, a)) || ours.has(this?.canvas)) return real.apply(this, a);
      strange("kanvas");
      return empty(a);
    };
  };
  guard(canvas, "toDataURL", () => "data:,");
  guard(canvas, "toBlob", ([done]) => void done?.(null));
  guard(canvas, "captureStream", () => new MediaStream());
  guard(pen, "drawImage", () => undefined, (_, [from]) => from);
  guard(window, "createImageBitmap", () => Promise.reject(new DOMException("", "InvalidStateError")), (_, [from]) => from);
  const pixels = pen.getImageData;
  pen.getImageData = function (x, y, w, h, ...more) {
    if (!ours.has(this.canvas)) return pixels.call(this, x, y, w, h, ...more);
    strange("kanvas");
    return new ImageData(Math.max(1, w | 0), Math.max(1, h | 0));
  };
})();

// Scans: one image per page, loaded as it comes near.
async function scans(list) {
  const probe = new Image();
  probe.src = list[0];
  await probe.decode().catch(() => {});
  const ratio = probe.naturalWidth ? `${probe.naturalWidth} / ${probe.naturalHeight}` : "7 / 10";
  return {
    pages: list.length,
    scales: true, // an image fits any width: zooming needs no new request
    together: 6,
    ratio,
    draw(i, _w, slot) {
      const img = new Image();
      img.alt = "";
      img.draggable = false;
      img.decoding = "async";
      img.src = list[i - 1];
      const done = img.decode().then(() => {
        slot.style.aspectRatio = `${img.naturalWidth} / ${img.naturalHeight}`;
        return img;
      });
      return { done, cancel: () => {}, free: () => {} };
    },
  };
}

// Once the page's other scripts have run: one of them may put the reader behind a tab.
let begun = false;
const frames = () => {
  if (!begun) document.querySelectorAll(".ls-pdf[data-src], .ls-pdf[data-images]").forEach(reader);
  begun = true;
};
if (document.readyState === "complete") frames();
else for (const e of ["DOMContentLoaded", "load"]) addEventListener(e, frames, { once: true });

if (document.querySelector(".ls-pdf")) {
  document.addEventListener("keydown", (e) => {
    if (!(e.ctrlKey || e.metaKey) || (e.key !== "s" && e.key !== "p")) return;
    e.preventDefault();
    strange(e.key === "s" ? "simpan" : "cetak");
  });
}
