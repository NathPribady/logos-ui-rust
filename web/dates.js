// Calendars and date fields.
import { $, $$, D, L, W, attr, closeLayer, data, emit, escapeHtml as esc, fill, flag, has, html, icon, idOf, num, on, openLayer, setup, trapFocus } from "./core.js";

/* ---------- Dates: plain calendar days, held in UTC so that no clock change can shift them ---------- */

const make = (y, m, d) => new Date(Date.UTC(y, m, d));
const valid = (y, m, d) => {
  const date = make(y, m - 1, d);
  return date.getUTCFullYear() === y && date.getUTCMonth() === m - 1 && date.getUTCDate() === d ? date : null;
};
const iso = (d) => (d ? d.toISOString().slice(0, 10) : "");
const parse = (text) => {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text || "");
  return m ? valid(+m[1], +m[2], +m[3]) : null;
};
/** The date where the visitor is. */
const now = () => {
  const n = new Date();
  return make(n.getFullYear(), n.getMonth(), n.getDate());
};
const addDays = (d, n) => make(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate() + n);
const addMonths = (d, n) => {
  const days = make(d.getUTCFullYear(), d.getUTCMonth() + n + 1, 0).getUTCDate();
  return make(d.getUTCFullYear(), d.getUTCMonth() + n, Math.min(d.getUTCDate(), days));
};
const startOfMonth = (d) => make(d.getUTCFullYear(), d.getUTCMonth(), 1);
const same = (a, b) => !!a && !!b && a.getTime() === b.getTime();
const sameMonth = (a, b) => a.getUTCFullYear() === b.getUTCFullYear() && a.getUTCMonth() === b.getUTCMonth();
const clampDate = (d, min, max) => (min && d < min ? min : max && d > max ? max : d);
const pad = (n, width = 2) => String(n).padStart(width, "0");
const written = (pattern, d) => fill(pattern, { weekday: L.weekdays[d.getUTCDay()], day: d.getUTCDate(), month: L.months[d.getUTCMonth()], month_short: L.monthsShort[d.getUTCMonth()], year: d.getUTCFullYear() });
/** Short numeric date in the page's own order, e.g. 08/12/2026. */
const formatInput = (d) => (d ? L.dateOrder.map((p) => ({ d: pad(d.getUTCDate()), m: pad(d.getUTCMonth() + 1), y: pad(d.getUTCFullYear(), 4) })[p]).join(L.dateSeparator) : "");
/** Reads what a person typed: the page's numeric order, or YYYY-MM-DD. */
function parseInput(text) {
  const t = text.trim();
  if (parse(t)) return parse(t);
  const nums = t.split(/[^0-9]+/).filter(Boolean).map(Number);
  if (nums.length !== 3) return null;
  const v = {};
  L.dateOrder.forEach((p, i) => (v[p] = nums[i]));
  if (v.y < 100) v.y += v.y < 50 ? 2000 : 1900;
  return valid(v.y, v.m, v.d);
}
const list = (el, name) => (data(el, name) || "").split(" ").filter(Boolean);
/** The limits a calendar or date field was written with. */
const limits = (el) => ({ min: parse(data(el, "min")), max: parse(data(el, "max")), off: new Set(list(el, "off")), offDays: new Set(list(el, "off-days").map(Number)) });
const allowed = (o, d) => !(o.min && d < o.min) && !(o.max && d > o.max) && !o.off.has(iso(d)) && !o.offDays.has(d.getUTCDay());
const OPTIONS = ["min", "max", "off", "off-days", "week-start", "caption", "from-year", "to-year"];
const passOn = (from) => OPTIONS.map((name) => (has(from, name) ? ` data-lg-${name}="${esc(data(from, name))}"` : "")).join("");

