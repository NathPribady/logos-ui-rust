// Maps on a touch screen: taps on markers, big enough controls, and gestures that leave one finger to scroll the page.
export const sizes = ["phone", "tablet"];

export default async (page, t) => {
  await t.visit("map");
  const map = t.demo("markers").locator(".lg-map");
  await page.waitForSelector(".lg-map__marker");
  await map.scrollIntoViewIfNeeded();
  await page.evaluate(() => window.scrollBy(0, -80));
  const view = () => page.evaluate(async () => (await LogosUI.map(document.querySelector(".lg-map"))).getView());
  const touch = await page.context().newCDPSession(page);
  const fingers = (type, points) => touch.send("Input.dispatchTouchEvent", { type, touchPoints: points.map(([x, y], id) => ({ x: Math.round(x), y: Math.round(y), id })) });
  /** Moves one or two fingers from their start points by (dx, dy) each, in steps. */
  const drag = async (starts, moves) => {
    await fingers("touchStart", starts);
    for (let step = 1; step <= 6; step++) await fingers("touchMove", starts.map(([x, y], i) => [x + (moves[i][0] * step) / 6, y + (moves[i][1] * step) / 6]));
    await fingers("touchEnd", []);
    await page.waitForTimeout(350);
  };

  // A marker that has no neighbour under the same finger.
  const marker = map.getByRole("button", { name: "Jayapura" });
  await marker.tap();
  await page.waitForTimeout(400);
  const popup = map.getByRole("dialog", { name: "Jayapura" });
  t.ok(await popup.isVisible(), "a tap on a marker opens its popup");
  const [frame, bubble] = [await map.boundingBox(), await popup.boundingBox()];
  t.ok(bubble.x >= frame.x && bubble.x + bubble.width <= frame.x + frame.width + 1, "the popup is brought inside the map");
  const controls = await map.locator(".lg-map__controls").boundingBox();
  t.ok(bubble.x + bubble.width <= controls.x || bubble.y >= controls.y + controls.height, "and clear of the zoom buttons");
  await popup.locator(".lg-map__popup-close").tap();
  t.eq(await map.locator(".lg-map__popup").count(), 0, "its close button closes it");

  for (const button of await map.locator(".lg-map__controls button").all()) {
    const box = await button.boundingBox();
    t.ok(box.width >= 44 && box.height >= 44, `“${await button.getAttribute("aria-label")}” is a 44 pixel target (${Math.round(box.width)} by ${Math.round(box.height)})`);
  }
  const before = await view();
  await map.locator('.lg-map__controls button[aria-label="Zoom in"]').tap();
  await page.waitForTimeout(450);
  t.ok((await view()).zoom > before.zoom, "the zoom button zooms");
  await map.locator('.lg-map__controls button[aria-label="Reset view"]').tap();
  await page.waitForTimeout(600);

  // One finger belongs to the page: the map stays put and says how to move it.
  // Gestures, on a map with open ground: one that starts on a marker or a button belongs to that control.
  const plain = t.demo("lines").locator(".lg-map");
  await plain.scrollIntoViewIfNeeded();
  await page.evaluate(() => window.scrollBy(0, -80));
  await page.waitForTimeout(300);
  const viewOf = () => plain.evaluate(async (el) => (await LogosUI.map(el)).getView());
  const box = await plain.boundingBox();
  const [cx, cy] = [box.x + box.width * 0.3, box.y + box.height * 0.75];

  // One finger belongs to the page: the map stays put and says how to move it.
  const still = await viewOf();
  await drag([[cx, cy]], [[-60, 0]]);
  const after = await viewOf();
  t.ok(Math.abs(after.center[0] - still.center[0]) < 1e-6 && after.zoom === still.zoom, "one finger does not move the map");
  t.eq(await plain.locator(".lg-map__hint").getAttribute("data-visible"), "true", "and a hint says to use two fingers");
  t.ok(/two fingers/i.test(await plain.locator(".lg-map__hint").textContent()), "in words for touch screens");

  // Two fingers move it, and spreading them zooms.
  await drag([[cx - 30, cy], [cx + 30, cy]], [[-70, 0], [-70, 0]]);
  const panned = await viewOf();
  t.ok(Math.abs(panned.center[0] - still.center[0]) > 0.2, `two fingers move the map (${still.center[0].toFixed(2)} to ${panned.center[0].toFixed(2)})`);
  await drag([[cx - 20, cy], [cx + 20, cy]], [[-50, 0], [50, 0]]);
  const pinched = await viewOf();
  t.ok(pinched.zoom >= panned.zoom + 1, `spreading two fingers zooms in (${panned.zoom} to ${pinched.zoom})`);
  t.eq(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), true, "no sideways scroll");
};
