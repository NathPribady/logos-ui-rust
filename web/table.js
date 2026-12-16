// Data tables: sorting, search, pages and selection, done on the rows the server wrote. And the pagination redraw.
import { $, $$, D, L, W, attr, data, emit, escapeHtml as esc, fill, flag, fold, has, html, icon, num, on, setup, swapIcon } from "./core.js";

/* ---------- Pagination ---------- */

/** The page numbers to show, with null for a gap. */
function pageSlots(page, count, sib) {
  if (count <= sib * 2 + 5) return Array.from({ length: count }, (_, i) => i + 1);
  const left = Math.max(2, Math.min(page - sib, count - sib * 2 - 2));
  const right = Math.min(count - 1, Math.max(page + sib, sib * 2 + 3));
  const out = [1];
  if (left > 2) out.push(null);
  for (let p = left; p <= right; p++) out.push(p);
  if (right < count - 1) out.push(null);
  out.push(count);
  return out;
}
/** Redraws a pagination of buttons for another page, as `LogosUI.setPage(nav, page, pageCount)` does. */
export function setPage(nav, page, count = num(nav, "count", 1)) {
  const sib = num(nav, "siblings", 1);
  const kept = D.activeElement && nav.contains(D.activeElement) ? D.activeElement.getAttribute("aria-label") : null;
  const only = (set) => (set ? ` data-lg-only="${set}"` : "");
  const button = (target, content, label, { current, disabled, glyph } = {}) =>
    `<button type="button" class="lg-pagination__item" aria-label="${esc(label)}"${current ? ' aria-current="page"' : ""}${glyph ? ' data-icon="true"' : ""}${disabled ? " disabled" : ` data-lg-page="${target}"`}>${content}</button>`;
  const numbers = (slots, set) =>
    slots.map((p) => (p === null ? `<li class="lg-pagination__gap" aria-hidden="true"${only(set)}>…</li>` : `<li${only(set)}>${button(p, p, fill(L.page, { n: p }), { current: p === page })}</li>`)).join("");
  // Phones get fewer numbers: both sets are written and the stylesheet shows the one that fits.
  const [wide, narrow] = [pageSlots(page, count, sib), pageSlots(page, count, 0)];
  $("ul", nav).innerHTML =
    `<li>${button(page - 1, icon("chevronLeft"), L.previousPage, { disabled: page <= 1, glyph: true })}</li>` +
    (String(wide) === String(narrow) ? numbers(wide) : numbers(wide, "wide") + numbers(narrow, "narrow")) +
    `<li>${button(page + 1, icon("chevronRight"), L.nextPage, { disabled: page >= count, glyph: true })}</li>`;
  nav.setAttribute("data-lg-count", count);
  // Focus stays where it was: on the same arrow, or on the page now shown.
  if (kept !== null) ($$("button:not(:disabled)", nav).find((b) => b.getAttribute("aria-label") === kept && b.offsetParent) || $$('[aria-current="page"]', nav).find((b) => b.offsetParent))?.focus();
}

/* ---------- Data table ---------- */

const tables = new WeakMap();
const rootOf = (el) => el.closest(".lg-datatable");
const stateOf = (el) => tables.get(rootOf(el));
const rowBox = (tr) => $(".lg-datatable__check input", tr);
const picked = (st) => st.rows.filter((tr) => rowBox(tr)?.checked);
const idsOf = (rows) => rows.map((tr) => data(tr, "row"));

function start(root) {
  const table = $("table", root);
  const body = table.tBodies[0];
  const rows = $$(":scope > tr[data-lg-row]", body);
  const sorted = $$("thead th[data-lg-key]", table).find((th) => /^(a|de)scending$/.test(th.getAttribute("aria-sort")));
  // The rows arrive in the order of the first sort; this is the order of the data itself.
  const original = [...rows].sort((a, b) => num(a, "i", 0) - num(b, "i", 0));
  tables.set(root, {
    manual: data(root, "table") === "manual",
    table,
    body,
    rows: has(rows[0] || root, "i") ? original : rows,
    empty: $(":scope > tr:not([data-lg-row])", body),
    sort: sorted ? { key: data(sorted, "key"), direction: sorted.getAttribute("aria-sort") } : null,
    query: $(".lg-datatable__search input", root)?.value ?? "",
    page: num(root, "page", 1),
    size: has(root, "page-size") ? num(root, "page-size") : null,
    filters: new Map(),
    shown: rows.filter((tr) => !tr.hidden),
  });
  if (tables.get(root).query.trim()) draw(root);
}
setup(".lg-datatable[data-lg-table]", start);

