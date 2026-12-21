// The tile map and the region map.
import { $, $$, D, L, W, attr, clamp, data, emit, escapeHtml as esc, fill, flag, formatNumber, html, icon, isApple, setup } from "./core.js";

/* ---------- Web Mercator. Positions are [longitude, latitude], as in GeoJSON ---------- */

const TILE = 256;
const MAX_LAT = 85.0511;
const OSM = "https://tile.openstreetmap.org/{z}/{x}/{y}.png";
const project = ([lng, lat], zoom) => {
  const scale = TILE * 2 ** zoom;
  const sin = Math.sin((clamp(lat, -MAX_LAT, MAX_LAT) * Math.PI) / 180);
  return [((lng + 180) / 360) * scale, (0.5 - Math.log((1 + sin) / (1 - sin)) / (4 * Math.PI)) * scale];
};
const unproject = ([x, y], zoom) => {
  const scale = TILE * 2 ** zoom;
  const n = Math.PI - (2 * Math.PI * y) / scale;
  return [(x / scale) * 360 - 180, (180 / Math.PI) * Math.atan(0.5 * (Math.exp(n) - Math.exp(-n)))];
};
const inUi = (target) => target instanceof Element && !!target.closest("[data-map-ui]");
const still = () => W.matchMedia("(prefers-reduced-motion: reduce)").matches;
const px = (n) => `${n}px`;

/* ---------- Layers: each builds its elements once, then is placed again when the zoom changes ---------- */

const REF = 2 ** 12; // paths are stored in zoom-12 pixels, relative to their first point, to keep numbers small and precise
/** Where a path layer sits at a zoom level. */
const placed = (base, zoom, ox, oy) => ({ scale: 2 ** zoom / REF, tx: base[0] * 2 ** zoom - ox, ty: base[1] * 2 ** zoom - oy });
const move = (group, at) => group.setAttribute("transform", `translate(${at.tx.toFixed(2)} ${at.ty.toFixed(2)}) scale(${at.scale})`);
const tip = (text) => html(`<div class="lg-tooltip lg-map__tip">${esc(text)}</div>`);

function markerLayer(map, m, index) {
  const pin = m.variant !== "dot";
  const btn = html(
    `<button type="button" data-map-ui="" class="lg-map__marker" data-variant="${pin ? "pin" : "dot"}" aria-label="${esc(m.label)}"${m.popup ? ' aria-haspopup="dialog" aria-expanded="false"' : ""}>${
      pin
        ? `<svg width="28" height="36" viewBox="0 0 28 36" aria-hidden="true" focusable="false"><path class="lg-map__pin" d="M14 1.5C7.1 1.5 1.5 7 1.5 13.8c0 8.7 10.6 18.9 12.5 20.7 1.9-1.8 12.5-12 12.5-20.7C26.5 7 20.9 1.5 14 1.5Z"/>${m.icon ? "" : '<circle class="lg-map__pin-dot" cx="14" cy="14" r="4.5"/>'}</svg>`
        : ""
    }${m.icon ? `<span class="lg-map__marker-icon">${m.icon}</span>` : ""}</button>`,
  );
  if (m.color) btn.style.color = m.color;
  flag(btn, "data-selected", !!m.selected);
  let at = [0, 0];
  let popup = null;
  const self = {
    marker: true,
    nodes: [btn],
    place(zoom, ox, oy) {
      const [wx, wy] = project(m.p, zoom);
      at = [Math.round(wx - ox), Math.round(wy - oy)];
      for (const node of [btn, popup]) if (node) Object.assign(node.style, { left: px(at[0]), top: px(at[1]) });
    },
    /** Closes the popup; with `refocus`, focus goes back to the marker. */
    close(refocus) {
      if (!popup) return;
      popup.remove();
      popup = null;
      btn.setAttribute("aria-expanded", "false");
      flag(btn, "data-selected", !!m.selected);
      if (refocus) btn.focus({ preventScroll: true });
    },
    open() {
      popup = html(
        `<div role="dialog" aria-label="${esc(m.label)}" tabindex="-1" data-map-ui="" class="lg-map__popup" data-variant="${pin ? "pin" : "dot"}" style="left:${at[0]}px;top:${at[1]}px"><div class="lg-map__popup-title">${esc(m.label)}</div><div class="lg-map__popup-body">${m.popup}</div><button type="button" class="lg-map__popup-close" aria-label="${esc(L.close)}">${icon("x", 14)}</button></div>`,
      );
      btn.after(popup);
      btn.setAttribute("aria-expanded", "true");
      flag(btn, "data-selected", true);
      popup.addEventListener("keydown", (e) => {
        if (e.key !== "Escape") return;
        e.stopPropagation();
        map.show(null, true);
      });
      $(".lg-map__popup-close", popup).addEventListener("click", () => map.show(null, true));
      popup.focus({ preventScroll: true });
      // The popup is brought fully into view, and clear of the map's own buttons.
      const [c, r, pad] = [map.el.getBoundingClientRect(), popup.getBoundingClientRect(), 12];
      let dx = r.left < c.left + pad ? c.left + pad - r.left : r.right > c.right - pad ? c.right - pad - r.right : 0;
      let dy = r.top < c.top + pad ? c.top + pad - r.top : r.bottom > c.bottom - pad ? c.bottom - pad - r.bottom : 0;
      const k = $(":scope > .lg-map__controls", map.el)?.getBoundingClientRect();
      if (k && k.width && r.right + dx > k.left - pad && r.left + dx < k.right && r.top + dy < k.bottom + pad && r.bottom + dy > k.top) {
        // Beside the buttons if there is room, otherwise below them.
        const aside = k.left - pad - (r.right + dx);
        if (r.left + dx + aside >= c.left + pad) dx += aside;
        else dy += k.bottom + pad - (r.top + dy);
      }
      if (dx || dy) map.panBy(dx, dy);
    },
  };
  btn.addEventListener("click", () => {
    if (m.popup) map.show(popup ? null : self);
    else emit(map.el, "select", { id: m.id ?? null, label: m.label, index });
  });
  btn.addEventListener("focus", () => {
    if (!btn.matches(":focus-visible")) return;
    const [c, r] = [map.el.getBoundingClientRect(), btn.getBoundingClientRect()];
    // Tabbing to a marker outside the view brings it to the centre.
    if (r.right < c.left + 8 || r.left > c.right - 8 || r.bottom < c.top + 8 || r.top > c.bottom - 8) map.panBy(c.left + c.width / 2 - (r.left + r.width / 2), c.top + c.height / 2 - (r.top + r.height / 2));
  });
  return self;
}

