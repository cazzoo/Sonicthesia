//! A grand staff scrolling past a fixed playing line, alone or above the falling notes.
//!
//! The clefs, key and time signature stay on the left. Positions come from the engraving in
//! staff spaces and time from its `x_at`, so the staff follows the song wherever it goes:
//! waiting, looping, seeking or before the first note.

use neothesia_core::design::studio::{TextStyle, text_scale};
use sheet_model::engrave::{Engraving, Item, Shape, TREBLE_TOP};

use super::sheet_layout::{SheetLayout, is_head};
use super::{ViewFrame, falling};
use crate::gfx::{
    Color, Vec2, draw_circle, draw_convex, draw_glyph, draw_gradient_rect_across, draw_line,
    draw_note_name, draw_polyline, draw_rectangle, draw_rounded_rectangle, draw_styled,
    note_name_width, pop_clip, push_clip, text_width, with_opacity,
};
use crate::scene::play_hud::layout::hud_layout;
use crate::ui::kit::button::with_alpha;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

/// Px in a staff space, at least and at most.
const MIN_SPACE: f32 = 12.0;
const MAX_SPACE: f32 = 26.0;
/// The staff is sized as if it were at least this many spaces high.
const MIN_HEIGHT: f32 = 20.0;
/// The playing line is this many spaces right of the clefs and signatures,
const LINE_AFTER: f32 = 5.0;
/// with a band this wide around the head on it.
const BAND_W: f32 = 2.4;
/// What scrolls under the header is gone over this many spaces.
const FADE: f32 = 1.5;
const HALO_RADIUS: f32 = 1.25;
const HALO_ALPHA: f32 = 0.35;
const PAST_ALPHA: f32 = 0.4;
const LINE_ALPHA: f32 = 0.6;
/// Staff lines, in spaces.
const STAFF_LINE: f32 = 0.11;
const HEAD_W: f32 = 1.18;
/// Lines wider than this lying flat are ledger lines, not triplet brackets.
const LEDGER_MIN: f32 = 0.12;
/// A file that sits worse than this on the grid is told so.
const APPROXIMATE_BELOW: f32 = 0.6;
/// The staff's share of the canvas height above the falling notes.
const DUO_SHARE: f32 = 0.34;
/// The tuplet digit 3.
const TUPLET_3: char = '\u{E883}';
const TUPLET_3_W: f32 = 1.2;

/// Where the staff may be drawn, between the parts of the HUD and above the keys.
fn area(frame: &ViewFrame, duo: bool) -> Rect {
    let (w, h) = frame.canvas;
    let hud = hud_layout(w, h, frame.keyboard.y, text_scale());
    let right = w - 32.0;
    if duo {
        let (x, y) = (hud.score_card.right() + 24.0, hud.pill.bottom() + 12.0);
        Rect::new(x, y, right - x, h * DUO_SHARE)
    } else {
        let x = hud.timeline_track.right() + 32.0;
        let y = hud.hands[0].bottom() + 22.0;
        Rect::new(x, y, right - x, (frame.keyboard.y - 14.0 - y).max(0.0))
    }
}

/// The staff on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Placement {
    area: Rect,
    /// Px between two staff lines.
    space: f32,
    /// The y of the top line of the treble staff.
    origin_y: f32,
    /// The right edge of the clefs and signatures.
    header_right: f32,
    /// Where the column due now stands.
    play_x: f32,
}

impl Placement {
    fn new(area: Rect, engraving: &Engraving, header_w: f32) -> Self {
        let top = engraving.top.min(TREBLE_TOP - 1.5);
        let bottom = engraving.bottom.max(engraving.bass_top + 5.5);
        let height = (bottom - top).max(MIN_HEIGHT);
        let space = (area.h / height).clamp(MIN_SPACE, MAX_SPACE);
        // Too tall even so: keep the two staves in the middle and cut the far notes.
        let middle = if height * space > area.h + 0.5 {
            (TREBLE_TOP + engraving.bass_top + 4.0) / 2.0
        } else {
            (top + bottom) / 2.0
        };
        let header_right = area.x + header_w * space;
        Self {
            area,
            space,
            origin_y: area.y + area.h / 2.0 - middle * space,
            header_right,
            play_x: header_right + LINE_AFTER * space,
        }
    }

