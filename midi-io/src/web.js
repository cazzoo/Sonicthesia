// Web MIDI. The browser asks the player once, on their first touch or key (at once when
// they have already allowed it). Ports are found by name and by which one of that name.

let access = null;
let state = navigator.requestMIDIAccess ? "waiting" : "unsupported";
let armed = false;
let asked = false;
let nextId = 1;
/** id -> what closes it, or an output port. */
const open = new Map();

function request() {
  if (asked) return;
  asked = true;
  // SysEx drives keyboard lights; without it the keyboard still plays.
  navigator
    .requestMIDIAccess({ sysex: true })
    .catch(() => navigator.requestMIDIAccess({ sysex: false }))
    .then(
      (granted) => {
        access = granted;
        state = "ready";
      },
      (error) => {
        console.warn("MIDI access refused:", error);
        state = "denied";
      },
    );
}

export function midi_arm() {
  if (armed || state === "unsupported") return;
  armed = true;
  for (const type of ["pointerdown", "keydown"]) {
    window.addEventListener(type, request, { capture: true, once: true });
  }
  navigator.permissions
    ?.query({ name: "midi", sysex: true })
    .then((permission) => {
      if (permission.state === "granted") request();
    })
    .catch(() => {});
}

export function midi_state() {
  return state;
}

const ports = (map) => (map ? [...map.values()].filter((port) => port.state === "connected") : []);
const names = (map) => ports(map).map((port) => port.name ?? "");

export function midi_input_names() {
  return names(access?.inputs);
}

export function midi_output_names() {
  return names(access?.outputs);
}

/** Returns an id, or 0 when there is no such port. */
export function midi_open_input(name, occurrence, callback) {
  const port = ports(access?.inputs).filter((p) => (p.name ?? "") === name)[occurrence];
  if (!port) return 0;
  const handler = (event) => {
    callback(event.data, Math.max(0, performance.now() - event.timeStamp));
  };
  // Setting the handler opens the port.
  port.onmidimessage = handler;
  const id = nextId++;
  open.set(id, () => {
    if (port.onmidimessage === handler) port.onmidimessage = null;
  });
  return id;
}

/** `index` in `midi_output_names()`. Returns an id, or 0. */
export function midi_open_output(index) {
  const port = ports(access?.outputs)[index];
  if (!port) return 0;
  const id = nextId++;
  open.set(id, port);
  return id;
}

/** Returns why it could not be sent, or "". */
export function midi_send(id, bytes) {
  const port = open.get(id);
  if (!port || port.state !== "connected") return "the MIDI port is gone";
  try {
    port.send(bytes);
    return "";
  } catch (error) {
    return String(error);
  }
}

export function midi_close(id) {
  const entry = open.get(id);
  open.delete(id);
  if (typeof entry === "function") entry();
}
