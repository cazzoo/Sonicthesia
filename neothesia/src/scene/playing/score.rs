//! Run recording, resume records, score data and ranked submission for the playing scene.

use super::*;

impl PlyPlayingScene {
    /// Record this run (every expected note with its outcome) at song end.
    /// Remember where a free song was left (more than 5 s in, more than 5 s to go) so Home can
    /// offer to continue; leaving it in its last 5 s forgets its record. Lesson rungs and songs
    /// without a file are left alone.
    pub(super) fn save_resume_on_leave(&self, ctx: &Context) {
        use crate::scene::play_hud::logic;
        let Some(path) = self.song.path.as_ref().filter(|_| self.lesson.is_none()) else {
            return;
        };
        match logic::resume_action(
            self.lesson.is_some(),
            self.playback_time,
            self.song_length,
            false,
        ) {
            logic::ResumeAction::Save => {}
            logic::ResumeAction::Clear => {
                ctx.progress_clear_resume_for(path);
                return;
            }
            logic::ResumeAction::Keep => return,
        }
        ctx.progress_save_resume(&crate::progress::store::ResumeRecord {
            song_path: path.clone(),
            position_secs: self.playback_time,
            duration_secs: self.song_length,
            hand: Some(
                match ctx.session.hand_selection {
                    crate::common::HandSelection::Left => "Left hand",
                    crate::common::HandSelection::Right => "Right hand",
                    crate::common::HandSelection::Both => "Both hands",
                }
                .to_string(),
            ),
            mode: Some(ctx.session.mode.label().to_string()),
            bar: logic::bar_position(&self.song.file.measures, self.playback_time),
        });
    }

    /// Leaving a lesson rung returns to the page the lesson was started from.
    pub(super) fn lesson_exit(&self) -> NeothesiaEvent {
        NeothesiaEvent::Back
    }

    /// Returns the recorded run (`None` when the song has no file to record it under).
    pub(super) fn save_run(
        &mut self,
        ctx: &mut Context,
    ) -> Option<crate::coach::recorder::RunRecord> {
        let key = match (&self.lesson, &self.song.path) {
            (Some(l), _) => l.play.song_key.clone(),
            (None, Some(path)) => path.to_string_lossy().into_owned(),
            (None, None) => return None,
        };
        let map = match &self.lesson {
            Some(l) => Some((l.play.rh_track, l.play.lh_track)),
            None => crate::coach::two_part_map(&self.song.file.tracks),
        };
        // A drill's time 0 is the start of its passage in the song.
        let offset = self.lesson.as_ref().map_or(0.0, |l| l.play.time_offset);
        let expected = crate::coach::recorder::expected_notes(
            &self.song.file.tracks,
            &self.song.config,
            &ctx.config.piano_range(),
            |n| self.is_scored(n),
            map,
            offset,
        );
        let presses: Vec<(u8, f32)> = self
            .presses
            .iter()
            .map(|(p, t)| (*p, *t + offset))
            .collect();
        let timed = crate::coach::recorder::run_timed(self.wait_mode, self.run_disturbed);
        let run = crate::coach::recorder::build_run(
            &key,
            self.speed_multiplier,
            timed,
            &expected,
            &presses,
        );
        let meta = self.lesson.is_none().then(|| self.run_meta(&ctx.session));
        if let Err(e) = ctx.song_library_db.save_run_with_meta(&run, meta.as_ref()) {
            log::warn!("Could not save run: {e}");
        }
        self.run_reported = true;
        let ev = crate::progress::events::run_event_from_record(
            &run,
            self.activity.active_secs(),
            self.run_devices(ctx),
        );
        if let Some(ev) = crate::progress::events::report_if_played(ev) {
            ctx.progress_event(ev);
        }
        Some(run)
    }

    /// Mode, hands and speed stored with the run. A hand counts only when the song has two
    /// hand tracks, as for scoring.
    fn run_meta(
        &self,
        session: &crate::common::SessionConfig,
    ) -> crate::song_library::models::RunMeta {
        use crate::common::PlayMode;
        let focus = crate::scene::courses::HandFocus::for_selection(
            session.hand_selection,
            midi_file::hand_tracks(&self.song.file),
        );
        let hands = match focus.map(|f| f.active) {
            Some(crate::course::Hands::Left) => "left",
            Some(crate::course::Hands::Right) => "right",
            _ => "both",
        };
        crate::song_library::models::RunMeta {
            mode: match session.mode {
                PlayMode::Learn => "learn",
                PlayMode::Practice => "practice",
                PlayMode::Play => "play",
            },
            hands,
            speed_pct: (self.speed_multiplier * 100.0).round() as u32,
        }
    }