/** Thousands of dots drawn as a few SVG paths: one per colour. */
function pointsLayer(map, layer) {
  const items = layer.items;
  if (!items.length) return null;
  const base = project(items[0], 0);
  const xy = new Float64Array(items.length * 2);
  const groups = {};
  let live = !!layer.press;
  items.forEach((p, i) => {
    const [x, y] = project(p, 0);
    const [dx, dy] = [(x - base[0]) * REF, (y - base[1]) * REF];
    xy.set([dx, dy], i * 2);
    const color = p[3] ?? layer.color;
    groups[color] = `${groups[color] ?? ""}M${dx.toFixed(2)} ${dy.toFixed(2)}h0`;
    if (p[2]) live = true;
  });
  const r = layer.radius;
  const svg = html(
    `<svg class="lg-map__svg" width="1" height="1" aria-hidden="true" focusable="false"><g${layer.opacity == null ? "" : ` style="opacity:${layer.opacity}"`}>${Object.entries(groups)
      .map(([color, d]) => `<g><path class="lg-map__dot-ring" d="${d}" stroke-width="${r * 2 + 3}"/><path class="lg-map__dot" d="${d}" stroke-width="${r * 2}" style="stroke:${esc(color)}${live ? ";cursor:pointer" : ""}"/></g>`)
      .join("")}</g></svg>`,
  );
  const group = svg.firstElementChild;
  let at = { scale: 1, tx: 0, ty: 0 };
  let hover = null;
  let ring = null;
  let label = null;
  const nearest = (e) => {
    const o = svg.getBoundingClientRect();
    const [x, y] = [(e.clientX - o.left - at.tx) / at.scale, (e.clientY - o.top - at.ty) / at.scale];
    let best = -1;
    let reach = ((r + 4) / at.scale) ** 2;
    for (let i = 0; i < items.length; i++) {
      const d = (xy[i * 2] - x) ** 2 + (xy[i * 2 + 1] - y) ** 2;
      if (d <= reach) [reach, best] = [d, i];
    }
    return best;
  };
  const point = (i) => {
    if (i === hover) return;
    hover = i;
    ring?.remove();
    label?.remove();
    ring = label = null;
    if (i === null) return;
    const [x, y] = [xy[i * 2], xy[i * 2 + 1]];
    group.insertAdjacentHTML("beforeend", `<path class="lg-map__dot-hover" d="M${x.toFixed(2)} ${y.toFixed(2)}h0" stroke-width="${r * 2 + 4}"/>`);
    ring = group.lastElementChild;
    if (items[i][2]) {
      label = tip(items[i][2]);
      Object.assign(label.style, { left: px(at.tx + x * at.scale), top: px(at.ty + y * at.scale - r - 6) });
      svg.after(label);
    }
  };
  if (live)
    for (const path of $$(".lg-map__dot", svg)) {
      path.addEventListener("pointermove", (e) => {
        const i = e.pointerType === "touch" ? -1 : nearest(e);
        point(i < 0 ? null : i);
      });
      path.addEventListener("pointerleave", () => point(null));
      path.addEventListener("click", (e) => {
        const i = nearest(e);
        if (i < 0) return;
        point(i);
        if (layer.press) emit(map.el, "point", { index: i, label: items[i][2] ?? null, position: [items[i][0], items[i][1]], layer: layer.id ?? null });
      });
    }
  return {
    nodes: [svg],
    place(zoom, ox, oy) {
      at = placed(base, zoom, ox, oy);
      move(group, at);
      point(null);
    },
  };
}

