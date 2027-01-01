"use strict";

const $ = (id) => document.getElementById(id);
const COLORS = {
  stage: "#141416", surface: "#1E1E22", border: "#3A3A41", text: "#F2F0EC", muted: "#A3A09A",
  white: "#E8E5DE", black: "#222226", hands: ["#F2A93B", "#7AA7FF"], player: "#4FD1C5",
};
const SOURCES = { midi: "clavier MIDI", screen: "écran", computer: "clavier d'ordinateur" };
// Physical keys, from middle C: the home row is white, the row above black.
const COMPUTER_KEYS = [
  "KeyA", "KeyW", "KeyS", "KeyE", "KeyD", "KeyF", "KeyT", "KeyG", "KeyY", "KeyH", "KeyU", "KeyJ",
  "KeyK", "KeyO", "KeyL", "KeyP", "Semicolon",
];
const TOUCH_VELOCITY = 90;
const LOOKAHEAD_SECONDS = 3;
const HISTORY = 20;

let ctx = null;
let node = null;
let ready = false;
let loadMs = 0;
let duration = 0;
let notes = new Float32Array(0);
let keys = [];
let sizing = null;
let anchor = { position: 0, contextTime: 0, playing: false };
let midiNames = [];
let midiAccess = null;
let noteId = 0;
const pending = new Map(); // note id -> { t0, source }
const held = new Map(); // key -> Set of holders
const stats = new Map(); // source -> { recent: [], last, worst, count }
let lastSource = null;
const heard = [true, true];

// ---------------------------------------------------------------- start

function bytesFrom(id) {
  const text = atob($(id).textContent.trim());
  const bytes = new Uint8Array(text.length);
  for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i);
  return bytes;
}

async function inflate(bytes) {
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Response(stream).arrayBuffer();
}

class Failure extends Error {}

function startStatus(text) {
  $("start-status").textContent = text;
}

async function start() {
  $("go").disabled = true;
  startStatus("Chargement du piano…");
  const choice = document.querySelector("input[name=latency]:checked").value;
  try {
    if (!window.isSecureContext) {
      throw new Failure("Cette page n'est pas dans un contexte sécurisé : ouvre le fichier directement ou via une adresse en https.");
    }
    if (!window.AudioContext || !window.AudioWorkletNode) {
      throw new Failure("Ce navigateur ne sait pas produire le son de cet essai (AudioWorklet manquant). Essaie avec Chrome.");
    }
    if (!window.DecompressionStream) {
      throw new Failure("Ce navigateur est trop ancien pour décompresser le piano. Essaie avec un Chrome récent.");
    }
    // Created inside the click: this is what unlocks sound.
    ctx = new AudioContext({ latencyHint: choice === "0" ? 0 : choice });
    ctx.resume();
    startMidi();
    await loadEngine();
  } catch (error) {
    console.warn(error);
    startStatus(error instanceof Failure ? error.message : "Le son n'a pas pu démarrer. Recharge la page pour réessayer.");
    if (ctx) ctx.close();
    ctx = null;
    $("go").disabled = false;
  }
}

async function loadEngine() {
  const workletUrl = URL.createObjectURL(new Blob([bytesFrom("worklet-b64")], { type: "text/javascript" }));
  try {
    await ctx.audioWorklet.addModule(workletUrl);
  } catch (error) {
    // Some browsers refuse blob modules for pages opened from disk.
    await ctx.audioWorklet.addModule("data:text/javascript;base64," + $("worklet-b64").textContent.trim());
  }
  let bank;
  try {
    bank = await inflate(bytesFrom("bank-b64"));
  } catch (error) {
    throw new Failure("Le son de piano n'a pas pu être décompressé. Recharge la page pour réessayer.");
  }
  node = new AudioWorkletNode(ctx, "sonicthesia", { numberOfInputs: 0, outputChannelCount: [2] });
  node.connect(ctx.destination);
  const analyser = ctx.createAnalyser();
  node.connect(analyser);
  window.__proto = { ctx, analyser, state: () => ({ ready, anchor, loadMs, heard, held: held.size, position: heardPosition(), stats: Object.fromEntries(stats) }) };

  await new Promise((resolve, reject) => {
    node.onprocessorerror = () => {
      const failure = new Failure("Le moteur de son s'est arrêté. Recharge la page.");
      showError(failure.message);
      reject(failure);
    };
    node.port.onmessage = (e) => onWorklet(e.data, resolve, reject);
    const wasm = bytesFrom("wasm-b64").buffer;
    const song = bytesFrom("song-b64").buffer;
    node.port.postMessage({ type: "init", wasm, bank, song }, [wasm, bank, song]);
  });
}