/** The hidden fields written after a calendar or date field, which carry its value in a form. */
function carriers(owner) {
  const found = [];
  for (let el = owner.nextElementSibling; el && !el.matches(".lg-control, .lg-cal, .lg-field"); el = el.nextElementSibling) if (el.matches('input[type="hidden"]')) found.push(el);
  return found;
}
const carry = (owner, dates) => carriers(owner).forEach((field, i) => i < dates.length && (field.value = iso(dates[i])));

/* ---------- The month view ---------- */

const cals = new WeakMap();
const narrow = W.matchMedia("(max-width: 639px)");
const upTo = (n) => Array.from({ length: n }, (_, i) => i);
const monthsShown = (st) => (narrow.matches ? 1 : st.wide);
const inView = (st, d) => upTo(monthsShown(st)).some((i) => sameMonth(addMonths(st.shown, i), d));
const anchorOf = (st) => clampDate((st.range ? st.from : st.value) || st.today, st.min, st.max);

function dayState(st, d) {
  if (!st.range) return same(d, st.value) ? "selected" : null;
  const end = st.to || (st.from ? st.preview : null);
  if (!st.from) return null;
  const [lo, hi] = end && end < st.from ? [end, st.from] : [st.from, end];
  if (!hi || same(lo, hi)) return same(d, lo) ? "selected" : null;
  return same(d, lo) ? "start" : same(d, hi) ? "end" : d > lo && d < hi ? "middle" : null;
}
/** Writes the frame: navigation, one caption and one empty grid per month. */
function frame(root, st, count) {
  const id = idOf(root);
  const weekday = (i) => (st.weekStart + i) % 7;
  const head = `<thead><tr>${upTo(7)
    .map((i) => `<th scope="col" abbr="${esc(L.weekdays[weekday(i)])}">${esc(L.weekdaysShort[weekday(i)])}</th>`)
    .join("")}</tr></thead>`;
  const nav = (label, name) => `<button type="button" class="lg-cal__navbtn" aria-label="${esc(label)}">${icon(name, 18)}</button>`;
  root.innerHTML = `<div class="lg-cal__nav">${nav(L.previousMonth, "chevronLeft")}${nav(L.nextMonth, "chevronRight")}</div><div class="lg-cal__months">${upTo(count)
    .map((mi) => {
      const caption =
        st.dropdown && mi === 0
          ? `<span id="${id}-m${mi}" class="lg-sr-only" aria-live="polite"></span><select class="lg-cal__select" aria-label="${esc(L.month)}">${L.months.map((name, i) => `<option value="${i}">${esc(name)}</option>`).join("")}</select><select class="lg-cal__select" aria-label="${esc(L.year)}"></select>`
          : `<span id="${id}-m${mi}" class="lg-cal__title" aria-live="polite"></span>`;
      return `<div class="lg-cal__month"><div class="lg-cal__caption">${caption}</div><table role="grid" aria-labelledby="${id}-m${mi}" class="lg-cal__grid">${head}<tbody></tbody></table></div>`;
    })
    .join("")}</div>`;
}
/** Draws the months on screen. */
function paint(root) {
  const st = cals.get(root);
  const count = monthsShown(st);
  if ($$(".lg-cal__month", root).length !== count) frame(root, st, count);
  root.setAttribute("data-months", count);
  const [prev, next] = $$(".lg-cal__navbtn", root);
  prev.disabled = !!st.min && st.shown <= startOfMonth(st.min);
  next.disabled = !!st.max && addMonths(st.shown, count - 1) >= startOfMonth(st.max);
  $$(".lg-cal__month", root).forEach((el, mi) => {
    const month = addMonths(st.shown, mi);
    const title = written(L.monthYear, month);
    const caption = $(".lg-cal__caption > span", el);
    if (caption.textContent !== title) caption.textContent = title;
    const [months, years] = $$("select", el);
    if (months) {
      const year = month.getUTCFullYear();
      const from = Math.min(st.fromYear ?? st.min?.getUTCFullYear() ?? st.today.getUTCFullYear() - 100, year);
      const to = Math.max(st.toYear ?? st.max?.getUTCFullYear() ?? st.today.getUTCFullYear() + 10, year, from);
      if (years.options.length !== to - from + 1 || Number(years.options[0].value) !== from) years.innerHTML = upTo(to - from + 1).map((i) => `<option value="${from + i}">${from + i}</option>`).join("");
      months.value = month.getUTCMonth();
      years.value = year;
    }
    const lead = (month.getUTCDay() - st.weekStart + 7) % 7;
    const days = make(month.getUTCFullYear(), month.getUTCMonth() + 1, 0).getUTCDate();
    let rows = "";
    for (let i = 0; i < Math.ceil((lead + days) / 7) * 7; i++) {
      const day = addDays(month, i - lead);
      const outside = !sameMonth(day, month);
      const today = same(day, st.today);
      if (i % 7 === 0) rows += "<tr>";
      rows +=
        outside && count > 1
          ? '<td role="gridcell" aria-hidden="true"></td>'
          : `<td role="gridcell"><button type="button" class="lg-cal__day" tabindex="-1" data-date="${iso(day)}"${outside ? ' data-outside=""' : ""}${today ? ' data-today="true" aria-current="date"' : ""} aria-label="${esc(written(L.dateLong, day))}"${allowed(st, day) ? "" : ' aria-disabled="true"'}>${day.getUTCDate()}</button></td>`;
      if (i % 7 === 6) rows += "</tr>";
    }
    $("tbody", el).innerHTML = rows;
  });
  mark(root);
}
/** Updates what is chosen and which day is the tab stop, without replacing any day. */
function mark(root) {
  const st = cals.get(root);
  const anchor = anchorOf(st);
  const stop = iso(inView(st, st.focused) ? st.focused : inView(st, anchor) ? anchor : st.shown);
  for (const btn of $$(".lg-cal__day", root)) {
    const state = dayState(st, parse(btn.dataset.date));
    attr(btn.parentElement, "aria-selected", state ? "true" : null);
    attr(btn.parentElement, "data-range", state);
    btn.tabIndex = !btn.hasAttribute("data-outside") && btn.dataset.date === stop ? 0 : -1;
  }
}
function start(root) {
  if (cals.has(root)) return;
  const range = data(root, "cal") === "range";
  const [a, b] = (data(root, "value") || "").split("/");
  const st = {
    ...limits(root),
    range,
    value: range ? null : parse(a),
    from: range ? parse(a) : null,
    to: range ? parse(b) : null,
    preview: null,
    weekStart: num(root, "week-start", L.weekStart),
    dropdown: data(root, "caption", "dropdown") === "dropdown",
    fromYear: has(root, "from-year") ? num(root, "from-year") : null,
    toYear: has(root, "to-year") ? num(root, "to-year") : null,
    wide: num(root, "wide", 1),
    // The server wrote the page with its own date; from here on the visitor's date counts.
    today: now(),
  };
  st.focused = anchorOf(st);
  const written = $(".lg-cal__day:not([data-outside])", root);
  st.shown = startOfMonth((written && parse(written.dataset.date)) || st.focused);
  // Nothing chosen and the server's month is not the visitor's: follow the visitor.
  const server = parse(data(root, "today"));
  if (server && !same(server, st.today) && !st.value && !st.from && sameMonth(st.shown, clampDate(server, st.min, st.max))) st.shown = startOfMonth(st.focused);
  cals.set(root, st);
  paint(root);
}
setup(".lg-cal[data-lg-cal]", start);
narrow.addEventListener("change", () => $$(".lg-cal").forEach((root) => cals.has(root) && paint(root)));

