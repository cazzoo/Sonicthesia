//! Cover images: finding them next to a song, decoding them off the UI thread, caching the
//! textures, and the generated cover shown when there is no image.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Condvar, Mutex};

use image::RgbaImage;
use neothesia_core::design::studio::NOTE_PALETTE;

use super::button::{lerp, with_alpha};
use crate::gfx::{
    self, Color, ImageHandle, draw_rounded_rectangle, draw_rounded_rectangle_corners, pop_clip,
    push_clip,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

/// Files above this size are never decoded.
pub const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;
/// Decoded images are downscaled so their long side is at most this.
pub const MAX_SIDE: u32 = 512;
/// At most this many decoded covers are uploaded to the GPU per frame.
pub const UPLOADS_PER_FRAME: usize = 4;
/// The default cache size, in textures.
pub const DEFAULT_TEXTURES: usize = 128;
/// A queued decode that was not requested again within this many frames is dropped before it
/// starts: its card scrolled away.
pub const STALE_FRAMES: u64 = 60;
/// The "decode" result of a request dropped from the queue before decoding.
pub(crate) const CANCELLED: &str = "cancelled";

/// Pending decode requests, each with the frame it was last requested in.
#[derive(Default)]
struct Queue {
    /// Oldest request first, newest last.
    items: Vec<(PathBuf, u64)>,
    closed: bool,
}

impl Queue {
    /// Queue `path`, or refresh it as the newest request if it is already queued.
    fn push_or_touch(&mut self, path: &Path, frame: u64) {
        self.items.retain(|(p, _)| p != path);
        self.items.push((path.to_path_buf(), frame));
    }

    /// Refresh `path` as the newest request, only if it is still waiting in the queue. A path
    /// the worker already took is not queued again: that would decode it twice.
    fn touch(&mut self, path: &Path, frame: u64) {
        if let Some(i) = self.items.iter().position(|(p, _)| p == path) {
            self.items.remove(i);
            self.items.push((path.to_path_buf(), frame));
        }
    }

    /// Remove and return the requests not seen in the last [`STALE_FRAMES`] frames, then the
    /// newest request (the one on screen now), if any is left.
    fn take_next(&mut self, frame: u64) -> (Vec<PathBuf>, Option<PathBuf>) {
        let mut dropped = Vec::new();
        self.items.retain(|(p, f)| {
            let fresh = f + STALE_FRAMES >= frame;
            if !fresh {
                dropped.push(p.clone());
            }
            fresh
        });
        (dropped, self.items.pop().map(|(p, _)| p))
    }
}

struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
    /// The frame counter, advanced by `poll`.
    frame: AtomicU64,
}

/// The cover image of `midi_path`: the same stem with `.png`/`.jpg`/`.jpeg`, else `cover.*`
/// or `folder.*` in the same directory. Names and extensions match case-insensitively.
pub fn find_cover(midi_path: &Path) -> Option<PathBuf> {
    let dir = midi_path.parent()?;
    let stem = midi_path.file_stem()?.to_str()?.to_lowercase();
    // (name stem, rank): the song's own image beats `cover`, which beats `folder`.
    let rank = |name: &str| -> Option<usize> {
        let (base, ext) = name.rsplit_once('.')?;
        if !matches!(ext.to_lowercase().as_str(), "png" | "jpg" | "jpeg") {
            return None;
        }
        let base = base.to_lowercase();
        if base == stem {
            Some(0)
        } else if base == "cover" {
            Some(1)
        } else if base == "folder" {
            Some(2)
        } else {
            None
        }
    };
    let mut best: Option<(usize, PathBuf)> = None;
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let Some(r) = entry.file_name().to_str().and_then(rank) else {
            continue;
        };
        // Ties (e.g. a.png and a.JPG) break on the path so the result is stable.
        let better = best
            .as_ref()
            .is_none_or(|(br, bp)| (r, entry.path()) < (*br, bp.clone()));
        if better {
            best = Some((r, entry.path()));
        }
    }
    best.map(|(_, p)| p)
}

