// Pattern: search results.
export default async (page, t) => {
  await t.visit("pattern-search");
  const demo = t.demo("searchpage");
  const wide = (await page.viewportSize()).width >= 900;
  const status = demo.locator('section [role="status"]');
  const visible = () => demo.locator("[data-docs-record]:visible");
  t.eq(await status.innerText(), "16 records", "all records at first");
  t.eq(await visible().count(), 4, "four results on a page");
  // search
  await demo.locator('form[role="search"] input').fill("harbour");
  await page.waitForTimeout(100);
  t.eq(await status.innerText(), "2 records", "the query filters");
  t.eq(await visible().first().locator("mark").first().innerText(), "Harbour", "the match is marked");
  t.ok(await demo.locator(".lg-pagination").isHidden(), "no pagination for one page");
  await demo.locator('form[role="search"] input').fill("zzzz");
  await page.waitForTimeout(100);
  t.eq(await demo.locator(".lg-empty__title").innerText(), "No records match “zzzz”", "empty state names the query");
  await demo.locator(".lg-empty .lg-btn").click();
  await page.waitForTimeout(100);
  t.eq(await status.innerText(), "16 records", "Start again clears the query");
  // filters
  const openFilters = async () => {
    if (wide) return demo.locator("aside");
    await demo.locator(".docs-narrow > .lg-btn").click();
    await page.waitForSelector(".lg-drawer:visible");
    return page.locator(".lg-drawer:visible");
  };
  const closeFilters = async () => {
    if (!wide) {
      await page.keyboard.press("Escape");
      await page.waitForTimeout(350);
    }
  };
  let panel = await openFilters();
  t.eq(await panel.locator(".lg-facet").count(), 3, wide ? "filters beside the results" : "filters inside the drawer");
  await panel.locator("label", { hasText: "Photograph" }).click();
  await page.waitForTimeout(100);
  t.eq(await status.innerText(), "3 records", "a type filters");
  t.eq(await panel.locator(".lg-facet").first().locator(".lg-facet__active").innerText().then((s) => s.trim().split("\n")[0].trim()[0]), "1", "the group counts its active filters");
  const jakarta = panel.locator(".lg-facet-list").nth(1).locator("li", { hasText: "Jakarta" }).locator(".lg-facet__count");
  t.eq(await jakarta.innerText(), "0", "place counts follow the type");
  const bookCount = panel.locator(".lg-facet-list").first().locator("li", { hasText: "Book" }).locator(".lg-facet__count");
  t.eq(await bookCount.innerText(), "3", "type counts ignore the type filter itself");
  await panel.locator("label", { hasText: "Surabaya" }).click();
  await page.waitForTimeout(100);
  await closeFilters();
  t.eq(await status.innerText(), "1 record", "type and place together; singular");
  t.eq(await demo.locator(".docs-chips .lg-chip").allInnerTexts().then((a) => a.map((s) => s.trim()).join("|")), "Photograph|Surabaya", "active filters are chips");
  if (!wide) t.eq(await demo.locator(".docs-narrow .lg-badge").innerText(), "2", "the Filters button counts them");
  await demo.locator('.docs-chips .lg-chip__remove[aria-label="Remove filter Surabaya"]').click();
  await page.waitForTimeout(100);
  t.eq(await status.innerText(), "3 records", "removing a chip removes the filter");
  panel = await openFilters();
  t.ok(!(await panel.locator("label", { hasText: "Surabaya" }).locator("input").isChecked()), "and unticks the option");
  await closeFilters();
  await demo.locator(".docs-chips > .lg-btn").click();
  await page.waitForTimeout(100);
  t.eq(await status.innerText(), "16 records", "Clear all");
  t.ok(await demo.locator(".docs-chips").isHidden(), "no chips left");
  // sort and pages
  await demo.locator("section select").selectOption("newest");
  await page.waitForTimeout(100);
  t.ok((await visible().first().innerText()).includes("1991"), "newest first");
  await demo.locator('.lg-pagination button[aria-label="Next page"]').click();
  await page.waitForTimeout(150);
  t.eq(await demo.locator('.lg-pagination [aria-current="page"]:visible').innerText(), "2", "page two");
  t.ok((await visible().first().innerText()).includes("1971"), "the next four results");
  await t.shot("search");
  t.eq(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), true, "no sideways scroll");
};
