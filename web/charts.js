// Bar and line charts, drawn to the width they are given, and the "View as table" switch of every chart frame.
import { $, L, attr, clamp, emit, escapeHtml as esc, formatNumber, has, html, idOf, on, setup } from "./core.js";

/* ---------- Numbers ---------- */

/** Round tick values covering [0 or min, max]: 0, 50, 100, 150… */
function niceTicks(min, max, count = 4) {
  if (!isFinite(min) || !isFinite(max)) return [0];
  if (min === max) max = min + 1;
  const raw = (max - min) / Math.max(1, count);
  const mag = Math.pow(10, Math.floor(Math.log10(raw)));
  const norm = raw / mag;
  const step = (norm >= 5 ? 10 : norm >= 2.5 ? 5 : norm >= 1.5 ? 2 : 1) * mag;
  const ticks = [];
  for (let v = Math.floor(min / step) * step; v <= max + step * 0.5; v += step) ticks.push(Math.round(v / step) * step);
  if (ticks[ticks.length - 1] < max) ticks.push(ticks[ticks.length - 1] + step);
  return ticks;
}
const scale = (d0, d1, r0, r1) => (v) => (d1 === d0 ? r0 : r0 + ((v - d0) / (d1 - d0)) * (r1 - r0));
const round = (x, digits) => Math.round(x * 10 ** digits) / 10 ** digits;
/** 12900 → "12.9K", with the page's own separators and suffixes. */
export function formatCompact(n) {
  const abs = Math.abs(n);
  if (abs < 1000 || !isFinite(abs)) return formatNumber(n, 1);
  let unit = 0;
  let scaled = abs / 1000;
  while (unit < 3 && round(scaled, scaled < 100 ? 1 : 0) >= 1000) {
    scaled /= 1000;
    unit++;
  }
  const digits = scaled < 100 ? 1 : 0;
  return (n < 0 ? "-" : "") + formatNumber(round(scaled, digits), digits) + L.compact[unit];
}
/** Approximate width of a tick label at 12px, without measuring the page. */
const textWidth = (s) => s.length * 6.6;
const textOf = (series, i) => (series.values[i] == null ? null : (series.text?.[i] ?? formatNumber(series.values[i])));

/* ---------- Drawing ---------- */

function axis(ticks, tickText, y, left, pw) {
  return ticks
    .map((v, i) => `<g><line class="${v === 0 ? "lg-chart__axis" : "lg-chart__grid"}" x1="${left}" x2="${left + pw}" y1="${Math.round(y(v))}" y2="${Math.round(y(v))}"/><text class="lg-chart__tick" x="${left - 8}" y="${y(v)}" dy="0.32em" text-anchor="end">${esc(tickText[i])}</text></g>`)
    .join("");
}
/** The hover card. Values are in text colour; the swatch carries the series colour. */
function tooltip({ x, width, gap = 12, title, rows, shape = "square" }) {
  const side = x > width / 2 ? `right:${clamp(width - x + gap, 0, width)}px` : `left:${clamp(x + gap, 0, width)}px`;
  return `<div class="lg-chart-tip" style="top:8px;${side}"><div class="lg-chart-tip__title">${esc(title)}</div>${rows
    .map((r) => `<div class="lg-chart-tip__row"><span class="lg-legend__swatch" data-shape="${shape}" style="color:${esc(r.color)}"></span><span class="lg-chart-tip__label">${esc(r.label)}</span><span class="lg-chart-tip__value">${esc(r.value)}</span></div>`)
    .join("")}</div>`;
}
const tipRows = (c, index) => c.series.map((s) => ({ label: s.label, value: textOf(s, index) ?? "–", color: s.color }));

