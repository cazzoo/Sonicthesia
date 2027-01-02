# LUMI protocol reference

Derived from hyperb1iss/blocksd (ISC licence, see BLOCKSD-LICENSE).

- PROTOCOL.md: byte-level host protocol spec
- golden.txt: reference SysEx vectors produced with blocksd's encoders (gen.py)
- lumi_led_program.bin: pre-assembled LittleFoot per-key LED renderer (144 B), uploaded by the game

Not yet verified against hardware by this project.
- Factory SysEx (colour mode, brightness, octave, strike/pressure sensitivity, fixed velocity): see https://github.com/benob/LUMI-lights/blob/master/SYSEX.txt (no licence on that repo, so it is linked, not copied)

## Running the probe

`--lumi-probe` is a text-only diagnostic: no window, nothing saved. Close other apps that use the LUMI, then:

```sh
cargo try master -- --lumi-probe   # or a pull request number
cargo run -p neothesia --release -- --lumi-probe
```

Answer each question by pressing the lowest key for yes, or wait 10 s for no. Send back the block between `copy from here` and `to here`.

On Windows a release `neothesia.exe` started by hand has no console and shows nothing: start it through `cargo try`, or redirect its output to a file.

### The settings stages

They check whether the keyboard obeys its own colour mode and brightness messages, once before the light program is uploaded and once after it ended. Each asks whether the keys went from a rainbow to dark, trying the addresses 0x37 (the one the app uses), 0 and 63 until one works. The colour mode and brightness read beforehand are put back at the end; if the keyboard did not report them, choose your colours again in the app.

| Verdict | Meaning |
| --- | --- |
| settings work before and after the light program | The messages arrive and are obeyed, at the address named in each stage. |
| the LUMI ignores its light settings after the light program ran | Something the light program or API mode leaves behind stops them. |
| the LUMI never reacted to the settings | No tried address worked, or the messages do not reach the keyboard. |
| settings work only after the light program ran | Not expected; send the whole summary. |
| unknown (a settings stage did not run) | The LUMI disconnected or a stage was interrupted. |

The summary also lists the reported values and the topology index bits of the replies.

### Reported elsewhere, not verified by us

A blocksd user reported ([hyperb1iss/blocksd issue 24](https://github.com/hyperb1iss/blocksd/issues/24); Piano M, firmware 1.3.9, Windows) that the device used topology index 63, and that its keys stayed dim after a session until it was power-cycled.
