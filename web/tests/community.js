// The community features of the browser build, against a real community server that serves
// the page. Start one with a data folder you can throw away, for example
//   COMMUNITY_DATA_DIR=/tmp/community-test cargo web --community
// then:
//   node web/tests/community.js http://localhost:8080
// It creates accounts and shares a song there, and expects no transcription model and fresh
// data (the nickname is taken the second time). Needs the `playwright` package and its
// Chromium, and Node 22 (`node:sqlite`). Steps click at fixed places of a 1280 by 720
// window. With DESKTOP=1 it also links a desktop client (an ignored test, run with cargo)
// to the browser's account. Screenshots go to SHOTS (default: none).

const assert = require("node:assert/strict");
const { execFile } = require("node:child_process");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { promisify } = require("node:util");
const { DatabaseSync } = require("node:sqlite");
const { chromium } = require("playwright");

const url = process.argv[2] ?? "http://localhost:8080";
const ARGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"];
const SIZE = { width: 1280, height: 720 };
const ROOT = path.join(__dirname, "../..");
const SHOTS = process.env.SHOTS;

// Where things are on a 1280 by 720 window.
const SKIP_SETUP = [1195, 32];
const HOME = [73, 87];
const LIBRARY = [73, 124];
const CREATE = [73, 203];
const COMMUNITY = [73, 238];
const SETTINGS = [73, 684];
const SETTINGS_COMMUNITY = [315, 386];
const FIRST_CARD = [330, 240];
const SECOND_CARD = [535, 200];
const SONG_MENU = [1228, 155];
const MENU_SHARE = [1175, 195];
const NICKNAME = [700, 373];
const CREATE_ACCOUNT = [842, 443];
const SAVED_CODE = [863, 468];
const RIGHTS = [542, 437];
const SHARE = [889, 483];
const SEARCH = [840, 109];
const DOWNLOAD = [1127, 177];
const SONGS_TAB = [269, 109];
const MY_SPACE_TAB = [635, 109];
const ADD_TO_SPACE = [865, 176];
const FIRST_CHOICE = [740, 241];
const SPACE_LINK_DEVICE = [1022, 451];
const LINK_DEVICE = [510, 597];
const USE_CODE = [1101, 287];
const CODE_FIELD = [640, 266];
const GET_BACK = [640, 322];
const DONE = [584, 438];
const START_SONG = [1125, 155];
const BACK_TO_SONG = [1134, 167];
const REMOVE_DEVICE = [1112, 402];
const CONFIRM_REMOVE = [751, 425];
const TRANSCRIBE = [907, 354];
const RETRY = [740, 473];

/** Errors no run may have: script errors and what the security policy stopped. */
const errors = [];

async function open(browser, options = {}) {
  const context = await browser.newContext({ viewport: SIZE, acceptDownloads: true });
  const page = await context.newPage();
  await page.addInitScript(() => {
    document.addEventListener("securitypolicyviolation", (e) =>
      console.error(`Content Security Policy: ${e.violatedDirective} ${e.blockedURI}`),
    );
  });
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => {
    // The browser logs every refused or failed request itself: those are steps here.
    if (m.type() === "error" && !m.text().startsWith("Failed to load resource")) errors.push(m.text());
  });
  page.requests = [];
  page.on("request", (r) => page.requests.push(new URL(r.url()).pathname));
  await page.goto(options.url ?? url);
  await started(page);
  await press(page, SKIP_SETUP, 1500);
  return page;
}

const started = async (page) => {
  await page.waitForFunction(() => document.getElementById("screen").hidden, null, { timeout: 90_000 });
  await page.waitForTimeout(1000);
};

async function press(page, [x, y], wait = 900) {
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.waitForTimeout(80);
  await page.mouse.up();
  await page.waitForTimeout(wait);
}

async function type(page, text) {
  await page.keyboard.type(text, { delay: 30 });
  await page.waitForTimeout(600);
}

const shot = (page, name) => SHOTS && page.screenshot({ path: path.join(SHOTS, `community-${name}.png`) });

/** Runs `action` and answers the server's reply to the request it makes. */
async function reply(page, route, action) {
  const response = page.waitForResponse((r) => new URL(r.url()).pathname === route, { timeout: 15_000 });
  await action();
  return response;
}

/** The saved files: path to bytes. */
const saved = async (page) => {
  const files = await page.evaluate(
    () =>
      new Promise((resolve) => {
        const request = indexedDB.open("sonicthesia");
        request.onsuccess = () => {
          const files = [];
          const db = request.result;
          const cursor = db.transaction("files").objectStore("files").openCursor();
          cursor.onsuccess = () => {
            const at = cursor.result;
            if (!at) {
              db.close();
              resolve(files);
              return;
            }
            if (at.value.data) {
              let text = "";
              for (const byte of at.value.data) text += String.fromCharCode(byte);
              files.push([at.key, btoa(text)]);
            }
            at.continue();
          };
        };
      }),
  );
  return new Map(files.map(([name, data]) => [name, Buffer.from(data, "base64")]));
};