/// Read, validate and downscale an image file. Never panics; every failure is an `Err`.
pub fn decode(path: &Path) -> Result<RgbaImage, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("not a file".into());
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!("file too large ({} bytes)", meta.len()));
    }
    let mut reader = image::ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let rgba = reader.decode().map_err(|e| e.to_string())?.into_rgba8();
    let (w, h) = rgba.dimensions();
    let long = w.max(h);
    if long <= MAX_SIDE {
        return Ok(rgba);
    }
    let k = MAX_SIDE as f32 / long as f32;
    let nw = ((w as f32 * k).round() as u32).max(1);
    let nh = ((h as f32 * k).round() as u32).max(1);
    Ok(image::imageops::resize(
        &rgba,
        nw,
        nh,
        image::imageops::FilterType::Triangle,
    ))
}

pub enum CoverState {
    Loading,
    Ready(ImageHandle),
    Missing,
}

pub struct ImageCache {
    entries: HashMap<PathBuf, (CoverState, u64)>,
    /// Covers whose decode failed this session: never retried, even after eviction.
    failed: std::collections::HashSet<PathBuf>,
    /// The decoder thread did not start: every cover is `Missing`, so the placeholder shows.
    decoder_down: bool,
    tick: u64,
    max_textures: usize,
    shared: Arc<Shared>,
    /// Decoded images taken from the worker, waiting for their upload slot.
    pending: std::collections::VecDeque<(PathBuf, Result<RgbaImage, String>)>,
    results: Receiver<(PathBuf, Result<RgbaImage, String>)>,
}

impl Drop for ImageCache {
    fn drop(&mut self) {
        self.shared
            .queue
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .closed = true;
        self.shared.wake.notify_all();
    }
}