/** Path for a bar from the baseline (y0) to its value (y1), rounded at the value end only. */
function barPath(x, w, y0, y1, rounded) {
  const up = y1 < y0 ? 1 : -1;
  const r = rounded ? Math.min(4, w / 2, Math.abs(y1 - y0)) : 0;
  return `M${x} ${y0}V${y1 + r * up}Q${x} ${y1} ${x + r} ${y1}H${x + w - r}Q${x + w} ${y1} ${x + w} ${y1 + r * up}V${y0}Z`;
}
function bars(c, width, index) {
  const { cats, series, height } = c;
  const n = cats.length;
  let lo = 0;
  let hi = 0;
  for (let i = 0; i < n; i++) {
    if (c.stacked) hi = Math.max(hi, series.reduce((sum, s) => sum + Math.max(0, s.values[i] ?? 0), 0));
    else
      for (const s of series) {
        lo = Math.min(lo, s.values[i] ?? 0);
        hi = Math.max(hi, s.values[i] ?? 0);
      }
  }
  const ticks = niceTicks(lo, hi || 1, c.yTicks);
  const tickText = ticks.map(formatCompact);
  const left = Math.ceil(Math.max(...tickText.map(textWidth))) + 10;
  const top = 8;
  const pw = Math.max(0, width - left - 4);
  const ph = Math.max(0, height - top - 26);
  const y = scale(ticks[0], ticks[ticks.length - 1], top + ph, top);
  const bw = pw / n;
  const k = c.stacked ? 1 : series.length;
  const bar = Math.max(1, Math.min(c.maxBarWidth, (bw * 0.76 - (k - 1) * 2) / k));
  const group = bar * k + (k - 1) * 2;
  const every = Math.max(1, Math.ceil((Math.max(0, ...cats.map(textWidth)) + 12) / (bw || 1)));
  let svg = `<svg width="${width}" height="${height}" aria-hidden="true" focusable="false">`;
  if (index !== null) svg += `<rect class="lg-chart__band" x="${left + index * bw}" y="${top}" width="${bw}" height="${ph}" rx="4"/>`;
  svg += axis(ticks, tickText, y, left, pw);
  for (let i = 0; i < n; i++) {
    const x0 = left + i * bw + (bw - group) / 2;
    let acc = 0;
    const last = c.stacked ? series.reduce((at, s, si) => ((s.values[i] ?? 0) > 0 ? si : at), -1) : -1;
    svg += "<g>";
    series.forEach((s, si) => {
      const v = s.values[i];
      if (v == null || (c.stacked && v <= 0)) return;
      if (!c.stacked) return void (svg += `<path d="${barPath(x0 + si * (bar + 2), bar, y(0), y(v), true)}" style="fill:${esc(s.color)}"/>`);
      const from = y(acc) - (acc > 0 ? 2 : 0); // 2px of surface between stacked segments
      acc += v;
      if (from - y(acc) >= 0.5) svg += `<path d="${barPath(x0, bar, from, y(acc), si === last)}" style="fill:${esc(s.color)}"/>`;
    });
    if (i % every === 0) svg += `<text class="lg-chart__tick" x="${left + (i + 0.5) * bw}" y="${top + ph + 18}" text-anchor="middle">${esc(cats[i])}</text>`;
    svg += "</g>";
  }
  svg += `<rect x="${left}" y="${top}" width="${pw}" height="${ph}" fill="transparent"/></svg>`;
  if (index !== null) svg += tooltip({ x: left + (index + 0.5) * bw, gap: group / 2 + 8, width, title: cats[index], rows: tipRows(c, index) });
  return { markup: svg, at: (x) => Math.floor((x - left) / bw) };
}
function lines(c, width, index) {
  const { cats, series, height } = c;
  const n = cats.length;
  let lo = Infinity;
  let hi = -Infinity;
  for (const s of series)
    for (const v of s.values) {
      if (v == null) continue;
      lo = Math.min(lo, v);
      hi = Math.max(hi, v);
    }
  if (!isFinite(lo)) lo = hi = 0;
  if (c.zeroBased !== false) {
    lo = Math.min(0, lo);
    hi = Math.max(0, hi);
  }
  const ticks = niceTicks(lo, hi === lo ? lo + 1 : hi, c.yTicks);
  const tickText = ticks.map(formatCompact);
  const left = Math.ceil(Math.max(...tickText.map(textWidth))) + 10;
  const right = Math.max(8, Math.ceil(textWidth(cats[n - 1] ?? "") / 2) + 2);
  const top = 8;
  const pw = Math.max(0, width - left - right);
  const ph = Math.max(0, height - top - 26);
  const y = scale(ticks[0], ticks[ticks.length - 1], top + ph, top);
  const xAt = c.xs ? scale(Math.min(...c.xs), Math.max(...c.xs), left, left + pw) : null;
  const px = (i) => (xAt ? xAt(c.xs[i]) : n < 2 ? left + pw / 2 : left + (i * pw) / (n - 1));
  const step = n > 1 ? pw / (n - 1) : pw;
  const every = Math.max(1, Math.ceil((Math.max(0, ...cats.map(textWidth)) + 16) / (step || 1)));
  const base = y(Math.max(ticks[0], Math.min(0, ticks[ticks.length - 1])));
  let svg = `<svg width="${width}" height="${height}" aria-hidden="true" focusable="false">` + axis(ticks, tickText, y, left, pw);
  cats.forEach((cat, i) => {
    if (i % every === 0 || (i === n - 1 && (n - 1) % every >= every / 2)) svg += `<text class="lg-chart__tick" x="${px(i)}" y="${top + ph + 18}" text-anchor="middle">${esc(cat)}</text>`;
  });
  if (index !== null) svg += `<line class="lg-chart__cursor" x1="${Math.round(px(index))}" x2="${Math.round(px(index))}" y1="${top}" y2="${top + ph}"/>`;
  for (const s of series) {
    let line = "";
    let fill = "";
    let run = [];
    // A missing value ends the line; it picks up again at the next value.
    const close = () => {
      if (run.length > 1) fill += `M${px(run[0]).toFixed(1)} ${base}${run.map((i) => `L${px(i).toFixed(1)} ${y(s.values[i]).toFixed(1)}`).join("")}L${px(run[run.length - 1]).toFixed(1)} ${base}Z`;
      run = [];
    };
    s.values.forEach((v, i) => {
      if (v == null) return close();
      line += `${run.length ? "L" : "M"}${px(i).toFixed(1)} ${y(v).toFixed(1)}`;
      run.push(i);
    });
    close();
    svg += "<g>";
    if (c.area) svg += `<path d="${fill}" style="fill:${esc(s.color)};opacity:0.12"/>`;
    svg += `<path class="lg-chart__line" d="${line}" style="stroke:${esc(s.color)}"/>`;
    s.values.forEach((v, i) => {
      const lone = v != null && s.values[i - 1] == null && s.values[i + 1] == null;
      if (v != null && (i === index || n <= 12 || lone)) svg += `<circle class="lg-chart__dot" cx="${px(i)}" cy="${y(v)}" r="${i === index ? 5 : 4}" style="fill:${esc(s.color)}"/>`;
    });
    svg += "</g>";
  }
  svg += `<rect x="0" y="${top}" width="${width}" height="${ph}" fill="transparent"/></svg>`;
  if (index !== null) svg += tooltip({ x: px(index), width, title: cats[index], rows: tipRows(c, index), shape: "line" });
  return {
    markup: svg,
    at(x) {
      let best = 0;
      for (let i = 1; i < n; i++) if (Math.abs(px(i) - x) < Math.abs(px(best) - x)) best = i;
      return best;
    },
  };
}

