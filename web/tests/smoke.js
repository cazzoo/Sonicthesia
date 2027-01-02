// Smoke test of the browser build. Serve it (`cargo web`, or `cargo web --community`: both
// are checked, with the server's headers), then:
//   node web/tests/smoke.js http://localhost:8080
// Needs the `playwright` package and its Chromium, and the repository around it (it reads
// two sound banks). It checks loading, saving, the one-tab lock, the crash page, the
// messages of the page, adding and removing files, sound and MIDI. Web MIDI is a stand-in and the sound is heard
// through an analyser that only the test adds. Some steps click at fixed places of a
// 1280 by 720 window. Screenshots of what it saw go to SHOTS (default: none).

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { chromium } = require("playwright");

const url = process.argv[2] ?? "http://localhost:8080";
const ARGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"];
const SIZE = { width: 1280, height: 720 };
const SETTINGS = "/sonicthesia/settings.ron";

const errors = [];
/** Whether the page is served by a community server (set at the start). */
let community = false;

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

const ROOT = path.join(__dirname, "../..");
const SHOTS = process.env.SHOTS;
const shot = (page, name) => SHOTS && page.screenshot({ path: path.join(SHOTS, `${name}.png`) });

// Where things are on a 1280 by 720 window.
const SKIP_SETUP = [1195, 32];
const FREE_PLAY = [1200, 52];
const FREE_PLAY_KEY = [640, 690];
const CLOSE_FREE_PLAY = [1237, 42];
const SETTINGS_ITEM = [73, 684];
const DEVICES = [305, 200];
const PIANO_SOUND = [318, 312];
const HOME_ITEM = [73, 87];
const FIRST_LESSON = [415, 656];
const START_PLAYING = [1163, 677];
const FIRST_INSTRUMENT = [1000, 231];
const ADD_SONGS = [739, 298];
const LIBRARY_ITEM = [73, 124];
const SECOND_CARD = [535, 200];
const START_SONG = [1125, 155];
const SONG_MENU = [1228, 155];
const MENU_REMOVE = [1150, 195];
// With a community server the menu has "Share to Community" above it.
const MENU_REMOVE_WITH_COMMUNITY = [1150, 224];
const CONFIRM_REMOVE = [752, 425];
const LIGHT_PLUGINS = [1123, 526];
const OPEN_PLUGIN = [810, 484];
const SHARE_PLUGIN = [1106, 421];
const SAVE_PLUGIN = [890, 303];
const SAVE_PLUGIN_WITH_COMMUNITY = [890, 355];
const BANKS = { bundled: [477, 225], broken: [477, 265], sine: [477, 305] };

/** Runs before the page: an audio tap, a log of what the synth is told, and timing. */
function spies() {
  window.__sent = [];
  window.__said = [];
  const post = MessagePort.prototype.postMessage;
  MessagePort.prototype.postMessage = function (message, transfer) {
    if (message?.command) window.__sent.push({ at: performance.now(), bytes: Array.from(message.command) });
    return post.call(this, message, transfer);
  };
  const connect = AudioNode.prototype.connect;
  AudioNode.prototype.connect = function (to, ...rest) {
    if (this instanceof AudioWorkletNode) {
      const analyser = this.context.createAnalyser();
      analyser.fftSize = 2048;
      connect.call(this, analyser);
      window.__audio = { analyser, context: this.context };
      const context = this.context;
      // Read here, by the page itself: looking from the test counts as a touch.
      this.port.addEventListener("message", ({ data }) =>
        window.__said.push({ at: performance.now(), state: context.state, ...data }),
      );
    }
    return connect.call(this, to, ...rest);
  };
  for (const name of ["instantiate", "instantiateStreaming"]) {
    const real = WebAssembly[name];
    WebAssembly[name] = async (...args) => {
      const result = await real.apply(WebAssembly, args);
      window.__memory = (result.instance ?? result).exports.memory;
      return result;
    };
  }
}