function linesLayer(map, layer) {
  const start = layer.items.find((line) => line.path.length)?.path[0];
  if (!start) return null;
  const base = project(start, 0);
  const paths = layer.items.map((line) => {
    const pts = line.path.map((p) => {
      const [x, y] = project(p, 0);
      return [(x - base[0]) * REF, (y - base[1]) * REF];
    });
    const d = pts
      .map(([x, y], i) => {
        if (!i) return `M${x.toFixed(2)} ${y.toFixed(2)}`;
        if (!layer.curved) return `L${x.toFixed(2)} ${y.toFixed(2)}`;
        const [a, b] = pts[i - 1];
        return `Q${((a + x) / 2 + (y - b) * 0.18).toFixed(2)} ${((b + y) / 2 - (x - a) * 0.18).toFixed(2)} ${x.toFixed(2)} ${y.toFixed(2)}`;
      })
      .join("");
    return `<path class="lg-map__line" d="${d}" stroke-width="${layer.width}"${line.dashed ? ' stroke-dasharray="6 5"' : ""} style="stroke:${esc(line.color ?? layer.color)}"/>`;
  });
  const svg = html(`<svg class="lg-map__svg" width="1" height="1" aria-hidden="true" focusable="false"><g${layer.opacity == null ? "" : ` style="opacity:${layer.opacity}"`}>${paths.join("")}</g></svg>`);
  return { nodes: [svg], place: (zoom, ox, oy) => move(svg.firstElementChild, placed(base, zoom, ox, oy)) };
}

/** Circles sized by a number. Larger ones are drawn first, so small ones stay on top and reachable. */
function bubblesLayer(map, layer) {
  const items = layer.items;
  if (!items.length) return null;
  const top = layer.max ?? items.reduce((m, b) => Math.max(m, b.v), 0);
  const order = items.map((_, i) => i).sort((a, b) => items[b].v - items[a].v);
  let label = null;
  const made = order.map((i) => {
    const b = items[i];
    const r = Math.max(layer.minRadius, top > 0 ? layer.maxRadius * Math.sqrt(Math.max(0, b.v) / top) : layer.minRadius);
    // A bubble that can be pressed answers on at least 24px, however small its circle is drawn.
    const box = layer.press ? Math.max(r * 2, 24) : r * 2;
    const el = html(layer.press ? `<button type="button" data-map-ui="" class="lg-map__bubble" aria-label="${esc(b.label ?? b.text)}"></button>` : '<span class="lg-map__bubble" aria-hidden="true"></span>');
    const dot = html(`<span class="lg-map__bubble-dot">${layer.showValues && r >= 12 ? esc(b.text) : ""}</span>`);
    Object.assign(dot.style, { width: px(r * 2), height: px(r * 2) });
    if (b.color ?? layer.color) dot.style.setProperty("--_c", b.color ?? layer.color);
    Object.assign(el.style, { width: px(box), height: px(box) });
    el.appendChild(dot);
    const over = (on) => {
      label?.remove();
      label = null;
      if (!on || !b.label) return;
      label = tip(b.label);
      Object.assign(label.style, { left: el.style.left, top: px(parseFloat(el.style.top) - r - 6) });
      el.after(label);
    };
    if (layer.press || b.label) {
      el.addEventListener("pointerenter", () => over(true));
      el.addEventListener("pointerleave", () => over(false));
    }
    if (layer.press) {
      el.addEventListener("focus", () => over(true));
      el.addEventListener("blur", () => over(false));
      el.addEventListener("click", () => emit(map.el, "bubble", { index: i, label: b.label ?? null, value: b.v, layer: layer.id ?? null }));
    }
    return { el, b };
  });
  return {
    nodes: made.map((x) => x.el),
    place(zoom, ox, oy) {
      for (const { el, b } of made) {
        const [wx, wy] = project(b.p, zoom);
        Object.assign(el.style, { left: px(Math.round(wx - ox)), top: px(Math.round(wy - oy)) });
      }
      label?.remove();
      label = null;
    },
  };
}

