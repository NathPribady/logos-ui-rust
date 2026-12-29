// Resizable panes, sliders, trees and filter lists.
import { $, $$, D, L, attr, clamp, data, emit, escapeHtml, fill, flag, fold, formatNumber, has, html, num, on, setup, typeahead } from "./core.js";

/* ---------- Resizable panes ---------- */

const rootOf = (handle) => handle.closest(".lg-resizable");
const horizontal = (root) => root.getAttribute("data-orientation") !== "vertical";
const scrolls = (el) => el.scrollHeight > el.clientHeight + 1 || el.scrollWidth > el.clientWidth + 1;

function setSize(root, value) {
  const handle = $(':scope > [role="separator"]', root);
  const size = clamp(Math.round(value), Number(handle.getAttribute("aria-valuemin")), Number(handle.getAttribute("aria-valuemax")));
  if (String(size) === handle.getAttribute("aria-valuenow")) return;
  root.style.setProperty("--lg-resizable-size", `${size}%`);
  handle.setAttribute("aria-valuenow", size);
  emit(root, "resize", { size });
}
setup(".lg-resizable", (root) => {
  const handle = $(':scope > [role="separator"]', root);
  const panes = $$(":scope > .lg-resizable__pane", root);
  const limit = num(root, "stack-below", 640);
  // While the panes are stacked there is nothing to resize: the divider leaves the page.
  const mark = D.createComment("");
  const sync = () => {
    const stacked = horizontal(root) && root.clientWidth > 0 && root.clientWidth < limit;
    flag(root, "data-stacked", stacked);
    if (stacked && handle.isConnected) handle.replaceWith(mark);
    else if (!stacked && mark.isConnected) mark.replaceWith(handle);
    // A pane that scrolls becomes a tab stop, so its content can be scrolled from the keyboard.
    for (const pane of panes) attr(pane, "tabindex", !stacked && scrolls(pane) ? "0" : null);
  };
  new ResizeObserver(sync).observe(root);
  root.addEventListener("lg:resize", sync);
  sync();
});
// Where a press on a divider began, whether it became a drag, and which way the next press without a drag moves it.
const press = { x: 0, y: 0, moved: false };
const ways = new WeakMap();
on("pointerdown", ".lg-resizable__handle", (e, handle) => {
  e.preventDefault();
  handle.setPointerCapture(e.pointerId);
  handle.focus();
  Object.assign(press, { x: e.clientX, y: e.clientY, moved: false });
  flag(rootOf(handle), "data-dragging", true);
});
on("pointermove", ".lg-resizable__handle", (e, handle) => {
  const root = rootOf(handle);
  if (root.getAttribute("data-dragging") !== "true" || (!press.moved && Math.hypot(e.clientX - press.x, e.clientY - press.y) < 4)) return;
  press.moved = true;
  const r = root.getBoundingClientRect();
  setSize(root, horizontal(root) ? ((e.clientX - r.left) / r.width) * 100 : ((e.clientY - r.top) / r.height) * 100);
});
on("pointercancel", ".lg-resizable__handle", (e, handle) => flag(rootOf(handle), "data-dragging", false));
// A press without dragging moves the divider by 10%, and turns around at the limits (WCAG 2.5.7).
on("pointerup", ".lg-resizable__handle", (e, handle) => {
  const root = rootOf(handle);
  if (root.getAttribute("data-dragging") !== "true") return;
  flag(root, "data-dragging", false);
  if (press.moved) return;
  const now = Number(handle.getAttribute("aria-valuenow"));
  if (now >= Number(handle.getAttribute("aria-valuemax"))) ways.set(handle, -1);
  else if (now <= Number(handle.getAttribute("aria-valuemin"))) ways.set(handle, 1);
  setSize(root, now + (ways.get(handle) ?? 1) * 10);
});
on("keydown", ".lg-resizable__handle", (e, handle) => {
  const root = rootOf(handle);
  const now = Number(handle.getAttribute("aria-valuenow"));
  const step = e.shiftKey ? 10 : 2;
  const [less, more] = horizontal(root) ? ["ArrowLeft", "ArrowRight"] : ["ArrowUp", "ArrowDown"];
  if (e.key === less) setSize(root, now - step);
  else if (e.key === more) setSize(root, now + step);
  else if (e.key === "Home") setSize(root, Number(handle.getAttribute("aria-valuemin")));
  else if (e.key === "End") setSize(root, Number(handle.getAttribute("aria-valuemax")));
  else return;
  e.preventDefault();
});

