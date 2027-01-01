# Browser latency prototype

A single HTML page that answers one question: is the sound fast enough between pressing a MIDI key
and hearing it, when the synth runs in a browser? It uses the app's synth (oxisynth, `default.sf2`)
compiled to WebAssembly and run in an AudioWorklet, with "Ode to Joy" to play along to.

## Build

Needs the `wasm32-unknown-unknown` Rust target and Python 3.

```sh
python3 web-prototype/build.py --out /tmp/web-prototype/sonicthesia-prototype.html
```

Open the file in Chrome (it works from disk, with no server and no network). Do not commit it.

## What the number means

For each note the player presses, it is the time from the input event's timestamp to the moment the
browser says the matching audio frame reaches the output (`getOutputTimestamp`). The page shows the
median of the last 20 notes, per input source.

It does **not** include:

- the delay between the finger and the event (keyboard scan, USB or Bluetooth MIDI, touch screen);
- delay after the operating system that the browser does not know about (Bluetooth headphones,
  some speakers and TVs);
- the attack of the piano sample itself.

So it is a lower bound. To check it, record the key noise and the sound with a microphone.