/** Shapes such as provinces, each one path. Without tiles they are the map's base. */
function areasLayer(map, layer) {
  const first = layer.items.find((a) => a.r.some((ring) => ring.length >= 2));
  if (!first) return null;
  const start = first.r.find((ring) => ring.length >= 2);
  const base = project([start[0], start[1]], 0);
  const live = !!layer.press || layer.items.some((a) => a.label);
  const paths = layer.items.map((a, i) => {
    const d = a.r
      .map((ring) => {
        let out = "";
        for (let k = 0; k + 1 < ring.length; k += 2) {
          const [x, y] = project([ring[k], ring[k + 1]], 0);
          out += `${k ? "L" : "M"}${((x - base[0]) * REF).toFixed(1)} ${((y - base[1]) * REF).toFixed(1)}`;
        }
        return out ? `${out}Z` : "";
      })
      .join("");
    const c = a.color ?? layer.color;
    return `<path class="lg-map__area" d="${d}" data-i="${i}"${live ? ' data-live=""' : ""}${c || layer.press ? ` style="${c ? `--_c:${esc(c)}` : ""}${c && layer.press ? ";" : ""}${layer.press ? "cursor:pointer" : ""}"` : ""}/>`;
  });
  const svg = html(`<svg class="lg-map__svg" width="1" height="1" aria-hidden="true" focusable="false"><g${layer.opacity == null ? "" : ` style="opacity:${layer.opacity}"`}>${paths.join("")}</g></svg>`);
  const group = svg.firstElementChild;
  let active = null;
  let label = null;
  const show = (path, e) => {
    if (active !== path) {
      active?.removeAttribute("data-active");
      active = path;
      if (path) path.setAttribute("data-active", "true");
    }
    label?.remove();
    label = null;
    const text = path && layer.items[Number(path.getAttribute("data-i"))].label;
    if (!text) return;
    const o = svg.getBoundingClientRect();
    label = tip(text);
    Object.assign(label.style, { left: px(e.clientX - o.left), top: px(e.clientY - o.top - 10) });
    svg.after(label);
  };
  if (live) {
    group.addEventListener("pointermove", (e) => e.pointerType !== "touch" && show(e.target.closest(".lg-map__area"), e));
    group.addEventListener("pointerleave", () => show(null));
    if (layer.press)
      group.addEventListener("click", (e) => {
        const path = e.target.closest(".lg-map__area");
        if (!path) return;
        show(path, e);
        const index = Number(path.getAttribute("data-i"));
        emit(map.el, "area", { index, label: layer.items[index].label ?? null, layer: layer.id ?? null });
      });
  }
  return {
    nodes: [svg],
    place(zoom, ox, oy) {
      move(group, placed(base, zoom, ox, oy));
      show(null);
    },
  };
}

/** Builds one layer from its configuration. Empty layers give null and take no room. */
const build = (map, layer, i) =>
  layer.kind === "marker" ? markerLayer(map, layer.m, i) : layer.kind === "points" ? pointsLayer(map, layer) : layer.kind === "lines" ? linesLayer(map, layer) : layer.kind === "areas" ? areasLayer(map, layer) : bubblesLayer(map, layer);

/** Items as `setLayer` takes them, the same shapes as the React components' props, in the form the layers read. */
const ITEMS = {
  points: (p) => (Array.isArray(p) ? p : [p.position[0], p.position[1], p.label ?? null, ...(p.color ? [p.color] : [])]),
  bubbles: (b) => ("p" in b ? b : { p: b.position, v: b.value, text: b.text ?? formatNumber(b.value), label: b.label, color: b.color }),
  lines: (l) => l,
};

/* ---------- The map ---------- */

const maps = new WeakMap();
/** The controls of a map, as `LogosUI.map(element)` gives them: flyTo, fitBounds and getView. */
export const mapOf = (el) => maps.get(el)?.api;