    fn x(&self, item_x: f32, now_x: f32) -> f32 {
        self.play_x + (item_x - now_x) * self.space
    }

    fn y(&self, y: f32) -> f32 {
        self.origin_y + y * self.space
    }

    /// The engraving's x at the screen's `x`.
    fn engraved(&self, x: f32, now_x: f32) -> f32 {
        now_x + (x - self.play_x) / self.space
    }

    /// The seconds from the header to the playing line, and from there to the right edge.
    fn window(&self, engraving: &Engraving, now: f32) -> (f32, f32) {
        let now_x = engraving.x_at(now);
        let from = engraving.secs_at(self.engraved(self.header_right, now_x));
        let to = engraving.secs_at(self.engraved(self.area.right(), now_x));
        ((now - from).max(0.0), (to - now).max(0.0))
    }
}

/// The top of the falling notes under the staff.
fn split_y(frame: &ViewFrame) -> f32 {
    area(frame, true).bottom() + 6.0
}

pub(super) fn window_secs(frame: &ViewFrame, sheet: &SheetLayout) -> (f32, f32) {
    let placement = Placement::new(area(frame, false), &sheet.engraving, sheet.header_w);
    placement.window(&sheet.engraving, frame.time())
}

/// With the staff above, the falling half says what is shown.
pub(super) fn duo_window_secs(frame: &ViewFrame) -> (f32, f32) {
    let falling_height = (frame.keyboard.y - split_y(frame)).max(0.0);
    (0.0, falling_height / frame.fall_speed())
}

pub(super) fn render(frame: &ViewFrame, sheet: &SheetLayout) {
    draw_staff(frame, sheet, area(frame, false));
}

pub(super) fn render_duo(frame: &ViewFrame, sheet: &SheetLayout) {
    let staff = area(frame, true);
    let (w, h) = frame.canvas;
    let split = split_y(frame);
    push_clip(0.0, split, w, h - split);
    falling::render(frame);
    pop_clip();
    draw_staff(frame, sheet, staff);
    // From right of the note map: nothing of the HUD is crossed out.
    let left = hud_layout(w, h, frame.keyboard.y, text_scale())
        .timeline_track
        .right()
        + 32.0;
    draw_rectangle(left, split - 2.0, w - left, 2.0, c(theme().border));
}

fn draw_staff_lines(p: &Placement, bass_top: f32, from: f32, to: f32) {
    let colour = with_alpha(c(theme().text_muted), LINE_ALPHA);
    let width = (STAFF_LINE * p.space).max(1.0);
    for top in [TREBLE_TOP, bass_top] {
        for line in 0..5 {
            let y = p.y(top + line as f32) - width / 2.0;
            draw_rectangle(from, y, to - from, width, colour);
        }
    }
}

fn draw_shape(item: &Item, x: f32, y: f32, space: f32, colour: Color) {
    let px = |v: f32| v * space;
    match item.shape {
        Shape::Glyph(glyph) => draw_glyph(glyph.codepoint(), x, y, space, colour),
        Shape::Line { dx, dy, width } => {
            let width = px(width).max(1.0);
            if dx == 0.0 {
                let top = y + px(dy.min(0.0));
                draw_rectangle(x - width / 2.0, top, width, px(dy.abs()), colour);
            } else if dy == 0.0 {
                draw_rectangle(x, y - width / 2.0, px(dx), width, colour);
            } else {
                draw_line(x, y, x + px(dx), y + px(dy), width, colour);
            }
        }
        Shape::Beam { dx, dy, thick } => {
            let half = px(thick) / 2.0;
            let (x1, y1) = (x + px(dx), y + px(dy));
            draw_convex(
                &[
                    Vec2::new(x, y - half),
                    Vec2::new(x1, y1 - half),
                    Vec2::new(x1, y1 + half),
                    Vec2::new(x, y + half),
                ],
                colour,
            );
        }
        Shape::Tie { dx, up } => {
            let bulge = px((0.25 + dx * 0.06).min(0.9)) * if up { -1.0 } else { 1.0 };
            // A quadratic curve reaches half way to its control point.
            let points: Vec<Vec2> = (0..=16)
                .map(|i| {
                    let t = i as f32 / 16.0;
                    Vec2::new(x + px(dx) * t, y + bulge * 4.0 * t * (1.0 - t))
                })
                .collect();
            draw_polyline(&points, px(0.16), colour);
        }
        Shape::Triplet { dx } => {
            let centre = x + px(dx) / 2.0;
            draw_glyph(
                TUPLET_3,
                centre - px(TUPLET_3_W) / 2.0,
                y + px(0.75),
                space,
                colour,
            );
        }
    }
}

