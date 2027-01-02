// Loads the game: checks the browser, takes the one-tab lock, downloads, opens the saved
// files, starts. It also shows what the game cannot say itself.

const LOCK = "sonicthesia";

const element = (id) => document.getElementById(id);
const canvas = element("game");
const boot = JSON.parse(element("boot").textContent);

/** Whether changes are being kept. */
let saving = false;

// ---- the screens ---------------------------------------------------------------

function screen(message, { progress = false, action, details } = {}) {
  element("screen").hidden = false;
  element("message").textContent = message;
  element("progress").hidden = !progress;
  element("amount").hidden = !progress;
  const button = element("action");
  button.hidden = !action;
  if (action) {
    button.textContent = action[0];
    button.onclick = action[1];
  }
  element("details").hidden = !details;
  element("details").querySelector("pre").textContent = details ?? "";
}

const reload = ["Reload", () => location.reload()];

function banner(...content) {
  const bar = element("banner");
  bar.querySelector("span").replaceChildren(...content);
  bar.querySelector("button").onclick = () => { bar.hidden = true; };
  bar.hidden = false;
}

// ---- what the game asks of the page ----------------------------------------------

const host = {
  dead: false,
  /** A panic or a trap: the game is over until a reload, and saves nothing more. */
  crashed(details) {
    if (host.dead) return;
    host.dead = true;
    element("banner").hidden = true;
    screen(
      saving
        ? "Something went wrong. Your songs and progress are saved."
        : "Something went wrong. Nothing was being saved in this window.",
      { action: reload, details: String(details) },
    );
  },
  banner: (message) => banner(message),
  openUrl(url) {
    if (!/^(https?:|mailto:)/i.test(url)) return false;
    const opened = window.open(url, "_blank");
    if (opened) {
      opened.opener = null;
      return true;
    }
    const link = document.createElement("a");
    link.href = url;
    link.target = "_blank";
    link.rel = "noopener";
    link.textContent = url;
    banner("Your browser blocked the new tab. Open it here: ", link);
    return false;
  },
};
window.sonicthesiaHost = host;

// A trap that no panic hook sees: out of memory, stack overflow.
const isTrap = (error) => error instanceof WebAssembly.RuntimeError;
window.addEventListener("error", (e) => { if (isTrap(e.error)) host.crashed(e.error.stack); });
window.addEventListener("unhandledrejection", (e) => {
  if (isTrap(e.reason)) host.crashed(e.reason.stack);
});

// F3 shows frame times in the game, not the browser's search; no pinch zoom of the page.
window.addEventListener("keydown", (e) => { if (e.key === "F3") e.preventDefault(); }, true);
window.addEventListener("wheel", (e) => { if (e.ctrlKey) e.preventDefault(); }, { passive: false });
document.addEventListener("gesturestart", (e) => e.preventDefault());
canvas.addEventListener("contextmenu", (e) => e.preventDefault());

// ---- loading --------------------------------------------------------------------

function hasWebGl2() {
  const gl = document.createElement("canvas").getContext("webgl2");
  gl?.getExtension("WEBGL_lose_context")?.loseContext();
  return !!gl;
}

/** Resolves once this tab holds the lock, which it then keeps until it closes. */
function oneTab() {
  if (!navigator.locks) {
    banner("This browser cannot tell whether Sonicthesia is open twice. Use one tab only.");
    return Promise.resolve();
  }
  return new Promise((resolve, reject) => {
    const attempt = () => {
      navigator.locks
        .request(LOCK, { ifAvailable: true }, (lock) => {
          if (!lock) {
            screen("Sonicthesia is already open in another tab.", {
              action: ["Try again", attempt],
            });
            return undefined;
          }
          resolve();
          return new Promise(() => {});
        })
        .catch(reject);
    };
    attempt();
  });
}

const megabytes = (bytes) => (bytes / 1e6).toFixed(1);

/** Downloads every file of `list`, moving the bar by the bytes that arrive. */
async function download(list) {
  const total = list.reduce((sum, file) => sum + file.size, 0);
  let done = 0;
  screen("Loading\u2026", { progress: true });
  return Promise.all(
    list.map(async ({ url, size }) => {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`${url}: ${response.status}`);
      const data = new Uint8Array(size);
      const reader = response.body.getReader();
      let at = 0;
      for (;;) {
        const { done: end, value } = await reader.read();
        if (end) break;
        if (at + value.length > size) throw new Error(`${url}: longer than expected`);
        data.set(value, at);
        at += value.length;
        done += value.length;
        element("progress").value = done / total;
        element("amount").textContent = `${megabytes(done)} of ${megabytes(total)} MB`;
      }
      if (at !== size) throw new Error(`${url}: cut off`);
      return data;
    }),
  );
}

/** Opens the saved files. Resolves when the game may start. */
async function openStorage(game) {
  const status = await game.open_storage();
  if (status === "ok") {
    saving = true;
  } else if (status === "unavailable") {
    banner("This browser is not keeping data (a private window?). Nothing will be saved.");
  } else if (status === "newer") {
    screen("Your data was saved by a newer version of Sonicthesia. Reload to get it.", {
      action: reload,
    });
    await new Promise(() => {});
  } else {
    await new Promise((resolve) => {
      screen("Your saved data could not be read. Nothing was deleted.", {
        action: ["Start without saving", resolve],
      });
    });
    banner("Your saved data was not loaded. Nothing you do now will be saved.");
  }
}

async function run() {
  if (!window.WebAssembly || !hasWebGl2()) {
    screen(
      "Sonicthesia needs WebGL 2, which this browser does not offer. Try a recent version "
        + "of Chrome, Edge, Firefox or Safari, with hardware acceleration turned on.",
    );
    return;
  }
  await oneTab();
  const [wasm, synth, ...files] = await download([boot.wasm, boot.synth, ...boot.files]);
  // Where the game finds the synth that runs on the audio thread.
  window.sonicthesiaSynth = { worklet: new URL(boot.worklet, document.baseURI).href, wasm: synth };
  window.sonicthesiaMic = { worklet: new URL(boot.micWorklet, document.baseURI).href };
  screen("Starting\u2026");
  const game = await import(new URL(boot.js, document.baseURI).href);
  await game.default({ module_or_path: wasm });
  await openStorage(game);
  boot.files.forEach((file, i) => game.mount_file(file.path, files[i]));
  screen("Starting\u2026");
  await game.start(canvas);
  if (!host.dead) {
    element("screen").hidden = true;
    canvas.focus();
    // After the game has started, so that storing it does not slow the first load.
    navigator.serviceWorker?.register("sw.js").catch((error) => console.warn(error));
  }
}

run().catch((error) => {
  console.error(error);
  if (!host.dead) {
    screen("Sonicthesia could not load. Check your connection and try again.", {
      action: reload,
      details: String(error?.stack ?? error),
    });
  }
});
