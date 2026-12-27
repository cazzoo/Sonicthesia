//! Snapshots of the earlier screens at 130 % text.

use neothesia_core::design::studio::with_text_scale;

/// The eight shots committed next to the mockups; the others (1440 wide, other tabs) are only
/// written when `TEXT_SCALE_ALL` is set.
const COMMITTED: [&str; 8] = [
    "home-130-dark.png",
    "library-130-dark.png",
    "song-details-130-dark.png",
    "learn-today-130-light.png",
    "profile-130-dark.png",
    "community-130-dark.png",
    "settings-accessibility-130-high_contrast.png",
    "first-run-130-dark.png",
];

/// `TEXT_SCALE_PNG_DIR=$PWD/design/studio-stage/5 cargo test -p neothesia write_text_scale_pngs -- --ignored`
/// (an absolute path: tests run inside `neothesia/`).
#[test]
#[ignore = "writes PNGs; needs a GPU adapter"]
fn write_text_scale_pngs() {
    let out = std::env::var_os("TEXT_SCALE_PNG_DIR")
        .map(std::path::PathBuf::from)
        .expect("set TEXT_SCALE_PNG_DIR to the directory to write into");
    std::fs::create_dir_all(&out).unwrap();
    let all = std::env::var_os("TEXT_SCALE_ALL").is_some();
    // 100 renders the same screens unscaled, to compare a defect against the baseline.
    let pct = std::env::var("TEXT_SCALE_PCT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(130);
    let screens: [fn() -> Vec<(&'static str, image::RgbaImage)>; 11] = [
        super::home::text_scale_shots,
        super::library::text_scale_shots,
        super::song_details::text_scale_shots,
        super::learn::text_scale_shots,
        super::course::text_scale_shots,
        super::profile::text_scale_shots,
        super::score::text_scale_shots,
        super::create::text_scale_shots,
        super::community::text_scale_shots,
        super::settings::text_scale_shots,
        super::first_run::text_scale_shots,
    ];
    for screen in screens {
        for (name, image) in with_text_scale(pct, screen) {
            if all || COMMITTED.contains(&name) {
                image.save(out.join(name)).unwrap();
            }
        }
    }
}