/// The colour of an item that belongs to no note.
fn plain_colour(item: &Item) -> Color {
    let pal = theme();
    let is_line = match item.shape {
        // Bar lines, and the ledger lines.
        Shape::Line { dy, width, .. } => item.staff.is_none() || (dy == 0.0 && width > LEDGER_MIN),
        _ => false,
    };
    if is_line {
        with_alpha(c(pal.text_muted), LINE_ALPHA)
    } else {
        c(pal.text)
    }
}

/// Names under or above the heads, away from the stem; one that would cover another is left
/// out.
struct Names {
    taken: Vec<Rect>,
}

impl Names {
    fn place(&mut self, rect: Rect) -> bool {
        let free = self.taken.iter().all(|o| {
            rect.x >= o.right()
                || o.x >= rect.right()
                || rect.y >= o.bottom()
                || o.y >= rect.bottom()
        });
        if free {
            self.taken.push(rect);
        }
        free
    }
}

fn draw_staff(frame: &ViewFrame, sheet: &SheetLayout, area: Rect) {
    let engraving = &sheet.engraving;
    let p = Placement::new(area, engraving, sheet.header_w);
    let (space, bg) = (p.space, c(theme().bg));
    let now = frame.time();
    let now_x = engraving.x_at(now);
    let song = frame.song;

    // Under the header and its fade the lines are drawn last, over what goes under them.
    let faded_to = p.header_right + FADE * space;
    push_clip(area.x, area.y, area.w, area.h);
    // The band the heads cross, under the staff lines.
    let band_top = p.y(TREBLE_TOP - 2.0);
    draw_rounded_rectangle(
        p.play_x + (HEAD_W - BAND_W) / 2.0 * space,
        band_top,
        BAND_W * space,
        p.y(engraving.bass_top + 6.0) - band_top,
        space * 0.5,
        c(theme().accent_soft),
    );
    draw_staff_lines(&p, engraving.bass_top, faded_to, area.right());

    let items = engraving.items_between(
        p.engraved(area.x, now_x) - 2.0,
        p.engraved(area.right(), now_x) + 2.0,
    );
    let first = match items.first() {
        Some(item) => engraving.items.partition_point(|i| i.x < item.x),
        None => 0,
    };
    let shown = items.iter().zip(&sheet.info[first..]);

    // Halos under every sign.
    for (item, info) in shown.clone() {
        let Some(note) = info.note.map(|n| &sheet.notes[n as usize]) else {
            continue;
        };
        let start = note.start.as_secs_f32();
        if is_head(item.shape) && start <= now && now < info.end_secs && item.x <= now_x + 0.5 {
            let fill = song.look_of(note).fill;
            let colour = Color::from_rgba(fill[0], fill[1], fill[2], 255);
            with_opacity(song.opacity_of(note), || {
                draw_circle(
                    p.x(item.x + HEAD_W / 2.0, now_x),
                    p.y(item.y),
                    HALO_RADIUS * space,
                    with_alpha(colour, HALO_ALPHA),
                );
            });
        }
    }

    let mut heads = Vec::new();
    for (item, info) in shown {
        let (x, y) = (p.x(item.x, now_x), p.y(item.y));
        let past = if info.end_secs <= now {
            PAST_ALPHA
        } else {
            1.0
        };
        match info.note.map(|n| &sheet.notes[n as usize]) {
            // Heads, accidentals and dots take the note's colour; every head is solid, as a
            // hollow one means a half note.
            Some(note) if matches!(item.shape, Shape::Glyph(_)) => {
                let fill = song.look_of(note).fill;
                let colour = Color::from_rgba(fill[0], fill[1], fill[2], 255);
                let alpha = past * song.opacity_of(note);
                with_opacity(alpha, || draw_shape(item, x, y, space, colour));
                if is_head(item.shape) && song.labels() {
                    heads.push((x, y, info.stem_up, note.note, alpha));
                }
            }
            _ => with_opacity(past, || {
                draw_shape(item, x, y, space, plain_colour(item));
            }),
        }
    }

    let style = TextStyle::Caption;
    let line = style.spec().line_height;
    let mut names = Names { taken: Vec::new() };
    for (x, y, stem_up, pitch, alpha) in heads {
        let name = song.name_of(pitch);
        let width = note_name_width(&name, style);
        let centre = x + HEAD_W / 2.0 * space;
        let top = if stem_up {
            y + 0.6 * space
        } else {
            y - 0.6 * space - line * 0.8
        };
        if names.place(Rect::new(
            centre - width / 2.0,
            top,
            width + 2.0,
            line * 0.8,
        )) {
            let baseline = top + line * 0.4 + style.spec().size * 0.36;
            with_opacity(alpha, || {
                draw_note_name(&name, centre, baseline, style, c(theme().text));
            });
        }
    }

    // The clefs and signatures, over what has scrolled past them.
    draw_rectangle(area.x, area.y, p.header_right - area.x, area.h, bg);
    draw_gradient_rect_across(
        Rect::new(p.header_right, area.y, faded_to - p.header_right, area.h),
        bg,
        with_alpha(bg, 0.0),
    );
    draw_staff_lines(&p, engraving.bass_top, area.x, faded_to);
    let header = engraving.header(now);
    draw_rectangle(
        area.x,
        p.y(TREBLE_TOP),
        (0.16 * space).max(1.0),
        p.y(header.bass_top + 4.0) - p.y(TREBLE_TOP),
        with_alpha(c(theme().text_muted), LINE_ALPHA),
    );
    for item in &header.items().0 {
        let x = area.x + item.x * space;
        draw_shape(item, x, p.y(item.y), space, c(theme().text));
    }

    if sheet.fit < APPROXIMATE_BELOW {
        let text = "Approximate score";
        let style = TextStyle::Caption;
        draw_styled(
            text,
            area.right() - text_width(text, style),
            area.bottom() - style.spec().line_height,
            style,
            c(theme().text_muted),
        );
    }
    pop_clip();
}

