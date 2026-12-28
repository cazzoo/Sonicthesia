//! Score: the page after a song. A full-screen page with no sidebar.
//!
//! The page state is a pure [`data::ScoreView`], built from the run when the scene opens;
//! `render` only draws it.

pub mod data;
pub mod view;
#[cfg(test)]
pub(crate) use view::tests::text_scale_shots;

use std::time::Duration;

use crate::NeothesiaEvent;
use crate::context::Context;
use crate::scene::PlyScene;
use crate::scene::ply_scene::SceneLayout;
use crate::scoring::run_summary::{VsBest, song_title};
use crate::scoring_data::ScoreData;
use crate::song::Song;
use crate::ui::shell::content_rect;
use data::{
    HardestView, ScoreView, SideCards, hardest_view, rank_row, score_view, streak_row, xp_view,
};

/// What the player asked for in `render`, carried out in `update`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pending {
    Retry,
    BackToSong,
    Library,
    Back,
}

/// The event for what the player chose on the Hardest bars card.
fn card_event(song: &Song, hardest: &HardestView, out: &view::Outcome) -> Option<NeothesiaEvent> {
    if let Some(row) = out.drill.and_then(|i| hardest.rows.get(i)) {
        // Rows only exist for a song with a file.
        return Some(NeothesiaEvent::StartDrill {
            song_path: song.path.clone()?,
            section: row.section.clone(),
        });
    }
    if let Some(bars) = out.practice {
        return Some(NeothesiaEvent::ShowSongWithLoop {
            song: song.clone(),
            bars,
        });
    }
    out.lesson
        .clone()
        .map(|(course_id, lesson_id)| NeothesiaEvent::StartLesson {
            course_id,
            lesson_id,
        })
}

pub struct ScoreScene {
    song: Song,
    score_data: ScoreData,
    view: ScoreView,
    /// The song's composer, read once on the first update.
    composer: Option<String>,
    composer_loaded: bool,
    /// Coach advice, computed once on the first frame.
    advice_loaded: bool,
    pending: Option<Pending>,
    /// A lesson or the loop the cards asked for.
    card_event: Option<NeothesiaEvent>,
    /// XP earned by the run (label, xp) and the names of the achievements it unlocked.
    xp_lines: Vec<(String, u32)>,
    achievements: Vec<String>,
    /// Level, XP into the level, level cost.
    level_bar: Option<(u32, u32, u32)>,
    /// Consecutive days and freezes, read once with the progress snapshot.
    streak: (u32, u8),
    /// Comparison with the best earlier score of this song.
    vs_best: VsBest,
    /// What the Hardest bars, XP and ranking cards draw.
    cards: SideCards,
    /// The community outcome the ranking row was built for (rebuilt when it changes).
    rank_outcome: Option<crate::community::scores::ScoreOutcome>,
    rank_built: bool,
}

impl ScoreScene {
    pub fn new(song: Song, score_data: ScoreData) -> Self {
        let view = score_view(&score_data, &VsBest::FirstRun);
        Self {
            song,
            score_data,
            view,
            composer: None,
            composer_loaded: false,
            advice_loaded: false,
            pending: None,
            card_event: None,
            xp_lines: Vec::new(),
            achievements: Vec::new(),
            level_bar: None,
            streak: (0, 0),
            vs_best: VsBest::FirstRun,
            cards: SideCards::default(),
            rank_outcome: None,
            rank_built: false,
        }
    }

    /// The best earlier score of this song (`None`: first run).
    pub fn set_previous_best(&mut self, best: Option<u64>) {
        self.vs_best = VsBest::new(self.score_data.score, best);
        self.view = score_view(&self.score_data, &self.vs_best);
    }

    /// Show what progression awarded for the run that just ended.
    pub fn set_progress(
        &mut self,
        rewards: Vec<crate::progress::engine::Reward>,
        snapshot: Option<crate::progress::engine::ProfileSnapshot>,
    ) {
        use crate::progress::engine::Reward;
        for r in &rewards {
            match r {
                Reward::Xp(line) => {
                    match self.xp_lines.iter_mut().find(|(l, _)| *l == line.label) {
                        Some((_, xp)) => *xp += line.xp,
                        None => self.xp_lines.push((line.label.clone(), line.xp)),
                    }
                }
                Reward::Achievement(def) => self.achievements.push(def.name.to_string()),
                _ => {}
            }
        }
        self.level_bar = snapshot
            .as_ref()
            .map(|s| (s.level, s.xp_into_level, s.level_cost));
        self.streak = snapshot.map_or((0, 0), |s| (s.streak.current, s.streak.freezes));
        self.cards.xp = xp_view(&self.xp_lines, &self.achievements, self.level_bar);
        self.cards.streak = streak_row(self.streak.0, self.streak.1);
    }

    /// Read the coach advice from the recorded runs (once) and build the Hardest bars card.
    fn load_advice(&mut self, ctx: &mut Context) {
        self.advice_loaded = true;
        let Some(path) = self.song.path.clone() else {
            return;
        };
        let bars = crate::coach::bars::BarMap::from_file(&self.song.file);
        let key = path.to_string_lossy().into_owned();
        let courses = crate::scene::courses::load_all_courses();
        let advice = crate::coach::advice::song_advice(&ctx.song_library_db, &key, &bars, &courses);
        self.report_analysis(ctx, &key, &bars, &advice);
        self.cards.hardest = hardest_view(&advice, &courses);
    }

