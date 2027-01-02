// The browser's half of the synth output: one AudioContext, one AudioWorkletNode running
// the synth module, and what browsers ask of a page that wants to make sound. The page
// leaves the worklet's address and module in `window.sonicthesiaSynth`.

let context = null;
let node = null;
/** Messages posted before the node exists. */
let queue = [];
let listener = null;
let armed = false;

function resume() {
  if (context && context.state !== "running" && context.state !== "closed") {
    context.resume().catch(() => {});
  }
}

function send(message, transfer) {
  if (node) node.port.postMessage(message, transfer ?? []);
  else if (context) queue.push([message, transfer]);
}

/** A browser lets a page make sound only once the player has touched it. */
function arm() {
  if (armed) return;
  armed = true;
  for (const type of ["pointerdown", "pointerup", "keydown", "touchend"]) {
    window.addEventListener(type, resume, true);
  }
  document.addEventListener("visibilitychange", () => {
    // A hidden page draws no frames, so nothing would release what is held.
    if (document.hidden) send({ silence: true });
    else resume();
  });
}

function fail(failed) {
  if (failed !== context) return;
  context = null;
  node = null;
  queue = [];
  if (failed.state !== "closed") failed.close().catch(() => {});
  listener("failed", 0, "", 0);
}

/** Opens the sound output, unless it is open. Throws when the browser has none. */
export function audio_start(on) {
  listener = on;
  if (context && context.state !== "closed") return;
  const config = window.sonicthesiaSynth;
  const opened = new AudioContext({ latencyHint: 0 });
  if (!config || !opened.audioWorklet) {
    opened.close().catch(() => {});
    throw new Error("this browser has no AudioWorklet (it needs https or localhost)");
  }
  context = opened;
  node = null;
  queue = [];
  arm();
  opened.addEventListener("statechange", () => {
    if (opened.state === "closed") fail(opened);
  });
  opened.audioWorklet
    .addModule(config.worklet)
    .then(() => {
      if (opened !== context) return;
      node = new AudioWorkletNode(opened, "sonicthesia-synth", {
        numberOfInputs: 0,
        outputChannelCount: [2],
        processorOptions: { wasm: config.wasm },
      });
      node.port.onmessage = ({ data }) =>
        listener(data.kind, data.ticket ?? 0xffffffff, data.text ?? "", data.ms ?? 0);
      node.onprocessorerror = () => fail(opened);
      node.connect(opened.destination);
      for (const [message, transfer] of queue) node.port.postMessage(message, transfer ?? []);
      queue = [];
    })
    .catch((error) => {
      console.error(error);
      fail(opened);
    });
}

/** `command` is a copy made for this call. */
export function audio_post(command) {
  send({ command }, [command.buffer]);
}

export function audio_load(ticket, bank) {
  send({ ticket, bank }, [bank.buffer]);
}

export function audio_running() {
  return context?.state === "running";
}

export function audio_resume() {
  resume();
}