const calOf = (el) => {
  const root = el.closest(".lg-cal");
  return cals.has(root) ? root : null;
};
const focusDay = (root) => $(`.lg-cal__day[data-date="${iso(cals.get(root).focused)}"]:not([data-outside])`, root)?.focus();
function show(root, month) {
  cals.get(root).shown = startOfMonth(month);
  paint(root);
  emit(root, "month", { month: iso(startOfMonth(month)) });
}
/** Moves to a day, turning the page if it is not on screen. */
function goTo(root, d, focus) {
  const st = cals.get(root);
  st.focused = clampDate(d, st.min, st.max);
  if (!inView(st, st.focused)) show(root, st.focused < st.shown ? st.focused : addMonths(st.focused, -(monthsShown(st) - 1)));
  else mark(root);
  if (focus) focusDay(root);
}
function pick(root, d) {
  const st = cals.get(root);
  if (!st.range) st.value = d;
  else if (!st.from || st.to) [st.from, st.to] = [d, null];
  else [st.from, st.to] = d < st.from ? [d, st.from] : [st.from, d];
  st.preview = null;
  mark(root);
  carry(root, st.range ? [st.from, st.to] : [st.value]);
  emit(root, "change", st.range ? { from: iso(st.from) || null, to: iso(st.to) || null } : { value: iso(st.value) || null });
}
function preview(root, d) {
  const st = cals.get(root);
  if (!st.range || !st.from || st.to || same(st.preview, d) || (!st.preview && !d)) return;
  st.preview = d;
  mark(root);
}
on("click", ".lg-cal__navbtn", (e, btn) => {
  const root = calOf(btn);
  if (root) show(root, addMonths(cals.get(root).shown, btn.previousElementSibling ? 1 : -1));
});
on("change", ".lg-cal__select", (e, select) => {
  const root = calOf(select);
  if (!root) return;
  const [months, years] = $$(".lg-cal__select", root);
  show(root, make(Number(years.value), Number(months.value), 1));
});
on("click", ".lg-cal__day", (e, btn) => {
  const root = calOf(btn);
  if (!root || btn.getAttribute("aria-disabled") === "true") return;
  const d = parse(btn.dataset.date);
  goTo(root, d, true);
  pick(root, d);
});
on("keydown", ".lg-cal__grid", (e, grid) => {
  const root = calOf(grid);
  const btn = e.target.closest("[data-date]");
  if (!root || !btn) return;
  const cur = parse(btn.dataset.date);
  const dow = (cur.getUTCDay() - cals.get(root).weekStart + 7) % 7;
  const moves = {
    ArrowLeft: () => addDays(cur, -1),
    ArrowRight: () => addDays(cur, 1),
    ArrowUp: () => addDays(cur, -7),
    ArrowDown: () => addDays(cur, 7),
    Home: () => addDays(cur, -dow),
    End: () => addDays(cur, 6 - dow),
    PageUp: () => addMonths(cur, e.shiftKey ? -12 : -1),
    PageDown: () => addMonths(cur, e.shiftKey ? 12 : 1),
  };
  if (!moves[e.key]) return;
  e.preventDefault();
  goTo(root, moves[e.key](), true);
});
D.addEventListener("focusin", (e) => {
  const btn = e.target instanceof Element && e.target.closest(".lg-cal__day");
  const root = btn && calOf(btn);
  if (!root) return;
  const st = cals.get(root);
  const d = parse(btn.dataset.date);
  if (!btn.hasAttribute("data-outside") && !same(st.focused, d)) {
    st.focused = d;
    mark(root);
  }
  preview(root, d);
});
on("mouseover", ".lg-cal__day", (e, btn) => calOf(btn) && preview(calOf(btn), parse(btn.dataset.date)));
on("mouseout", ".lg-cal__day", (e, btn) => calOf(btn) && preview(calOf(btn), null));