/* ---------- Sliders ---------- */

/** Fills a value template: {value} is the plain number, {number} the number with the page's separators. */
const valueText = (owner, v) => {
  const template = data(owner, "format");
  return template === undefined ? String(v) : template.replace("{value}", String(v)).replace("{number}", formatNumber(v));
};
function syncSlider(input) {
  const [min, max, v] = [Number(input.min || 0), Number(input.max || 100), Number(input.value)];
  input.style.setProperty("--lg-slider-ratio", max > min ? (v - min) / (max - min) : 0);
  if (has(input, "format")) input.setAttribute("aria-valuetext", valueText(input, v));
  const output = input.parentElement.matches(".lg-slider-wrap") && $(".lg-slider__value", input.parentElement);
  if (output) output.textContent = valueText(input, v);
}
on("input", ".lg-slider", (e, input) => syncSlider(input));

/** Draws a range slider from its two inputs. */
function syncRange(root) {
  const [low, high] = $$(".lg-range__input", root);
  const [min, max, from, to] = [Number(low.min), Number(low.max), Number(low.value), Number(high.value)];
  const span = max - min || 1;
  root.style.setProperty("--lg-range-from", (from - min) / span);
  root.style.setProperty("--lg-range-to", (to - min) / span);
  low.setAttribute("aria-valuetext", valueText(root, from));
  high.setAttribute("aria-valuetext", valueText(root, to));
  // When both thumbs sit at the top end, the lower one must be the one on top or neither can move.
  flag(low, "data-top", from > min + span / 2);
  const shown = $$(".lg-range__values > span", root);
  if (shown.length) [shown[0].textContent, shown[1].textContent] = [valueText(root, from), valueText(root, to)];
  const bars = $$(".lg-range__bar", root);
  bars.forEach((bar, i) => {
    const mid = min + ((i + 0.5) / bars.length) * span;
    flag(bar, "data-in", mid >= from && mid <= to);
  });
}
/** Sets both values of a range slider, as `LogosUI.setRange(slider, from, to)` does. */
export function setRange(root, from, to) {
  const [low, high] = $$(".lg-range__input", root);
  low.value = from;
  high.value = to;
  syncRange(root);
  emit(root, "change", { value: [Number(low.value), Number(high.value)] });
}
on("input", ".lg-range__input", (e, input) => {
  const root = input.closest(".lg-range");
  const [low, high] = $$(".lg-range__input", root);
  const gap = num(root, "min-distance", 0);
  // The thumbs never cross: the one being moved stops at the other.
  if (input === low) low.value = clamp(Number(low.value), Number(low.min), Number(high.value) - gap);
  else high.value = clamp(Number(high.value), Number(low.value) + gap, Number(high.max));
  syncRange(root);
  emit(root, "change", { value: [Number(low.value), Number(high.value)] });
});

// A press on the track brings the nearer thumb there, so nobody has to drag (WCAG 2.5.7).
on("click", ".lg-range__track", (e, track) => {
  const [low, high] = $$(".lg-range__input", track);
  if (low.disabled || e.target.matches("input")) return;
  const box = track.getBoundingClientRect();
  const thumb = parseFloat(getComputedStyle(track).getPropertyValue("--_t")) || 20;
  const [min, max, from, to] = [Number(low.min), Number(low.max), Number(low.value), Number(high.value)];
  // The input itself rounds the value to its step.
  const probe = low.cloneNode();
  probe.value = min + clamp((e.clientX - box.left - thumb / 2) / (box.width - thumb), 0, 1) * (max - min);
  const at = Number(probe.value);
  const input = Math.abs(at - from) < Math.abs(at - to) || (from === to && at < from) ? low : high;
  input.focus();
  input.value = at;
  input.dispatchEvent(new Event("input", { bubbles: true }));
});

