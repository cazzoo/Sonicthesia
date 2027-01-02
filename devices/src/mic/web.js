// The browser's half of the microphone: asks for it, and hands blocks of mono samples from
// an AudioWorklet to the game. The page leaves the worklet's address in
// `window.sonicthesiaMic`.

const captures = new Map();
let nextId = 1;

/** The names of the inputs, as far as the browser tells them. */
let names = [];
let watching = false;

const BLOCKED =
  "The microphone is blocked for this site. Allow it in the browser's site settings, beside the address";
const UNSUPPORTED =
  "This browser can't use the microphone here (it needs https or localhost, and a recent browser)";

/** Inputs without Chrome's two stand-ins for "the default one". */
async function inputs() {
  const all = await navigator.mediaDevices.enumerateDevices();
  return all.filter(
    (d) => d.kind === "audioinput" && d.deviceId !== "default" && d.deviceId !== "communications",
  );
}

function refresh() {
  inputs().then(
    (found) => { names = found.map((d) => d.label).filter(Boolean); },
    () => {},
  );
}

export function mic_inputs() {
  if (!watching && navigator.mediaDevices?.enumerateDevices) {
    watching = true;
    navigator.mediaDevices.addEventListener?.("devicechange", refresh);
    refresh();
  }
  return names;
}

/** Resolves when the browser may be asked: at once after a touch, else on the first one. */
async function mayAsk() {
  try {
    const permission = await navigator.permissions.query({ name: "microphone" });
    if (permission.state === "granted") return;
  } catch {
    // Not every browser knows this permission's name.
  }
  if (navigator.userActivation?.hasBeenActive) return;
  await new Promise((resolve) => {
    const types = ["pointerdown", "keydown"];
    const go = () => {
      for (const type of types) window.removeEventListener(type, go, true);
      resolve();
    };
    for (const type of types) window.addEventListener(type, go, true);
  });
}

const stop = (stream) => stream?.getTracks().forEach((track) => track.stop());

/** The sound as it is: the processing meant for calls would eat notes. */
const request = (deviceId) =>
  navigator.mediaDevices.getUserMedia({
    audio: {
      echoCancellation: false,
      noiseSuppression: false,
      autoGainControl: false,
      ...(deviceId && { deviceId: { exact: deviceId } }),
    },
  });

/** The stream of the input called `wanted`, or of the default one. */
async function stream(wanted) {
  const first = await request();
  if (!wanted) return first;
  // Names are only told once allowed, hence the default one first.
  const match = (await inputs()).find((d) => d.label === wanted);
  if (match && first.getAudioTracks()[0].getSettings().deviceId === match.deviceId) return first;
  stop(first);
  if (!match) throw new Error(`input device '${wanted}' not found`);
  return request(match.deviceId);
}

async function open(capture, wanted, onBlock) {
  const config = window.sonicthesiaMic;
  if (!config || !navigator.mediaDevices?.getUserMedia || !window.AudioWorkletNode) {
    throw new Error(UNSUPPORTED);
  }
  await mayAsk();
  if (capture.closed) return;
  capture.stream = await stream(wanted);
  refresh();
  mic_inputs();
  // Closed while the player was being asked.
  if (capture.closed) return release(capture);
  const context = new AudioContext({ latencyHint: "interactive" });
  capture.context = context;
  await context.audioWorklet.addModule(config.worklet);
  if (capture.closed) return release(capture);
  const source = context.createMediaStreamSource(capture.stream);
  const node = new AudioWorkletNode(context, "sonicthesia-mic", {
    numberOfInputs: 1,
    numberOfOutputs: 1,
    channelCount: 1,
    channelCountMode: "explicit",
  });
  capture.node = node;
  const heard = (samples) => {
    if (!capture.closed) onBlock(samples, context.sampleRate);
  };
  node.port.onmessage = ({ data }) => heard(data);
  node.onprocessorerror = () => { capture.failed = true; };
  source.connect(node);
  // Its output is silent: this only keeps the node running.
  node.connect(context.destination);
  for (const track of capture.stream.getAudioTracks()) {
    track.addEventListener("ended", () => { capture.failed = true; });
  }

  // A hidden page draws no frames: let go of what is held, and stop listening until it is
  // back. A context that may not start yet does so on the next touch.
  const resume = () => {
    if (!document.hidden && context.state === "suspended") context.resume().catch(() => {});
  };
  const visibility = () => {
    if (document.hidden) {
      heard(new Float32Array(8192));
      context.suspend().catch(() => {});
    } else {
      resume();
    }
  };
  document.addEventListener("visibilitychange", visibility);
  window.addEventListener("pointerdown", resume, true);
  window.addEventListener("keydown", resume, true);
  capture.unlisten = () => {
    document.removeEventListener("visibilitychange", visibility);
    window.removeEventListener("pointerdown", resume, true);
    window.removeEventListener("keydown", resume, true);
  };
  resume();
}

function release(capture) {
  capture.unlisten?.();
  if (capture.node) capture.node.port.onmessage = null;
  stop(capture.stream);
  if (capture.context && capture.context.state !== "closed") capture.context.close().catch(() => {});
}

function reason(error) {
  switch (error?.name) {
    case "NotAllowedError":
    case "SecurityError":
      return BLOCKED;
    case "NotFoundError":
    case "OverconstrainedError":
      return "No audio input device";
    case "NotReadableError":
      return "The microphone could not be opened: another app may be using it";
    case "NotSupportedError":
      return "This browser can't record from this microphone";
    default:
      return error?.message || String(error);
  }
}

/** `wanted` is an input's name. Returns an id; `mic_state` tells how it went. */
export function mic_open(wanted, onBlock) {
  const capture = { state: "", failed: false, closed: false };
  const id = nextId++;
  captures.set(id, capture);
  open(capture, wanted, onBlock).then(
    () => { capture.state = "ok"; },
    (error) => {
      console.warn("microphone:", error);
      release(capture);
      capture.state = reason(error);
    },
  );
  return id;
}

export function mic_state(id) {
  return captures.get(id)?.state ?? "closed";
}

export function mic_failed(id) {
  return captures.get(id)?.failed ?? false;
}

export function mic_close(id) {
  const capture = captures.get(id);
  if (!capture) return;
  captures.delete(id);
  capture.closed = true;
  release(capture);
}