/** A Web MIDI with keyboards the test plugs in. */
function fakeMidi() {
  const inputs = new Map();
  const outputs = new Map();
  const midi = { sysex: [], received: [], asked: [] };
  window.__midi = midi;
  navigator.requestMIDIAccess = async (options) => {
    midi.asked.push(options);
    return { inputs, outputs };
  };
  midi.plug = (name) => {
    inputs.set(name, { name, state: "connected", onmidimessage: null });
    outputs.set(name, { name, state: "connected", send: (data) => midi.received.push({ name, data: Array.from(data) }) });
  };
  midi.unplug = (name) => {
    for (const map of [inputs, outputs]) {
      map.get(name).state = "disconnected";
      map.delete(name);
    }
  };
  midi.listening = (name) => !!inputs.get(name)?.onmidimessage;
  midi.play = (name, ...data) => {
    const at = performance.now();
    inputs.get(name).onmidimessage({ data: new Uint8Array(data), timeStamp: at });
    return at;
  };
}

const level = (page) =>
  page.evaluate(() => {
    const a = window.__audio.analyser;
    const samples = new Float32Array(a.fftSize);
    a.getFloatTimeDomainData(samples);
    return Math.max(...samples.map(Math.abs));
  });

async function audible(page, what) {
  await page.waitForFunction(
    () => {
      const a = window.__audio.analyser;
      const samples = new Float32Array(a.fftSize);
      a.getFloatTimeDomainData(samples);
      return samples.some((s) => Math.abs(s) > 0.001);
    },
    null,
    { timeout: 5000, polling: 20 },
  ).catch(() => assert.fail(`${what}: no sound`));
}

async function quiet(page, what) {
  await page.waitForFunction(
    () => {
      const a = window.__audio.analyser;
      const samples = new Float32Array(a.fftSize);
      a.getFloatTimeDomainData(samples);
      return samples.every((s) => Math.abs(s) < 0.002);
    },
    null,
    { timeout: 15_000, polling: 50 },
  ).catch(() => assert.fail(`${what}: still sounding`));
}

const press = async (page, place, wait = 1000) => {
  await click(page, ...place);
  await page.waitForTimeout(wait);
};

const NOTE_ON = 0;
/** The note-ons the synth was told about since `from`: [kind, engine, midi kind, channel, key, velocity]. */
const noteOns = (page, from) =>
  page.evaluate(
    ([from, on]) => window.__sent.slice(from).filter((s) => s.bytes[0] === 11 && s.bytes[2] === on),
    [from, NOTE_ON],
  );
const sentSoFar = (page) => page.evaluate(() => window.__sent.length);

const loaded = (page, count) =>
  page.waitForFunction(
    (count) => window.__said.filter((m) => m.kind === "loaded").length >= count,
    count,
    { timeout: 30_000 },
  );

