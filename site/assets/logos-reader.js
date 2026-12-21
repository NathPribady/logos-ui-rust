// The document reader of the Logos ID sites: pages drawn inside a frame, with page buttons, a link to
// the page being read, zoom and full screen. PDFs are drawn as images (no download, print or text to
// copy); documents already drawn as page images are shown as images; scans are a list of images.
//
// The page carries one `.ls-pdf` element (built by `logosid_site::reader`):
//   data-src     the way to the document. With data-door (the default), a same-origin address that
//                answers JSON: {src} for a PDF, or {pages, sizes, base, t} for page images. Without a
//                door (data-door="false"), the PDF's own address.
//   data-images  JSON list of image addresses, one per page (scans).
//   data-cover   an image shown as page 1 at once, while the document loads.
//   data-doc     the document's id, for analytics and for "continue reading".
//   data-header  the header the site requires on document requests (x-ls-reader unless set).
// Analytics: window.lsTrack(event, properties), when the site defines it.

const V = new URL(".", import.meta.url).href;
const PDFJS = document.querySelector('meta[name="ls-pdfjs"]')?.content || V + "../pdfjs/";
const track = (e, p) => (window.lsTrack || window.gwTrack)?.(e, p);
const LIMIT = /^(Batas|Dokumen)/;

async function reader(el) {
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
    holder.style.width = `${Math.min(pages.clientWidth - 24, 1400)}px`;
    pages.append(holder);
  }

  if (el.dataset.ask === "true") await pressed(el, pages, count);

  let source;
  try {
    source = el.dataset.images ? await scans(JSON.parse(el.dataset.images)) : await pdf(el, count);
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
  const width = () => Math.max(200, Math.min(pages.clientWidth - 24, 1400) * zoom);
  const size = () => slots.forEach((d) => (d.style.width = `${width()}px`));
  size();

  const drawn = new Map();
  async function draw(d) {
    const i = Number(d.dataset.n);
    const w = width();
    if (drawn.has(i) && (source.scales || drawn.get(i).w === w)) return;
    drawn.get(i)?.cancel?.();
    const job = source.draw(i, w, d);
    drawn.set(i, { w, cancel: job.cancel, free: job.free });
    try {
      const node = await job.done;
      if (drawn.get(i)?.cancel === job.cancel) d.replaceChildren(node);
    } catch (_) {
      // Cancelled: the page left the screen or the zoom changed.
      if (drawn.get(i)?.cancel === job.cancel) drawn.delete(i);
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
  // One PDF page drawn at a time, the one nearest the page being read first, so the page on screen
  // never waits behind the ones below it. Images load side by side, nearest first.
  const wanted = new Set();
  let busy = false;
  async function next() {
    if (busy) return;
    busy = true;
    try {
      for (;;) {
        const w = width();
        let pick = null;
        for (const d of wanted) {
          const i = Number(d.dataset.n);
          if (drawn.has(i) && (source.scales || drawn.get(i).w === w)) continue;
          if (!pick || Math.abs(i - current) < Math.abs(Number(pick.dataset.n) - current)) pick = d;
        }
        if (!pick) break;
        if (source.scales) draw(pick);
        else await draw(pick);
      }
    } finally {
      busy = false;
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
  const near = new IntersectionObserver(
    (es) => {
      es.forEach((e) => (e.isIntersecting ? wanted.add(e.target) : (wanted.delete(e.target), release(e.target))));
      next();
    },
    { root: pages, rootMargin: "1500px 0px" },
  );
  const visible = new IntersectionObserver(
    (es) =>
      es.forEach((e) => {
        if (!e.isIntersecting) return;
        current = Number(e.target.dataset.n);
        if (current > furthest) furthest = current;
        const i = current;
        // Counted as read after a moment on screen, once per visit.
        if (!read.has(i)) setTimeout(() => current === i && !read.has(i) && (read.add(i), track("PDF Page Viewed", { doc_id: doc, page: i, pages: n })), 1500);
        show();
        followAddress(current);
      }),
    { root: pages, threshold: 0.5 },
  );
  slots.forEach((d) => (near.observe(d), visible.observe(d)));
  show();

  // Moves inside the frame only, so the toolbar and the page around it stay where they are.
  const go = (i) => {
    const k = Math.max(0, Math.min(n - 1, i - 1));
    pages.scrollTop += slots[k].getBoundingClientRect().top - pages.getBoundingClientRect().top - 12;
    current = k + 1;
    show();
    followAddress(current);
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
function pressed(el, pages, count) {
  if (opened().includes(el.dataset.src)) return Promise.resolve(begin(el));
  return new Promise((ok) => {
    const box = make("div", "ls-lock");
    const act = make("p", "ls-lock__do");
    const b = make("button", "lg-btn", "Buka PDF");
    b.type = "button";
    b.dataset.variant = "primary";
    b.dataset.size = "md";
    act.append(b);
    box.append(make("p", "ls-lock__title", "Baca PDF ini"), make("p", "", "Membuka PDF memakai satu jatah harian Anda: 2 PDF per hari untuk pengguna yang masuk, 20 untuk pendukung."), act);
    pages.querySelectorAll(".ls-pdf__note").forEach((n) => n.remove());
    pages.prepend(box);
    count.textContent = "";
    el.dataset.locked = "true";
    b.addEventListener("click", () => {
      begin(el);
      box.remove();
      delete el.dataset.locked;
      count.textContent = "Memuat…";
      ok();
    });
  });
}

// The document is closed to this reader for now: the frame says why, with the ways to sign in and to
// support, and the reader comes back to this page (and this page number) afterwards.
function locked(el, pages, count, j) {
  const link = (path, label, variant) => {
    const a = make("a", "lg-btn", label);
    a.href = `${path}?next=${encodeURIComponent(location.pathname + location.search)}`;
    a.dataset.variant = variant;
    a.dataset.size = "md";
    return a;
  };
  const box = make("div", "ls-lock");
  const act = make("p", "ls-lock__do");
  if (j.kunci === "masuk") act.append(link("/masuk", "Masuk", "primary"));
  if (j.kunci !== "besok") act.append(link("/dukung", "Dukung", j.kunci === "masuk" ? "outline" : "primary"));
  box.append(make("p", "ls-lock__title", j.error), make("p", "", j.teks), act);
  pages.querySelectorAll(".ls-pdf__note, noscript").forEach((n) => n.remove());
  pages.prepend(box);
  count.textContent = "";
  el.dataset.locked = "true";
  track("Document Locked", { doc_id: el.dataset.doc || "", need: j.kunci });
}

// ── Fetching ────────────────────────────────────────────────────────────────
// The start and the end of the file are fetched at once, side by side and while PDF.js itself loads:
// a PDF is read from its end (the table of its parts) and then its start, so this saves the round
// trips PDF.js would otherwise make one after another.
const HEAD = 1 << 21;
const TAIL = 1 << 19;
const header = (el) => el.dataset.header || "x-ls-reader";
const part = (el, url, range) =>
  fetch(url, { headers: { [header(el)]: "1", range }, credentials: "same-origin", cache: "no-store" }).then((r) => {
    if (r.status !== 206 && r.status !== 200) throw new Error(`file ${r.status}`);
    const m = /\/(\d+)$/.exec(r.headers.get("content-range") || "");
    return r.arrayBuffer().then((b) => ({ bytes: new Uint8Array(b), total: m ? Number(m[1]) : b.byteLength, whole: r.status === 200 }));
  });
const door = (el) => el.dataset.door !== "false";
// The door answers with the document's address, signed for this visitor's network, or its page images.
const ask = (el) =>
  door(el)
    ? fetch(el.dataset.src, { headers: { [header(el)]: "1" }, credentials: "same-origin", cache: "no-store" }).then(async (r) => {
        const j = await r.json().catch(() => ({}));
        if (!r.ok || !(j.src || j.pages)) throw Object.assign(new Error(j.error || `izin ${r.status}`), { lock: j.kunci ? j : null });
        return j;
      })
    : Promise.resolve({ src: el.dataset.src });
const early = new Map();
function begin(el) {
  const info = ask(el).then((j) => {
    if (el.dataset.ask) remember(el.dataset.src);
    const left = j.jatah;
    const why = el.nextElementSibling;
    if (left?.limit && why?.classList.contains("ls-why")) why.prepend(make("b", "", `Hari ini Anda sudah membuka ${left.used} dari ${left.limit} PDF. `));
    return j;
  });
  const src = info.then((j) => j.src);
  const whenPdf = (f) => src.then((u) => (u ? f(u) : null));
  const g = { info, src, head: whenPdf((u) => part(el, u, `bytes=0-${HEAD - 1}`)), tail: whenPdf((u) => part(el, u, `bytes=-${TAIL}`)).catch(() => null) };
  // Avoids unhandled rejections for parts never awaited (a document drawn as images).
  g.info.catch(() => {});
  g.head.catch(() => {});
  early.set(el, g);
}
document.querySelectorAll('.ls-pdf[data-src]:not([data-ask="true"])').forEach(begin);

// A document drawn as page images: each fetched when it comes near the screen.
function images(el, j, count) {
  const sizes = String(j.sizes || "")
    .split(";")
    .map((p) => p.split(",").map(Number));
  let t = j.t;
  let renewing = null;
  const renew = () =>
    (renewing ||= ask(el)
      .then((x) => (t = x.t))
      .catch((e) => {
        if (LIMIT.test(String(e?.message || ""))) count.textContent = e.message;
      })
      .finally(() => setTimeout(() => (renewing = null), 5000)));
  const [w1, h1] = sizes[0] || [1000, 1414];
  return {
    pages: j.pages,
    scales: true, // an image fits any width: zooming needs no new request
    ratio: `${w1} / ${h1}`,
    draw(i, _w, slot) {
      const [w, h] = sizes[i - 1] || [w1, h1];
      slot.style.aspectRatio = `${w} / ${h}`;
      const img = new Image();
      img.alt = "";
      img.draggable = false;
      img.decoding = "async";
      let tried = false;
      const done = new Promise((ok, fail) => {
        img.onload = () => ok(img);
        img.onerror = () => {
          if (tried) return fail(new Error("page"));
          tried = true;
          // Refused: usually a new network. Ask for a new signature once and try again.
          renew().then(() => (img.src = `${j.base}${i}?t=${encodeURIComponent(t)}`));
        };
      });
      img.src = `${j.base}${i}?t=${encodeURIComponent(t)}`;
      return { done, cancel: () => {}, free: () => {} };
    },
  };
}

// Scans: one image per page, loaded as it comes near.
async function scans(list) {
  const probe = new Image();
  probe.src = list[0];
  await probe.decode().catch(() => {});
  const ratio = probe.naturalWidth ? `${probe.naturalWidth} / ${probe.naturalHeight}` : "7 / 10";
  return {
    pages: list.length,
    scales: true,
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

// A PDF from its locked address, read in parts.
async function pdf(el, count) {
  const got = early.get(el);
  const answer = await got.info;
  if (answer.pages) return images(el, answer, count);
  const pdfjs = await import(PDFJS + "pdf.min.mjs");
  pdfjs.GlobalWorkerOptions.workerSrc = PDFJS + "pdf.worker.min.mjs";
  const opts = {
    wasmUrl: PDFJS,
    standardFontDataUrl: PDFJS + "standard_fonts/",
    // Only the parts of the file being read are fetched, never the whole file in the background.
    disableAutoFetch: true,
    disableStream: true,
    rangeChunkSize: 1 << 19,
    enableXfa: false,
    isEvalSupported: false,
  };
  let file = await got.src;
  const head = await got.head;
  let task;
  if (head.whole || head.bytes.byteLength >= head.total) {
    task = pdfjs.getDocument({ ...opts, data: head.bytes });
  } else {
    const total = head.total;
    const tail = await got.tail;
    const tailStart = tail && !tail.whole ? total - tail.bytes.byteLength : -1;
    const transport = new pdfjs.PDFDataRangeTransport(total, head.bytes);
    transport.requestDataRange = (begin, end) => {
      if (tailStart >= 0 && begin >= tailStart && end <= total) {
        const chunk = tail.bytes.slice(begin - tailStart, end - tailStart);
        queueMicrotask(() => transport.onDataRange(begin, chunk));
        return;
      }
      const get = () => part(el, file, `bytes=${begin}-${end - 1}`).then((r) => transport.onDataRange(begin, r.bytes));
      // A refusal usually means the network changed or the address expired: ask once more, then try again.
      get().catch(() =>
        (door(el) ? ask(el).then((j) => (file = j.src)) : Promise.reject(new Error("file")))
          .then(get)
          .catch((e) => (count.textContent = LIMIT.test(String(e?.message || "")) ? e.message : "Sebagian dokumen gagal dimuat. Muat ulang halaman ini.")),
      );
    };
    task = pdfjs.getDocument({ ...opts, range: transport });
  }
  let ready = false;
  task.onProgress = ({ loaded, total }) => {
    if (total && !ready) count.textContent = `Memuat… ${Math.min(99, Math.round((loaded / total) * 100))}%`;
  };
  const doc = await task.promise;
  ready = true;
  const first = (await doc.getPage(1)).getViewport({ scale: 1 });
  return {
    pages: doc.numPages,
    ratio: `${first.width} / ${first.height}`,
    draw(i, w, slot) {
      let job = null;
      let canvas = null;
      let stop = false;
      const done = (async () => {
        const page = await doc.getPage(i);
        if (stop) throw new Error("cancelled");
        const base = page.getViewport({ scale: 1 });
        slot.style.aspectRatio = `${base.width} / ${base.height}`;
        const vp = page.getViewport({ scale: (w / base.width) * Math.min(devicePixelRatio || 1, 2) });
        canvas = document.createElement("canvas");
        canvas.width = Math.floor(vp.width);
        canvas.height = Math.floor(vp.height);
        job = page.render({ canvas, viewport: vp });
        await job.promise;
        return canvas;
      })();
      return { done, cancel: () => ((stop = true), job?.cancel()), free: () => canvas && (canvas.width = canvas.height = 0) };
    },
  };
}

document.querySelectorAll(".ls-pdf[data-src], .ls-pdf[data-images]").forEach(reader);

if (document.querySelector(".ls-pdf")) {
  document.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && (e.key === "s" || e.key === "p")) e.preventDefault();
  });
}