/* ---------- The popup shared by the date field and the range picker ---------- */

const footerButton = (hook, label, disabled) => `<button type="button" class="lg-btn" data-variant="ghost" data-size="sm" ${hook}${disabled ? " disabled" : ""}>${esc(label)}</button>`;
function popup(owner, button, label, cls, body) {
  const panel = html(`<div role="dialog" aria-label="${esc(label)}" tabindex="-1" class="lg-popover lg-datepicker__panel${cls}" data-lg-layer="dates">${body}</div>`);
  // The panel sits beside its field, after the hidden fields that carry the value, so it stays inside
  // the same form and the same dialog.
  (carriers(owner).pop() || owner).after(panel);
  panel.lgOwner = owner;
  let release;
  openLayer(panel, {
    anchor: owner,
    inside: [owner],
    position: { side: "bottom", align: "start", offset: 6 },
    onClose() {
      button.setAttribute("aria-expanded", "false");
      release?.();
      panel.remove();
    },
  });
  start($(".lg-cal", panel));
  button.setAttribute("aria-expanded", "true");
  release = trapFocus(panel, $('.lg-cal__day[tabindex="0"]', panel));
  return panel;
}
const panelOf = (owner) => $$(".lg-datepicker__panel").find((panel) => panel.lgOwner === owner);
const toggle = (owner, open) => (panelOf(owner) ? closeLayer(panelOf(owner)) : open(owner));

