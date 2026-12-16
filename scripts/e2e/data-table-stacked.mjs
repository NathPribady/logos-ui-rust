// The data table on a narrow screen: rows are cards, and sorting moves from the header row to a select.
export const sizes = ["small", "phone"];

export default async (page, t) => {
  await t.visit("data-table");
  const dt = t.demo("full").locator(".lg-datatable");
  const years = async () => (await dt.locator('tbody tr:visible td[data-label="Year"]').allTextContents()).map(Number);
  const titles = () => dt.locator("tbody tr:visible th[scope=row]").allTextContents();
  t.eq((await titles()).length, 5, "five rows, as cards");
  const [first, second] = await dt.locator("tbody tr:visible").evaluateAll((rows) => rows.slice(0, 2).map((r) => r.getBoundingClientRect().toJSON()));
  t.ok(second.top >= first.bottom && first.width > 200, "each row is a block of its own");
  t.eq(await dt.locator('tbody tr:visible td[data-label="Year"]').first().evaluate((td) => getComputedStyle(td, "::before").content), '"Year"', "each value carries its column's name");
  t.eq(await dt.locator("thead").evaluate((el) => getComputedStyle(el).visibility), "hidden", "the header row is out of the way, and out of the tab order");
  const sort = dt.locator(".lg-datatable__sort select");
  t.ok(await sort.isVisible(), "a Sort by control takes its place");
  t.eq(await dt.locator(".lg-datatable__sort span").innerText(), "Sort by", "with a visible label");
  t.eq(await sort.inputValue(), "year:ascending", "it shows the sort in effect");
  await sort.selectOption("year:descending");
  const down = await years();
  t.eq(down, [...down].sort((a, b) => b - a), "choosing an option sorts the rows");
  t.eq(await dt.locator(".lg-datatable__status").textContent(), "1–5 of 16", "from the first page");
  await sort.selectOption("title:ascending");
  const byTitle = await titles();
  t.eq(byTitle, [...byTitle].sort((a, b) => a.localeCompare(b, "en", { sensitivity: "base", numeric: true })), "by another column");
  await sort.selectOption("");
  t.eq((await titles())[0], "Minutes of the teachers' union congress", "Original order returns to the order of the data");
  await dt.locator(".lg-datatable__search input").fill("harbour");
  const found = await titles();
  t.ok(found.length > 0 && found.every((x) => /harbour/i.test(x)), `search still filters (${found.length})`);
  await dt.locator(".lg-datatable__search input").fill("");
  await dt.getByRole("button", { name: "Next page" }).click();
  t.eq(await dt.locator(".lg-datatable__status").textContent(), "6–10 of 16", "and paging still pages");
  t.eq(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), true, "no sideways scroll");
  await t.shot("datatable-stacked");
};