/* ---------- One chart: its size, and the position being read ---------- */

const charts = new WeakMap();
const statusOf = (plot) => $(':scope > [role="status"]', plot);
function draw(plot) {
  const st = charts.get(plot);
  $(":scope > svg", plot)?.remove();
  $(":scope > .lg-chart-tip", plot)?.remove();
  if (!(st.width > 0)) return;
  const out = (st.c.kind === "bar" ? bars : lines)(st.c, st.width, st.index);
  st.at = out.at;
  statusOf(plot).insertAdjacentHTML("beforebegin", out.markup);
}
function describe(c, i) {
  const many = c.series.length > 1;
  return `${c.cats[i]}: ${c.series.map((s) => `${many ? `${s.label} ` : ""}${textOf(s, i) ?? (c.kind === "bar" ? formatNumber(0) : L.noData)}`).join(", ")}`;
}
/** Moves the cursor to a position, or away with null. Keyboard moves are also announced. */
function setIndex(plot, to, speak) {
  const st = charts.get(plot);
  const next = to === null ? null : clamp(to, 0, st.c.cats.length - 1);
  if (speak && next !== null) statusOf(plot).textContent = describe(st.c, next);
  if (next === st.index) return;
  st.index = next;
  draw(plot);
  emit(plot, "cursor", { index: next });
}
setup(".lg-chart__plot", (plot) => {
  const source = $(':scope > script[type="application/json"]', plot);
  if (!source || charts.has(plot)) return;
  const st = { c: JSON.parse(source.textContent), index: null, width: 0, at: null };
  charts.set(plot, st);
  const count = st.c.cats.length;
  const measure = () => {
    if (plot.clientWidth === st.width) return;
    st.width = plot.clientWidth;
    draw(plot);
  };
  new ResizeObserver(measure).observe(plot);
  measure();
  const point = (e) => {
    const hit = e.target instanceof Element && e.target.matches("svg > rect:last-child") && e.target;
    if (hit) setIndex(plot, st.at(e.clientX - hit.ownerSVGElement.getBoundingClientRect().left));
  };
  plot.addEventListener("pointermove", point);
  plot.addEventListener("pointerdown", point);
  plot.addEventListener("pointerleave", () => setIndex(plot, null));
  plot.addEventListener("blur", () => setIndex(plot, null));
  plot.addEventListener("focus", () => st.index === null && plot.matches(":focus-visible") && setIndex(plot, 0, true));
  // One tab stop: the arrow keys step through the data and each value is announced.
  plot.addEventListener("keydown", (e) => {
    if (e.key === "ArrowRight") setIndex(plot, (st.index ?? -1) + 1, true);
    else if (e.key === "ArrowLeft") setIndex(plot, (st.index ?? count) - 1, true);
    else if (e.key === "Home") setIndex(plot, 0, true);
    else if (e.key === "End") setIndex(plot, count - 1, true);
    else if (e.key === "Escape" && st.index !== null) setIndex(plot, null);
    else return;
    e.preventDefault();
  });
});

