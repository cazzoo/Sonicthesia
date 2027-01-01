// Runs the wasm engine on the audio thread. Loaded from a blob URL by main.js.
class SonicthesiaProcessor extends AudioWorkletProcessor {
  constructor() {
    super();
    this.wasm = null;
    this.queue = [];
    this.view = null;
    this.failed = false;
    this.lastPost = -1;
    this.lastPlaying = false;
    this.port.onmessage = (e) => {
      if (e.data.type === "init") this.init(e.data);
      else this.queue.push(e.data);
    };
  }

  init({ wasm, bank, song }) {
    try {
      const started = Date.now();
      const instance = new WebAssembly.Instance(new WebAssembly.Module(wasm), {});
      const x = instance.exports;
      x.engine_new(sampleRate);
      const load = (bytes, fn) => {
        const ptr = x.alloc(bytes.byteLength);
        new Uint8Array(x.memory.buffer, ptr, bytes.byteLength).set(new Uint8Array(bytes));
        const status = fn(ptr, bytes.byteLength);
        x.dealloc(ptr, bytes.byteLength);
        return status;
      };
      if (load(bank, x.engine_load_bank) !== 0) return this.fail("bank");
      if (load(song, x.song_load) !== 0) return this.fail("song");
      const floats = (ptr, len) => new Float32Array(x.memory.buffer, ptr, len).slice();
      const notes = floats(x.song_notes_ptr(), x.song_notes_len());
      const layout = floats(x.layout_ptr(), x.layout_len());
      this.wasm = x;
      this.port.postMessage({
        type: "ready",
        loadMs: Date.now() - started,
        duration: x.song_duration(),
        notes,
        layout,
      });
    } catch (error) {
      this.fail("engine", error);
    }
  }

  fail(what, error) {
    this.failed = true;
    this.port.postMessage({ type: "error", what, detail: String(error || "") });
  }

  apply(message) {
    const x = this.wasm;
    switch (message.type) {
      case "noteOn":
        x.note_on(message.key, message.vel);
        this.port.postMessage({ type: "ack", id: message.id, frameTime: currentTime });
        return false;
      case "noteOff": x.note_off(message.key); return false;
      case "pedal": x.pedal(message.value); return false;
      case "play": x.song_play(); return true;
      case "pause": x.song_pause(); return true;
      case "seek": x.song_seek(message.seconds); return true;
      case "hand": x.song_set_hand_heard(message.hand, message.on ? 1 : 0); return true;
      default: return false;
    }
  }

  process(inputs, outputs) {
    const out = outputs[0];
    if (!this.wasm || this.failed || !out.length) return true;
    try {
      const x = this.wasm;
      let changed = false;
      for (let i = 0; i < this.queue.length; i++) changed = this.apply(this.queue[i]) || changed;
      this.queue.length = 0;

      const playing = x.song_playing() === 1;
      if (changed || playing !== this.lastPlaying || currentTime - this.lastPost >= 0.05) {
        this.lastPost = currentTime;
        this.lastPlaying = playing;
        this.port.postMessage({
          type: "position",
          position: x.song_position(),
          contextTime: currentTime,
          playing,
        });
      }

      const frames = out[0].length;
      const ptr = x.render(frames);
      // Growing the wasm memory detaches the previous buffer.
      if (!this.view || this.view.buffer !== x.memory.buffer) {
        this.view = new Float32Array(x.memory.buffer);
      }
      const view = this.view;
      const left = ptr >> 2;
      const right = left + frames;
      if (out.length === 1) {
        for (let i = 0; i < frames; i++) out[0][i] = (view[left + i] + view[right + i]) * 0.5;
      } else {
        for (let i = 0; i < frames; i++) {
          out[0][i] = view[left + i];
          out[1][i] = view[right + i];
        }
      }
    } catch (error) {
      this.fail("render", error);
    }
    return true;
  }
}

registerProcessor("sonicthesia", SonicthesiaProcessor);