function create(el) {
  const source = $(':scope > script[type="application/json"]', el);
  if (!source || maps.has(el)) return;
  const cfg = JSON.parse(source.textContent);
  const { minZoom, maxZoom } = cfg;
  const greedy = el.getAttribute("data-gestures") === "greedy";
  const tilesEl = $(":scope > .lg-map__tiles", el);
  const layerEl = $(":scope > .lg-map__layer", el);
  const hintEl = $(":scope > .lg-map__hint", el);
  const buttons = $$(":scope > .lg-map__controls > button", el);
  let [width, height] = [0, 0];
  let home = { center: cfg.center, zoom: cfg.zoom };
  let view = home; // what is drawn
  let target = home; // the newest view, ahead of the drawing during gestures
  let origin = home.center;
  let [frame, anim, hintTimer, snapTimer] = [0, 0, 0, 0];
  let drag = null;
  let opened = null;
  let layers = null;
  let at = null; // zoom and origin the layers were last placed for
  let told = false;
  const tiles = new Map();

  const normalize = (v) => {
    const z = clamp(v.zoom, minZoom, maxZoom);
    const world = TILE * 2 ** z;
    const half = height / 2;
    const [x, y] = project(v.center, z);
    return { center: unproject([((x % world) + world) % world, world <= half * 2 ? world / 2 : clamp(y, half, world - half)], z), zoom: z };
  };
  const apply = (v, now) => {
    target = normalize(v);
    if (now) {
      cancelAnimationFrame(frame);
      frame = 0;
      draw();
    } else if (!frame)
      frame = requestAnimationFrame(() => {
        frame = 0;
        draw();
      });
  };
  const stop = () => {
    cancelAnimationFrame(anim);
    anim = 0;
    clearTimeout(snapTimer);
  };
  const animate = (step, ms = 240) => {
    stop();
    if (ms <= 0 || still()) return apply(step(1), true);
    const start = performance.now();
    const tick = () => {
      const k = Math.min(1, (performance.now() - start) / ms);
      apply(step(1 - (1 - k) ** 3), true);
      anim = k < 1 ? requestAnimationFrame(tick) : 0;
    };
    anim = requestAnimationFrame(tick);
  };
  const moved = (v, dx, dy) => {
    const [x, y] = project(v.center, v.zoom);
    return { center: unproject([x - dx, y - dy], v.zoom), zoom: v.zoom };
  };
  /** Zooms while keeping the point at (x, y) of the map where it is. */
  const zoomedAt = (v, z, x = width / 2, y = height / 2) => {
    const next = clamp(z, minZoom, maxZoom);
    const [wx, wy] = project(v.center, v.zoom);
    const k = 2 ** (next - v.zoom);
    const [ax, ay] = [x - width / 2, y - height / 2];
    return { center: unproject([(wx + ax) * k - ax, (wy + ay) * k - ay], next), zoom: next };
  };
  const zoomTo = (z, x, y) => {
    const from = target;
    animate((k) => zoomedAt(from, from.zoom + (z - from.zoom) * k, x, y));
  };
  const panBy = (dx, dy, ms = 200) => {
    const from = target;
    animate((k) => moved(from, dx * k, dy * k), ms);
  };
  const flyTo = (to, ms = 450) => {
    const from = target;
    const end = normalize({ center: to.center ?? from.center, zoom: to.zoom ?? from.zoom });
    const [a, b] = [project(from.center, 0), project(end.center, 0)];
    animate((k) => ({ center: unproject([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k], 0), zoom: from.zoom + (end.zoom - from.zoom) * k }), ms);
  };
  const fit = (b, padding = 24) => {
    const [x0, y1] = project(b[0], 0);
    const [x1, y0] = project(b[1], 0);
    // Quarter steps: close to the tightest fit, while tiles are scaled by at most a fifth.
    const z = Math.floor(Math.log2(Math.min(Math.max(48, width - padding * 2) / Math.max(1e-9, x1 - x0), Math.max(48, height - padding * 2) / Math.max(1e-9, y1 - y0))) * 4) / 4;
    return normalize({ center: unproject([(x0 + x1) / 2, (y0 + y1) / 2], 0), zoom: isFinite(z) ? z : target.zoom });
  };
  const hint = (kind) => {
    hintEl.textContent = kind === "touch" ? L.mapTouchHint : fill(L.mapWheelHint, { key: isApple() ? "⌘" : "Ctrl" });
    flag(hintEl, "data-visible", true);
    clearTimeout(hintTimer);
    hintTimer = setTimeout(() => flag(hintEl, "data-visible", false), 1600);
  };
  const local = (e) => {
    const r = el.getBoundingClientRect();
    return [e.clientX - r.left, e.clientY - r.top];
  };
  const map = {
    el,
    panBy,
    /** Opens a marker's popup, closing any other. */
    show(marker, refocus) {
      if (opened === marker) return;
      opened?.close(refocus);
      opened = marker;
      marker?.open();
    },
  };

  function draw() {
    const before = view;
    view = target;
    const ready = width > 0 && height > 0;
    /* Tiles: the level nearest the zoom, over its parent level so zooming never shows a blank map. */
    const tz = clamp(Math.round(view.zoom), 0, 19);
    const wanted = new Map();
    if (ready && cfg.tiles !== false)
      for (const z of tz > 0 ? [tz - 1, tz] : [tz]) {
        const s = 2 ** (view.zoom - z);
        const n = 2 ** z;
        const [tx, ty] = project(view.center, z);
        const x0 = Math.floor((tx - width / 2 / s) / TILE);
        const x1 = Math.floor((tx + width / 2 / s) / TILE);
        const y0 = Math.max(0, Math.floor((ty - height / 2 / s) / TILE));
        const y1 = Math.min(n - 1, Math.floor((ty + height / 2 / s) / TILE));
        for (let x = x0; x <= x1 && wanted.size < 96; x++)
          for (let y = y0; y <= y1; y++) {
            const left = Math.round((x * TILE - tx) * s + width / 2);
            const top = Math.round((y * TILE - ty) * s + height / 2);
            wanted.set(`${z}/${x}/${y}`, {
              src: (cfg.tiles || OSM).replace("{z}", z).replace("{x}", ((x % n) + n) % n).replace("{y}", y),
              box: { left: px(left), top: px(top), width: px(Math.round(((x + 1) * TILE - tx) * s + width / 2) - left), height: px(Math.round(((y + 1) * TILE - ty) * s + height / 2) - top), zIndex: z === tz ? 1 : 0 },
            });
          }
      }
    for (const [key, img] of tiles)
      if (!wanted.has(key)) {
        img.remove();
        tiles.delete(key);
      }
    for (const [key, tile] of wanted) {
      let img = tiles.get(key);
      if (!img) {
        img = new Image();
        img.alt = "";
        img.draggable = false;
        img.decoding = "async";
        img.onload = () => (img.dataset.loaded = "true");
        img.onerror = () => (img.style.visibility = "hidden");
        img.src = tile.src;
        tilesEl.appendChild(img);
        tiles.set(key, img);
      }
      Object.assign(img.style, tile.box);
    }
    /* Overlays are placed relative to a fixed origin, so panning only moves one transform. */
    const [cx, cy] = project(view.center, view.zoom);
    let [ox, oy] = project(origin, view.zoom);
    if (Math.abs(cx - ox) > 40000 || Math.abs(cy - oy) > 40000) {
      origin = view.center;
      [ox, oy] = [cx, cy];
    }
    layerEl.style.transform = `translate3d(${Math.round(width / 2 - (cx - ox))}px, ${Math.round(height / 2 - (cy - oy))}px, 0)`;
    if (ready) {
      if (!layers) {
        // One slot per configured layer, empty ones included, so `setLayer` can fill them in place.
        layers = cfg.layers.map((layer, i) => build(map, layer, i));
        for (const layer of layers) if (layer) layerEl.append(...layer.nodes);
      }
      if (!at || at[0] !== view.zoom || at[1] !== ox || at[2] !== oy) {
        at = [view.zoom, ox, oy];
        for (const layer of layers) layer?.place(view.zoom, ox, oy);
      }
    }
    if (buttons.length) {
      buttons[0].disabled = view.zoom >= maxZoom;
      buttons[1].disabled = view.zoom <= minZoom;
    }
    if (ready && (before !== view || !told)) {
      told = true;
      emit(el, "view", { center: view.center, zoom: view.zoom, bounds: [unproject([cx - width / 2, cy + height / 2], view.zoom), unproject([cx + width / 2, cy - height / 2], view.zoom)] });
    }
  }

  /* The size: `bounds` are fitted as soon as it is known. */
  let fitted = false;
  new ResizeObserver(() => {
    if (el.clientWidth === width && el.clientHeight === height) return;
    [width, height] = [el.clientWidth, el.clientHeight];
    if (width > 0 && height > 0 && cfg.bounds && !fitted) {
      fitted = true;
      home = fit(cfg.bounds);
      return apply(home, true);
    }
    apply(target, true);
  }).observe(el);

  /* Wheel and touch need listeners that may refuse the default, so the map can claim the gesture. */
  const settle = (x, y, from) => {
    clearTimeout(snapTimer);
    snapTimer = setTimeout(() => {
      const d = target.zoom - from;
      zoomTo(Math.abs(d) < 0.15 ? from : d > 0 ? Math.ceil(target.zoom) : Math.floor(target.zoom), x, y);
    }, 160);
  };
  let wheelFrom = null;
  let wheelIdle = 0;
  el.addEventListener(
    "wheel",
    (e) => {
      if (inUi(e.target)) return;
      if (!greedy && !e.ctrlKey && !e.metaKey) return hint("wheel");
      e.preventDefault();
      const [x, y] = local(e);
      const dy = e.deltaY * (e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? 120 : 1);
      // A mouse wheel notch: one whole level.
      if (e.deltaMode !== 0 || (Number.isInteger(e.deltaY) && Math.abs(e.deltaY) >= 100)) return void (anim || zoomTo(Math.round(target.zoom) + (dy < 0 ? 1 : -1), x, y));
      // A trackpad: follow the fingers, then settle on a whole level so tiles stay sharp.
      stop();
      wheelFrom ??= Math.round(target.zoom);
      apply(zoomedAt(target, target.zoom + clamp(-dy * 0.01, -0.5, 0.5), x, y));
      settle(x, y, wheelFrom);
      clearTimeout(wheelIdle);
      wheelIdle = setTimeout(() => (wheelFrom = null), 200);
    },
    { passive: false },
  );
  let last = null;
  let pinchFrom = null;
  const fingers = (ts) => {
    let [x, y] = [0, 0];
    for (const touch of ts) {
      x += touch.clientX;
      y += touch.clientY;
    }
    return { x: x / ts.length, y: y / ts.length, d: ts.length > 1 ? Math.hypot(ts[0].clientX - ts[1].clientX, ts[0].clientY - ts[1].clientY) : 0, n: ts.length };
  };
  el.addEventListener(
    "touchstart",
    (e) => {
      if (inUi(e.target)) return void (last = null);
      if (e.touches.length > 1 && e.cancelable) e.preventDefault();
      if (e.touches.length > 1 || greedy) stop();
      last = fingers(e.touches);
      if (e.touches.length > 1) pinchFrom ??= Math.round(target.zoom);
    },
    { passive: false },
  );
  el.addEventListener(
    "touchmove",
    (e) => {
      if (!last) return;
      const m = fingers(e.touches);
      if (m.n < 2 && !greedy) return void (Math.hypot(m.x - last.x, m.y - last.y) > 12 && hint("touch"));
      if (e.cancelable) e.preventDefault();
      if (m.n === last.n) {
        let v = moved(target, m.x - last.x, m.y - last.y);
        if (m.n > 1 && last.d > 0 && m.d > 0) v = zoomedAt(v, v.zoom + Math.log2(m.d / last.d), ...local({ clientX: m.x, clientY: m.y }));
        apply(v);
      }
      last = m;
    },
    { passive: false },
  );
  const touchEnd = (e) => {
    if (last && pinchFrom !== null && e.touches.length < 2) {
      settle(...local({ clientX: last.x, clientY: last.y }), pinchFrom);
      pinchFrom = null;
    }
    last = e.touches.length ? fingers(e.touches) : null;
  };
  el.addEventListener("touchend", touchEnd);
  el.addEventListener("touchcancel", touchEnd);

  /* Mouse and pen drag. */
  el.addEventListener("pointerdown", (e) => {
    if (e.pointerType === "touch" || e.button !== 0 || inUi(e.target)) return void (drag = null);
    stop();
    drag = { x: e.clientX, y: e.clientY, moved: false };
  });
  el.addEventListener("pointermove", (e) => {
    if (!drag || e.pointerType === "touch") return;
    if (!drag.moved) {
      if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 4) return;
      drag.moved = true;
      flag(el, "data-dragging", true);
      el.setPointerCapture(e.pointerId);
    }
    apply(moved(target, e.clientX - drag.x, e.clientY - drag.y));
    [drag.x, drag.y] = [e.clientX, e.clientY];
  });
  const pointerUp = () => {
    if (drag?.moved) setTimeout(() => (drag = null)); // after the click that follows a drag
    else drag = null;
    flag(el, "data-dragging", false);
  };
  el.addEventListener("pointerup", pointerUp);
  el.addEventListener("pointercancel", pointerUp);
  // Focusing an off-screen marker makes the browser scroll this box; the map pans instead.
  el.addEventListener("scroll", () => {
    el.scrollTop = 0;
    el.scrollLeft = 0;
  });
  el.addEventListener("click", (e) => {
    if (drag?.moved || inUi(e.target)) return;
    map.show(null);
    const [x, y] = local(e);
    const [cx, cy] = project(view.center, view.zoom);
    emit(el, "click", { position: unproject([cx + x - width / 2, cy + y - height / 2], view.zoom) });
  });
  el.addEventListener("dblclick", (e) => inUi(e.target) || zoomTo(Math.round(target.zoom) + (e.shiftKey ? -1 : 1), ...local(e)));
  el.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && opened) return map.show(null, true);
    if (e.target !== el) return;
    const step = 96;
    if (e.key === "ArrowUp") panBy(0, step);
    else if (e.key === "ArrowDown") panBy(0, -step);
    else if (e.key === "ArrowLeft") panBy(step, 0);
    else if (e.key === "ArrowRight") panBy(-step, 0);
    else if (e.key === "+" || e.key === "=") zoomTo(Math.round(target.zoom) + 1);
    else if (e.key === "-" || e.key === "_") zoomTo(Math.round(target.zoom) - 1);
    else if (e.key === "0") flyTo(home);
    else return;
    e.preventDefault();
  });
  buttons[0]?.addEventListener("click", () => zoomTo(Math.round(target.zoom) + 1));
  buttons[1]?.addEventListener("click", () => zoomTo(Math.round(target.zoom) - 1));
  buttons[2]?.addEventListener("click", () => flyTo(home));
  if (isApple()) hintEl.textContent = fill(L.mapWheelHint, { key: "⌘" });

  maps.set(el, {
    api: {
      /** Moves smoothly to a new centre and/or zoom: `flyTo({ center: [lng, lat], zoom })`. */
      flyTo: (to) => flyTo(to),
      /** Shows the whole of an area: `fitBounds([[west, south], [east, north]], padding)`. */
      fitBounds: (bounds, padding) => flyTo(fit(bounds, padding)),
      /** The centre and zoom on screen now. */
      getView: () => target,
      /**
       * Replaces the markers: `setMarkers([{ position: [lng, lat], label, popup, variant, color, selected, id }])`.
       * `popup` is HTML: escape text that is not your own.
       */
      setMarkers(list) {
        const focused = D.activeElement?.closest?.(".lg-map__marker");
        const label = focused && el.contains(focused) ? focused.getAttribute("aria-label") : null;
        map.show(null);
        const before = cfg.layers;
        cfg.layers = [...before.filter((layer) => layer.kind !== "marker"), ...list.map((m) => ({ kind: "marker", m: { ...m, p: m.p ?? m.position } }))];
        if (!layers) return;
        // Other layers stay as they are; only the markers are made again.
        for (const layer of layers) if (layer?.marker) for (const node of layer.nodes) node.remove();
        const kept = layers.filter((_, i) => before[i].kind !== "marker");
        layers = [...kept, ...cfg.layers.slice(kept.length).map((layer, i) => markerLayer(map, layer.m, i))];
        for (const layer of layers.slice(kept.length)) layerEl.append(...layer.nodes);
        at = null;
        apply(target, true);
        if (label) $$(".lg-map__marker", el).find((b) => b.getAttribute("aria-label") === label)?.focus({ preventScroll: true });
      },
      /**
       * Replaces the items of a layer named with `id` in Rust: `setLayer("events", points)`. Items take the shapes of
       * the React props: points `{ position, label, color }`, bubbles `{ position, value, label, color, text }`,
       * lines `{ path, color, dashed }`. `options` changes the layer's own settings too, such as `{ max: 400 }` for
       * bubbles that keep one scale while the data changes. An empty list hides the layer.
       */
      setLayer(id, items, options) {
        const i = cfg.layers.findIndex((layer) => layer.id === id);
        if (i < 0) throw new Error(`No map layer named ${id}`);
        const layer = (cfg.layers[i] = { ...cfg.layers[i], ...options, items: Array.from(items, ITEMS[cfg.layers[i].kind] ?? ((x) => x)) });
        if (!layers) return;
        for (const node of layers[i]?.nodes ?? []) node.remove();
        $$(":scope > .lg-map__tip", layerEl).forEach((t) => t.remove());
        layers[i] = build(map, layer, i);
        if (layers[i]) {
          // In its place among the others: before the first node of the next layer that has one.
          const next = layers.slice(i + 1).find((l) => l?.nodes.length && !l.marker)?.nodes[0];
          for (const node of layers[i].nodes) layerEl.insertBefore(node, next ?? layerEl.querySelector(":scope > .lg-map__marker") ?? null);
          if (at) layers[i].place(...at);
        }
      },
    },
  });
}
setup(".lg-map", create);