/* ---------- Date field ---------- */

const fieldOf = (el) => el.closest(".lg-datepicker");
const dateOf = (box) => parse(data(box, "value"));
function setInvalid(box, on) {
  const input = $(".lg-control__input", box);
  const was = box.getAttribute("data-invalid") === "true";
  flag(box, "data-invalid", on);
  attr(input, "aria-invalid", on ? "true" : null);
  // Reported through the browser's validity, so a Field can show it and a Form can hold back.
  input.setCustomValidity(on ? L.invalidDate : "");
  if (on) input.checkValidity();
  // Tells the field around it that the problem is gone.
  else if (was) input.dispatchEvent(new Event("input", { bubbles: true }));
}
// Editing a date that was refused takes the complaint away at once; it is checked again when the field is left.
D.addEventListener(
  "input",
  (e) => {
    const box = e.target instanceof Element && e.target.matches(".lg-datepicker > .lg-control__input") && fieldOf(e.target);
    if (!box || box.getAttribute("data-invalid") !== "true") return;
    e.target.setCustomValidity("");
    flag(box, "data-invalid", false);
    attr(e.target, "aria-invalid", null);
  },
  true,
);
function setDate(box, date) {
  const changed = !same(date, dateOf(box));
  attr(box, "data-lg-value", date ? iso(date) : null);
  $(".lg-control__input", box).value = formatInput(date);
  setInvalid(box, false);
  carry(box, [date]);
  if (changed) emit(box, "change", { value: iso(date) || null });
}
/** Takes what was typed: a date, nothing, or something that is not a date. */
function commit(box) {
  const text = $(".lg-control__input", box).value;
  if (!text.trim()) return setDate(box, null);
  const date = parseInput(text);
  if (date && allowed(limits(box), date)) setDate(box, date);
  else setInvalid(box, true);
}
function openField(box) {
  const date = dateOf(box);
  popup(
    box,
    $(".lg-control__btn", box),
    L.chooseDate,
    "",
    `<div class="lg-cal" data-lg-cal="single"${date ? ` data-lg-value="${iso(date)}"` : ""}${passOn(box)}></div><div class="lg-datepicker__footer">${footerButton("data-lg-date-today", L.today, !allowed(limits(box), now()))}${date ? footerButton("data-lg-date-clear", L.clear) : ""}</div>`,
  );
}
function choose(panel, date) {
  setDate(panel.lgOwner, date);
  closeLayer(panel);
}
on("click", ".lg-datepicker > .lg-control__btn", (e, btn) => toggle(fieldOf(btn), openField));
on("focusout", ".lg-datepicker > .lg-control__input", (e, input) => commit(fieldOf(input)));
on("keydown", ".lg-datepicker > .lg-control__input", (e, input) => {
  if (e.key === "Enter") commit(fieldOf(input));
  else if (e.key === "ArrowDown" && e.altKey) {
    e.preventDefault();
    if (!panelOf(fieldOf(input))) openField(fieldOf(input));
  }
});
on("click", "[data-lg-date-today]", (e, btn) => choose(btn.closest(".lg-datepicker__panel"), now()));
on("click", "[data-lg-date-clear]", (e, btn) => {
  const panel = btn.closest(".lg-datepicker__panel");
  if (panel.lgOwner.matches(".lg-daterange")) {
    // The range picker stays open: the calendar is ready for a new start.
    setRange(panel.lgOwner, null, null);
    const st = cals.get($(".lg-cal", panel));
    [st.from, st.to, st.preview] = [null, null, null];
    mark($(".lg-cal", panel));
    btn.parentElement.remove();
  } else choose(panel, null);
});