function showError(text) {
  $("error").textContent = text;
  resize();
}

function onWorklet(message, resolve, reject) {
  switch (message.type) {
    case "ready":
      ready = true;
      loadMs = message.loadMs;
      duration = message.duration;
      notes = message.notes;
      readLayout(message.layout);
      $("start").hidden = true;
      $("play").hidden = false;
      updateMidiStatus();
      resize();
      requestAnimationFrame(draw);
      resolve();
      break;
    case "ack":
      measure(message);
      break;
    case "position":
      anchor = message;
      $("playpause").textContent = message.playing ? "Pause" : "Jouer";
      break;
    case "error": {
      console.error(message.what, message.detail);
      const text = message.what === "bank"
        ? "Le son de piano n'a pas pu être chargé. Recharge la page pour réessayer."
        : "Le moteur de son a rencontré une erreur. Recharge la page.";
      showError(text);
      reject(new Failure(text));
      break;
    }
  }
}

function send(message) {
  if (ready) node.port.postMessage(message);
}

function wake() {
  if (ctx && ctx.state !== "running") ctx.resume();
}

// ---------------------------------------------------------------- notes played by the user

function press(key, velocity, holder, source, timeStamp) {
  if (!ready) return;
  wake();
  let holders = held.get(key);
  if (!holders) held.set(key, (holders = new Set()));
  const first = holders.size === 0;
  holders.add(holder);
  if (!first) return;
  const id = ++noteId;
  pending.set(id, { t0: timeStamp, source });
  send({ type: "noteOn", key, vel: velocity, id });
}

function release(key, holder) {
  const holders = held.get(key);
  if (!holders || !holders.delete(holder) || holders.size) return;
  held.delete(key);
  send({ type: "noteOff", key });
}

/** Releases every key held by a holder whose name starts with `prefix`. */
function releaseAll(prefix) {
  for (const [key, holders] of [...held]) {
    for (const holder of [...holders]) {
      if (holder.startsWith(prefix)) release(key, holder);
    }
  }
}

// ---------------------------------------------------------------- latency

/** The context's output timestamp, or null while the browser has none. */
function outputTimestamp() {
  const ts = ctx.getOutputTimestamp ? ctx.getOutputTimestamp() : null;
  return ts && ts.performanceTime > 0 ? ts : null;
}

function reportedDelay() {
  return (ctx.baseLatency || 0) + (ctx.outputLatency || 0);
}