impl ImageCache {
    /// A cache holding at most `max_textures` covers (the default is [`DEFAULT_TEXTURES`]),
    /// with one decoder thread. The thread ends when the cache is dropped.
    pub fn new(max_textures: usize) -> Self {
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue::default()),
            wake: Condvar::new(),
            frame: AtomicU64::new(0),
        });
        let (result_tx, results) = std::sync::mpsc::channel();
        let worker = shared.clone();
        let spawned = std::thread::Builder::new()
            .name("cover-decoder".into())
            .spawn(move || {
                loop {
                    let (dropped, next) = {
                        let mut q = worker.queue.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            if q.closed {
                                return;
                            }
                            let taken = q.take_next(worker.frame.load(Ordering::Relaxed));
                            if taken.0.is_empty() && taken.1.is_none() {
                                q = worker.wake.wait(q).unwrap_or_else(|e| e.into_inner());
                            } else {
                                break taken;
                            }
                        }
                    };
                    for path in dropped {
                        if result_tx.send((path, Err(CANCELLED.to_string()))).is_err() {
                            return;
                        }
                    }
                    if let Some(path) = next {
                        // A decoder panic becomes a failed cover, not a dead worker.
                        let decoded =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                decode(&path)
                            }))
                            .unwrap_or_else(|_| {
                                log::warn!("cover decoder panicked on {}", path.display());
                                Err("decoder panicked".into())
                            });
                        if result_tx.send((path, decoded)).is_err() {
                            return;
                        }
                    }
                }
            });
        let decoder_down = spawned.is_err();
        if let Err(e) = spawned {
            log::warn!("cover decoder thread did not start: {e}");
        }
        Self {
            entries: HashMap::new(),
            failed: Default::default(),
            decoder_down,
            tick: 0,
            max_textures: max_textures.max(1),
            shared,
            pending: Default::default(),
            results,
        }
    }

    /// The state of the cover at `path`. The first request starts decoding in the
    /// background and returns `Loading`; this never blocks.
    pub fn request(&mut self, path: &Path) -> &CoverState {
        self.tick += 1;
        let tick = self.tick;
        let frame = self.shared.frame.load(Ordering::Relaxed);
        if !self.entries.contains_key(path) {
            let state = if self.decoder_down || self.failed.contains(path) {
                CoverState::Missing
            } else {
                self.queue(path, frame);
                CoverState::Loading
            };
            self.entries.insert(path.to_path_buf(), (state, tick));
        } else if matches!(self.entries.get(path), Some((CoverState::Loading, _))) {
            // Still wanted: keep it fresh as the newest request, if it has not started.
            let mut q = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
            q.touch(path, frame);
        }
        let entry = self.entries.get_mut(path).expect("just inserted");
        entry.1 = tick;
        &entry.0
    }

    fn queue(&self, path: &Path, frame: u64) {
        let mut q = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
        q.push_or_touch(path, frame);
        self.shared.wake.notify_one();
    }

    /// Take decoded images from the worker and upload them. Call once per frame, inside a
    /// gfx frame (uploading needs the egui context).
    pub fn poll(&mut self) {
        self.shared.frame.fetch_add(1, Ordering::Relaxed);
        self.poll_with(UPLOADS_PER_FRAME, |path, img| {
            let (w, h) = img.dimensions();
            match gfx::upload_image(&path.to_string_lossy(), img.as_raw(), w, h) {
                Some(handle) => CoverState::Ready(handle),
                None => CoverState::Missing,
            }
        });
    }
    pub(crate) fn poll_with(
        &mut self,
        max_uploads: usize,
        mut upload: impl FnMut(&Path, RgbaImage) -> CoverState,
    ) {
        self.pending.extend(self.results.try_iter());
        let mut uploaded = 0;
        while uploaded < max_uploads {
            let Some((path, decoded)) = self.pending.pop_front() else {
                break;
            };
            // The entry may have been evicted while it decoded.
            let Some(entry) = self.entries.get_mut(&path) else {
                continue;
            };
            if matches!(&decoded, Err(r) if r == CANCELLED) {
                // Dropped before decoding (scrolled away): forget it, a new request restarts it.
                self.entries.remove(&path);
                continue;
            }
            entry.0 = match decoded {
                Ok(img) => {
                    uploaded += 1;
                    upload(&path, img)
                }
                Err(reason) => {
                    log::debug!("cover {}: {reason}", path.display());
                    self.failed.insert(path.clone());
                    CoverState::Missing
                }
            };
        }
        self.evict();
    }

    /// Drop the least recently requested finished entries beyond the cap. Entries still
    /// loading are kept: their result is on its way.
    fn evict(&mut self) {
        while self.entries.len() > self.max_textures {
            let oldest = self
                .entries
                .iter()
                .filter(|(_, (state, _))| !matches!(state, CoverState::Loading))
                .min_by_key(|(_, (_, used))| *used)
                .map(|(p, _)| p.clone());
            match oldest {
                Some(p) => self.entries.remove(&p),
                None => break,
            };
        }
    }

    #[cfg(test)]
    pub(crate) fn insert_for_test(&mut self, path: &Path, state: CoverState) {
        self.tick += 1;
        self.entries.insert(path.to_path_buf(), (state, self.tick));
    }
    #[cfg(test)]
    pub(crate) fn queued(&self) -> usize {
        self.pending.len()
    }
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }
    #[cfg(test)]
    pub(crate) fn contains(&self, path: &Path) -> bool {
        self.entries.contains_key(path)
    }
}

/// One falling note bar of a generated cover, in fractions of the cover size.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NoteBar {
    pub x: f32,
    pub w: f32,
    pub y: f32,
    pub len: f32,
    pub alpha: f32,
}