const downloaded = async (page) =>
  [...(await saved(page)).keys()].filter((name) => /\/community\/songs\/.*\.mid$/.test(name));

/** One number from the saved song library. */
async function count(page, sql) {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "community-db-"));
  const file = path.join(folder, "library.db");
  fs.writeFileSync(file, (await saved(page)).get("/sonicthesia/song_library.db"));
  const db = new DatabaseSync(file);
  const value = Object.values(db.prepare(sql).get())[0];
  db.close();
  fs.rmSync(folder, { recursive: true });
  return value;
}

async function until(what, check, timeout = 30_000) {
  const end = Date.now() + timeout;
  while (!(await check())) {
    if (Date.now() > end) throw new Error(`timed out: ${what}`);
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
}

const step = async (name, run) => {
  const from = Date.now();
  await run();
  console.log(`ok ${name} (${Date.now() - from} ms)`);
};

/** A short one-track song of quarter notes. */
function midiFile(notes) {
  const events = [];
  for (const note of notes) events.push(0, 0x90, note, 90, 0x83, 0x60, 0x80, note, 0);
  events.push(0, 0xff, 0x2f, 0);
  const length = Buffer.alloc(4);
  length.writeUInt32BE(events.length);
  const header = [...Buffer.from("MThd"), 0, 0, 0, 6, 0, 0, 0, 1, 1, 0xe0, ...Buffer.from("MTrk")];
  return Buffer.concat([Buffer.from(header), length, Buffer.from(events)]);
}

// Public-domain tunes.
const ODE = ["Ode to Joy.mid", midiFile([64, 64, 65, 67, 67, 65, 64, 62])];
const GREENSLEEVES = ["Greensleeves.mid", midiFile([57, 60, 62, 64, 65, 64])];

async function drop(page, [name, bytes]) {
  await press(page, HOME);
  await page.evaluate(
    ([name, bytes]) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([new Uint8Array(bytes)], name));
      for (const type of ["dragenter", "dragover", "drop"]) {
        const event = new DragEvent(type, { dataTransfer: transfer, bubbles: true, cancelable: true });
        document.getElementById("game").dispatchEvent(event);
      }
    },
    [name, [...bytes]],
  );
  await page.waitForTimeout(2000);
}

/** A link code for the account of `page`, which has no linked device yet. */
async function linkCode(page) {
  await press(page, COMMUNITY, 1500);
  await press(page, MY_SPACE_TAB, 2500);
  await press(page, SPACE_LINK_DEVICE, 2500);
  const response = await reply(page, "/v1/link/start", () => press(page, LINK_DEVICE, 2000));
  assert.equal(response.status(), 200);
  await shot(page, "link-code");
  return (await response.json()).code;
}