async function soundAndMidi(browser) {
  const context = await browser.newContext({ viewport: SIZE });
  await context.addInitScript(spies);
  await context.addInitScript(fakeMidi);
  let page;
  const logged = [];

  await step("sound waits for a touch, without complaint", async () => {
    page = await context.newPage();
    page.on("pageerror", (e) => errors.push(String(e)));
    page.on("console", (m) => { logged.push(m.text()); if (m.type() === "error") errors.push(m.text()); });
    const start = Date.now();
    await page.goto(url);
    await page.waitForTimeout(8000);
    const first = await page.evaluate(() => window.__said.find((m) => m.kind === "loaded"));
    assert.equal(first?.state, "suspended", "the bank loaded while the context waited");
    await started(page);
    assert.deepEqual(logged.filter((l) => /Could not open the sound|sound output stopped/i.test(l)), []);
    assert.deepEqual(await page.evaluate(() => window.__midi.asked), [], "MIDI is not asked for yet");
  });

  await step("a first click unlocks sound and asks for MIDI once, with SysEx", async () => {
    await press(page, SKIP_SETUP);
    assert.equal(await page.evaluate(() => window.__audio.context.state), "running");
    await press(page, FREE_PLAY);
    assert.deepEqual(await page.evaluate(() => window.__midi.asked), [{ sysex: true }]);
  });

  await step("a click on a key sounds, and stops when released", async () => {
    await quiet(page, "before");
    await page.mouse.move(...FREE_PLAY_KEY);
    await page.mouse.down();
    await audible(page, "click");
    await shot(page, "free-play");
    await page.mouse.up();
    await quiet(page, "released");
  });

  await step("keyboards that are plugged in connect", async () => {
    await page.evaluate(() => {
      window.__midi.plug("Smoke Keys");
      window.__midi.plug("LUMI Keys BLOCK");
    });
    await page.waitForFunction(
      () => window.__midi.listening("Smoke Keys") && window.__midi.listening("LUMI Keys BLOCK"),
      null,
      { timeout: 10_000 },
    );
  });

  await step("a MIDI key sounds at once, and only once", async () => {
    const delays = [];
    for (let i = 0; i < 20; i++) {
      await page.waitForTimeout(37 + (i % 5) * 7); // anywhere within a frame
      const from = await sentSoFar(page);
      const at = await page.evaluate(() => window.__midi.play("Smoke Keys", 0x90, 60, 100));
      await page.waitForTimeout(60);
      const ons = await noteOns(page, from);
      assert.equal(ons.length, 1, `one note-on for one key, not ${ons.length}`);
      delays.push(ons[0].at - at);
      if (i === 0) await audible(page, "MIDI key");
      await page.evaluate(() => window.__midi.play("Smoke Keys", 0x80, 60, 0));
    }
    delays.sort((a, b) => a - b);
    console.log(`   key event to worklet message: median ${delays[10].toFixed(2)} ms, worst ${delays[19].toFixed(2)} ms`);
    assert.ok(delays[19] < 8, "no key waited for a frame");
    await quiet(page, "note off");
  });

  await step("unplugging releases the held key", async () => {
    await page.evaluate(() => window.__midi.play("Smoke Keys", 0x90, 64, 100));
    await audible(page, "held key");
    await page.evaluate(() => window.__midi.unplug("Smoke Keys"));
    await quiet(page, "unplugged");
    await page.evaluate(() => window.__midi.plug("Smoke Keys"));
    await page.waitForFunction(() => window.__midi.listening("Smoke Keys"), null, { timeout: 10_000 });
  });

  await step("a hidden page falls silent", async () => {
    await page.evaluate(() => window.__midi.play("Smoke Keys", 0x90, 67, 100));
    await audible(page, "before hiding");
    await page.evaluate(() => {
      Object.defineProperty(document, "hidden", { value: true, configurable: true });
      document.dispatchEvent(new Event("visibilitychange"));
    });
    await quiet(page, "hidden");
    await page.evaluate(() => {
      delete document.hidden;
      document.dispatchEvent(new Event("visibilitychange"));
      window.__midi.play("Smoke Keys", 0x80, 67, 0);
    });
  });

  await step("Settings lists the keyboards", async () => {
    await press(page, CLOSE_FREE_PLAY);
    // Two imported banks, which Settings lists when it opens.
    const banks = { "Sine.sf2": fs.readFileSync(path.join(ROOT, "sin_wave.sf2")) };
    const broken = fs.readFileSync(path.join(ROOT, "neothesia/tests/fixtures/sf3/test_piano.sf3"));
    // Wreck the compressed samples past their first page header.
    const at = broken.indexOf("smpl") + 8 + 60;
    broken.fill(0xff, at, at + 400);
    banks["Broken.sf3"] = broken;
    await page.evaluate(async (banks) => {
      const boot = JSON.parse(document.getElementById("boot").textContent);
      const game = await import(new URL(boot.js, document.baseURI).href);
      for (const [name, bytes] of banks) game.mount_file(`/sonicthesia/banks/${name}`, new Uint8Array(bytes));
    }, Object.entries(banks).map(([name, data]) => [name, [...data]]));
    await press(page, SETTINGS_ITEM);
    await press(page, DEVICES, 5000);
    await shot(page, "settings-devices");
  });

  const play = async (what) => {
    await page.evaluate(() => window.__midi.play("Smoke Keys", 0x90, 72, 100));
    await audible(page, what);
    await page.evaluate(() => window.__midi.play("Smoke Keys", 0x80, 72, 0));
    await quiet(page, what);
  };

  await step("another sound bank plays after it is chosen", async () => {
    await press(page, PIANO_SOUND);
    await press(page, BANKS.sine);
    await press(page, FIRST_INSTRUMENT, 2000);
    await loaded(page, 2);
    console.log(errors.filter((e) => e.includes("DBG")).join("\n"));
    await shot(page, "settings-sound-bank");
    await play("the other bank");
  });

  await step("a corrupt bank is reported and the sound comes back", async () => {
    const seen = errors.length;
    const from = logged.length;
    await press(page, BANKS.broken);
    await press(page, FIRST_INSTRUMENT, 3000);
    await page.waitForFunction(() => window.__said.some((m) => m.kind === "trap"), null, { timeout: 10_000 });
    await shot(page, "settings-sound-corrupt");
    await play("after the corrupt bank");
    // The trap, and the load that failed, are logged.
    assert.ok(logged.slice(from).some((line) => line.includes("corrupt sound bank")), "reported as corrupt");
    errors.length = seen;
    await press(page, BANKS.bundled);
    await press(page, FIRST_INSTRUMENT, 2000);
    await play("the bundled bank again");
  });

  await step("in a lesson a key sounds and a LUMI is sent SysEx", async () => {
    await press(page, HOME_ITEM);
    await press(page, FIRST_LESSON);
    await press(page, START_PLAYING, 3000);
    await page.waitForFunction(
      () => window.__midi.received.some((m) => m.name === "LUMI Keys BLOCK" && m.data[0] === 0xf0),
      null,
      { timeout: 10_000 },
    );
    const sent = await page.evaluate(() => window.__midi.received.filter((m) => m.name === "LUMI Keys BLOCK"));
    assert.ok(sent.every((m) => m.data[0] !== 0xf0 || m.data.at(-1) === 0xf7), "whole messages");
    await play("in the lesson");
    await shot(page, "lesson");
  });

  await step("memory and load times", async () => {
    const report = await page.evaluate(() => ({
      app: window.__memory.buffer.byteLength,
      worklet: Math.max(...window.__said.map((m) => m.memory ?? 0)),
      loads: window.__said.filter((m) => m.kind === "loaded").map((m) => m.ms),
      js: performance.memory?.usedJSHeapSize ?? 0,
      output: [window.__audio.context.baseLatency, window.__audio.context.outputLatency],
    }));
    const mb = (b) => (b / 1048576).toFixed(0);
    console.log(
      `   app wasm ${mb(report.app)} MB, worklet wasm at most ${mb(report.worklet)} MB, JS heap ${mb(report.js)} MB;` +
        ` bank loads ${report.loads.join(", ")} ms; base/output latency ${report.output.join("/")} s`,
    );
  });
  await context.close();

  await step("refused MIDI is explained", async () => {
    const context = await browser.newContext({ viewport: SIZE });
    await context.addInitScript(() => {
      window.__asked = [];
      navigator.requestMIDIAccess = async (options) => {
        window.__asked.push(options.sysex);
        throw new DOMException("no", "SecurityError");
      };
    });
    const page = await open(context);
    await started(page);
    await press(page, SKIP_SETUP);
    await press(page, SETTINGS_ITEM);
    await press(page, DEVICES);
    assert.deepEqual(await page.evaluate(() => window.__asked), [true, false], "then without SysEx");
    await shot(page, "settings-devices-denied");
    await context.close();
  });

  await step("a browser without MIDI is explained", async () => {
    const context = await browser.newContext({ viewport: SIZE });
    await context.addInitScript(() => { Navigator.prototype.requestMIDIAccess = undefined; });
    const page = await open(context);
    await started(page);
    await press(page, SKIP_SETUP);
    await press(page, SETTINGS_ITEM);
    await press(page, DEVICES);
    await shot(page, "settings-devices-unsupported");
    await context.close();
  });
}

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