    /// "Practice · Medium · Both hands · 100 % speed"
    pub(super) fn settings_label(&self, session: &crate::common::SessionConfig) -> String {
        use crate::common::{DifficultyLevel, HandSelection};
        let difficulty = match session.difficulty {
            DifficultyLevel::Easy => "Easy",
            DifficultyLevel::Medium => "Medium",
            DifficultyLevel::Hard => "Hard",
        };
        let hands = match session.hand_selection {
            HandSelection::Left => "Left hand",
            HandSelection::Right => "Right hand",
            HandSelection::Both => "Both hands",
        };
        format!(
            "{} \u{00b7} {difficulty} \u{00b7} {hands} \u{00b7} {:.0} % speed",
            session.mode.label(),
            self.speed_multiplier * 100.0
        )
    }

    pub(super) fn create_score_data(&self) -> crate::scoring_data::ScoreData {
        let result = self.live_score.to_score_data();
        crate::scoring_data::ScoreData {
            total_notes: result.total_notes as usize,
            correct_notes: (result.total_notes - result.miss_count) as usize,
            missed_notes: result.miss_count as usize,
            too_early: 0,
            too_late: 0,
            on_time: (result.perfect_count + result.good_count + result.okay_count) as usize,
            accuracy: result.accuracy,
            grade: result.grade().to_string(),
            stars: result.stars.count(),
            max_streak: result.max_streak,
            score: result.score,
            perfect_count: result.perfect_count,
            good_count: result.good_count,
            okay_count: result.okay_count,
            summary: Default::default(),
            ranked: None,
        }
    }

    /// Decide whether the run is ranked and, if so (and sharing is on, with an account), queue
    /// it for the community server. Returns the verdict for the score screen.
    pub(super) fn submit_ranked(
        &self,
        ctx: &mut Context,
        run: Option<&crate::coach::recorder::RunRecord>,
        score: &crate::scoring_data::ScoreData,
    ) -> Option<Result<(), crate::community::ranked::NotRanked>> {
        use crate::community::{ranked::*, scores};
        let (run, path) = (run?, self.song.path.clone()?);
        let notes_total = run.notes.len() as u32;
        let notes_hit = run.notes.iter().filter(|n| !n.outcome.is_error()).count() as u32;
        let input = RankInput {
            lesson: self.lesson.is_some(),
            free_play: false,
            wait_mode: self.wait_mode,
            disturbed: self.run_disturbed || !run.timed,
            speed: self.speed_multiplier,
            hands: ctx.session.hand_selection,
            learn_mode: is_learn(ctx.session.mode),
            notes_hit,
        };
        let accuracy = if notes_total == 0 {
            0.0
        } else {
            notes_hit as f32 / notes_total as f32
        };
        let verdict = scores::score_to_submit(
            &input,
            scores::PendingScore {
                score: score.score,
                accuracy,
                stars: score.stars.min(5) as u8,
                max_streak: score.max_streak.min(notes_hit),
                notes_hit,
                notes_total,
                duration_secs: self.song_length,
                played_at: chrono::Utc::now().timestamp(),
            },
        );
        let sharing = crate::community::ranking_on(
            ctx.config.share_scores(),
            crate::community::server_url::server_url().is_some(),
            ctx.community.has_key,
        );
        match verdict {
            Ok(pending) => {
                if sharing {
                    ctx.community
                        .submit(crate::community::Request::SubmitScore {
                            path,
                            score: pending,
                        });
                }
                Some(Ok(()))
            }
            Err(reason) => Some(Err(reason)),
        }
    }

    /// Devices that took part in the run, for the "used" achievements.
    fn run_devices(&self, ctx: &Context) -> Vec<crate::progress::events::Feature> {
        use crate::progress::events::Feature;
        let mut v = Vec::new();
        if ctx.lumi.lights_available() {
            v.push(Feature::Lumi);
        }
        let mic = ctx
            .midi_input
            .devices()
            .iter()
            .any(|(info, settings, present)| {
                info.id.0 == devices::MIC_ID && settings.enabled && *present
            });
        if mic && !self.presses.is_empty() {
            v.push(Feature::Microphone);
        }
        v
    }

    /// A run left before its end: report what was played if it was at least 30 s.
    pub(super) fn report_early_exit(&mut self, ctx: &mut Context) {
        if self.run_reported {
            return;
        }
        self.run_reported = true;
        if !crate::progress::xp::counts_as_play(self.activity.active_secs()) {
            return;
        }
        let key = match (&self.lesson, &self.song.path) {
            (Some(l), _) => l.play.song_key.clone(),
            (None, Some(path)) => path.to_string_lossy().into_owned(),
            (None, None) => return,
        };
        let score = self.live_score.to_score_data();
        let hit = score.total_notes.saturating_sub(score.miss_count);
        let timed = crate::coach::recorder::run_timed(self.wait_mode, self.run_disturbed);
        let ev = crate::progress::events::partial_run_event(
            &key,
            timed,
            self.speed_multiplier,
            self.activity.active_secs(),
            score.total_notes,
            hit,
            score.max_streak,
            self.run_devices(ctx),
        );
        if let Some(ev) = crate::progress::events::report_if_played(ev) {
            ctx.progress_event(ev);
        }
    }
}
