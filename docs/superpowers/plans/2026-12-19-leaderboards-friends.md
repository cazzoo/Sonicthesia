# Leaderboards and Friends (step 6b) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Per-song global and following leaderboards, one-way follows, player profiles and a feed, built on the 6a community server, protocol and game client.

**Architecture:** `community-proto` gains the score, board, player and feed types and `max_score`. `community-server` gains three tables (scores, follows, player_stats) and their routes, plus admin commands. The game:
- computes song fingerprints;
- decides whether a run is ranked;
- queues the best unsent score per song;
- sends scores through the existing community worker thread;
- shows the boards, player profiles and feed.

**Tech Stack:** As in 6a. Server: axum, rusqlite 0.30, tokio. Game: ureq, through the worker in `neothesia/src/community/`, with egui through `neothesia/src/gfx`.

**Spec:** `docs/superpowers/specs/2026-12-18-leaderboards-friends-design.md` (builds on `docs/superpowers/specs/2026-12-18-community-library-design.md`)

## Global Constraints

- No personal data. Scores carry no title or path. Profiles show only nickname, level, streaks, follower and following counts, and best scores.
- Never block the game UI: all network work goes through the existing community worker (`CommunityState::submit` / `poll`).
- **Ranked run:**
  - it's a library song (no lesson rung, no Free Play) that ended on the score-screen path;
  - `run_timed` is true;
  - speed is at least 0.999;
  - hand selection is `Both`;
  - it's not Learn mode;
  - `notes_hit ≥ 1`.
- Submission needs an account, a server in the build, and "Share my scores" on (default on).
- `max_score(n) = 50 × 8 × n` (u64). The server rejects with `invalid_score` when any of these fails:
  - `1 ≤ notes_total`
  - `notes_hit ≤ notes_total`
  - `|accuracy − hit/total| ≤ 0.01`
  - `stars ≤ 5`
  - `max_streak ≤ notes_hit`
  - `score ≤ max_score(notes_total)`
  - `duration_secs > 0`
  - `played_at ≤ now + 300`
- The server keeps only the best score per (key, song). A lower score gets `improved: false` and the current rank.
- **Limits:**
  - 30 score submissions per key per hour
  - 500 follows per player
  - 10 entries in a board top
  - 20 results in a player search
  - 5 best songs on a profile
  - feed: 50 items within 14 days
  - stats pushed at most once every 5 minutes
- **Rank** = 1 + the number of players with a strictly higher score. Ties share a rank and are listed earliest `played_at` first.
- **Hidden from boards, feed, search and profiles:** banned players while banned, and deleted accounts. Following yourself is refused. Follows are stored by key, and a deleted account's follows (both ways) are dropped.
- `cargo test --workspace` stays green. `cargo clippy -p neothesia` warnings must not exceed the count measured before Task 1 (record it).
- Commits end with the session's Co-Authored-By and Claude-Session lines; no model names.

## Review Focus

1. **Offline ranked run, then reconnect:** exactly one score is sent, the best, and the pending row is cleared. Covered by Task 4 `pending_keeps_best_and_clears_on_send`.
2. **A banned player re-submitting, or appearing on boards:** refused, and hidden from boards. Task 2 `banned_player_hidden_and_refused`.
3. **Ties:** same rank, earliest first. Task 2 `ties_share_rank_earliest_first`.
4. **A deleted account that someone follows:** it disappears from Following and the feed, and the nickname reused later is not followed. Task 3 `deleted_account_drops_follows`.
5. **An unranked run:** it's never queued or sent, and the score screen gets the reason. Task 4 `unranked_runs_not_queued` plus `not_ranked_reason_labels`.

---

### Task 1: Protocol types

**Files:** Modify `community-proto/src/api.rs`, `community-proto/src/lib.rs`; create `community-proto/src/scores.rs`