const asFile = (name, buffer) => ({ name, mimeType: "application/octet-stream", buffer });
const ODE = asFile("Ode to Joy.mid", midiFile([64, 64, 65, 67, 67, 65, 64, 62]));
const GREENSLEEVES = asFile("Traditional - Greensleeves.mid", midiFile([57, 60, 62, 64, 65, 64]));
const BROKEN = asFile("Scarborough Fair.mid", Buffer.from("not midi"));

const drop = async (page, files) => {
  await page.evaluate((files) => {
    const transfer = new DataTransfer();
    for (const [name, bytes] of files) transfer.items.add(new File([new Uint8Array(bytes)], name));
    for (const type of ["dragenter", "dragover", "drop"]) {
      const event = new DragEvent(type, { dataTransfer: transfer, bubbles: true, cancelable: true });
      document.getElementById("game").dispatchEvent(event);
    }
  }, files.map((f) => [f.name, [...f.buffer]]));
  await page.waitForTimeout(1500);
};

const choose = async (page, place, files) => {
  const chooser = page.waitForEvent("filechooser", { timeout: 5000 });
  await click(page, ...place);
  await (await chooser).setFiles(files);
  await page.waitForTimeout(1500);
};

/** The names of the saved files in `folder`. */
const inFolder = async (page, folder) =>
  Object.keys(await saved(page))
    .filter((path) => path.startsWith(`/sonicthesia/${folder}/`))
    .map((path) => path.slice(`/sonicthesia/${folder}/`.length))
    .sort();

