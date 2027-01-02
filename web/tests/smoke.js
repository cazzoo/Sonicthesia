// Smoke test of the browser build. Serve it (`cargo web`), then:
//   node web/tests/smoke.js http://localhost:8080
// Needs the `playwright` package and its Chromium. It checks what does not depend on
// where things are drawn: loading, saving, the one-tab lock, the crash page and the
// messages of the page.

const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const url = process.argv[2] ?? "http://localhost:8080";
const ARGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"];
const SIZE = { width: 1280, height: 720 };
const SETTINGS = "/sonicthesia/settings.ron";

const errors = [];

async function open(context) {
  const page = await context.newPage();
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => { if (m.type() === "error") errors.push(m.text()); });
  await page.goto(url);
  return page;
}

const started = (page) =>
  page.waitForFunction(() => document.getElementById("screen").hidden, null, { timeout: 90_000 });

const says = (page, text) =>
  page.waitForFunction(
    (wanted) => document.getElementById("message").textContent.includes(wanted),
    text,
    { timeout: 90_000 },
  );

/** The saved files: path to contents as text. */
const saved = (page) =>
  page.evaluate(
    () =>
      new Promise((resolve, reject) => {
        const request = indexedDB.open("sonicthesia");
        request.onerror = () => reject(request.error);
        request.onsuccess = () => {
          const files = {};
          const db = request.result;
          const cursor = db.transaction("files").objectStore("files").openCursor();
          cursor.onsuccess = () => {
            const at = cursor.result;
            if (!at) {
              db.close();
              resolve(files);
              return;
            }
            files[at.key] = at.value.data ? new TextDecoder().decode(at.value.data) : "";
            at.continue();
          };
        };
      }),
  );

const drawing = (page) =>
  page.evaluate(
    () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true)))),
  );

async function click(page, x, y) {
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.waitForTimeout(80);
  await page.mouse.up();
}

async function step(name, body) {
  const start = Date.now();
  await body();
  console.log(`ok ${name} (${Date.now() - start} ms)`);
}