**Interfaces (Produces):**
- `ApiErrorCode::InvalidScore`, serialised as `invalid_score`.
- `scores.rs`: `pub fn max_score(notes_total: u32) -> u64` and `pub fn check_plausible(s: &ScoreSubmit, now: i64) -> Result<(), ApiErrorCode>`. The second implements the Global Constraints rules.
- `ScoreSubmit { song_id: String, score: u64, accuracy: f32, stars: u8, max_streak: u32, notes_hit: u32, notes_total: u32, duration_secs: f32, played_at: i64 }`
- `ScoreAck { improved: bool, rank: u32, total_players: u32, following_rank: Option<u32> }`
- `Scope { All, Following }`, serialised in snake_case.
- `BoardEntry { rank: u32, nickname: String, score: u64, accuracy: f32, stars: u8, played_at: i64 }`
- `Board { top: Vec<BoardEntry>, me: Option<BoardEntry>, total_players: u32 }`
- `PlayerSummary { nickname: String, followed: bool }`
- `BestSong { song_id: String, song_title: Option<String>, score: u64, rank: u32 }`
- `PlayerProfile { nickname, level: u32, current_streak: u32, best_streak: u32, followers: u32, following: u32, best: Vec<BestSong>, followed: bool }`
- `PlayerStats { level: u32, current_streak: u32, best_streak: u32 }`
- `FeedItem { nickname, song_id, song_title: Option<String>, score: u64, rank_at_time: u32, played_at: i64 }`
- Tests:
  - `max_score_is_400_per_note`
  - `plausibility_rules`: one valid case, and one failing case per rule.
  - `invalid_score_serialises_snake_case`
- Commit: "feat: leaderboard and player protocol types".

### Task 2: Server scores and stats

**Files:** Create `community-server/src/routes/scores.rs`. Modify `db.rs` (schema: add the tables idempotently), `lib.rs` (routes), `limits.rs`.

**Interfaces:**
- Consumes the Task 1 types, the 6a `Signed` extractor (also accepted as optional for GET), the clock `AppState.now`, and the account and ban fields.
- Produces:
  - Tables:
    - `scores(song_id, player_key, score, accuracy, stars, max_streak, notes_hit, notes_total, duration_secs, played_at, rank_at_time, PK(song_id, player_key))`
    - `player_stats(player_key PK, level, current_streak, best_streak, updated_at)`
  - `POST /v1/scores` is signed. It returns `ScoreAck`. On an improvement it stores `rank_at_time`. `following_rank` is computed among the caller and the players they follow; it's `None` when they follow no one.
  - `GET /v1/scores/{song_id}?scope=all|following` returns `Board`. `following` needs a signature (`BadSignature` without one). `me` is set when signed and the caller has a score.
  - `PUT /v1/players/me/stats` is signed and upserts.
  - `pub fn rank_of(conn, song_id, score, scope_keys: Option<&[String]>) -> u32` is shared with Task 3.
- Tests (oneshot on `app()`), written first:
  - `submit_keeps_only_best`
  - `implausible_score_rejected`
  - `ties_share_rank_earliest_first`
  - `board_top_ten_and_me_outside_top`
  - `following_scope_needs_signature_and_limits_to_followed`. This one inserts follows rows directly, since the routes come in Task 3.
  - `banned_player_hidden_and_refused`
  - `deleted_account_scores_hidden`
  - `score_rate_limit_30_per_hour`
  - `stats_upsert`
- Commit: "feat: community server scores, boards and player stats".

### Task 3: Server follows, players, feed, admin

**Files:** Create `community-server/src/routes/{follows.rs,players.rs}`. Modify `db.rs` (`follows(follower_key, followee_key, created_at, PK both)`), `admin.rs`, `main.rs` (subcommands), `routes/accounts.rs` (account delete drops follows both ways), and `README.md`.

**Interfaces (Produces):**
- `POST|DELETE /v1/follows/{nickname}` is signed. Following yourself gives `NotOwner`. An unknown or deleted nickname gives `NotFound`. More than 500 follows gives `RateLimited`. Following twice is idempotent.
- `GET /v1/follows` is signed and returns `Vec<PlayerSummary>`.
- `GET /v1/players?q=` returns at most 20 results: prefix matches first, then contains matches. `followed` is set when the request is signed.
- `GET /v1/players/{nickname}` returns `PlayerProfile`.
  - `best` holds the top 5 by score, each with its current rank.
  - `song_title` comes from a live shared song in 6a `items` with `id = song_id`.
  - Stats are 0 when none have been pushed.