/* ---------- Date range picker ---------- */

const rangeOf = (trigger) => (data(trigger, "value") || "/").split("/").map(parse);
function setRange(trigger, from, to) {
  attr(trigger, "data-lg-value", from ? `${iso(from)}/${iso(to)}` : null);
  flag(trigger, "data-placeholder", !from);
  $(".lg-select-trigger__value", trigger).textContent = from ? `${written(L.dateMedium, from)} – ${to ? written(L.dateMedium, to) : "…"}` : data(trigger, "placeholder", L.chooseDateRange);
  carry(trigger, [from, to]);
  emit(trigger, "change", { from: iso(from) || null, to: iso(to) || null });
}
function openRange(trigger) {
  const [from, to] = rangeOf(trigger);
  const presets = JSON.parse(data(trigger, "presets", "[]"));
  const check = icon("check", 16).replace('stroke-width="2"', 'stroke-width="3"');
  const shortcuts = presets
    .map((p, i) => {
      const on = same(parse(p.from), from) && same(parse(p.to), to);
      return `<li><button type="button" class="lg-daterange__preset" aria-pressed="${on}" data-lg-preset="${i}"><span>${esc(p.label)}</span>${on ? check : ""}</button></li>`;
    })
    .join("");
  const caption = has(trigger, "caption") ? "" : ' data-lg-caption="label"';
  popup(
    trigger,
    trigger,
    L.chooseDateRange,
    " lg-daterange__panel",
    `${shortcuts ? `<ul class="lg-daterange__presets">${shortcuts}</ul>` : ""}<div><div class="lg-cal" data-lg-cal="range" data-lg-wide="2"${from ? ` data-lg-value="${iso(from)}/${iso(to)}"` : ""}${caption}${passOn(trigger)}></div>${from ? `<div class="lg-datepicker__footer">${footerButton("data-lg-date-clear", L.clear)}</div>` : ""}</div>`,
  );
}
on("click", ".lg-daterange", (e, trigger) => toggle(trigger, openRange));
on("click", "[data-lg-preset]", (e, btn) => {
  const panel = btn.closest(".lg-datepicker__panel");
  const preset = JSON.parse(data(panel.lgOwner, "presets"))[num(btn, "preset")];
  setRange(panel.lgOwner, parse(preset.from), parse(preset.to));
  closeLayer(panel);
});
// A choice in a popup's calendar belongs to the field that opened it.
D.addEventListener("lg:change", (e) => {
  const panel = e.target instanceof Element && e.target.matches(".lg-cal") && e.target.closest(".lg-datepicker__panel");
  if (!panel) return;
  e.stopPropagation();
  if (!panel.lgOwner.matches(".lg-daterange")) return choose(panel, parse(e.detail.value));
  const [from, to] = [parse(e.detail.from), parse(e.detail.to)];
  setRange(panel.lgOwner, from, to);
  if (to) return closeLayer(panel);
  if (!$(".lg-datepicker__footer", panel)) e.target.after(html(`<div class="lg-datepicker__footer">${footerButton("data-lg-date-clear", L.clear)}</div>`));
}, true);
