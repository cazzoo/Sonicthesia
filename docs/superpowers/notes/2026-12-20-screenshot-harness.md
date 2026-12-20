# Screenshot harness (batch 0a, Task 8)

**Working path: offscreen egui_kittest + wgpu (the primary approach). The Xvfb fallback was not needed.**

## What it does

`neothesia/src/ui/specimen.rs` has `draw_specimen(area)`, a dev-only type and colour sheet drawn
through the `gfx` shim on the 1920x1080 virtual canvas in the active theme. The ignored test
`ui::specimen::snapshot::write_specimen_pngs` renders it offscreen for Dark, Light and High contrast
and writes `design/studio-stage/0a/specimen-{dark,light,high_contrast}.png` (1920x1080 RGBA).

The test builds an `egui_kittest::Harness` (`.wgpu()`, 1920x1080 points, pixels_per_point 1.0), sets
`gfx::font_definitions()` on the context, then in the UI closure calls
`gfx::begin_frame(ctx)`, `gfx::set_virtual_camera()`, the draw code and `gfx::end_frame()`.
`harness.render()` returns the image. Any future screen can be screenshotted the same way:
copy the test, swap `draw_specimen` for the screen's `render`.

## Command

```
cargo test -p neothesia write_specimen -- --ignored
```

It needs no env vars (the test sets the theme itself, so `SONICTHESIA_DEV_THEMES` is not involved).
The binary crate has no lib target, so the harness has to live inside the crate as a test (an
`examples/` file cannot reach `crate::ui`). `neothesia/Cargo.toml` gains the dev-dependency
`egui_kittest = { version = "0.38", features = ["wgpu"] }` (dev-only, no runtime or feature-flag change).

## Environment

- Packages installed: none. The sandbox already had Mesa (`libegl-mesa0`, `libgl1-mesa-dri`,
  llvmpipe software GL) and `libvulkan1`. `xvfb` and ImageMagick `import` were also present, unused.
- wgpu picks the **GL backend** (llvmpipe via EGL). Vulkan fails with "No adapter found" because no
  Vulkan ICD (lavapipe, `mesa-vulkan-drivers`) is installed. If a machine has neither, install
  `mesa-vulkan-drivers` (or `libgl1-mesa-dri` + `libegl1`) first. `WGPU_BACKEND=gl` forces what worked here.
- Spike effort: about 10 tool calls to a working render; the timebox was never in danger.

## Timing

- First build of the test binary with the new dev-dependency: about 45 s.
- Incremental rebuild plus all three renders: about 7 s; re-running with nothing changed: about 0.7 s
  (roughly 0.1-0.2 s per screenshot).

## Limits and gotchas

- **egui_kittest panics on a missing glyph** (it sets `MissingGlyphPolicy::Panic`). The real app uses
  Tofu. The app bundles no CJK font, so CJK song titles draw as boxes in the app and panic in a
  screenshot test. The specimen therefore leaves CJK out; the star, accents, music note and arrow
  render through the fallbacks. A CJK fallback font is a separate decision for a later batch.
- Software rendering: text and AA look right, but it is not pixel-identical to the user's GPU. Use it for
  layout, colour and type review, not for sub-pixel comparison.
- It renders one static frame (`harness.run()` settles it). Animations, hover and pressed states need
  `harness.hover_at`/`key_press` style input or a custom frame count; not exercised here.
- Only the `gfx` shim's draw calls are captured. Screens needing a live `Context` (audio, MIDI, DB)
  need that built in the test; `Context::new()` was not tried.
- The test is `#[ignore]`d so `cargo test` never writes into the repo.
- `ui::specimen` carries `#[allow(dead_code)]` (only the test uses it). `ui::layout` and `ui::theme` still
  warn without their `#[allow(dead_code)]` in the non-test build (nothing in the app uses them yet), so
  those allows stay until a screen adopts them.
