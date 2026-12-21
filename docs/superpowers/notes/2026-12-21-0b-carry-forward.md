# Batch 0b kit: carry-forward notes for later batches

Batch 0b (the component kit, `neothesia/src/ui/kit/`) shipped with these open items. Later plans must pick them up.

## Must do in batch 1 (Library)

- **Duplicate cover decode.** `ImageCache::request` (`ui/kit/images.rs`) re-queues a path that is still `Loading` on every frame. The worker does not track which paths it is already decoding. As a result, a path can be decoded and uploaded twice. Fix: keep an in-flight set and only touch items that are still queued. Do this as the first step, before the Library uses covers.
- `find_cover` uses a synchronous `read_dir`. Call it once at scan time, never per frame.
- If the decoder thread fails to spawn, entries stay `Loading` forever. Map that failure to `Missing`.
- Drop the module-level `allow(dead_code)` on `ui::kit` as screens adopt the kit.

## Later batches

- Deferred tooltips paint above toasts. `kit::reset` couples to gallery textures. Both need an `app.rs` ordering change (0c, with the shell).
- The texture budget (LRU 128) is a plan decision; revisit it with real libraries.
- The toast/overlay pointer swallow hides the pointer from legacy scenes for that frame, so a drag that ends over a toast is swallowed. This goes away as scenes move to the kit.
- The reduce-motion gallery test only proves there is no panic. Add hover and press snap assertions when screens adopt the kit.
- Token hygiene: a few off-token radii and pixel literals remain in `display.rs`, `text_input.rs` and `toggle.rs`, and icon size 22 is a literal.
- "Sonic Obsidian" comments remain in `ply_scene.rs`, `ply_fonts.rs` and `header.rs`.
- Test debt: multi-byte and backspace edge cases in text fields, star and avatar edge cases, and `Ready` cover paint.