#[cfg(test)]
mod tests {
    use super::super::sheet_layout::tests::file;
    use super::*;
    use crate::coach::bars::BarMap;
    use crate::render::note_view::{self, key_fills, place_keys};
    use crate::render::ply::piano_keyboard::KeyboardFrame;
    use crate::render::ply::piano_keyboard::PianoKeyboardRenderer;
    use crate::render::ply::waterfall::PlyWaterfallRenderer;
    use midi_file::HandMap;
    use neothesia_core::config::Config;
    use neothesia_core::config::NoteView;
    use std::time::{Duration, Instant};

    fn layout() -> SheetLayout {
        let notes: Vec<(u32, u32, u8)> = (0..64).map(|i| (i, 1, 60 + (i % 12) as u8)).collect();
        let file = file(&notes, 0);
        SheetLayout::build(&file, &HandMap::detect(&file), &[]).expect("a sheet")
    }

    const AREA: Rect = Rect::new(112.0, 290.0, 1776.0, 540.0);

    #[test]
    fn the_staff_is_sized_and_centred_in_its_area() {
        let sheet = layout();
        let p = Placement::new(AREA, &sheet.engraving, sheet.header_w);
        assert!((MIN_SPACE..=MAX_SPACE).contains(&p.space), "{}", p.space);
        let top = sheet.engraving.top.min(-1.5);
        let bottom = sheet.engraving.bottom.max(sheet.engraving.bass_top + 5.5);
        assert!((p.y(top) - AREA.y - (AREA.bottom() - p.y(bottom))).abs() < 1e-3);
        assert_eq!(p.header_right, AREA.x + sheet.header_w * p.space);
        assert_eq!(p.play_x, p.header_right + 5.0 * p.space);

        // Too low for the smallest space: the staves stay in the middle.
        let low = Rect::new(112.0, 290.0, 1776.0, 100.0);
        let p = Placement::new(low, &sheet.engraving, sheet.header_w);
        assert_eq!(p.space, MIN_SPACE);
        let middle = p.y((sheet.engraving.bass_top + 4.0) / 2.0);
        assert!((middle - (low.y + 50.0)).abs() < 1e-3);
    }

