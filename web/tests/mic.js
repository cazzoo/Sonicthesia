// Microphone test of the browser build. Serve it (`cargo web`), then:
//   node web/tests/mic.js http://localhost:8080
// Needs the `playwright` package and its Chromium. The microphone is Chromium's fake one,
// playing piano-like notes that the test writes itself. Some steps click at fixed places
// of a 1280 by 720 window. Screenshots of what it saw go to SHOTS (default: none).

const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { chromium } = require("playwright");

const url = process.argv[2] ?? "http://localhost:8080";
const SHOTS = process.env.SHOTS;
const SIZE = { width: 1280, height: 720 };
const ARGS = ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"];

// Where things are on a 1280 by 720 window.
const SKIP_SETUP = [1195, 32];
const HOME_ITEM = [73, 87];
const FREE_PLAY = [1200, 52];
const SETTINGS_ITEM = [73, 684];
const DEVICES = [305, 200];
// With the Devices page scrolled to its end.
const USE_MICROPHONE = [1134, 409];
const CALIBRATE = [1103, 638];
const START_CALIBRATION = [306, 494];
const ACCEPT = [402, 365];
/** The white keys of Free play: C4, E4, G4 and C5. */
const KEYS = [582, 629, 676, 746];
const KEY_Y = 690;

/** C4, E4, G4, C5 as decaying harmonics with rests between, 48 kHz mono. */
function notes() {
  const rate = 48_000;
  const out = [];
  for (const midi of [60, 64, 67, 72]) {
    const f = 440 * 2 ** ((midi - 69) / 12);
    for (let i = 0; i < 0.6 * rate; i++) {
      const t = i / rate;
      const sound = [1, 0.6, 0.4, 0.25].reduce((sum, h, k) => sum + h * Math.sin(2 * Math.PI * f * (k + 1) * t), 0);
      out.push((0.35 / 2.25) * sound * Math.exp(-t / 0.5) * Math.min(1, t * 200));
    }
    for (let i = 0; i < 0.5 * rate; i++) out.push(0);
  }
  const data = Buffer.alloc(out.length * 2);
  out.forEach((s, i) => data.writeInt16LE(Math.round(s * 32767), i * 2));
  const head = Buffer.alloc(44);
  head.write("RIFF", 0);
  head.writeUInt32LE(36 + data.length, 4);
  head.write("WAVEfmt ", 8);
  head.writeUInt32LE(16, 16);
  head.writeUInt16LE(1, 20);
  head.writeUInt16LE(1, 22);
  head.writeUInt32LE(rate, 24);
  head.writeUInt32LE(rate * 2, 28);
  head.writeUInt16LE(2, 32);
  head.writeUInt16LE(16, 34);
  head.write("data", 36);
  head.writeUInt32LE(data.length, 40);
  return Buffer.concat([head, data]);
}

const errors = [];

/** Runs before the page: what is asked of the browser, and how long each block takes. */
function spies() {
  window.__asked = [];
  window.__tracks = [];
  window.__cost = [];
  window.__contexts = [];
  const Real = window.AudioWorkletNode;
  window.AudioWorkletNode = class extends Real {
    constructor(context, name, options) {
      super(context, name, options);
      if (name !== "sonicthesia-mic") return;
      window.__contexts.push(context);
      const port = this.port;
      const own = Object.getOwnPropertyDescriptor(MessagePort.prototype, "onmessage");
      Object.defineProperty(port, "onmessage", {
        set(handler) {
          own.set.call(port, handler && ((event) => {
            const start = performance.now();
            handler(event);
            window.__cost.push([performance.now() - start, event.data.length / context.sampleRate]);
          }));
        },
      });
    }
  };
  const ask = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
  navigator.mediaDevices.getUserMedia = async (constraints) => {
    window.__asked.push(constraints);
    const stream = await ask(constraints);
    window.__tracks.push(...stream.getTracks());
    return stream;
  };
  // Synth commands: [11, engine, kind, channel, key, velocity] is a note.
  const post = MessagePort.prototype.postMessage;
  window.__onNote = null;
  MessagePort.prototype.postMessage = function (message, transfer) {
    const bytes = message?.command;
    if (bytes?.[0] === 11 && bytes[2] === 0 && window.__onNote) window.__onNote(bytes[4]);
    return post.call(this, message, transfer);
  };
}