/* ---------- The same numbers as a table ---------- */

on("click", "[data-lg-chart-table]", (e, btn) => {
  const figure = btn.closest(".lg-chart");
  const asTable = !has(figure, "as-table");
  attr(figure, "data-lg-as-table", asTable ? "" : null);
  btn.textContent = asTable ? L.viewAsChart : L.viewAsTable;
  const legend = $(":scope > .lg-chart__legend", figure);
  if (legend) legend.hidden = asTable;
  $(":scope > .lg-chart__body", figure).hidden = asTable;
  const table = $(":scope > .lg-sr-only > table, :scope > .lg-table-wrap > table", figure);
  const caption = $("caption", table);
  // The table is in the page once: hidden for screen readers only, or shown in the usual table frame.
  let holder;
  if (asTable) {
    holder = html(`<div class="lg-table-wrap" data-variant="bordered" role="region" aria-labelledby="${idOf(caption)}" tabindex="0" style="max-height:420px"></div>`);
    table.className = "lg-table";
    table.setAttribute("data-density", "compact");
    table.setAttribute("data-sticky", "true");
    caption.className = "lg-sr-only";
  } else {
    holder = html('<div class="lg-sr-only"></div>');
    for (const name of ["class", "data-density", "data-sticky"]) table.removeAttribute(name);
    caption.removeAttribute("class");
  }
  table.parentElement.replaceWith(holder);
  holder.appendChild(table);
  emit(figure, "toggle", { table: asTable });
});
