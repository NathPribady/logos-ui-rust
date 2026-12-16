// The working examples that filter the sample archive. A real site would answer each change with a new page from
// the server; this site is static files, so the browser does the filtering over the list the page came with.

const RECORDS = JSON.parse(document.querySelector("[data-docs-records]").textContent);
const [FIRST, LAST] = [1950, 1994];
const fold = (text) => text.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();
const esc = (text) => String(text).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const count = (n, one = "record", many = "records") => `${n} ${n === 1 ? one : many}`;
const all = (root, selector) => [...root.querySelectorAll(selector)];

/** Marks each word of the query in a text, as the Highlight component does on the server. */
function mark(el, text, query) {
  const terms = query.split(/\s+/).filter(Boolean).map((term) => term.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"));
  if (!terms.length) return void (el.textContent = text);
  const parts = text.split(new RegExp(`(${terms.join("|")})`, "gi"));
  el.innerHTML = parts.map((part, i) => (i % 2 ? `<mark class="lg-mark">${esc(part)}</mark>` : esc(part))).join("");
}

/** Unticks every option of a facet list and tells the list once. */
function untick(list, value) {
  const inputs = all(list, "input:checked").filter((input) => value === undefined || input.value === value);
  for (const input of inputs) input.checked = false;
  inputs[0]?.dispatchEvent(new Event("change", { bubbles: true }));
}

/* ---------- Search results ---------- */

for (const root of document.querySelectorAll("[data-docs-search-page]")) {
  const PAGE = 4;
  const one = (selector) => root.querySelector(selector);
  const form = one('form[role="search"]');
  const input = one('form[role="search"] input');
  const [typeList, placeList] = all(root, ".lg-facet-list");
  const range = one(".lg-range");
  const sort = one("section select");
  const status = one('section [role="status"]');
  const chips = one(".docs-chips");
  const empty = one("section .lg-empty");
  const nav = one("section .lg-pagination");
  const badge = one(".docs-narrow .lg-badge");
  const rows = new Map(all(root, "[data-docs-record]").map((li) => [li.dataset.docsRecord, li]));
  const list = rows.values().next().value.parentElement;
  const state = { query: "", types: [], places: [], range: [FIRST, LAST], sort: "relevance", page: 1 };

  // A count ignores the facet's own selection, so it says what choosing the option would add.
  const matches = (r, skip) => {
    const q = fold(state.query.trim());
    return (
      (skip === "type" || !state.types.length || state.types.includes(r.type)) &&
      (skip === "place" || !state.places.length || state.places.includes(r.place)) &&
      r.year >= state.range[0] &&
      r.year <= state.range[1] &&
      (!q || fold(`${r.title} ${r.excerpt} ${r.place}`).includes(q))
    );
  };

  function draw() {
    const found = RECORDS.filter((r) => matches(r)).sort((a, b) => (state.sort === "oldest" ? a.year - b.year : state.sort === "newest" ? b.year - a.year : 0));
    const pages = Math.max(1, Math.ceil(found.length / PAGE));
    state.page = Math.min(state.page, pages);
    const shown = found.slice((state.page - 1) * PAGE, state.page * PAGE);
    list.replaceChildren(
      ...shown.map((r) => {
        const li = rows.get(r.id);
        li.hidden = false;
        mark(li.querySelector('[data-docs-mark="title"]'), r.title, state.query);
        mark(li.querySelector('[data-docs-mark="excerpt"]'), r.excerpt, state.query);
        return li;
      }),
    );
    list.hidden = !found.length;
    empty.hidden = !!found.length;
    empty.querySelector(".lg-empty__title").textContent = state.query.trim() ? `No records match “${state.query.trim()}”` : "No records match these filters";
    status.textContent = count(found.length);
    nav.hidden = found.length <= PAGE;
    if (!nav.hidden) LogosUI.setPage(nav, state.page, pages);
    for (const [facet, key, skip] of [
      [typeList, "type", "type"],
      [placeList, "place", "place"],
    ])
      for (const option of all(facet, ".lg-facet-list__options > li")) option.querySelector(".lg-facet__count").textContent = RECORDS.filter((r) => r[key] === option.querySelector("input").value && matches(r, skip)).length;
    // Active filters, each as a chip that removes it.
    const narrowed = state.range[0] !== FIRST || state.range[1] !== LAST;
    const active = state.types.length + state.places.length + (narrowed ? 1 : 0);
    for (const chip of all(chips, ".lg-chip")) chip.remove();
    const template = chips.querySelector("template");
    for (const [facet, value] of [...state.types.map((t) => ["type", t]), ...state.places.map((p) => ["place", p])]) {
      const chip = template.content.firstElementChild.cloneNode(true);
      chip.dataset.docsFacet = facet;
      chip.dataset.docsValue = value;
      chip.querySelector(".lg-chip__label").textContent = value;
      chip.querySelector(".lg-chip__remove").setAttribute("aria-label", `Remove filter ${value}`);
      template.before(chip);
    }
    chips.hidden = !active;
    badge.hidden = !active;
    badge.textContent = active;
  }
  const update = (change) => {
    Object.assign(state, change, { page: change.page ?? 1 });
    draw();
  };
  function reset() {
    untick(typeList);
    untick(placeList);
    LogosUI.setRange(range, FIRST, LAST);
  }

  form.addEventListener("submit", (e) => e.preventDefault());
  input.addEventListener("input", () => update({ query: input.value }));
  sort.addEventListener("change", () => update({ sort: sort.value }));
  typeList.addEventListener("lg:change", (e) => update({ types: e.detail.value }));
  placeList.addEventListener("lg:change", (e) => update({ places: e.detail.value }));
  range.addEventListener("lg:change", (e) => update({ range: e.detail.value }));
  nav.addEventListener("lg:page", (e) => update({ page: e.detail.page }));
  // The chip is removed by the library; the option it stands for is unticked here.
  chips.addEventListener("lg:remove", (e) => {
    e.preventDefault();
    untick(e.target.dataset.docsFacet === "type" ? typeList : placeList, e.target.dataset.docsValue);
    (chips.hidden ? input : chips.querySelector(".lg-chip__remove, .lg-btn")).focus();
  });
  chips.querySelector(":scope > .lg-btn").addEventListener("click", () => {
    reset();
    input.focus();
  });
  empty.querySelector(".lg-btn").addEventListener("click", () => {
    reset();
    input.value = "";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    input.focus();
  });

  // Below 900 pixels the filters live in the drawer behind the Filters button.
  const filters = all(root, "aside > *");
  const wide = matchMedia("(min-width: 900px)");
  const place = () => (wide.matches ? one("aside") : one("[data-docs-filters]")).append(...filters);
  wide.addEventListener("change", place);
  place();
}

/** The records of each place, in the order the places first appear. */
function byPlace(records) {
  const places = new Map();
  for (const r of records) places.set(r.place, [...(places.get(r.place) ?? []), r]);
  return [...places];
}

/* ---------- Map explorer ---------- */

for (const root of document.querySelectorAll("[data-docs-map-explorer]")) {
  const LIMIT = 6;
  const COLORS = { Text: "var(--lg-chart-1)", Image: "var(--lg-chart-2)", Sound: "var(--lg-chart-4)" };
  const kindOf = (r) => (r.type === "Photograph" ? "Image" : r.type === "Recording" ? "Sound" : "Text");
  const one = (selector) => root.querySelector(selector);
  const mapEl = one(".lg-map");
  const map = LogosUI.map(mapEl);
  const slider = one('input[type="range"]');
  const play = one("[data-docs-play]");
  const icons = { play: play.innerHTML, pause: one("template").innerHTML };
  const bars = one(".lg-barlist");
  const row = bars.firstElementChild.cloneNode(true);
  const more = bars.nextElementSibling;
  const state = { year: Number(slider.value), kind: "all" };
  let timer = 0;

  function draw() {
    const shown = RECORDS.filter((r) => r.year <= state.year && (state.kind === "all" || kindOf(r) === state.kind));
    const places = byPlace(shown);
    mapEl.setAttribute("aria-label", `Sample records up to ${state.year}`);
    map.then((api) =>
      api?.setMarkers(
        places.map(([name, list]) => ({
          position: list[0].position,
          label: `${name}: ${count(list.length)}`,
          variant: "dot",
          color: COLORS[kindOf(list[0])],
          popup: list.map((r) => `<div>${esc(`${r.year}: ${r.title}`)}</div>`).join(""),
        })),
      ),
    );
    one(".lg-stat__value").textContent = shown.length;
    one(".lg-stat__label").textContent = `Records up to ${state.year}`;
    one(".lg-stat__desc").textContent = `In ${count(places.length, "place", "places")}`;
    // The same numbers as a ranking, longest bar first.
    const ranked = places.map(([name, list]) => [name, list.length]).sort((a, b) => b[1] - a[1]);
    const top = Math.max(1, ...ranked.map(([, n]) => n));
    const open = more.getAttribute("aria-expanded") === "true";
    bars.replaceChildren(
      ...ranked.map(([name, n], i) => {
        const li = row.cloneNode(true);
        li.querySelector(".lg-barlist__label").textContent = name;
        li.querySelector(".lg-barlist__value").textContent = n;
        li.querySelector(".lg-barlist__bar").style.width = `${(n / top) * 100}%`;
        li.toggleAttribute("data-lg-kept", i >= LIMIT);
        li.hidden = i >= LIMIT && !open;
        return li;
      }),
    );
    more.hidden = ranked.length <= LIMIT;
    const label = (more.dataset.lgMore ?? more.textContent).replace(/\d+/, ranked.length);
    if (more.dataset.lgMore) more.dataset.lgMore = label;
    if (!open) more.textContent = label;
  }
  function setYear(year) {
    state.year = year;
    slider.value = year;
    // The slider's own script shows the new value.
    slider.dispatchEvent(new Event("input", { bubbles: true }));
  }
  function stop() {
    clearInterval(timer);
    timer = 0;
    play.innerHTML = icons.play;
    play.setAttribute("aria-label", "Play through the years");
  }
  // Play steps through the years; it stops at the last one and can be paused at any time.
  play.addEventListener("click", () => {
    if (timer) return stop();
    if (state.year >= LAST) setYear(FIRST);
    play.innerHTML = icons.pause;
    play.setAttribute("aria-label", "Pause");
    timer = setInterval(() => (state.year >= LAST ? stop() : setYear(state.year + 1)), 220);
  });
  slider.addEventListener("input", (e) => {
    // Moving the slider by hand takes over from the animation.
    if (e.isTrusted) stop();
    state.year = Number(slider.value);
    draw();
  });
  one(".lg-seg").addEventListener("lg:change", (e) => {
    state.kind = e.detail.value;
    draw();
  });
}

/* ---------- The explorer on the overview ---------- */

for (const root of document.querySelectorAll(".explorer")) {
  const one = (selector) => root.querySelector(selector);
  const input = one(".explorer__bar input");
  const types = one(".explorer__bar .lg-seg");
  const range = one(".lg-range");
  const map = LogosUI.map(one(".lg-map"));
  const status = one(".explorer__count");
  const empty = one(".lg-empty");
  const list = one(".explorer__results");
  const rows = new Map(all(root, "[data-docs-record]").map((li) => [li.dataset.docsRecord, li]));
  const state = { query: "", types: [], range: [FIRST, LAST], place: null };

  function draw() {
    const q = fold(state.query.trim());
    const found = RECORDS.filter((r) => (!state.types.length || state.types.includes(r.type)) && r.year >= state.range[0] && r.year <= state.range[1] && (!q || fold(`${r.title} ${r.place} ${r.creator}`).includes(q)));
    const focused = document.activeElement?.closest?.("[data-docs-record]")?.dataset.docsRecord;
    list.replaceChildren(
      ...found.map((r) => {
        const li = rows.get(r.id);
        mark(li.querySelector('[data-docs-mark="title"]'), r.title, state.query);
        li.dataset.current = String(r.place === state.place);
        li.querySelector(".lg-btn").setAttribute("aria-pressed", String(r.place === state.place));
        return li;
      }),
    );
    // Rebuilding the list must not take the keyboard away from the button that was pressed.
    if (focused) rows.get(focused).querySelector(".lg-btn").focus({ preventScroll: true });
    list.hidden = !found.length;
    empty.hidden = !!found.length;
    status.textContent = `${found.length} of ${RECORDS.length} records`;
    map.then((api) =>
      api?.setMarkers(
        byPlace(found).map(([name, records]) => ({
          position: records[0].position,
          label: `${name}: ${count(records.length)}`,
          selected: name === state.place,
          popup: records.map((r) => `<div>${esc(`${r.title}, ${r.year}`)}</div>`).join(""),
        })),
      ),
    );
  }
  const update = (change) => {
    Object.assign(state, change);
    draw();
  };

  input.addEventListener("input", () => update({ query: input.value }));
  types.addEventListener("lg:change", (e) => update({ types: e.detail.value }));
  range.addEventListener("lg:change", (e) => update({ range: e.detail.value }));
  // The pin beside a record shows its place on the map; pressing it again lets go.
  list.addEventListener("click", (e) => {
    const pin = e.target.closest(".lg-btn");
    if (!pin) return;
    const record = RECORDS.find((r) => r.id === pin.closest("[data-docs-record]").dataset.docsRecord);
    const place = record.place === state.place ? null : record.place;
    update({ place });
    if (place) map.then((api) => api?.flyTo({ center: record.position, zoom: 6 }));
  });
  empty.querySelector(".lg-btn").addEventListener("click", () => {
    for (const on of all(types, '[aria-pressed="true"]')) on.click();
    LogosUI.setRange(range, FIRST, LAST);
    input.value = "";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    input.focus();
  });
}