(async () => {
  const browser = await chromium.launch({ args: ARGS });
  const context = await browser.newContext({ viewport: SIZE });
  let page;
  let settings;

  await step("loads, draws and saves", async () => {
    page = await open(context);
    await started(page);
    await drawing(page);
    await page.waitForTimeout(1500);
    assert.ok((await saved(page))[SETTINGS], "the first settings were saved");
  });

  await step("a choice is kept over a reload", async () => {
    // "Skip setup", top right of the first screen.
    const first = (await saved(page))[SETTINGS];
    await click(page, 1195, 32);
    await page.waitForTimeout(1500);
    settings = (await saved(page))[SETTINGS];
    assert.notEqual(settings, first, "the choice changed the saved settings");
    await page.reload();
    await started(page);
    await page.waitForTimeout(1500);
    assert.equal((await saved(page))[SETTINGS], settings);
  });

  await step("a change is saved even if the page is left at once", async () => {
    const before = (await saved(page))[SETTINGS];
    await page.evaluate(() => indexedDB.databases());
    await page.evaluate(
      () =>
        new Promise((resolve) => {
          const request = indexedDB.open("sonicthesia");
          request.onsuccess = () => {
            const write = request.result.transaction("files", "readwrite");
            write.objectStore("files").delete("/sonicthesia/settings.ron");
            write.oncomplete = () => { request.result.close(); resolve(); };
          };
        }),
    );
    // The game holds the settings and writes them when it is closed.
    await page.reload();
    await started(page);
    await page.waitForTimeout(1500);
    assert.equal((await saved(page))[SETTINGS], before);
  });

  await step("one tab at a time", async () => {
    const second = await open(context);
    await says(second, "already open in another tab");
    await second.click("#action");
    await says(second, "already open in another tab");
    await page.close();
    await second.click("#action");
    await started(second);
    page = second;
  });

  await step("keeps running offline", async () => {
    await context.setOffline(true);
    await click(page, 640, 360);
    await page.waitForTimeout(1500);
    await drawing(page);
    assert.equal(await page.isVisible("#screen"), false);
    await context.setOffline(false);
  });

  await step("a panic shows the crash page and loses nothing saved", async () => {
    const before = await saved(page);
    const seen = errors.length;
    await page.evaluate(async () => {
      const boot = JSON.parse(document.getElementById("boot").textContent);
      const game = await import(new URL(boot.js, document.baseURI).href);
      game.panic_for_tests();
    });
    await says(page, "Your songs and progress are saved.");
    assert.match(await page.textContent("#details pre"), /asked for by the test/);
    errors.length = seen;
    await page.click("#action");
    await started(page);
    const after = await saved(page);
    assert.deepEqual(Object.keys(after), Object.keys(before));
    assert.equal(after[SETTINGS], before[SETTINGS]);
  });
  await context.close();

  await step("starts without storage and says nothing is kept", async () => {
    const context = await browser.newContext({ viewport: SIZE });
    await context.addInitScript(() => {
      indexedDB.open = () => { throw new DOMException("no", "SecurityError"); };
    });
    const seen = errors.length;
    const page = await open(context);
    await started(page);
    assert.match(await page.textContent("#banner"), /Nothing will be saved/);
    errors.length = seen;
    await context.close();
  });

  await step("unreadable data is left alone", async () => {
    const context = await browser.newContext({ viewport: SIZE });
    const page = await context.newPage();
    // A page of the same origin that does not start the game.
    await page.goto(new URL("favicon-none", url).href);
    await page.evaluate(
      () =>
        new Promise((resolve) => {
          const request = indexedDB.open("sonicthesia", 1);
          request.onupgradeneeded = () => request.result.createObjectStore("files");
          request.onsuccess = () => {
            const write = request.result.transaction("files", "readwrite");
            write.objectStore("files").put("not a file", "/sonicthesia/broken");
            write.oncomplete = () => { request.result.close(); resolve(); };
          };
        }),
    );
    await page.goto(url);
    await says(page, "Nothing was deleted");
    await page.click("#action");
    await started(page);
    await page.waitForTimeout(1000);
    assert.deepEqual(Object.keys(await saved(page)), ["/sonicthesia/broken"]);
    await context.close();
  });

  await step("data of a newer version is left alone", async () => {
    const context = await browser.newContext({ viewport: SIZE });
    const page = await context.newPage();
    await page.goto(new URL("favicon-none", url).href);
    await page.evaluate(
      () =>
        new Promise((resolve) => {
          const request = indexedDB.open("sonicthesia", 99);
          request.onsuccess = () => { request.result.close(); resolve(); };
        }),
    );
    await page.goto(url);
    await says(page, "saved by a newer version");
    await context.close();
  });

  await step("a full disk is reported and the game goes on", async () => {
    const context = await browser.newContext({ viewport: SIZE });
    await context.addInitScript(() => {
      IDBObjectStore.prototype.put = () => { throw new DOMException("full", "QuotaExceededError"); };
    });
    const page = await open(context);
    const logged = [];
    page.on("console", (m) => logged.push(m.text()));
    await started(page);
    await page.waitForTimeout(3000);
    assert.ok(logged.some((line) => line.includes("QuotaExceededError")), "the failure was logged");
    await drawing(page);
    assert.equal(await page.isVisible("#screen"), false);
    await context.close();
  });

  await step("says when WebGL 2 is missing", async () => {
    const context = await browser.newContext({ viewport: SIZE });
    await context.addInitScript(() => {
      const get = HTMLCanvasElement.prototype.getContext;
      HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
        return kind === "webgl2" ? null : get.call(this, kind, ...rest);
      };
    });
    const page = await open(context);
    await says(page, "needs WebGL 2");
    await context.close();
  });

  await browser.close();
  assert.deepEqual(errors, [], "no errors on the console");
  console.log("all passed");
})().catch((error) => {
  console.error(error);
  if (errors.length) console.error(errors);
  process.exit(1);
});