const songs = (page) => inFolder(page, "songs");
const BOTH = [ODE.name, GREENSLEEVES.name];

async function addedFiles(browser) {
  const context = await browser.newContext({ viewport: SIZE });
  await context.addInitScript(spies);
  const page = await open(context);
  await started(page);
  await press(page, SKIP_SETUP, 5000);

  await step("songs are added from the chooser, a broken one is not", async () => {
    await shot(page, "home-empty");
    await choose(page, ADD_SONGS, [ODE, GREENSLEEVES, BROKEN]);
    await shot(page, "songs-added");
    assert.deepEqual(await songs(page), BOTH);
    assert.deepEqual(Object.keys(await saved(page)).filter((p) => p.includes("inbox")), []);
  });

  await step("the library lists them and one plays, and drops wait until after", async () => {
    await press(page, LIBRARY_ITEM);
    await shot(page, "library");
    await press(page, SECOND_CARD, 2000);
    await shot(page, "song");
    const from = await sentSoFar(page);
    await press(page, START_SONG, 6000);
    await shot(page, "song-playing");
    assert.ok((await noteOns(page, from)).length > 0, "the song sounds");
    await drop(page, [asFile("Amazing Grace.mid", midiFile([60, 62, 64]))]);
    assert.deepEqual(await songs(page), BOTH, "a drop during play is ignored");
  });

  await step("a reload keeps them", async () => {
    await page.reload();
    await started(page);
    await page.waitForTimeout(3000);
    assert.deepEqual(await songs(page), BOTH);
    await press(page, LIBRARY_ITEM);
    await shot(page, "library-after-reload");
  });

  await step("the same song is not added twice", async () => {
    await drop(page, [ODE, GREENSLEEVES]);
    await shot(page, "already-here");
    assert.deepEqual(await songs(page), BOTH);
  });

  await step("a song can be removed, and added again", async () => {
    await press(page, SECOND_CARD, 2000);
    await press(page, SONG_MENU);
    await shot(page, "song-menu");
    await press(page, community ? MENU_REMOVE_WITH_COMMUNITY : MENU_REMOVE);
    await shot(page, "remove-confirm");
    await press(page, CONFIRM_REMOVE, 2000);
    await shot(page, "removed");
    const left = await songs(page);
    assert.equal(left.length, 1, "one song left");
    await drop(page, [ODE, GREENSLEEVES]);
    assert.deepEqual(await songs(page), BOTH);
  });

  await step("another song of the same name sits beside it", async () => {
    await drop(page, [asFile(ODE.name, midiFile([60, 62, 64]))]);
    assert.deepEqual(await songs(page), ["Ode to Joy (2).mid", ...BOTH]);
  });

  await step("a dropped sound bank is imported", async () => {
    await drop(page, [asFile("Sine.sf2", fs.readFileSync(path.join(ROOT, "sin_wave.sf2")))]);
    await shot(page, "bank-dropped");
    assert.deepEqual(await inFolder(page, "banks"), ["Sine.sf2"]);
  });

  await step("a plug-in is opened from a file and saved as a download", async () => {
    await press(page, SETTINGS_ITEM);
    await press(page, DEVICES, 2000);
    await press(page, LIGHT_PLUGINS);
    const plugin = `(format: 1, id: "glow", name: "Glow", keyboard: "LUMI", body: Blocks((
      light: [Fixed(144), Key, Fixed(127)], dark: Own([Fixed(128), Key, Fixed(0)]), palette: [])))`;
    await choose(page, OPEN_PLUGIN, [asFile("glow.lightplugin", Buffer.from(plugin))]);
    await shot(page, "plugin-added");
    assert.equal((await inFolder(page, "light_plugins")).length, 1);
    await press(page, SHARE_PLUGIN, 2000);
    const download = page.waitForEvent("download", { timeout: 5000 });
    await click(page, ...(community ? SAVE_PLUGIN_WITH_COMMUNITY : SAVE_PLUGIN));
    const file = await download;
    assert.equal(file.suggestedFilename(), "glow.lightplugin");
    assert.match(fs.readFileSync(await file.path(), "utf8"), /name: "Glow"/);
  });
  await context.close();

  await step("a browser that will not open the chooser gets a button", async () => {
    const context = await browser.newContext({ viewport: SIZE });
    await context.addInitScript(() => {
      HTMLInputElement.prototype.showPicker = () => { throw new DOMException("no", "NotAllowedError"); };
    });
    const page = await open(context);
    await started(page);
    await press(page, SKIP_SETUP, 5000);
    await press(page, ADD_SONGS);
    await shot(page, "chooser-button");
    await page.click("text=Cancel");
    assert.equal(await page.locator(".chooser, .chooser-input").count(), 0);
    await press(page, ADD_SONGS);
    const chooser = page.waitForEvent("filechooser", { timeout: 5000 });
    await page.click(".chooser >> text=Choose files");
    await (await chooser).setFiles([ODE]);
    await page.waitForTimeout(1500);
    assert.deepEqual(await songs(page), [ODE.name]);
    await context.close();
  });

  await step("a closed chooser leaves nothing behind, and no room is said", async () => {
    const context = await browser.newContext({ viewport: SIZE });
    await context.addInitScript(() => {
      navigator.storage.estimate = async () => ({ usage: 0, quota: 1000 });
    });
    const page = await open(context);
    await started(page);
    await press(page, SKIP_SETUP, 5000);
    const chooser = page.waitForEvent("filechooser", { timeout: 5000 });
    await click(page, ...ADD_SONGS);
    await chooser;
    await page.evaluate(() => document.querySelector(".chooser-input").dispatchEvent(new Event("cancel")));
    assert.equal(await page.locator(".chooser-input").count(), 0);
    await choose(page, ADD_SONGS, [ODE]);
    await shot(page, "no-space");
    assert.deepEqual(await songs(page), []);
    await context.close();
  });
}

async function step(name, body) {
  const start = Date.now();
  await body();
  console.log(`ok ${name} (${Date.now() - start} ms)`);
}

(async () => {
  community = (await fetch(new URL("/v1/info", url))).status === 200;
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
    await shot(page, "storage-full");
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

  await addedFiles(browser);

  // Chromium lets a test's page play at once unless told otherwise.
  const strict = await chromium.launch({
    args: [...ARGS, "--autoplay-policy=document-user-activation-required"],
    ignoreDefaultArgs: ["--autoplay-policy=no-user-gesture-required"],
  });
  await soundAndMidi(strict);
  await strict.close();

  await browser.close();
  assert.deepEqual(errors, [], "no errors on the console");
  console.log("all passed");
})().catch((error) => {
  console.error(error);
  if (errors.length) console.error(errors);
  process.exit(1);
});
