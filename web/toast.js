// Toasts: brief messages that do not interrupt.
import { $, D, L, data, emit, escapeHtml, html, icon, num, on, setup } from "./core.js";

/** The messages waiting or showing, oldest first: { id, opts, el?, timer? }. */
let list = [];

function toaster() {
  let box = $(".lg-toaster");
  if (!box) {
    box = html(`<div class="lg-toaster" data-position="bottom-right" data-lg-live role="region" aria-label="${escapeHtml(L.notifications)}"></div>`);
    D.body.appendChild(box);
  }
  return box;
}
/** Keeps the toasts above dialogs and other layers, which open in the browser's top layer. */
function raise(box) {
  if (!box.showPopover) return;
  box.setAttribute("popover", "manual");
  try {
    box.hidePopover();
  } catch {
    /* was not showing */
  }
  box.showPopover();
}
D.addEventListener(
  "toggle",
  (e) => {
    const box = $(".lg-toaster");
    if (box && e.target !== box && e.newState === "open" && box.children.length) raise(box);
  },
  true,
);

const text = (el, content) => (content instanceof Node ? el.replaceChildren(content) : (el.textContent = content ?? ""));
const normalize = (o) => (typeof o === "string" || o instanceof Node ? { title: o } : o);
const durationOf = (o) => o.duration ?? (o.action ? 10000 : 5000);

function build(item) {
  const o = item.opts;
  const el = html(
    `<div role="${o.variant === "danger" ? "alert" : "status"}" class="lg-toast"${o.variant && o.variant !== "default" ? ` data-variant="${escapeHtml(o.variant)}"` : ""}><div class="lg-toast__body"><p class="lg-toast__title"></p></div><button type="button" class="lg-btn lg-toast__close" data-variant="ghost" data-size="icon-sm" aria-label="${escapeHtml(L.dismiss)}">${icon("x")}</button></div>`,
  );
  const body = el.firstElementChild;
  text(body.firstElementChild, o.title);
  if (o.description) {
    const p = html('<p class="lg-toast__desc"></p>');
    text(p, o.description);
    body.appendChild(p);
  }
  if (o.action) {
    const btn = html('<button type="button" class="lg-btn lg-toast__action" data-variant="link" data-size="sm"></button>');
    text(btn, o.action.label);
    btn.addEventListener("click", () => o.action.onClick?.());
    body.appendChild(btn);
  }
  return el;
}
function arm(item) {
  clearTimeout(item.timer);
  const ms = durationOf(item.opts);
  if (ms && !item.paused) item.timer = setTimeout(() => dismiss(item.id), ms);
}
/** Shows as many as the toaster allows at once; older ones are shown first and the rest wait their turn. */
function sync() {
  const box = toaster();
  const max = num(box, "max", 4);
  list.forEach((item, i) => {
    if (i >= max || item.el) return;
    item.el = build(item);
    item.el.lgToast = item;
    box.appendChild(item.el);
    arm(item);
  });
  if (list.length) raise(box);
}

/** Shows a message. `opts` is the text, or `{ title, description?, variant?, duration?, action? }`. */
export function show(id, opts) {
  list.push({ id, opts: normalize(opts) });
  sync();
}
/** Replaces a message that is showing or waiting, and restarts its timer. */
export function update(id, opts) {
  const item = list.find((t) => t.id === id);
  if (!item) return;
  item.opts = normalize(opts);
  if (item.el) {
    const el = build(item);
    el.lgToast = item;
    item.el.replaceWith(el);
    item.el = el;
    arm(item);
  }
}
/** Removes one message, or all of them when no id is given. */
export function dismiss(id) {
  for (const item of list) {
    if (id !== undefined && item.id !== id) continue;
    clearTimeout(item.timer);
    item.el?.remove();
  }
  list = id === undefined ? [] : list.filter((t) => t.id !== id);
  sync();
}

// Messages the server wrote into the page (after a redirect, say) behave the same.
let adopted = 0;
setup(".lg-toaster > .lg-toast", (el) => {
  if (el.lgToast) return;
  const item = { id: `s${++adopted}`, el, opts: { duration: data(el, "duration") === undefined ? undefined : num(el, "duration", 5000), action: $(".lg-toast__action", el) ? {} : undefined } };
  el.lgToast = item;
  list.push(item);
  arm(item);
  raise(el.parentElement);
});

const itemOf = (target) => target.closest(".lg-toast")?.lgToast;
on("click", ".lg-toast__close", (e, btn) => itemOf(btn) && dismiss(itemOf(btn).id));
on("click", ".lg-toast__action", (e, btn) => {
  const item = itemOf(btn);
  if (!item) return;
  emit(item.el, "action", null);
  // A link is followed first; the message goes either way.
  setTimeout(() => dismiss(item.id));
});
on("keydown", ".lg-toast", (e, el) => e.key === "Escape" && itemOf(el) && dismiss(itemOf(el).id));
// The timer pauses while a message is hovered or focused, so there is time to read and act (WCAG 2.2.1).
for (const [type, paused] of [["mouseover", true], ["mouseout", false], ["focusin", true], ["focusout", false]]) {
  D.addEventListener(type, (e) => {
    const el = e.target instanceof Element && e.target.closest(".lg-toast");
    const item = el && el.lgToast;
    if (!item || (e.relatedTarget instanceof Node && el.contains(e.relatedTarget))) return;
    item.paused = paused;
    arm(item);
  });
}