    #[test]
    fn the_column_due_now_stands_on_the_playing_line_at_any_time() {
        let sheet = layout();
        let e = &sheet.engraving;
        let p = Placement::new(AREA, e, sheet.header_w);
        // Before the song, at its start, in it and past its end.
        for now in [-3.0f32, 0.0, 7.25, 500.0] {
            let now_x = e.x_at(now);
            assert!((p.x(e.x_at(now), now_x) - p.play_x).abs() < 1e-2);
            assert!(p.x(e.x_at(now + 0.5), now_x) > p.play_x);
            assert!((p.engraved(p.play_x, now_x) - now_x).abs() < 1e-3);
            let (behind, ahead) = p.window(e, now);
            assert!(behind > 0.0 && ahead > behind, "{now}: {behind} {ahead}");
            let right = p.x(e.x_at(now + ahead), now_x);
            assert!((right - AREA.right()).abs() < 0.5, "{right}");
        }
    }

    #[test]
    fn a_name_that_would_cover_another_is_left_out() {
        let mut names = Names { taken: Vec::new() };
        assert!(names.place(Rect::new(0.0, 0.0, 20.0, 10.0)));
        assert!(!names.place(Rect::new(10.0, 5.0, 20.0, 10.0)));
        assert!(names.place(Rect::new(20.0, 0.0, 20.0, 10.0)), "touching");
        assert!(names.place(Rect::new(0.0, 10.0, 20.0, 10.0)));
    }

    /// The box of what is drawn over a black canvas: left, top, right, bottom.
    fn inked(image: &image::RgbaImage) -> [f32; 4] {
        let mut found = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for (x, y, p) in image.enumerate_pixels() {
            if p.0[0] > 127 {
                found[0] = found[0].min(x as f32);
                found[1] = found[1].min(y as f32);
                found[2] = found[2].max(x as f32 + 1.0);
                found[3] = found[3].max(y as f32 + 1.0);
            }
        }
        found
    }

    #[test]
    #[ignore = "renders offscreen; needs a GPU adapter"]
    fn a_glyph_stands_with_its_origin_on_the_point_given() {
        use crate::scene::playing::snapshots::render_png;
        use neothesia_core::design::studio::ThemeKind;
        use sheet_model::engrave::Glyph;

        let (x, y, space) = (400.0, 500.0, 50.0);
        // Bravura's own boxes, in spaces right of and above the origin.
        for (glyph, [left, bottom, right, top]) in [
            (Glyph::HeadBlack, [0.0, -0.5, 1.18, 0.5]),
            (Glyph::TrebleClef, [0.0, -2.632, 2.684, 4.392]),
        ] {
            let image = render_png(1920.0, ThemeKind::Dark, 100, None, || {
                crate::gfx::draw_rectangle(
                    0.0,
                    0.0,
                    1920.0,
                    1080.0,
                    Color::new(0.0, 0.0, 0.0, 1.0),
                );
                draw_glyph(
                    glyph.codepoint(),
                    x,
                    y,
                    space,
                    Color::new(1.0, 1.0, 1.0, 1.0),
                );
            });
            let wanted = [
                x + left * space,
                y - top * space,
                x + right * space,
                y - bottom * space,
            ];
            let found = inked(&image);
            for (found, wanted) in found.iter().zip(wanted) {
                assert!(
                    (found - wanted).abs() <= 2.0,
                    "{glyph:?}: {found} for {wanted}"
                );
            }
        }
    }