fn fnv1a(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The palette index and note bars of the cover for `seed`: the same every time.
pub fn cover_seed(seed: &str) -> (usize, Vec<NoteBar>) {
    let mut state = fnv1a(seed);
    // splitmix64 stream, seeded by the hash.
    let mut next = move || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let mut unit =
        move |lo: f32, hi: f32| lo + (next() >> 40) as f32 / (1u64 << 24) as f32 * (hi - lo);
    let index = (fnv1a(seed) % NOTE_PALETTE.len() as u64) as usize;
    let count = 9 + (unit(0.0, 1.0) * 6.0) as usize % 6;
    let bars = (0..count)
        .map(|_| {
            let w = unit(0.04, 0.08);
            NoteBar {
                x: unit(0.0, 1.0 - w),
                w,
                y: unit(-0.1, 0.75),
                len: unit(0.25, 0.6),
                alpha: unit(0.7, 1.0),
            }
        })
        .collect();
    (index, bars)
}

/// A deterministic cover for `seed`: a tinted background with falling note bars, clipped to
/// `rect`, whose corners are rounded by `radius`.
pub fn paint_generated_cover(rect: Rect, radius: f32, seed: &str) {
    paint_generated_cover_corners(rect, [radius; 4], seed);
}

/// [`paint_generated_cover`] with a radius per corner: `[top-left, top-right, bottom-right,
/// bottom-left]`.
pub fn paint_generated_cover_corners(rect: Rect, radii: [f32; 4], seed: &str) {
    let p = theme();
    let (index, bars) = cover_seed(seed);
    let accent: Color = NOTE_PALETTE[index].into();
    draw_rounded_rectangle_corners(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radii,
        lerp(c(p.surface_raised), accent, 0.18),
    );
    push_clip(rect.x, rect.y, rect.w, rect.h);
    for b in bars {
        let w = b.w * rect.w;
        draw_rounded_rectangle(
            rect.x + b.x * rect.w,
            rect.y + b.y * rect.h,
            w,
            b.len * rect.h,
            w / 2.0,
            with_alpha(accent, b.alpha),
        );
    }
    pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn touch(dir: &Path, name: &str) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, b"x").unwrap();
        p
    }

    /// Writes the test images: ok.png (64x48), wide.jpg (2400x1000), broken.png, notes.txt.
    fn fixtures(dir: &Path) {
        RgbaImage::from_pixel(64, 48, image::Rgba([200, 80, 40, 255]))
            .save(dir.join("ok.png"))
            .unwrap();
        image::RgbImage::from_pixel(2400, 1000, image::Rgb([20, 120, 220]))
            .save(dir.join("wide.jpg"))
            .unwrap();
        fs::write(dir.join("broken.png"), [7u8, 1, 9, 200, 33, 5, 0, 0, 12]).unwrap();
        fs::write(dir.join("notes.txt"), "not an image").unwrap();
    }

    #[test]
    fn find_cover_prefers_same_stem_then_cover_then_folder() {
        let d = tempfile::tempdir().unwrap();
        let midi = touch(d.path(), "Clair de Lune.mid");
        let folder = touch(d.path(), "Folder.JPG");
        assert_eq!(find_cover(&midi), Some(folder.clone()));
        let cover = touch(d.path(), "COVER.png");
        assert_eq!(find_cover(&midi), Some(cover.clone()));
        let stem = touch(d.path(), "clair de lune.JPEG");
        assert_eq!(find_cover(&midi), Some(stem));
    }

    #[test]
    fn find_cover_none_when_absent() {
        let d = tempfile::tempdir().unwrap();
        let midi = touch(d.path(), "song.mid");
        touch(d.path(), "song.txt");
        touch(d.path(), "cover.gif");
        assert_eq!(find_cover(&midi), None);
        assert_eq!(find_cover(&d.path().join("missing/none.mid")), None);
    }

    #[test]
    fn decode_reads_a_small_png_unchanged() {
        let d = tempfile::tempdir().unwrap();
        fixtures(d.path());
        let img = decode(&d.path().join("ok.png")).unwrap();
        assert_eq!(img.dimensions(), (64, 48));
    }

    #[test]
    fn cache_missing_file_becomes_missing() {
        let d = tempfile::tempdir().unwrap();
        assert!(decode(&d.path().join("nope.png")).is_err());
    }

    #[test]
    fn cache_broken_png_becomes_missing() {
        let d = tempfile::tempdir().unwrap();
        fixtures(d.path());
        assert!(decode(&d.path().join("broken.png")).is_err());
    }

    #[test]
    fn cache_text_file_becomes_missing() {
        let d = tempfile::tempdir().unwrap();
        fixtures(d.path());
        assert!(decode(&d.path().join("notes.txt")).is_err());
    }

    #[test]
    fn oversized_file_is_rejected_before_decoding() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("huge.png");
        let f = fs::File::create(&p).unwrap();
        f.set_len(MAX_FILE_BYTES + 1).unwrap();
        let err = decode(&p).unwrap_err();
        assert!(err.contains("too large"), "{err}");
    }

    #[test]
    fn large_image_downscaled_to_max_side() {
        let d = tempfile::tempdir().unwrap();
        fixtures(d.path());
        let (w, h) = decode(&d.path().join("wide.jpg")).unwrap().dimensions();
        assert_eq!(w, MAX_SIDE);
        assert!((h as i32 - 213).abs() <= 1, "{h}");
    }

    #[test]
    fn a_request_ends_as_missing_when_the_decoder_thread_did_not_start() {
        let mut cache = ImageCache::new(8);
        cache.decoder_down = true;
        let path = Path::new("/covers/clair-de-lune.png");
        assert!(matches!(cache.request(path), CoverState::Missing));
        cache.poll_with(UPLOADS_PER_FRAME, |_, _| CoverState::Missing);
        assert!(matches!(cache.request(path), CoverState::Missing));
    }

    #[test]
    fn worker_decodes_a_request_and_reports_a_bad_file() {
        let d = tempfile::tempdir().unwrap();
        fixtures(d.path());
        let mut cache = ImageCache::new(8);
        let ok = d.path().join("ok.png");
        let bad = d.path().join("broken.png");
        assert!(matches!(cache.request(&ok), CoverState::Loading));
        assert!(matches!(cache.request(&bad), CoverState::Loading));
        let mut uploaded = Vec::new();
        for _ in 0..200 {
            cache.poll_with(UPLOADS_PER_FRAME, |p, img| {
                uploaded.push((p.to_path_buf(), img.dimensions()));
                CoverState::Missing
            });
            if matches!(cache.request(&bad), CoverState::Missing)
                && matches!(cache.request(&ok), CoverState::Missing)
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(uploaded, vec![(ok, (64, 48))]);
        assert!(matches!(cache.request(&bad), CoverState::Missing));
    }

    #[test]
    fn touch_refreshes_only_queued_paths() {
        let mut q = Queue::default();
        let p = |s: &str| PathBuf::from(s);
        q.push_or_touch(&p("a"), 1);
        q.touch(&p("a"), 5);
        q.touch(&p("taken"), 5);
        assert_eq!(
            q.items,
            vec![(p("a"), 5)],
            "a path not in the queue is not added"
        );
    }

    #[test]
    fn repeated_requests_decode_a_loading_path_once() {
        let d = tempfile::tempdir().unwrap();
        fixtures(d.path());
        let mut cache = ImageCache::new(8);
        let ok = d.path().join("ok.png");
        let mut decoded = 0;
        for _ in 0..40 {
            cache.request(&ok);
            cache.poll_with(UPLOADS_PER_FRAME, |_, _| {
                decoded += 1;
                CoverState::Missing
            });
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(decoded, 1);
        let q = cache.shared.queue.lock().unwrap();
        assert!(
            q.items.is_empty(),
            "nothing re-queued after the worker took it"
        );
    }

    #[test]
    fn a_failed_decode_is_never_retried_even_after_eviction() {
        let d = tempfile::tempdir().unwrap();
        fixtures(d.path());
        let mut cache = ImageCache::new(1);
        let bad = d.path().join("broken.png");
        cache.request(&bad);
        for _ in 0..200 {
            cache.poll_with(UPLOADS_PER_FRAME, |_, _| CoverState::Missing);
            if cache.failed.contains(&bad) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(cache.failed.contains(&bad));
        cache.entries.remove(&bad);
        assert!(matches!(cache.request(&bad), CoverState::Missing));
        assert!(cache.shared.queue.lock().unwrap().items.is_empty());
    }

    #[test]
    fn generated_cover_is_deterministic() {
        let a = cover_seed("Clair de Lune");
        assert_eq!(a, cover_seed("Clair de Lune"));
        assert_ne!(a, cover_seed("The Entertainer"));
        assert!(a.0 < NOTE_PALETTE.len());
        assert!((9..=14).contains(&a.1.len()));
        for b in &a.1 {
            assert!((0.7..=1.0).contains(&b.alpha));
            assert!(b.x >= 0.0 && b.x + b.w <= 1.0);
        }
    }

    #[test]
    fn lru_evicts_oldest_beyond_cap() {
        let mut cache = ImageCache::new(2);
        let (a, b, c3) = (PathBuf::from("a"), PathBuf::from("b"), PathBuf::from("c"));
        cache.insert_for_test(&a, CoverState::Missing);
        cache.insert_for_test(&b, CoverState::Missing);
        cache.insert_for_test(&c3, CoverState::Missing);
        cache.request(&a); // a is now the most recent
        cache.poll_with(UPLOADS_PER_FRAME, |_, _| CoverState::Missing);
        assert_eq!(cache.len(), 2);
        assert!(cache.contains(&a) && cache.contains(&c3) && !cache.contains(&b));
    }

    #[test]
    fn uploads_are_limited_per_frame() {
        let d = tempfile::tempdir().unwrap();
        fixtures(d.path());
        let mut cache = ImageCache::new(16);
        let ok = d.path().join("ok.png");
        // Six distinct paths to the same file.
        let paths: Vec<PathBuf> = (0..6)
            .map(|i| {
                let p = d.path().join(format!("c{i}.png"));
                fs::copy(&ok, &p).unwrap();
                p
            })
            .collect();
        for p in &paths {
            cache.request(p);
        }
        // Wait (bounded) until the worker has queued all six results.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while cache.queued() < 6 && std::time::Instant::now() < deadline {
            cache.poll_with(0, |_, _| CoverState::Missing);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(cache.queued(), 6, "worker did not finish in time");
        let mut n = 0;
        cache.poll_with(UPLOADS_PER_FRAME, |_, _| {
            n += 1;
            CoverState::Missing
        });
        assert_eq!(n, UPLOADS_PER_FRAME);
        cache.poll_with(UPLOADS_PER_FRAME, |_, _| {
            n += 1;
            CoverState::Missing
        });
        assert_eq!(n, 6);
    }

    #[test]
    fn queue_serves_newest_first_and_drops_stale() {
        let mut q = Queue::default();
        let p = |n: &str| PathBuf::from(n);
        q.push_or_touch(&p("old"), 1);
        q.push_or_touch(&p("a"), 100);
        q.push_or_touch(&p("b"), 100);
        q.push_or_touch(&p("c"), 101);
        // Re-requesting "a" makes it the newest.
        q.push_or_touch(&p("a"), 102);
        let (dropped, next) = q.take_next(102);
        assert_eq!(
            dropped,
            vec![p("old")],
            "not requested for more than STALE_FRAMES"
        );
        assert_eq!(next, Some(p("a")));
        assert_eq!(q.take_next(102).1, Some(p("c")));
        assert_eq!(q.take_next(102).1, Some(p("b")));
        assert_eq!(q.take_next(102), (vec![], None));
    }

    #[test]
    fn stale_queue_entries_are_forgotten_and_can_be_requested_again() {
        let d = tempfile::tempdir().unwrap();
        fixtures(d.path());
        let mut cache = ImageCache::new(8);
        let ok = d.path().join("ok.png");
        // Enqueue as `request` would, but with the frame counter already far ahead, so the
        // worker finds the request stale.
        cache
            .shared
            .frame
            .store(STALE_FRAMES + 5, Ordering::Relaxed);
        cache.entries.insert(ok.clone(), (CoverState::Loading, 1));
        cache.queue(&ok, 0);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while cache.contains(&ok) && std::time::Instant::now() < deadline {
            cache.poll_with(1, |_, _| CoverState::Missing);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(
            !cache.contains(&ok),
            "the stale request was dropped, not decoded"
        );
        // A fresh request starts over and decodes.
        assert!(matches!(cache.request(&ok), CoverState::Loading));
        let mut decoded = 0;
        for _ in 0..400 {
            cache.poll_with(UPLOADS_PER_FRAME, |_, _| {
                decoded += 1;
                CoverState::Missing
            });
            if decoded > 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(decoded, 1);
    }
}
