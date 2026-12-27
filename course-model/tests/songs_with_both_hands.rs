//! Checks on the bundled "Songs with both hands" course.

use std::collections::HashSet;
use std::path::PathBuf;

use course_model::generate::lesson_notes;
use course_model::model::{Course, Lesson, NoteSource, TECHNIQUE_TAGS};
use course_model::notation::value_beats;
use course_model::parse_course;
use course_model::smf::{Hand, LessonNote, read_smf, render_smf};

const TOL: f32 = 1e-3;

fn load(name: &str) -> Course {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../assets/courses")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    parse_course(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn course() -> Course {
    load("songs_with_both_hands.ron")
}

fn notes_of(lesson: &Lesson) -> Vec<LessonNote> {
    lesson_notes(lesson).unwrap_or_else(|e| panic!("{}: {e}", lesson.id))
}

/// Onset groups of one hand, sorted by start: (start in beats, pitches that start together).
fn onset_groups(notes: &[LessonNote], hand: Hand) -> Vec<(f32, Vec<u8>)> {
    let mut hand_notes: Vec<&LessonNote> = notes.iter().filter(|n| n.hand == hand).collect();
    hand_notes.sort_by(|a, b| a.start_beats.total_cmp(&b.start_beats));
    let mut groups: Vec<(f32, Vec<u8>)> = Vec::new();
    for n in hand_notes {
        match groups.last_mut() {
            Some((start, pitches)) if (n.start_beats - *start).abs() < TOL => pitches.push(n.pitch),
            _ => groups.push((n.start_beats, vec![n.pitch])),
        }
    }
    groups
}

/// Smallest distance in semitones between a note of `a` and a note of `b`.
fn min_gap(a: &[u8], b: &[u8]) -> i32 {
    a.iter()
        .flat_map(|&x| b.iter().map(move |&y| (x as i32 - y as i32).abs()))
        .min()
        .unwrap_or(0)
}

fn is_on_eighth_grid(beats: f32) -> bool {
    let x = beats * 2.0;
    (x - x.round()).abs() < TOL
}

#[derive(Debug, Default)]
struct Features {
    right: bool,
    left: bool,
    chord: bool,
    black_keys: bool,
    hands_together: bool,
    leap: bool,
    big_leap: bool,
    fast_run: bool,
    syncopation: bool,
}

fn features(lesson: &Lesson, notes: &[LessonNote]) -> Features {
    let mut f = Features {
        right: notes.iter().any(|n| n.hand == Hand::Right),
        left: notes.iter().any(|n| n.hand == Hand::Left),
        black_keys: notes
            .iter()
            .any(|n| matches!(n.pitch % 12, 1 | 3 | 6 | 8 | 10)),
        syncopation: notes.iter().any(|n| !is_on_eighth_grid(n.start_beats)),
        ..Features::default()
    };
    let right_groups = onset_groups(notes, Hand::Right);
    let left_groups = onset_groups(notes, Hand::Left);
    f.chord = right_groups
        .iter()
        .chain(left_groups.iter())
        .any(|(_, p)| p.len() >= 3);
    f.hands_together = right_groups
        .iter()
        .any(|(r, _)| left_groups.iter().any(|(l, _)| (r - l).abs() < TOL));
    for groups in [&right_groups, &left_groups] {
        for pair in groups.windows(2) {
            let gap = min_gap(&pair[0].1, &pair[1].1);
            f.leap |= gap > 7;
            f.big_leap |= gap > 12;
        }
        // Four consecutive onsets: three gaps in the span; at least 6 gaps per second.
        for run in groups.windows(4) {
            let seconds = (run[3].0 - run[0].0) * 60.0 / lesson.bpm;
            if seconds > 0.0 && 3.0 / seconds >= 6.0 - 1e-6 {
                f.fast_run = true;
            }
        }
    }
    f
}

#[test]
fn parses_with_eight_units_of_five_lessons() {
    let c = course();
    assert_eq!(c.id, "songs_with_both_hands");
    assert_eq!(c.units.len(), 8);
    for unit in &c.units {
        assert_eq!(unit.lessons.len(), 5, "unit {}", unit.id);
    }
    for l in c.lessons() {
        assert!(!l.title.trim().is_empty(), "{} has no title", l.id);
        assert!(
            !l.instruction.trim().is_empty(),
            "{} has no instruction",
            l.id
        );
        assert!(
            (60.0..=130.0).contains(&l.bpm),
            "{} bpm {} outside 60..=130",
            l.id,
            l.bpm
        );
    }
}

#[test]
fn lesson_ids_do_not_clash_with_the_first_course() {
    let first = load("piano_from_zero.ron");
    let second = course();
    assert_ne!(first.id, second.id);
    let first_ids: HashSet<&str> = first.lessons().map(|l| l.id.as_str()).collect();
    for l in second.lessons() {
        assert!(
            !first_ids.contains(l.id.as_str()),
            "lesson id {} also used by the first course",
            l.id
        );
    }
}