(async () => {
  const browser = await chromium.launch({ args: ARGS });
  let a;
  let b;

  await step("the page has its security headers and finds its server", async () => {
    const response = await fetch(url);
    const csp = response.headers.get("content-security-policy") ?? "";
    for (const part of ["default-src 'none'", "connect-src 'self'", "frame-ancestors 'none'"]) {
      assert.ok(csp.includes(part), csp);
    }
    assert.equal(response.headers.get("permissions-policy"), "midi=(self), microphone=(self)");
    a = await open(browser);
    assert.ok(a.requests.includes("/v1/info"));
  });

  await step("an account is made and a song shared", async () => {
    await drop(a, ODE);
    await press(a, LIBRARY, 1500);
    await press(a, FIRST_CARD, 1500);
    await press(a, SONG_MENU);
    await press(a, MENU_SHARE, 2000);
    await press(a, NICKNAME, 400);
    await type(a, "alice");
    const made = await reply(a, "/v1/accounts", () => press(a, CREATE_ACCOUNT, 2000));
    assert.equal(made.status(), 200, "is the data folder fresh?");
    await shot(a, "account");
    await press(a, SAVED_CODE, 2000);
    await press(a, RIGHTS, 600);
    await press(a, SHARE, 3000);
    await shot(a, "shared");
    const list = await (await fetch(new URL("/v1/songs", url))).json();
    assert.deepEqual(list.items.map((item) => item.title), ["Ode to Joy"]);
  });

  await step("another browser finds it and downloads it", async () => {
    b = await open(browser);
    await press(b, COMMUNITY, 2000);
    await press(b, SEARCH);
    await type(b, "ode");
    await b.waitForTimeout(2000);
    await shot(b, "search");
    await press(b, DOWNLOAD, 3000);
    await until("the song is saved", async () => (await downloaded(b)).length === 1);
  });

  await step("a private song goes to the personal space", async () => {
    await drop(a, GREENSLEEVES);
    await press(a, COMMUNITY, 1500);
    await press(a, MY_SPACE_TAB, 2000);
    await press(a, ADD_TO_SPACE, 1500);
    const added = await reply(a, "/v1/space/songs", () => press(a, FIRST_CHOICE, 2500));
    assert.equal(added.status(), 200);
    await shot(a, "my-space");
  });

  await step("a song is played", async () => {
    await press(a, LIBRARY, 1500);
    await press(a, SECOND_CARD, 1500);
    await press(a, START_SONG, 16_000);
    await shot(a, "score");
    await press(a, BACK_TO_SONG, 4000);
  });

  await step("the second browser joins with a link code and gets the song and progress", async () => {
    const code = await linkCode(a);
    await press(b, SETTINGS, 1500);
    await press(b, SETTINGS_COMMUNITY, 1500);
    await press(b, USE_CODE, 1500);
    await press(b, CODE_FIELD, 500);
    await type(b, code.replace("-", ""));
    await press(b, GET_BACK, 6000);
    await shot(b, "linked");
    await press(b, DONE, 2000);
    await until("the key is saved", async () => (await saved(b)).has("/sonicthesia/community_key"));
    await until("the song of the space arrives", async () => (await downloaded(b)).length === 2);
    await b.reload();
    await started(b);
    await until("the run arrives", async () => (await count(b, "SELECT COUNT(*) FROM runs")) === 1);
    assert.equal(await count(b, "SELECT COUNT(*) FROM high_scores"), 1);
    await press(b, COMMUNITY, 1500);
    await press(b, MY_SPACE_TAB, 2500);
    await shot(b, "my-space-second");
  });

  await step("the second browser is unlinked", async () => {
    await press(a, SETTINGS, 1500);
    await press(a, SETTINGS_COMMUNITY, 2500);
    await a.mouse.move(700, 500);
    await a.mouse.wheel(0, 250);
    await a.waitForTimeout(1000);
    await shot(a, "devices");
    await press(a, REMOVE_DEVICE, 1500);
    await press(a, CONFIRM_REMOVE, 3000);
    await b.reload();
    await started(b);
    await until("its key is gone", async () => !(await saved(b)).has("/sonicthesia/community_key"));
    assert.equal((await downloaded(b)).length, 2, "its songs stay");
    await shot(b, "removed");
  });

  await step("without a transcription model the page says so", async () => {
    await press(a, CREATE, 2500);
    const credits = await reply(a, "/v1/credits", () => press(a, TRANSCRIBE, 2500));
    assert.equal((await credits.json()).transcription_available, false);
    await shot(a, "transcription");
  });

  await step("out of reach of the server it says so, and recovers", async () => {
    await a.context().setOffline(true);
    await press(a, COMMUNITY, 1500);
    await press(a, SONGS_TAB, 3000);
    await shot(a, "offline");
    await a.context().setOffline(false);
    const list = await reply(a, "/v1/songs", () => press(a, RETRY, 3000));
    assert.equal(list.status(), 200);
    await shot(a, "back");
  });

  if (process.env.DESKTOP) {
    await step("a desktop client joins, both ways", async () => {
      // A reload, so that Settings opens at its top with this browser alone.
      await a.reload();
      await started(a);
      const code = await linkCode(a);
      await promisify(execFile)(
        "cargo",
        ["test", "-p", "neothesia", "a_desktop_joins_a_browsers_space", "--", "--ignored"],
        {
          cwd: ROOT,
          env: { ...process.env, COMMUNITY_URL: url, COMMUNITY_LINK_CODE: code },
          maxBuffer: 1 << 26,
        },
      );
      await a.reload();
      await started(a);
      await until("its experience arrives", async () => (await count(a, "SELECT COUNT(*) FROM xp_events")) > 0);
      await press(a, COMMUNITY, 1500);
      await press(a, MY_SPACE_TAB, 3000);
      await until("its song is listed", async () =>
        String((await saved(a)).get("/sonicthesia/community_space.json")).includes("Amazing Grace"),
      );
      await shot(a, "desktop-song");
    });
  }

  await step("a page in the clear from another computer has no community", async () => {
    // The same server under a name that is not this computer's: plain http, so not trusted.
    const other = new URL(url);
    other.hostname = "sonicthesia.test";
    const strict = await chromium.launch({
      args: [...ARGS, "--host-resolver-rules=MAP sonicthesia.test 127.0.0.1"],
    });
    const page = await open(strict, { url: other.href });
    await press(page, COMMUNITY, 2000);
    await shot(page, "not-https");
    assert.deepEqual(page.requests.filter((p) => p.startsWith("/v1/")), []);
    await strict.close();
  });

  await browser.close();
  assert.deepEqual(errors, [], "no errors on the console");
  console.log("all passed");
})().catch((error) => {
  console.error(error);
  if (errors.length) console.error(errors);
  process.exit(1);
});