const shot = (page, name) => SHOTS && page.screenshot({ path: path.join(SHOTS, `${name}.png`) });

async function press(page, [x, y], wait = 1000) {
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.waitForTimeout(80);
  await page.mouse.up();
  await page.waitForTimeout(wait);
}

async function open(browser, init = spies) {
  const context = await browser.newContext({ viewport: SIZE });
  await context.addInitScript(init);
  const page = await context.newPage();
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => { if (m.type() === "error") errors.push(m.text()); });
  await page.goto(url);
  await started(page);
  return page;
}

const started = (page) =>
  page.waitForFunction(() => document.getElementById("screen").hidden, null, { timeout: 90_000 });

async function toEnd(page) {
  await page.mouse.move(700, 500);
  await page.mouse.wheel(0, 3000);
  await page.waitForTimeout(1200);
}

async function devices(page) {
  await press(page, SETTINGS_ITEM);
  await press(page, DEVICES, 1500);
  await toEnd(page);
}

/** Which of `KEYS` are lit in a screenshot of Free play. */
async function lit(page, viewer) {
  const png = (await page.screenshot()).toString("base64");
  return viewer.evaluate(
    async ([png, keys, y]) => {
      const bytes = Uint8Array.from(atob(png), (c) => c.charCodeAt(0));
      const image = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
      const canvas = new OffscreenCanvas(image.width, image.height);
      const pencil = canvas.getContext("2d");
      pencil.drawImage(image, 0, 0);
      return keys.filter((x) => {
        const [r, g, b] = pencil.getImageData(x, y, 1, 1).data;
        return Math.max(r, g, b) - Math.min(r, g, b) > 60;
      });
    },
    [png, KEYS, KEY_Y],
  );
}

/** The saved settings file, as text. */
const settings = (page) =>
  page.evaluate(
    () =>
      new Promise((resolve, reject) => {
        const request = indexedDB.open("sonicthesia");
        request.onerror = () => reject(request.error);
        request.onsuccess = () => {
          const db = request.result;
          const get = db.transaction("files").objectStore("files").get("/sonicthesia/settings.ron");
          get.onsuccess = () => {
            db.close();
            resolve(new TextDecoder().decode(get.result?.data));
          };
        };
      }),
  );

const live = (page) => page.evaluate(() => window.__tracks.filter((t) => t.readyState === "live").length);

async function step(name, body) {
  const start = Date.now();
  await body();
  console.log(`ok ${name} (${Date.now() - start} ms)`);
}