/* ---------- Tree ---------- */

const treeItems = (tree) => $$('[role="treeitem"]', tree);
const shownItems = (tree) => treeItems(tree).filter((li) => !li.closest("[hidden]"));
const isBranch = (li) => li.hasAttribute("aria-expanded");
const isOff = (li) => li.getAttribute("aria-disabled") === "true";
function stopAt(tree, li) {
  for (const other of treeItems(tree)) other.tabIndex = other === li ? 0 : -1;
}
function focusItem(tree, li) {
  if (!li) return;
  stopAt(tree, li);
  li.focus();
}
function toggleBranch(tree, li, to) {
  const open = to ?? li.getAttribute("aria-expanded") !== "true";
  li.setAttribute("aria-expanded", String(open));
  $(':scope > [role="group"]', li).hidden = !open;
  // A closing branch must not take the tab stop with it.
  if (!open && $('[tabindex="0"]', li)) stopAt(tree, li);
  emit(tree, "toggle", { id: li.dataset.id, open });
}
function chooseItem(tree, li) {
  if (isOff(li)) return;
  for (const other of treeItems(tree)) other.setAttribute("aria-selected", String(other === li));
  emit(tree, "select", { id: li.dataset.id });
}
on("click", ".lg-tree__row", (e, row) => {
  const li = row.parentElement;
  const tree = li.closest(".lg-tree");
  if (isOff(li)) return e.preventDefault();
  stopAt(tree, li);
  chooseItem(tree, li);
  if (isBranch(li) && row.tagName !== "A") toggleBranch(tree, li);
});
D.addEventListener("focusin", (e) => {
  if (e.target instanceof Element && e.target.matches(".lg-tree__item")) stopAt(e.target.closest(".lg-tree"), e.target);
});
on("keydown", ".lg-tree", (e, tree) => {
  const shown = shownItems(tree);
  const li = shown.find((item) => item.tabIndex === 0);
  if (!li || e.target !== li) return;
  const at = shown.indexOf(li);
  const open = li.getAttribute("aria-expanded") === "true";
  let handled = true;
  if (e.key === "ArrowDown") focusItem(tree, shown[at + 1]);
  else if (e.key === "ArrowUp") focusItem(tree, shown[at - 1]);
  else if (e.key === "Home") focusItem(tree, shown[0]);
  else if (e.key === "End") focusItem(tree, shown[shown.length - 1]);
  else if (e.key === "ArrowRight") {
    if (isBranch(li) && !open) toggleBranch(tree, li, true);
    else if (isBranch(li)) focusItem(tree, shown[at + 1]);
  } else if (e.key === "ArrowLeft") {
    if (isBranch(li) && open) toggleBranch(tree, li, false);
    else focusItem(tree, li.parentElement.closest(".lg-tree__item"));
  } else if (e.key === "Enter" || e.key === " ") {
    const row = $(":scope > .lg-tree__row", li);
    if (row.tagName === "A") row.click();
    else {
      chooseItem(tree, li);
      if (isBranch(li) && !isOff(li)) toggleBranch(tree, li);
    }
  } else {
    // Typing jumps to the next row that starts with the letters.
    const text = typeahead(e, tree);
    handled = !!text;
    const order = [...shown.slice(at + 1), ...shown.slice(0, at + 1)];
    if (text) focusItem(tree, order.find((item) => $(":scope > .lg-tree__row .lg-tree__label", item).textContent.toLowerCase().startsWith(text)));
  }
  if (handled) e.preventDefault();
});

/* ---------- Facets ---------- */