function measure({ id, frameTime }) {
  const note = pending.get(id);
  if (!note) return;
  pending.delete(id);
  const ts = outputTimestamp();
  const audible = ts
    ? ts.performanceTime + (frameTime - ts.contextTime) * 1000
    : performance.now() + (frameTime - ctx.currentTime + reportedDelay()) * 1000;
  const latency = audible - note.t0;
  if (!(latency >= 0 && latency <= 1000)) return;
  let s = stats.get(note.source);
  if (!s) stats.set(note.source, (s = { recent: [], last: 0, worst: 0, count: 0 }));
  s.recent.push(latency);
  if (s.recent.length > HISTORY) s.recent.shift();
  s.last = latency;
  s.worst = Math.max(s.worst, latency);
  s.count++;
  lastSource = note.source;
  showLatency();
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = sorted.length >> 1;
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

function verdict(ms) {
  if (ms < 25) return "On ne sent pas le délai";
  if (ms <= 45) return "Jouable, à peine perceptible";
  return "Le délai se sent";
}

function showLatency() {
  const s = stats.get(lastSource);
  const m = median(s.recent);
  $("median").textContent = Math.round(m);
  $("verdict").textContent = verdict(m);
  $("stats").textContent =
    `dernier ${Math.round(s.last)} · pire ${Math.round(s.worst)} · ${SOURCES[lastSource]}`;
}

function details() {
  const ms = (s) => (s === undefined ? "inconnu" : `${(s * 1000).toFixed(1)} ms`);
  return [
    ["Fréquence", `${ctx.sampleRate} Hz`],
    ["Latence de base", ms(ctx.baseLatency)],
    ["Latence de sortie", ms(ctx.outputLatency)],
    ["Contexte sécurisé", window.isSecureContext ? "oui" : "non"],
    ["Clavier MIDI", midiNames.join(", ") || "aucun"],
    ["Chargement du moteur", `${loadMs} ms`],
    ["Navigateur", navigator.userAgent],
  ];
}

function showDetails() {
  if (!$("details").open) return;
  const list = $("info");
  list.textContent = "";
  for (const [name, value] of details()) {
    const dt = document.createElement("dt");
    const dd = document.createElement("dd");
    dt.textContent = name;
    dd.textContent = value;
    list.append(dt, dd);
  }
}

function report() {
  const lines = ["Mesures de l'essai Sonicthesia"];
  lines.push(`Réglage : ${document.querySelector("input[name=latency]:checked").value === "0" ? "son le plus réactif" : "son plus stable"}`);
  if (!stats.size) lines.push("Aucune note mesurée.");
  for (const [source, s] of stats) {
    lines.push(`${SOURCES[source]} : médiane ${Math.round(median(s.recent))} ms, dernier ${Math.round(s.last)} ms, pire ${Math.round(s.worst)} ms (${s.count} notes)`);
  }
  for (const [name, value] of details()) lines.push(`${name} : ${value}`);
  return lines.join("\n");
}

async function copyReport() {
  const text = report();
  try {
    await navigator.clipboard.writeText(text);
    $("copy-status").textContent = "Copié.";
    $("copy-text").hidden = true;
  } catch (error) {
    $("copy-text").hidden = false;
    $("copy-text").value = text;
    $("copy-text").select();
    $("copy-status").textContent = "Copie le texte ci-dessous.";
  }
}

// ---------------------------------------------------------------- MIDI

let midiProblem = "";

function updateMidiStatus() {
  $("midi-status").textContent = midiProblem
    || (midiNames.length ? `Clavier MIDI : ${midiNames.join(", ")}` : midiAccess
      ? "Aucun clavier MIDI branché : branche-le, ou joue à l'écran ou au clavier d'ordinateur."
      : "En attente de l'accès au clavier MIDI. L'écran et le clavier d'ordinateur marchent déjà.");
  // A problem is a whole sentence: never cut it short.
  $("midi-status").classList.toggle("problem", !midiNames.length);
  showDetails();
  resize();
}

function onMidi(event) {
  const [status, data1, data2] = event.data;
  const type = status & 0xf0;
  const holder = `midi:${event.target.id}:${status & 0x0f}`;
  if (type === 0x90 && data2 > 0) press(data1, data2, holder, "midi", event.timeStamp);
  else if (type === 0x80 || type === 0x90) release(data1, holder);
  else if (type === 0xb0 && data1 === 64) send({ type: "pedal", value: data2 });
}

function scanMidi() {
  const names = [];
  for (const input of midiAccess.inputs.values()) {
    if (input.state === "disconnected") {
      input.onmidimessage = null;
      releaseAll(`midi:${input.id}:`);
      send({ type: "pedal", value: 0 });
      continue;
    }
    // A property, not a listener: a replugged device never gets two handlers.
    input.onmidimessage = onMidi;
    names.push(input.name || "clavier sans nom");
  }
  midiNames = names;
  updateMidiStatus();
}

function startMidi() {
  if (midiAccess) return;
  if (!navigator.requestMIDIAccess) {
    midiProblem = "Ce navigateur ne sait pas lire les claviers MIDI : joue à l'écran ou au clavier d'ordinateur.";
    return;
  }
  navigator.requestMIDIAccess({ sysex: false }).then(
    (access) => {
      midiAccess = access;
      access.onstatechange = scanMidi;
      scanMidi();
    },
    () => {
      midiProblem = "Accès au clavier MIDI refusé : autorise-le dans les réglages du site puis recharge. L'écran et le clavier d'ordinateur marchent toujours.";
      updateMidiStatus();
    },
  );
}

// ---------------------------------------------------------------- drawing

const canvas = $("stage");
const g = canvas.getContext("2d");
let view = null; // { width, height, keyboardTop, visible: [{note, x, w, h, sharp}] }

function readLayout(flat) {
  sizing = { width: flat[0], height: flat[1] };
  keys = [];
  for (let i = 4; i < flat.length; i += 5) {
    keys.push({ note: flat[i], x: flat[i + 1], width: flat[i + 2], height: flat[i + 3], sharp: flat[i + 4] === 1 });
  }
}

/** In portrait, only the white keys around the song; otherwise the whole keyboard. */
function visibleKeys(portrait) {
  if (!portrait || !notes.length) return keys;
  let low = 127;
  let high = 0;
  for (let i = 0; i < notes.length; i += 4) {
    low = Math.min(low, notes[i + 2]);
    high = Math.max(high, notes[i + 2]);
  }
  let first = keys.findIndex((k) => k.note >= low - 2);
  while (first > 0 && keys[first].sharp) first--;
  let last = keys.findIndex((k) => k.note >= high + 2);
  if (last < 0) last = keys.length - 1;
  while (last < keys.length - 1 && keys[last].sharp) last++;
  return keys.slice(first, last + 1);
}

function resize() {
  if (!keys.length) return;
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  if (!width || !height) return;
  const ratio = window.devicePixelRatio || 1;
  canvas.width = Math.round(width * ratio);
  canvas.height = Math.round(height * ratio);
  g.setTransform(ratio, 0, 0, ratio, 0, 0);

  const portrait = window.innerHeight > window.innerWidth;
  const shown = visibleKeys(portrait);
  const whites = shown.filter((k) => !k.sharp);
  const left = whites[0].x;
  const end = whites[whites.length - 1];
  const scale = width / (end.x + end.width - left);
  const whiteWidth = whites[0].width * scale;
  const keyboardHeight = Math.min(height * 0.42, Math.max(88, Math.min(whiteWidth * 5.5, height * 0.3)));
  const keyboardTop = height - keyboardHeight;
  view = {
    width, height, keyboardTop,
    // In portrait the notes reach both edges: the song time gets a strip of its own.
    top: portrait ? 28 : 0,
    keys: shown.map((k) => ({
      note: k.note,
      sharp: k.sharp,
      x: (k.x - left) * scale,
      w: k.width * scale,
      h: (k.height / sizing.height) * keyboardHeight,
    })),
  };
  view.byNote = new Map(view.keys.map((k) => [k.note, k]));
}

/** The song time being heard now, as opposed to the time being rendered. */
function heardPosition() {
  if (!anchor.playing) return anchor.position;
  const ts = outputTimestamp();
  const contextTime = ts
    ? ts.contextTime + (performance.now() - ts.performanceTime) / 1000
    : ctx.currentTime - reportedDelay();
  return Math.min(duration, Math.max(0, anchor.position + contextTime - anchor.contextTime));
}

function roundRect(x, y, w, h, r) {
  g.beginPath();
  g.roundRect(x, y, w, h, Math.min(r, w / 2, h / 2));
  g.fill();
}

const clock = (s) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;

function draw() {
  requestAnimationFrame(draw);
  if (!view) return;
  const { width, height, keyboardTop } = view;
  const now = heardPosition();
  const perSecond = keyboardTop / LOOKAHEAD_SECONDS;

  g.fillStyle = COLORS.stage;
  g.fillRect(0, 0, width, height);
  // Octave guides.
  g.fillStyle = COLORS.surface;
  for (const k of view.keys) if (k.note % 12 === 0) g.fillRect(k.x, 0, 1, keyboardTop);

  const sounding = new Map();
  for (let i = 0; i < notes.length; i += 4) {
    const start = notes[i];
    const end = notes[i + 1];
    const key = view.byNote.get(notes[i + 2]);
    const hand = notes[i + 3];
    if (!key || end <= now || start > now + LOOKAHEAD_SECONDS) continue;
    const bottom = keyboardTop - (start - now) * perSecond;
    const top = keyboardTop - (end - now) * perSecond;
    const y = Math.max(view.top, top);
    const h = Math.min(keyboardTop, bottom) - y - 2;
    if (h > 0) {
      g.fillStyle = COLORS.hands[hand];
      roundRect(key.x + 1, y, key.w - 2, h, 5);
    }
    if (start <= now && heard[hand] && anchor.playing) sounding.set(key.note, COLORS.hands[hand]);
  }

  for (const sharp of [false, true]) {
    for (const k of view.keys) {
      if (k.sharp !== sharp) continue;
      g.fillStyle = held.has(k.note) ? COLORS.player : sounding.get(k.note) || (sharp ? COLORS.black : COLORS.white);
      roundRect(k.x + 0.5, keyboardTop, k.w - 1, k.h, 4);
    }
  }
  g.fillStyle = COLORS.border;
  g.fillRect(0, keyboardTop - 2, width, 2);

  g.font = "16px system-ui, sans-serif";
  g.textBaseline = "top";
  if (view.top) {
    g.fillStyle = COLORS.surface;
    g.fillRect(0, view.top - 1, width, 1);
  }
  // Top right: in landscape the song has no notes there.
  g.fillStyle = COLORS.muted;
  g.textAlign = "right";
  g.fillText(`${clock(now)} / ${clock(duration)}`, width - 10, 6);
  g.textAlign = "left";
}

// ---------------------------------------------------------------- touch and computer keyboard

const pointers = new Map(); // pointer id -> key or null

function keyAt(event) {
  const box = canvas.getBoundingClientRect();
  const x = event.clientX - box.left;
  const y = event.clientY - box.top - view.keyboardTop;
  if (y < 0) return null;
  const hit = (sharp) => view.keys.find((k) => k.sharp === sharp && x >= k.x && x < k.x + k.w && y < k.h);
  const key = hit(true) || hit(false);
  return key ? key.note : null;
}

function movePointer(event) {
  const holder = `ptr:${event.pointerId}`;
  const key = keyAt(event);
  const previous = pointers.get(event.pointerId);
  if (key === previous) return;
  if (previous !== null && previous !== undefined) release(previous, holder);
  pointers.set(event.pointerId, key);
  if (key !== null) press(key, TOUCH_VELOCITY, holder, "screen", event.timeStamp);
}

function endPointer(event) {
  if (!pointers.has(event.pointerId)) return;
  const key = pointers.get(event.pointerId);
  pointers.delete(event.pointerId);
  if (key !== null) release(key, `ptr:${event.pointerId}`);
}

canvas.addEventListener("pointerdown", (event) => {
  if (!view || (event.pointerType === "mouse" && event.button !== 0)) return;
  event.preventDefault();
  canvas.setPointerCapture(event.pointerId);
  movePointer(event);
});
canvas.addEventListener("pointermove", (event) => {
  if (pointers.has(event.pointerId)) movePointer(event);
});
for (const type of ["pointerup", "pointercancel", "lostpointercapture"]) canvas.addEventListener(type, endPointer);
canvas.addEventListener("contextmenu", (event) => event.preventDefault());

addEventListener("keydown", (event) => {
  const index = COMPUTER_KEYS.indexOf(event.code);
  if (index < 0 || event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
  event.preventDefault();
  press(60 + index, TOUCH_VELOCITY, `kb:${event.code}`, "computer", event.timeStamp);
});
addEventListener("keyup", (event) => {
  const index = COMPUTER_KEYS.indexOf(event.code);
  if (index >= 0) release(60 + index, `kb:${event.code}`);
});
addEventListener("blur", () => releaseAll("kb:"));

// ---------------------------------------------------------------- controls

$("go").addEventListener("click", start);
$("playpause").addEventListener("click", () => {
  wake();
  send({ type: anchor.playing ? "pause" : "play" });
});
$("restart").addEventListener("click", () => {
  wake();
  send({ type: "seek", seconds: 0 });
});
for (const hand of [0, 1]) {
  $(`hand${hand}`).addEventListener("click", () => {
    heard[hand] = !heard[hand];
    $(`hand${hand}`).setAttribute("aria-pressed", String(heard[hand]));
    send({ type: "hand", hand, on: heard[hand] });
  });
}
$("details").addEventListener("toggle", showDetails);
$("copy").addEventListener("click", copyReport);

document.addEventListener("visibilitychange", () => {
  if (!ctx) return;
  if (document.hidden) {
    send({ type: "pause" });
    releaseAll("");
    pointers.clear();
    send({ type: "pedal", value: 0 });
  } else {
    ctx.resume();
  }
});
new ResizeObserver(resize).observe(canvas);
addEventListener("resize", resize);