    /// Draw `view` of `file` with its keyboard at each of `times`, without a GPU; what one
    /// frame takes.
    fn draw_at(
        view: NoteView,
        file: &midi_file::MidiFile,
        sheet: &SheetLayout,
        times: &[f32],
    ) -> Duration {
        let mut config = Config::for_tests();
        config.set_note_labels(true);
        let layout = piano_layout::KeyboardLayout::from_range(
            piano_layout::Sizing::new(40.0, 120.0),
            piano_layout::KeyboardRange::new(config.piano_range()),
        );
        let mut song = PlyWaterfallRenderer::new();
        song.initialize(&file.tracks, &[], &[], &config, &layout);
        let hands = HandMap::detect(file);
        song.set_hands(Some(Box::new(move |n: &midi_file::MidiNote| {
            hands.hand_of(n)
        })));
        let bars = BarMap::from_file(file);
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::gfx::font_definitions());

        // One keyboard for all the frames, placed each frame as the scene does.
        let mut keyboard = None;
        let mut spent = Duration::ZERO;
        for &time in times {
            song.update(time);
            ctx.run_ui(egui::RawInput::default(), |ui| {
                crate::gfx::begin_frame(ui.ctx());
                crate::gfx::set_virtual_camera(1920.0);
                let keyboard = keyboard
                    .get_or_insert_with(|| PianoKeyboardRenderer::new(layout.clone(), &config));
                let started = Instant::now();
                let frame = place_keys(view, Some(&song), (1920.0, 1080.0), 1080.0, 1.0);
                keyboard.set_frame(frame);
                let keys = keyboard.key_spans();
                let range = match frame {
                    Some(KeyboardFrame::Upright { low, high, .. }) => Some((low, high)),
                    _ => None,
                };
                let frame = ViewFrame {
                    song: &song,
                    canvas: (1920.0, 1080.0),
                    keyboard: keyboard.rect(),
                    keys: &keys,
                    bars: &bars,
                    sheet: Some(sheet),
                    reduce_motion: false,
                    range,
                    large: true,
                    waiting: &[],
                    wait_mode: false,
                    wobble_secs: time,
                };
                note_view::render(view, &frame);
                keyboard.render_filled(key_fills(view, &frame).as_ref());
                spent += started.elapsed();
                crate::gfx::end_frame();
            })
            .textures_delta
            .clear();
        }
        spent / times.len().max(1) as u32
    }

    #[test]
    fn every_view_draws_an_empty_and_a_one_note_song() {
        let one = file(&[(0, 1, 72)], 0);
        let sheet = SheetLayout::build(&one, &HandMap::detect(&one), &[]).expect("a sheet");
        for song in [file(&[], 0), one] {
            for view in NoteView::ALL {
                draw_at(view, &song, &sheet, &[-3.0, 0.0, 0.25, 1.0e4]);
            }
        }
    }

    /// `cargo test --release -p neothesia time_a_long_sheet -- --ignored --nocapture`
    #[test]
    #[ignore = "prints a timing; run it in release"]
    fn time_a_long_sheet() {
        // 20,000 notes, four to a quarter.
        let notes: Vec<(u32, u32, u8)> = (0..20_000)
            .map(|i| (i / 4, 1, 48 + ((i % 4) * 7 + i / 4 % 5) as u8))
            .collect();
        let file = file(&notes, 0);
        let started = Instant::now();
        let sheet = SheetLayout::build(&file, &HandMap::detect(&file), &[]).expect("a sheet");
        println!("build: {:?}, {} items", started.elapsed(), sheet.info.len());

        let times: Vec<f32> = (0..200).map(|i| 10.0 + i as f32 * 7.0).collect();
        for view in NoteView::ALL {
            println!(
                "{}: {:?} a frame",
                view.label(),
                draw_at(view, &file, &sheet, &times)
            );
        }
    }
}