/** Sorts, filters and pages the rows, then updates everything that reports the result. */
function draw(root) {
  const st = tables.get(root);
  if (st.manual) return;
  const cols = $$("thead th[data-lg-key]", st.table).map((th) => ({ th, at: th.cellIndex, key: data(th, "key"), number: data(th, "sort") === "number", search: !has(th, "nosearch") }));
  const raw = (tr, col) => (has(tr.cells[col.at], "v") ? data(tr.cells[col.at], "v") : tr.cells[col.at].textContent.trim());
  const query = fold(st.query.trim());
  const list = st.rows.filter((tr) => {
    for (const [key, value] of st.filters) {
      const col = cols.find((c) => c.key === key);
      if (value !== "" && col && raw(tr, col) !== value) return false;
    }
    return !query || cols.some((c) => c.search && fold(tr.cells[c.at].textContent).includes(query));
  });
  const col = st.sort && cols.find((c) => c.key === st.sort.key);
  if (col) {
    const collator = new Intl.Collator(L.tag, { numeric: true, sensitivity: "base" });
    const dir = st.sort.direction === "ascending" ? 1 : -1;
    list.sort((a, b) => {
      const [x, y] = [raw(a, col), raw(b, col)];
      // Empty values go last, either way.
      if (x === "") return y === "" ? 0 : 1;
      if (y === "") return -1;
      return (col.number ? Number(x) - Number(y) : collator.compare(x, y)) * dir;
    });
  }
  const total = list.length;
  const pages = st.size ? Math.max(1, Math.ceil(total / st.size)) : 1;
  st.page = Math.min(st.page, pages);
  const from = st.size ? (st.page - 1) * st.size : 0;
  st.shown = st.size ? list.slice(from, from + st.size) : list;
  st.body.append(...list);
  const visible = new Set(st.shown);
  for (const tr of st.rows) tr.hidden = !visible.has(tr);
  if (st.empty) st.empty.hidden = total > 0;
  for (const c of cols) {
    if (!c.th.hasAttribute("aria-sort")) continue;
    const direction = c === col ? st.sort.direction : "none";
    c.th.setAttribute("aria-sort", direction);
    swapIcon(c.th, direction === "ascending" ? "arrowUp" : direction === "descending" ? "arrowDown" : "arrowUpDown", 14);
  }
  const by = $(".lg-datatable__sort select", root);
  if (by) by.value = st.sort ? `${st.sort.key}:${st.sort.direction}` : "";
  $(".lg-datatable__status", root).textContent = total ? fill(L.rangeOf, { from: from + 1, to: st.size ? Math.min(from + st.size, total) : total, total }) : L.noResults;
  let nav = $(".lg-datatable__footer > .lg-pagination", root);
  if (st.size && pages > 1) {
    if (!nav) $(".lg-datatable__footer", root).appendChild((nav = html(`<nav aria-label="${esc(L.pagination)}" class="lg-pagination"><ul></ul></nav>`)));
    setPage(nav, st.page, pages);
  } else nav?.remove();
  mark(root);
}
/** Keeps the rows, the "select all" box and the bar of bulk actions in step with the ticked boxes. */
function mark(root) {
  const st = tables.get(root);
  const all = $("thead .lg-datatable__check input", st.table);
  if (!all) return;
  for (const tr of st.rows) {
    const on = rowBox(tr).checked;
    tr.setAttribute("aria-selected", String(on));
    flag(tr, "data-selected", on);
  }
  const here = st.shown.filter((tr) => rowBox(tr).checked).length;
  all.checked = st.shown.length > 0 && here === st.shown.length;
  all.indeterminate = here > 0 && here < st.shown.length;
  all.disabled = !st.shown.length;
  const count = picked(st).length;
  const bar = $(".lg-datatable__bulk", root);
  bar.hidden = !count;
  bar.firstElementChild.textContent = fill(L.rowsSelected, { n: count, total: st.manual ? num(root, "total", st.rows.length) : st.rows.length });
  const toolbar = bar.parentElement;
  if (has(toolbar, "kept")) toolbar.hidden = !count;
}
const firstPage = (root) => {
  tables.get(root).page = 1;
  draw(root);
};
on("input", ".lg-datatable__search input", (e, input) => {
  const st = stateOf(input);
  if (!st) return;
  // A server that searches is told what was typed; it may also read the field from a form.
  if (st.manual) return void emit(rootOf(input), "query", { query: input.value });
  st.query = input.value;
  firstPage(rootOf(input));
});
// A control in the toolbar can narrow the rows to one value of a column.
on("change", ".lg-datatable__toolbar [data-lg-filter]", (e, control) => {
  const st = stateOf(control);
  if (!st || st.manual) return;
  st.filters.set(data(control, "filter"), control.value);
  firstPage(rootOf(control));
});
function sortBy(root, key, direction) {
  const st = tables.get(root);
  emit(root, "sort", { key, direction });
  if (st.manual) return;
  st.sort = direction === "none" ? null : { key, direction };
  firstPage(root);
}
on("click", ".lg-datatable button.lg-table__sort", (e, btn) => {
  const st = stateOf(btn);
  const key = data(btn.closest("th"), "key");
  const now = st.sort?.key === key ? st.sort.direction : "none";
  // A third press returns to the order of the data.
  sortBy(rootOf(btn), key, now === "none" ? "ascending" : now === "ascending" ? "descending" : "none");
});
// A stacked table on a narrow screen is sorted from a select instead of its header row.
on("change", ".lg-datatable__sort select", (e, select) => {
  const option = select.selectedOptions[0];
  if (has(option, "href")) return void W.location.assign(data(option, "href"));
  const at = select.value.lastIndexOf(":");
  if (at < 0) sortBy(rootOf(select), stateOf(select).sort?.key ?? null, "none");
  else sortBy(rootOf(select), select.value.slice(0, at), select.value.slice(at + 1));
});
on("lg:page", ".lg-datatable__footer > .lg-pagination", (e, nav) => {
  const st = stateOf(nav);
  if (!st || st.manual) return;
  st.page = e.detail.page;
  draw(rootOf(nav));
});
on("change", ".lg-datatable__size select", (e, select) => {
  const st = stateOf(select);
  emit(rootOf(select), "size", { size: Number(select.value) });
  if (st.manual) return;
  st.size = Number(select.value);
  firstPage(rootOf(select));
});
on("change", ".lg-datatable__check input", (e, box) => {
  const root = rootOf(box);
  const st = tables.get(root);
  if (box.closest("thead")) for (const tr of st.shown) rowBox(tr).checked = box.checked;
  mark(root);
  emit(root, "select", { ids: idsOf(picked(st)) });
});
// A button among the bulk actions reports itself with the rows it applies to.
on("click", ".lg-datatable__bulk button", (e, btn) => emit(rootOf(btn), "action", { ids: idsOf(picked(stateOf(btn))), action: btn.value || btn.textContent.trim() }));
