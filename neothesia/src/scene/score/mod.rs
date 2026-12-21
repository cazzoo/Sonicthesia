//! Score: the page after a song. A full-screen page with no sidebar.
//!
//! The page state is a pure [`data::ScoreView`], built from the run when the scene opens;
//! `render` only draws it.

pub mod data;
pub mod view;

use std::time::Duration;

use crate::NeothesiaEvent;
use crate::context::Context;
use crate::scene::PlyScene;
use crate::scene::ply_scene::SceneLayout;
use crate::scoring::run_summary::{VsBest, song_title};
use crate::scoring_data::ScoreData;
use crate::song::Song;
use crate::ui::shell::content_rect;
use data::{ScoreView, score_view};

/// What the player asked for in `render`, carried out in `update`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pending {
    Retry,
    BackToSong,
    Library,
    Back,
}

pub struct ScoreScene {
    song: Song,
    score_data: ScoreData,
    view: ScoreView,
    /// The song's composer, read once on the first update.
    composer: Option<String>,
    composer_loaded: bool,
    /// Coach advice, computed once on the first frame; `None` hides the panel.
    panel: Option<crate::scene::coach_panel::CoachPanel>,
    panel_loaded: bool,
    pending: Option<Pending>,
    /// A drill or lesson the coach panel asked for.
    coach_event: Option<NeothesiaEvent>,
    /// XP earned by the run (label, xp) and the progression notes worth a line (challenges,
    /// level-ups, achievements). Drawn by the XP card.
    xp_lines: Vec<(String, u32)>,
    progress_notes: Vec<String>,
    /// Level, XP into the level, level cost.
    level_bar: Option<(u32, u32, u32)>,
    /// Comparison with the best earlier score of this song.
    vs_best: VsBest,
    /// Rank (or why there is none) for the leaderboards, kept up to date every frame.
    rank_line: Option<String>,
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
            panel: None,
            panel_loaded: false,
            pending: None,
            coach_event: None,
            xp_lines: Vec::new(),
            progress_notes: Vec::new(),
            level_bar: None,
            vs_best: VsBest::FirstRun,
            rank_line: None,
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
                Reward::Xp(line) => match self.xp_lines.iter_mut().find(|(l, _)| *l == line.label) {
                    Some((_, xp)) => *xp += line.xp,
                    None => self.xp_lines.push((line.label.clone(), line.xp)),
                },
                other => {
                    if let Some(text) = crate::progress::toasts::toast_text(other) {
                        self.progress_notes.push(text);
                    }
                }
            }
        }
        self.level_bar = snapshot.map(|s| (s.level, s.xp_into_level, s.level_cost));
    }

    /// Build the coach panel from the recorded runs (once).
    fn load_coach_panel(&mut self, ctx: &mut Context) {
        self.panel_loaded = true;
        let Some(path) = self.song.path.clone() else {
            return;
        };
        let bars = crate::coach::bars::BarMap::from_file(&self.song.file);
        let key = path.to_string_lossy().into_owned();
        let courses = crate::scene::courses::load_all_courses();
        let advice = crate::coach::advice::song_advice(&ctx.song_library_db, &key, &bars, &courses);
        self.report_analysis(ctx, &key, &bars, &advice);
        self.panel = crate::scene::coach_panel::CoachPanel::new(&advice, &courses);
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
        let Some(engine) = ctx.progress.as_mut() else {
            return;
        };
        let tags: Vec<String> = advice.techniques.iter().map(|t| t.tag.tag.to_string()).collect();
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
        self.composer = crate::scene::song_details::load_entry(&ctx.song_library_db, &self.song).composer;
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
        if !self.panel_loaded {
            self.load_coach_panel(ctx);
        }
        self.rank_line = crate::scene::leaderboard_panel::score_line(
            crate::community::ranking_on(
                ctx.config.share_scores(),
                crate::community::server_url::server_url().is_some(),
                ctx.community.has_key,
            ),
            self.score_data.ranked,
            self.song.path.as_deref().and_then(|p| ctx.community.score_outcome(p)),
        );
        if let Some(event) = self.coach_event.take() {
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
        let out = view::draw(&self.view, self.title(), self.composer.as_deref(), content);
        self.draw_temporary_slots(content);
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

impl ScoreScene {
    /// The coach panel and the rank line, drawn in the second and third card slots until
    /// the Hardest bars, XP and ranking cards replace them.
    fn draw_temporary_slots(&mut self, content: crate::ui::layout::Rect) {
        use crate::gfx::{MouseButton, is_mouse_button_pressed};
        let l = view::layout(content);
        let slots = crate::ui::layout::Rect::new(l.cards[1].x, l.cards[1].y, l.cards[2].right() - l.cards[1].x, l.cards[1].h);
        if let Some(panel) = &self.panel {
            let (mx, my) = crate::virtual_resolution::vmouse();
            let input = (mx, my, is_mouse_button_pressed(MouseButton::Left));
            match panel.render(slots.x, slots.y, slots.w, input) {
                Some(crate::scene::coach_panel::CoachAction::Drill(section)) => {
                    if let Some(path) = self.song.path.clone() {
                        self.coach_event = Some(NeothesiaEvent::StartDrill { song_path: path, section });
                    }
                }
                Some(crate::scene::coach_panel::CoachAction::Lesson(course_id, lesson_id)) => {
                    self.coach_event = Some(NeothesiaEvent::StartLesson { course_id, lesson_id });
                }
                None => {}
            }
        }
        if let Some(line) = &self.rank_line {
            use crate::ui::theme::{c, theme};
            let y = slots.y + self.panel.as_ref().map_or(0.0, |p| p.height() + 16.0);
            crate::gfx::draw_styled_ellipsized(line, slots.x, y, slots.w, neothesia_core::design::studio::TextStyle::Body, c(theme().text_muted));
        }
    }
}
