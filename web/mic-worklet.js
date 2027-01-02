// Gathers the microphone's mono samples into blocks and posts them to the page (the game's
// note detector runs there).

/** About 10 ms: half of what the detector waits for between two looks. */
const BLOCK = 512;

class Mic extends AudioWorkletProcessor {
  constructor() {
    super();
    this.block = new Float32Array(BLOCK);
    this.filled = 0;
  }

  process(inputs) {
    // No channel once the track has ended.
    const samples = inputs[0]?.[0];
    if (!samples) return true;
    for (let i = 0; i < samples.length; i++) {
      this.block[this.filled++] = samples[i];
      if (this.filled === BLOCK) {
        this.port.postMessage(this.block, [this.block.buffer]);
        this.block = new Float32Array(BLOCK);
        this.filled = 0;
      }
    }
    return true;
  }
}

registerProcessor("sonicthesia-mic", Mic);