/* ---------- Region map ---------- */

const SVG = "http://www.w3.org/2000/svg";
setup(".lg-geo", (root) => {
  const plot = $(".lg-geo__plot", root);
  const svg = $("svg", plot);
  const regions = $$(".lg-geo__region", svg);
  const status = $('[role="status"]', plot);
  const field = $(':scope > input[type="hidden"]', root);
  const width = svg.viewBox.baseVal.width;
  const centre = (i) => data(regions[i], "c").split(",").map(Number);
  const textOf = (i) => data(regions[i], "text") ?? L.noData;
  let active = null;
  let selected = regions.findIndex((r) => data(r, "id") === data(root, "selected"));
  const outlines = { active: null, selected: $(".lg-geo__outline", svg) };
  /** Draws (or removes) one of the two outlines: the selected region and the one being read. */
  const outline = (kind, i) => {
    outlines[kind]?.remove();
    outlines[kind] = null;
    if (i === null || i < 0) return;
    const path = D.createElementNS(SVG, "path");
    path.setAttribute("class", "lg-geo__outline");
    if (kind === "selected") path.setAttribute("data-kind", "selected");
    path.setAttribute("d", regions[i].getAttribute("d"));
    svg.appendChild(path);
    outlines[kind] = path;
    // The outline of the region being read stays above the selected one.
    if (outlines.active) svg.appendChild(outlines.active);
  };
  const setActive = (i, at) => {
    active = i;
    outline("active", i === selected ? null : i);
    $(".lg-chart-tip", plot)?.remove();
    if (i === null || !at) return;
    const [x, y, w] = at;
    const side = x > w / 2 ? `right:${clamp(w - x + 12, 0, w)}px` : `left:${clamp(x + 12, 0, w)}px`;
    const extra = data(regions[i], "tip");
    status.before(
      html(
        `<div class="lg-chart-tip" style="top:${Math.max(0, y - 20)}px;${side}"><div class="lg-chart-tip__title">${esc(data(regions[i], "name"))}</div><div class="lg-chart-tip__row"><span class="lg-chart-tip__label">${esc(data(root, "value-label", ""))}</span><span class="lg-chart-tip__value">${esc(textOf(i))}</span></div>${extra ? `<div class="lg-chart-tip__row"><span class="lg-chart-tip__label">${extra}</span><span class="lg-chart-tip__value"></span></div>` : ""}</div>`,
      ),
    );
  };
  /** Moves the keyboard's attention to a region, and says what it is. */
  const read = (i) => {
    const k = plot.clientWidth / width;
    const [cx, cy] = centre(i);
    status.textContent = `${data(regions[i], "name")}: ${textOf(i)}`;
    setActive(i, [cx * k, cy * k, plot.clientWidth]);
  };
  const choose = (i) => {
    if (root.getAttribute("data-interactive") !== "true") return;
    selected = i === selected ? -1 : i;
    const id = selected < 0 ? null : data(regions[selected], "id");
    attr(root, "data-lg-selected", id);
    outline("selected", selected);
    if (active === selected) outline("active", null);
    if (field) field.value = id ?? "";
    emit(root, "select", { id });
  };
  regions.forEach((region, i) => {
    region.addEventListener("pointermove", (e) => {
      const box = plot.getBoundingClientRect();
      setActive(i, [e.clientX - box.left, e.clientY - box.top, box.width]);
    });
    region.addEventListener("click", () => choose(i));
  });
  plot.addEventListener("pointerleave", () => setActive(null));
  plot.addEventListener("blur", () => setActive(null));
  plot.addEventListener("focus", () => active === null && regions.length && plot.matches(":focus-visible") && read(Math.max(0, selected)));
  plot.addEventListener("keydown", (e) => {
    const dir = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1] }[e.key];
    if (dir) {
      e.preventDefault();
      if (active === null) return read(Math.max(0, selected));
      // The nearest region whose centre lies in the direction of the arrow.
      const from = centre(active);
      let [best, score] = [-1, Infinity];
      regions.forEach((_, i) => {
        const c = centre(i);
        const along = (c[0] - from[0]) * dir[0] + (c[1] - from[1]) * dir[1];
        const across = Math.abs((c[0] - from[0]) * dir[1]) + Math.abs((c[1] - from[1]) * dir[0]);
        if (i !== active && along > 0 && along + across * 2 < score) [best, score] = [i, along + across * 2];
      });
      if (best >= 0) read(best);
    } else if ((e.key === "Enter" || e.key === " ") && active !== null && root.getAttribute("data-interactive") === "true") {
      e.preventDefault();
      choose(active);
    } else if (e.key === "Escape" && active !== null) setActive(null);
  });
});