- `GET /v1/feed` is signed and returns `Vec<FeedItem>`: followed players' stored best scores from the last 14 days, newest first, at most 50.
- Admin:
  - `admin scores <nickname>` lists a player's scores.
  - `admin scores-remove <nickname> [--song <id>]` removes them.
  - Each is a `pub fn` on `&Connection`.
- Tests:
  - `follow_unfollow_and_list`
  - `cannot_follow_self`
  - `follow_limit_500`
  - `player_search_prefix_first`
  - `profile_best_and_titles_for_shared_songs`
  - `feed_only_followed_recent_newest_first`
  - `deleted_account_drops_follows`: a reused nickname is not followed.
  - `admin_scores_remove`
- Commit: "feat: community follows, player profiles, feed and score moderation".

### Task 4: Game score pipeline

**Files:**
- Create `neothesia/src/community/{fingerprint.rs,ranked.rs,scores.rs}`.
- Modify:
  - `community/client.rs` (methods)
  - `community/mod.rs` (requests and responses, pending sends, stats throttle)
  - `song_library/database.rs` (schema v8)
  - `neothesia-core/src/config/model.rs` + `mod.rs`: `share_scores: bool`, default `true`, with getter and setter. Use `#[serde(default = ...)]` because `Model` has `deny_unknown_fields`.
  - `scene/ply_scene.rs`: on the score-screen path after `save_run`.
  - `context.rs`: stats push after progress events.

**Interfaces (Produces):**
- `fingerprint.rs`: `pub fn song_fingerprint(db_path, path: &Path) -> io::Result<String>`. It reads the `song_fingerprints(path PK, size, mtime, sha)` cache in the song-library DB, created at schema v8. It recomputes when the size or mtime changed, using `community_proto::ids::song_id` on the file bytes. It's only called on the worker thread.
- `ranked.rs`:
  - `pub enum NotRanked { Lesson, FreePlay, Disturbed, SlowedDown, WaitMode, OneHand, LearnMode, NoHits }` with `fn label(&self) -> &'static str`. The labels:

    | Variant | Label |
    |---|---|
    | `SlowedDown` | "slowed down" |
    | `WaitMode` | "Wait mode" |
    | `OneHand` | "one hand only" |
    | `LearnMode` | "Learn mode" |
    | `Disturbed` | "speed changed or resumed" |
    | `Lesson` | "lessons are not ranked" |
    | `FreePlay` | "Free Play" |
    | `NoHits` | "no notes hit" |

  - `pub struct RankInput { lesson: bool, free_play: bool, wait_mode: bool, disturbed: bool, speed: f32, hands: HandSelection, learn_mode: bool, notes_hit: u32 }`
  - `pub fn ranked(i: &RankInput) -> Result<(), NotRanked>`. Check order: Lesson, FreePlay, LearnMode, WaitMode, Disturbed, SlowedDown, OneHand, NoHits.
  - "Learn mode" is the session mode that plays untimed. Find it in `crate::common` (the mode behind `session.mode.label()`).
- `scores.rs`:
  - Table `pending_scores(song_path PK, json)` in schema v8. It holds the `ScoreSubmit` minus `song_id`, plus the path; the id is resolved on the worker.
  - `pub fn queue_best(db_path, path, s: PendingScore)` keeps the higher score.
  - `pub fn take_all(db_path) -> Vec<(PathBuf, PendingScore)>`
  - `pub fn clear(db_path, path)`
- Worker `Request`s: `SubmitScore { path, score }` and `SendPending`. The worker queues first, then tries every pending one.
- More worker `Request`s:
  - `Board { path_or_id, scope }`
  - `Follow(nick)`, `Unfollow(nick)`, `Following`
  - `Players(q)`, `Player(nick)`
  - `Feed`
  - `PushStats(PlayerStats)`