    /// Tell progression what the analysis found: the weak techniques (for "no longer weak"),
    /// the flagged passages, and any flagged passage that has since improved.
    fn report_analysis(
        &self,
        ctx: &mut Context,
        key: &str,
        bars: &crate::coach::bars::BarMap,
        advice: &crate::coach::advice::Advice,
    ) {
        let now = crate::progress::clock_now().0;
        ctx.fresh_progress();
        let Some(engine) = ctx.progress.as_mut() else {
            return;
        };
        let tags: Vec<String> = advice
            .techniques
            .iter()
            .map(|t| t.tag.tag.to_string())
            .collect();
        let rewards = engine.record_weak_tags(&tags, self.score_data.total_notes as u32, now);
        for s in &advice.sections {
            engine.flag_section(key, (s.first_bar, s.last_bar), s.error_rate);
        }
        let flagged = engine.flagged_sections(key);
        let mut improved = Vec::new();
        if !flagged.is_empty() {
            let runs = ctx.song_library_db.recent_runs(key, 20).unwrap_or_default();
            for (section, first_rate) in flagged {
                let trend = crate::coach::analysis::section_trend(&runs, bars, section);
                if crate::progress::events::section_improved(first_rate, &trend) {
                    engine.clear_flag(key, section);
                    improved.push(section);
                }
            }
        }
        ctx.take_rewards(rewards);
        for section in improved {
            ctx.progress_event(crate::progress::events::ProgressEvent::SectionImproved {
                song_key: key.to_string(),
                section,
            });
        }
    }

    /// The composer of this song, from the library (once).
    fn load_composer(&mut self, ctx: &mut Context) {
        self.composer_loaded = true;
        self.composer =
            crate::scene::song_details::load_entry(&ctx.song_library_db, &self.song).composer;
    }

    /// The title shown in the header.
    fn title(&self) -> &str {
        song_title(&self.song.file.name)
    }
}

impl PlyScene for ScoreScene {
    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        if !self.composer_loaded {
            self.load_composer(ctx);
        }
        if !self.advice_loaded {
            self.load_advice(ctx);
        }
        let outcome = self
            .song
            .path
            .as_deref()
            .and_then(|p| ctx.community.score_outcome(p))
            .cloned();
        if !self.rank_built || outcome != self.rank_outcome {
            self.cards.rank = rank_row(&crate::community::ranked::rank_view(
                crate::community::ranking_on(
                    ctx.config.share_scores(),
                    crate::community::server_url::server_url().is_some(),
                    ctx.community.has_key,
                ),
                self.score_data.ranked,
                outcome.as_ref(),
            ));
            self.rank_outcome = outcome;
            self.rank_built = true;
        }
        if let Some(event) = self.card_event.take() {
            return Some(event);
        }
        match self.pending.take()? {
            Pending::Retry => Some(NeothesiaEvent::StartSession {
                song: self.song.clone(),
                config: ctx.session.clone(),
                loop_secs: None,
            }),
            Pending::BackToSong => Some(NeothesiaEvent::ShowSongSelected {
                song: self.song.clone(),
                entry: crate::scene::song_details::load_entry(&ctx.song_library_db, &self.song),
            }),
            Pending::Library => Some(NeothesiaEvent::ShowSongLibrary(None)),
            Pending::Back => Some(NeothesiaEvent::Back),
        }
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::FullFlex
    }

    fn render(&mut self, _ctx: &mut Context) {
        let content = content_rect();
        let out = view::draw(
            &self.view,
            &self.cards,
            self.title(),
            self.composer.as_deref(),
            content,
        );
        if let Some(event) = card_event(&self.song, &self.cards.hardest, &out) {
            self.card_event = Some(event);
        }
        // Escape goes back, Enter opens the Library, R retries (the keys are read in `draw`).
        self.pending = if out.retry {
            Some(Pending::Retry)
        } else if out.back_to_song {
            Some(Pending::BackToSong)
        } else if out.library {
            Some(Pending::Library)
        } else if out.back {
            Some(Pending::Back)
        } else {
            self.pending
        };
    }
}

#[cfg(test)]
mod event_tests {
    use super::*;

    #[test]
    fn the_cards_choices_send_their_own_events() {
        let data = crate::course::smf::render_smf(&[], 120.0, 4);
        let mut song = Song::new(midi_file::MidiFile::from_bytes("t", &data).unwrap());
        song.path = Some("/songs/t.mid".into());
        let section = crate::coach::analysis::WeakSection {
            first_bar: 3,
            last_bar: 4,
            error_rate: 0.5,
            main_tags: Vec::new(),
            mostly_hand: None,
        };
        let advice = crate::coach::advice::Advice {
            sections: vec![section.clone()],
            ..Default::default()
        };
        let hardest = hardest_view(&advice, &[]);
        let send = |out: view::Outcome| card_event(&song, &hardest, &out);
        assert!(matches!(
            send(view::Outcome { drill: Some(0), ..Default::default() }),
            Some(NeothesiaEvent::StartDrill { song_path, section: s })
                if song_path == std::path::Path::new("/songs/t.mid") && s == section
        ));
        assert!(matches!(
            send(view::Outcome {
                practice: Some((3, 4)),
                ..Default::default()
            }),
            Some(NeothesiaEvent::ShowSongWithLoop { bars: (3, 4), .. })
        ));
        assert!(send(view::Outcome::default()).is_none());
    }
}