const optionsOf = (list) => $$(".lg-facet-list__options > li", list);
const chosen = (list) => $$("input:checked", list).map((input) => input.value);
/** Shows the options that match the search box, or the first few and the chosen ones. */
function drawFacet(list) {
  const query = fold(($(".lg-control__input", list)?.value ?? "").trim());
  const more = $("[data-lg-facet-more]", list);
  const all = !more || more.getAttribute("aria-expanded") === "true";
  const limit = num(list, "limit", Infinity);
  let shown = 0;
  optionsOf(list).forEach((li, i) => {
    const input = $("input", li);
    const on = input ? input.checked : $("a", li)?.getAttribute("aria-current") === "true";
    const show = query ? fold($(".lg-facet__label", li).textContent).includes(query) : all || i < limit || on;
    li.hidden = !show;
    shown += show;
  });
  const options = $(".lg-facet-list__options", list);
  let empty = $(":scope > .lg-facet__empty", list);
  if (!shown && !empty) options.before(html(`<p class="lg-facet__empty" role="status">${escapeHtml(L.noResults)}</p>`));
  else if (shown) empty?.remove();
  options.hidden = !shown;
  if (more) more.hidden = !!query;
}
on("input", ".lg-facet-list .lg-control__input", (e, input) => drawFacet(input.closest(".lg-facet-list")));
on("click", "[data-lg-facet-more]", (e, btn) => {
  const open = btn.getAttribute("aria-expanded") !== "true";
  if (!has(btn, "more")) btn.setAttribute("data-lg-more", btn.textContent);
  btn.setAttribute("aria-expanded", String(open));
  btn.textContent = data(btn, open ? "less" : "more");
  drawFacet(btn.closest(".lg-facet-list"));
});
// A single-choice filter can be switched off again by pressing the chosen option.
const picked = new WeakMap();
setup(".lg-facet-list", (list) => picked.set(list, $('input[type="radio"]:checked', list)));
on("click", '.lg-facet-list input[type="radio"]', (e, input) => {
  const list = input.closest(".lg-facet-list");
  if (picked.get(list) !== input) return;
  input.checked = false;
  picked.set(list, null);
  input.dispatchEvent(new Event("change", { bubbles: true }));
});
on("change", ".lg-facet-list", (e, list) => {
  if (e.target.matches(".lg-control__input")) return;
  if (e.target.type === "radio" && e.target.checked) picked.set(list, e.target);
  emit(list, "change", { value: chosen(list) });
});

const narrowed = (range) => {
  const [low, high] = $$(".lg-range__input", range);
  return Number(low.value) > Number(low.min) || Number(high.value) < Number(high.max);
};
/** Keeps a group's count and its "Clear" button in step with the filters inside it. */
function syncFacet(group) {
  const content = $(":scope > .lg-facet__content", group);
  const n = $$("input:checked", content).length + $$(".lg-range", content).filter(narrowed).length;
  let badge = $(".lg-facet__active", group);
  if (n && !badge) $(".lg-facet__title", group).after((badge = html('<span class="lg-facet__active"></span>')));
  if (n) badge.innerHTML = `${n}<span class="lg-sr-only"> ${escapeHtml(fill(L.selectedCount, { n }))}</span>`;
  else badge?.remove();
  if (!has(group, "clearable")) return;
  const clear = $(":scope > [data-lg-facet-clear]", content);
  if (n && !clear) content.appendChild(html(`<button type="button" class="lg-btn" data-variant="link" data-size="sm" data-lg-facet-clear>${escapeHtml(L.clear)}</button>`));
  else if (!n) clear?.remove();
}
for (const type of ["input", "change"]) on(type, ".lg-facet", (e, group) => syncFacet(group));
on("click", "[data-lg-facet-clear]", (e, btn) => {
  const group = btn.closest(".lg-facet");
  for (const input of $$(".lg-facet__content input:checked", group)) {
    input.checked = false;
    input.dispatchEvent(new Event("change", { bubbles: true }));
  }
  for (const range of $$(".lg-facet__content .lg-range", group).filter(narrowed)) setRange(range, Number($("input", range).min), Number($("input", range).max));
  syncFacet(group);
  emit(group, "clear", null);
  $(":scope > summary", group).focus();
});