- The matching `Response`s carry the proto types. `ScoreSent { path, ack }` and `ScorePending { path }` are used when the server is unreachable.
- `ply_scene`: build a `RankInput` from the scene state. `notes_hit` and `notes_total` come from the `RunRecord` (`run.notes.len()` and non-error outcomes). `score`, `stars` and `max_streak` come from `ScoreData`. `duration_secs` is the song length.
  - If ranked and sharing is on and there's an account: `submit(SubmitScore)`.
  - Store `Result<(), NotRanked>` on `ScoreData` (new field `ranked: Option<Result<(), NotRanked>>`, `None` for lessons) for the score screen.
- On app start, when there's an account: `submit(SendPending)`.
- **Stats:** after `progress_event`, if 5 minutes have passed since the last push and the snapshot changed, send `PushStats` with `{ snapshot.level, streak.current, streak.longest }`.
- Tests:
  - `ranked_rules`: one case per `NotRanked` variant, plus the passing case.
  - `not_ranked_reason_labels`
  - `fingerprint_cached_and_recomputed_on_change`
  - `pending_keeps_best_and_clears_on_send`: in-process server; queue two scores while the port is closed, then send against a live server.
  - `unranked_runs_not_queued`: test the decision function the scene calls, `fn score_to_submit(...) -> Option<PendingScore>`.
  - `share_scores_defaults_on_and_old_config_loads`
- Commit: "feat: ranked runs, song fingerprints and score submission".

### Task 5: Game UI

**Files:**
- Create `neothesia/src/scene/leaderboard_panel.rs`, `neothesia/src/scene/community/players.rs`.
- Modify:
  - `scene/library/selected_page.rs`: the panel.
  - `scene/ply_scene.rs` (`PlyScoreScene`): the rank line.
  - `scene/community/mod.rs`: a Players tab and a player profile view.
  - `scene/profile_scene.rs`: Following and the feed.
  - `settings/pages/community.rs`: a "Share my scores" toggle.

**Behaviour:**
- **Leaderboard panel** (song page). The state struct is testable without rendering.
  - Tabs: Everyone / Following.
  - Up to 10 rows showing rank, nickname, score, accuracy % and stars. Then a separator and your own row when it's outside the top.
  - Empty board: "No scores yet — be the first".
  - Following tab with no account: "Sign in to Community to see rankings". Everyone still loads.
  - Hidden entirely when the build has no server.
  - It requests on page open and on tab switch.
- **Score screen line:**

  | Situation | Line |
  |---|---|
  | improved | "New best! #R of N" + " · #F among people you follow" when `following_rank` is set |
  | not improved | "Your best stays #R of N" |
  | pending | "Ranking will be sent when the server is reachable" |
  | not ranked | "Not ranked: <label>" |
  | sharing off or no account | nothing |

- **Players tab:**
  - A search box that searches on Enter.
  - Result rows with a Follow / Unfollow button.
  - Clicking a row opens the profile view: nickname, level, current and best streak, followers and following, and best songs. A song's title is its `song_title`, else the local title when the game has a song with that fingerprint, else "A song not on Community". Each best song shows its rank.
  - A Follow button and a Back button.
- **Profile page:**
  - "Following": up to 20 names; clicking one opens Community → Players on that profile.
  - "Recent from people you follow": the feed, e.g. "<nick> beat <title> — #<rank> · <relative time>".
  - Both are hidden when there's no server or account.
- **Settings → Community:** a "Share my scores" toggle, saved to config.
- Errors use the 6a `user_message` mapping. Add an `InvalidScore` message: "The server did not accept this score".
- Tests:
  - `panel_state_tabs_and_me_row`
  - `score_line_texts`: each row of the table above.
  - `players_follow_toggle_updates_row`
  - `error_messages_cover_all_codes`: extend the 6a test to the new code.
  - Keep `every_character_in_the_ui_has_a_glyph` green.
- Commit: "feat: leaderboards, players and feed in the game".

## Execution notes

| Batch | Tasks | Implementer tier |
|---|---|---|
| A | 1–3 | Standard |
| B | 4–5 | Standard |

Then one whole-branch review on the most capable model, one fix round, and a scoped re-review.