#[test]
fn melody_hands_fill_whole_bars_and_end_together() {
    for lesson in course().lessons() {
        let NoteSource::Melody { right, left } = &lesson.source else {
            continue;
        };
        let bpb = lesson.beats_per_bar as f32;
        let hands: Vec<&str> = [Some(right.as_str()), left.as_deref()]
            .into_iter()
            .flatten()
            .filter(|s| !s.trim().is_empty())
            .collect();
        assert!(!hands.is_empty(), "{} has no melody", lesson.id);
        let mut totals = Vec::new();
        for text in hands {
            let total: f32 = text
                .split_whitespace()
                .map(|tok| {
                    let (_, value) = tok
                        .split_once('/')
                        .unwrap_or_else(|| panic!("{}: token {tok}", lesson.id));
                    value_beats(value).unwrap_or_else(|e| panic!("{}: {e}", lesson.id))
                })
                .sum();
            let bars = total / bpb;
            assert!(
                (bars - bars.round()).abs() < TOL && bars >= 1.0,
                "{}: hand lasts {total} beats, not whole bars of {bpb}",
                lesson.id
            );
            totals.push(total);
        }
        for t in &totals {
            assert!(
                (t - totals[0]).abs() < TOL,
                "{}: hands end at {totals:?}",
                lesson.id
            );
        }
    }
}

#[test]
fn hands_never_cross_or_collide() {
    for lesson in course().lessons() {
        let notes = notes_of(lesson);
        let right: Vec<&LessonNote> = notes.iter().filter(|n| n.hand == Hand::Right).collect();
        let left: Vec<&LessonNote> = notes.iter().filter(|n| n.hand == Hand::Left).collect();
        for r in &right {
            for l in &left {
                let overlap = r.start_beats < l.start_beats + l.len_beats - TOL
                    && l.start_beats < r.start_beats + r.len_beats - TOL;
                if overlap {
                    assert!(
                        r.pitch > l.pitch,
                        "{}: right {} and left {} sound together at beat {}",
                        lesson.id,
                        r.pitch,
                        l.pitch,
                        r.start_beats
                    );
                }
            }
        }
    }
}

#[test]
fn notes_fit_a_61_key_keyboard_and_one_hand() {
    for lesson in course().lessons() {
        let notes = notes_of(lesson);
        for n in &notes {
            assert!(
                (36..=96).contains(&n.pitch),
                "{}: pitch {} outside C2..C7",
                lesson.id,
                n.pitch
            );
        }
        for hand in [Hand::Right, Hand::Left] {
            for (_, pitches) in onset_groups(&notes, hand) {
                let lo = *pitches.iter().min().unwrap();
                let hi = *pitches.iter().max().unwrap();
                assert!(
                    hi - lo <= 12,
                    "{}: one hand spans {} semitones at once",
                    lesson.id,
                    hi - lo
                );
            }
        }
    }
}

#[test]
fn tags_match_the_notes() {
    for lesson in course().lessons() {
        for tag in &lesson.tags {
            assert!(
                TECHNIQUE_TAGS.contains(&tag.as_str()),
                "{}: unknown tag {tag}",
                lesson.id
            );
        }
        let notes = notes_of(lesson);
        let f = features(lesson, &notes);
        let has = |t: &str| lesson.tags.iter().any(|x| x == t);

        let exact = [
            ("right_hand", f.right),
            ("left_hand", f.left),
            ("chord", f.chord),
            ("black_keys", f.black_keys),
            ("hands_together", f.hands_together),
        ];
        for (tag, computed) in exact {
            assert_eq!(has(tag), computed, "{}: tag {tag}", lesson.id);
        }

        let required_if_declared = [
            ("leap", f.leap),
            ("big_leap", f.big_leap),
            ("fast_run", f.fast_run),
            ("syncopation", f.syncopation),
        ];
        for (tag, computed) in required_if_declared {
            if has(tag) {
                assert!(
                    computed,
                    "{}: tag {tag} declared but the notes do not have it",
                    lesson.id
                );
            }
        }
    }
}

#[test]
fn smf_round_trip_keeps_every_note() {
    for lesson in course().lessons() {
        let notes = notes_of(lesson);
        let bytes = render_smf(&notes, lesson.bpm, lesson.beats_per_bar);
        let (back, _) = read_smf(&bytes).unwrap_or_else(|e| panic!("{}: {e}", lesson.id));
        assert_eq!(back.len(), notes.len(), "{}", lesson.id);
    }
}

#[test]
fn course_trains_every_technique() {
    let course = course();
    let lessons: Vec<&Lesson> = course.lessons().collect();
    for tag in TECHNIQUE_TAGS {
        assert!(
            lessons
                .iter()
                .any(|l| l.tags.iter().any(|t| t.as_str() == tag)),
            "no lesson declares tag {tag}"
        );
    }
}