(async () => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "mic-"));
  const wav = path.join(folder, "notes.wav");
  fs.writeFileSync(wav, notes());
  const fake = [...ARGS, "--use-fake-device-for-media-stream"];
  const browser = await chromium.launch({
    args: [...fake, "--use-fake-ui-for-media-stream", `--use-file-for-fake-audio-capture=${wav}`],
  });
  const viewer = await browser.newPage();
  const page = await open(browser);
  await press(page, SKIP_SETUP);

  await step("the microphone is asked for only when turned on, as it is", async () => {
    await devices(page);
    assert.equal(await page.evaluate(() => window.__asked.length), 0);
    await press(page, USE_MICROPHONE, 2500);
    const asked = await page.evaluate(() => window.__asked);
    assert.equal(asked.length, 1);
    assert.deepEqual(asked[0].audio, { echoCancellation: false, noiseSuppression: false, autoGainControl: false });
    assert.equal(await live(page), 1);
    await shot(page, "mic-on");
  });

  await step("the notes it hears light their keys", async () => {
    await press(page, HOME_ITEM);
    await press(page, FREE_PLAY, 1500);
    const seen = new Set();
    for (let i = 0; i < 60 && seen.size < KEYS.length; i++) {
      for (const key of await lit(page, viewer)) {
        if (!seen.has(key)) await shot(page, `mic-key-${key}`);
        seen.add(key);
      }
      await page.waitForTimeout(100);
    }
    assert.deepEqual([...seen].sort(), KEYS);
  });

  await step("what the detector costs", async () => {
    await page.waitForTimeout(10_000);
    const cost = await page.evaluate(() => window.__cost);
    const times = cost.map(([ms]) => ms).sort((a, b) => a - b);
    const total = times.reduce((a, b) => a + b, 0);
    const audio = cost.reduce((a, [, s]) => a + s, 0);
    console.log(
      `   ${(total / audio).toFixed(1)} ms per second of audio; one block: median ${times[times.length >> 1].toFixed(2)} ms,` +
        ` 99th ${times[Math.floor(times.length * 0.99)].toFixed(2)} ms, worst ${times.at(-1).toFixed(2)} ms`,
    );
    assert.ok(total / audio < 100, "less than a tenth of a core");
  });

  await step("turned off, the browser stops recording", async () => {
    await press(page, [1237, 42]);
    await devices(page);
    await press(page, USE_MICROPHONE, 1500);
    assert.equal(await live(page), 0);
    assert.equal(await page.evaluate(() => window.__contexts.at(-1).state), "closed");
  });

  await step("on again it is kept over a reload, and an unplugged one is said", async () => {
    await press(page, USE_MICROPHONE, 2000);
    await page.reload();
    await started(page);
    // Allowed already or not, nothing may sit waiting after the first touch.
    await press(page, [640, 360], 2500);
    assert.equal(await live(page), 1);
    await devices(page);
    await page.evaluate(() => window.__tracks.at(-1).dispatchEvent(new Event("ended")));
    await page.waitForTimeout(1500);
    await toEnd(page);
    await shot(page, "mic-unplugged");
    assert.equal(await live(page), 0, "let go of");
  });
  await page.context().close();

  await step("the calibration hears its answers", async () => {
    const page = await open(browser);
    await press(page, SKIP_SETUP);
    // A microphone the test plays: C4 a moment after each click of the calibration.
    await page.evaluate(() => {
      const context = new AudioContext();
      const output = context.createMediaStreamDestination();
      navigator.mediaDevices.getUserMedia = async () => output.stream.clone();
      window.__onNote = (key) => {
        if (key !== 96) return;
        const oscillator = context.createOscillator();
        const gain = context.createGain();
        oscillator.frequency.value = 261.63;
        const at = context.currentTime + 0.08;
        gain.gain.setValueAtTime(0.4, at);
        gain.gain.exponentialRampToValueAtTime(0.001, at + 0.4);
        oscillator.connect(gain).connect(output);
        oscillator.start(at);
        oscillator.stop(at + 0.4);
      };
    });
    await devices(page);
    // Past the toasts, which cover the button for a moment.
    await press(page, USE_MICROPHONE, 6000);
    await toEnd(page);
    await press(page, CALIBRATE, 1500);
    await shot(page, "mic-calibration-ready");
    await press(page, START_CALIBRATION, 12_000);
    await shot(page, "mic-calibration-result");
    await press(page, ACCEPT, 2000);
    assert.match(await settings(page), /calibrated: true/);
    await page.context().close();
  });
  await browser.close();

  await step("a refusal is explained", async () => {
    // The full Chromium: the headless shell cannot refuse as a browser does.
    const browser = await chromium.launch({ channel: "chromium", args: [...fake, "--deny-permission-prompts"] });
    const page = await open(browser);
    await press(page, SKIP_SETUP);
    await devices(page);
    await press(page, USE_MICROPHONE, 2000);
    await toEnd(page);
    await shot(page, "mic-denied");
    assert.equal(await page.evaluate(() => window.__asked.length), 1, "asked once, not on every frame");
    assert.equal(await live(page), 0);
    await browser.close();
  });

  fs.rmSync(folder, { recursive: true });
  assert.deepEqual(errors.filter((e) => !e.includes("Microphone unavailable")), [], "no errors on the console");
  console.log("all passed");
})().catch((error) => {
  console.error(error);
  if (errors.length) console.error(errors);
  process.exit(1);
});
