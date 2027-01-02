// Runs the synth module (the `synth-worklet` crate) on the audio thread.

class Synth extends AudioWorkletProcessor {
  constructor(options) {
    super();
    this.module = new WebAssembly.Module(options.processorOptions.wasm);
    this.start();
    this.port.onmessage = ({ data }) => this.receive(data);
  }

  /** A new instance, with nothing loaded. */
  start() {
    this.wasm = new WebAssembly.Instance(this.module, {}).exports;
    this.wasm.host_new(sampleRate);
    this.view = null;
  }

  /** Calls `use` with `data` copied into the module's memory. */
  with(data, use) {
    const ptr = this.wasm.alloc(data.byteLength);
    new Uint8Array(this.wasm.memory.buffer, ptr, data.byteLength).set(data);
    const result = use(ptr, data.byteLength);
    this.wasm.dealloc(ptr, data.byteLength);
    return result;
  }

  receive(message) {
    try {
      if (message.silence) this.wasm.silence();
      else if (message.bank) this.load(message);
      else this.with(message.command, this.wasm.command);
    } catch (error) {
      this.trapped(message.ticket, error);
    }
  }

  /** Parsing blocks the audio thread: the sound drops out for `ms`. */
  load({ ticket, bank }) {
    const started = Date.now();
    const failed = this.with(bank, (ptr, len) => this.wasm.load(ticket, ptr, len));
    const ms = Date.now() - started;
    if (!failed) {
      this.port.postMessage({ kind: "loaded", ticket, ms, memory: this.wasm.memory.buffer.byteLength });
      return;
    }
    const reason = new Uint8Array(this.wasm.memory.buffer, this.wasm.error_ptr(), this.wasm.error_len());
    // There is no TextDecoder here.
    this.port.postMessage({ kind: "error", ticket, text: String.fromCharCode(...reason.slice(0, 500)) });
  }

  /** A trap leaves the instance unusable: start again and say so. */
  trapped(ticket, error) {
    this.start();
    this.port.postMessage({ kind: "trap", ticket, text: String(error) });
  }

  process(_inputs, outputs) {
    const out = outputs[0];
    try {
      const frames = out[0].length;
      const ptr = this.wasm.render(frames);
      // Growing the wasm memory detaches the previous buffer.
      if (!this.view || this.view.buffer !== this.wasm.memory.buffer) {
        this.view = new Float32Array(this.wasm.memory.buffer);
      }
      const left = ptr >> 2;
      const right = left + frames;
      if (out.length === 1) {
        for (let i = 0; i < frames; i++) out[0][i] = (this.view[left + i] + this.view[right + i]) * 0.5;
      } else {
        for (let i = 0; i < frames; i++) {
          out[0][i] = this.view[left + i];
          out[1][i] = this.view[right + i];
        }
      }
    } catch (error) {
      this.trapped(undefined, error);
    }
    return true;
  }
}

registerProcessor("sonicthesia-synth", Synth);
