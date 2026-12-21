# Batch 3: Learn (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking. Each task names its weight (Light or Standard); implementers never dispatch subagents.

**Goal:** Rebuild the Learn area on the 0b kit. That means the Learn page with its Today and Courses tabs, the course page (a lesson path with a lesson panel), and the full-screen lesson cards (instruction, between steps, offers, result and drill result). The lesson logic itself stays as it is.

**Architecture:**
- **The Learn page** is `scene/learn/{mod,data,view}.rs` on `SceneLayout::Shell(SidebarItem::Learn)`.
  - `Route::Practice` is the Today tab and `Route::Courses { course: None }` is the Courses tab.
  - The sidebar's Learn now opens `Route::Practice`.
- **The course page** is `scene/course/{mod,data,view}.rs` for `Route::Courses { course: Some(id) }`.
  - It replaces `View::Units` and `View::Lesson` in `scene/courses/course_page.rs`.
  - The pre-lesson page becomes the lesson panel.
- **Lesson cards:**
  - `scene/courses/lesson_scene.rs` keeps its ladder, phases, progress and navigation logic unchanged.
  - Its drawing moves to `scene/courses/lesson_view.rs`, and its pure view state to `scene/courses/lesson_data.rs`.
  - It becomes `SceneLayout::FullFlex`.
- **Pure view state** is built once when a scene is built, or on an event. `render` only draws.

**Tech stack:** Rust, the `gfx` shim and the 0b kit, `course-model`, `course/{progress,schedule,ladder}.rs`, `progress` engine.

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md` (Batch 3, decisions). Mockups: `design/studio-stage/3/` (copied in Task 1). Boards: `LearnToday`, `LearnCourses`, `LearnStates`, `CoursePage`, `CoursePageRail`, `Lesson`, `LessonStates`, also on the canvas https://claude.ai/artifact/ADMsT6enCpA9evLHCE2vQf.

## Global Constraints

- Every Global Constraint of the 0b, 0c, batch 1 and batch 2 plans still binds:
  - tokens only, no hex literals;
  - the `TextStyle` API, nothing smaller than Caption;
  - 44 px minimum hit area;
  - motion tokens, and reduce motion snaps every tween;
  - focus rings;
  - kit calls only in `render()`;
  - shell layout values and the Escape order (overlay, then Back);
  - commit trailers;
  - only public-domain titles and invented nicknames in fixtures;
  - no model names in code or docs;
  - tests never touch real user state (no `Sonicthesia::new()`, no real `song_library.db` or `settings.ron`).
- Clippy for the neothesia bin stays at or below 178 warnings, with no new ones. `cargo test --workspace` passes.
- No database or file-system call in `render`.
- Lessons keep the 3-star scale (`kit::star_rating(.., filled, 3)`), from `LessonProgress.best_stars`. Thresholds come from `course/ladder.rs`: 1 star at the goal, 2 at 90 %, 3 at 97 %. Songs keep 5 stars.
- Hand labels are exactly "Right hand", "Left hand" and "Both hands". Part labels are exactly "Warm-up", "Review" and "New", with the chip tones neutral, info and accent.
- Lesson card keys: Enter does the primary action and Escape goes back. The caption reads exactly "Esc back · Enter continue". On the offers card, the arrow keys move focus.
- Copy is exactly as in the mockups unless this plan says otherwise.

## Rulings made while planning (open to the user's correction)

1. **Step times are fixed estimates.** Warm-up is 2, Review 3 and New 5 minutes, as today. The session headline is "{n} short steps, about {sum} minutes"; with one step it reads "One short step, about {m} minutes".
2. **The "why" line comes from data the app already has.**
   - Warm-up: the first tag of the lesson that is in the player's weak tags, shown as "your shakiest skill: {tag with _ as space}". With no such tag it reads "a lesson you know, to loosen up".
   - Review: "due today, last played {n} days ago" ("yesterday" for 1). With no last day it reads "due today".
   - New: "next in {course title}".
3. **The "Done for today" card drops the list of the three items.** The app does not store which lessons made up today's session. It shows "+50 XP · {n}-day streak", the tomorrow line and the two buttons. "Practice more" opens the Courses tab.
4. **The lesson panel replaces the pre-lesson page.** Clicking a done lesson selects it and shows "Play again". Clicking a locked lesson does nothing. By default the selection is the current lesson ("Up next").
5. **"Polish weakest lesson"** (finished course only) selects the passed lesson with the fewest stars, with ties going to the lowest best accuracy and then path order. It does not start the lesson.
6. **The lesson card headline is the lesson title** and the body is its instruction. The top bar shows the course title, with "Unit {u} · Lesson {i}" under it. For a drill it shows the song title and "Bars {a}–{b}".
7. **The result card's XP pill shows what the progress engine awarded** for the events that card fired. With no XP, the pill is hidden. The "Session {k} of {n} done · +50 XP" pill appears only when the card finished the last item of a Today run.
8. **The miss headline:** at or above goal − 10 it is "Close. Aim for {goal}%.", otherwise "Not yet. Aim for {goal}%.". The mockup's bar hint ("Watch the rest in bar 3") is dropped, because no per-bar data exists for lessons.

## Review Focus

1. **A course with no units, or a unit with no lessons.** The page renders "This course has no lessons yet." with no panic. A community course that references a missing lesson id skips it.
2. **A lesson with `Hands::Both`.** The ladder has three hand sets, so the step strip shows every rung, "Step k of N" counts all of them, and the panel caption names "Right hand, then left, then both".
3. **Microphone only, with a chord-tagged lesson.** The warning appears and Start reads "Play anyway" in both the panel and the instruction card.
4. **A Today run of three items.**
   - Item 1's result offers "Next lesson" to item 2.
   - The last result shows the session pill once.
   - Back in the middle of the run leaves the run and returns to Learn.
5. **Long titles** (an 80-character community course or lesson). They are ellipsized on course cards, path rows, the panel title and the lesson top bar.

---

### Task 1 (Light): mockups, spec notes, plan

**Files:** copy `/tmp/claude-0/s/069448096964/scratchpad/canvas/project/{LearnToday,LearnCourses,LearnStates,CoursePage,CoursePageRail,Lesson,LessonStates}.dc.html` into `design/studio-stage/3/`. Modify the spec.

- [ ] Copy the files byte for byte.
- [ ] In the spec's Batch 3 bullets:
  - add "the pre-lesson page becomes a lesson panel on the course page";
  - add `*3 mockups*: design/studio-stage/3/ (LearnToday, LearnCourses, LearnStates, CoursePage, CoursePageRail, Lesson, LessonStates), approved 2026-12-21.`
- [ ] Add decision 13, which summarises rulings 1, 3, 4 and 7 of this plan in one line each.
- [ ] Commit `design: batch 3 mockups and spec notes`.

### Task 2 (Standard): Learn and course data

**Files:**
- Create `scene/learn/data.rs` (with `scene/learn/mod.rs` declaring it) and `scene/course/data.rs` (with `mod.rs`).
- Modify `progress/engine.rs` (one getter).
- Tests go in each `data.rs`.

**Interfaces:**
- `learn::data`:
  - `pub fn part_label(PracticePart) -> &'static str`
  - `pub fn part_minutes(PracticePart) -> u8`, which returns 2 / 3 / 5
  - `pub fn why_line(part, lesson: &Lesson, weak_tags: &[String], course_title: &str, last_day: Option<i64>, today: i64) -> String`, per ruling 2
  - `pub fn session_headline(minutes: &[u8]) -> String`
  - `pub struct PlanItemView { pub number: u8, pub part: PracticePart, pub why: String, pub title: String, pub meta: String, pub best_stars: Option<u8>, pub minutes: u8, pub key: LessonKey }`
    - `meta` is "Unit {u} · {hand} · {bpm} BPM"; New appends " · goal {goal}%".
  - `pub enum TodayState { FirstLesson { key: LessonKey, title: String }, Plan(Vec<PlanItemView>), Done { xp: u32, streak: u32 } }`
    - The state is `Done` when `Engine::practice_done_today(today)`, then `Plan` when the plan is non-empty, then `FirstLesson` (the first lesson of the first course).
  - `pub enum WeekCell { Played, TodayOpen, TodayDone, Missed, Future }`
  - `pub fn week_cells(days: &[CalendarDay], today_weekday: u8) -> [WeekCell; 7]`, with Monday first
  - `pub enum CourseTag { BuiltIn, Community, Yours }`
  - `pub struct CourseCardView { pub id: String, pub title: String, pub description: String, pub tag: CourseTag, pub units: usize, pub lessons: usize, pub done: usize, pub cta: &'static str, pub next: String, pub shareable: bool }`
    - `cta` is "Start" when `done == 0` and nothing is skipped, "Continue" otherwise, and "Replay" when finished.
    - `next` is "First: {t}", "Next: {t}" or "All {n} lessons done".
- `course::data`:
  - `pub enum NodeState { Done { stars: u8, best_pct: u8 }, Skipped, Current, Open, Locked }`
  - `pub struct NodeView { pub lesson_id: String, pub title: String, pub state: NodeState, pub meta: String }`
  - `pub enum UnitState { Done, Current, Open, Locked }`
  - `pub struct UnitView { pub number: usize, pub title: String, pub state: UnitState, pub done: usize, pub skipped: usize, pub total: usize, pub stars: u32, pub nodes: Vec<NodeView> }`
  - `pub struct CourseView { pub id: String, pub title: String, pub done: usize, pub total: usize, pub stars: u32, pub max_stars: u32, pub units: Vec<UnitView>, pub current: Option<String>, pub finished: bool, pub shareable: bool }`
  - `pub fn course_view(course: &Course, progress: &[LessonProgress]) -> CourseView`
    - It uses `is_unlocked`.
    - `current` is the first unlocked lesson that is not passed and not skipped.
    - The current unit is the one holding `current`. A unit is Done when every lesson is passed or skipped.
  - `pub struct StepStrip { pub labels: Vec<String>, pub caption: String }`
  - `pub fn step_strip(lesson: &Lesson, review: bool) -> StepStrip`
    - It builds from the same ladder builder as `LessonScene::begin`, with labels "Learn" or "{p}%".
    - The caption is per Review Focus 2, plus "It starts slow and waits for you, then speeds up step by step. Reach {goal}% at full speed to pass."
    - For a review, the caption is "A quick review: two steps at 80% and full speed."
  - `pub fn weakest_lesson(view: &CourseView) -> Option<String>`, per ruling 5
- `Engine::practice_done_today(&self, day) -> bool` reads `days[day].practice_done`.

The tag predicates: Yours uses the predicate the current Share button uses, and Community uses the current community tag predicate. Yours wins if both match; everything else is BuiltIn.

- [ ] Write failing tests:
  - every `why_line` branch, including "yesterday";
  - `session_headline` for 1 and 3 items;
  - the `TodayState` precedence;
  - `week_cells` across a week boundary;
  - `cta` and `next` for a fresh, partial and finished course;
  - `course_view` with a skipped lesson unlocking the next, a locked unit, an empty course (no panic) and a missing lesson id;
  - `step_strip` for Right (6 labels) and Both (18), and for a review;
  - `weakest_lesson` tie-breaks.
- [ ] Implement until green. Fixtures use the bundled "Piano from zero" ids where useful, with generic titles only.
- [ ] Commit `learn: view data for today, courses and course page`.

### Task 3 (Standard): Learn page (Today and Courses tabs)

**Files:**
- Create `scene/learn/{mod,view}.rs`.
- Modify the routing for `Route::Practice` and `Route::Courses { course: None }`, `ui/shell/mod.rs` (Learn goes to `Route::Practice`), and `nav.rs` if needed.
- Remove `PracticeScene` and `View::Courses` from `scene/courses/course_page.rs`.

**Interfaces:**
- It consumes Task 2.
- "Start session" keeps today's behaviour exactly: the queue is items 2..n, `practice_run = true`, and it fires `StartLesson` for item 1.
- The tabs are a kit `segmented` control. Switching tabs navigates the same way the sidebar does.

- [ ] Write failing tests:
  - the Today layout at 1920 and 1440 has one card per plan item;
  - Start emits `StartLesson` for item 1 and queues the rest;
  - `FirstLesson` shows `Start “{title}”`;
  - `Done` shows "Done for today";
  - the Courses tab draws one card per course;
  - a card click opens `Route::Courses { course: Some(id) }`;
  - Share appears only when `shareable`;
  - with no courses, the page reads "No courses yet", and "Try again" reloads.
- [ ] Course card art: a tone-tinted band with key stripes. Use a kit helper (add `kit::key_stripes(rect, tone)` with a kit test if none exists).
- [ ] Snapshots (ignored test `write_learn_pngs`, env `LEARN_PNG_DIR`) into `design/studio-stage/3/`:
  - `learn-today-{dark,light,high_contrast}.png`;
  - `learn-today-new-dark.png`;
  - `learn-today-done-light.png`;
  - `learn-courses-light.png`;
  - `learn-today-rail-light.png` (1440).
  
  Render them for real and compare them with the boards.
- [ ] Commit `learn: today and courses tabs on the kit`.

### Task 4 (Standard): course page

**Files:**
- Create `scene/course/{mod,view}.rs`.
- Delete `scene/courses/course_page.rs` once it is empty, and route `Route::Courses { course: Some(_) }` to the new scene.

**Interfaces:**
- Layout at 1920: a path column and a 600 px lesson panel on the right.
- Below 1600: the panel's content draws inline under the selected node.
- The rows:
  - Done units are collapsed rows that a click expands.
  - The current unit is a card with the vertical path. Node sizes are 44 px, and 56 px for the current lesson.
  - Locked units are one row reading "Opens after Unit {n-1}".
- The panel:
  - label "Unit {u} · Lesson {i}", then the title and the instruction;
  - chips: hand, "{bpm} BPM", "{beats}/4" and "Pass at {goal}%";
  - the step strip, with "about 5 min" (or "about 3 min" for a review);
  - "Your best", which shows "Not played yet", the stars with "{pct}%", or "Skipped";
  - the actions: "Start lesson" ("Play again" when done, "Play anyway" for mic-only chord lessons, with the warning box "Chords need a keyboard" from `LearnStates`), and "Skip" with its caption, shown only when the lesson is not passed.
- Start fires `StartLesson`. Skip uses the existing skip path and rebuilds the view.
- Share (shareable courses only) sits in the header and fires `ShareToCommunity`.
- Finished course: a card above the path reads "You finished {title}", with the counts of lessons with 3 stars and lessons to polish, and the "Polish weakest lesson" button.

- [ ] Write failing tests:
  - node and unit states for a fixture with a skipped lesson;
  - a locked node is not clickable;
  - clicking a done node shows "Play again";
  - Start emits `StartLesson` with the selected key;
  - the mic-only chord lesson shows "Play anyway";
  - the rail layout draws the panel inline;
  - the finished-course card;
  - an empty course;
  - long-title ellipsis.
- [ ] Snapshots: `course-page-dark.png`, `course-page-rail-light.png` and `course-page-finished-dark.png`.
- [ ] Commit `course: lesson path and lesson panel`.

### Task 5 (Standard): lesson cards

**Files:**
- Create `scene/courses/lesson_data.rs` and `scene/courses/lesson_view.rs`.
- Modify `scene/courses/lesson_scene.rs` (drawing only, plus `layout()` → FullFlex) and `scene/courses/mod.rs` (remove the `ui` helpers and the legacy `Header` once unused).

**Interfaces:**
- Top bar:
  - Back reads "Back to course", "Back to Learn" in a Today run, or "Back to song" for a drill;
  - the title, per ruling 6;
  - the step strip: done steps in the success tone, the current one in accent, the rest sunken;
  - "Step k of N".
- Instruction card:
  - the label "Step k · Learn mode" or "Step k · {p}% speed", the Display headline and the instruction;
  - three fact tiles:
    - Hand;
    - Speed: "Waits for each note" or "{p}% speed";
    - To pass: "Play it through once" or "{goal}% of notes";
  - the line "Next: {next step}. You need {goal}% at full speed to finish the lesson.";
  - the footer: Back, "Skip this lesson" (lessons only), and "Start playing" or "Play anyway".
- Between, pass: a success ring with the percent. The headline is "Nice, that's in time." ("Nice, you played it through." on a Learn step), with "Step k done. Next: {next}." under it, and Continue.
- Between, miss: an accent ring, the headline per ruling 8, "Same step again at {speed}." and "Try {n} of 3 before we suggest changes". The button is "Try again".
- Offers: the four existing offers as 2 × 2 tiles. "Keep trying" has focus by default. Arrow keys move focus, and Enter confirms.
- Result:
  - the label "Lesson complete", or "Not passed yet" at 0 stars;
  - a "Unit {u} complete" or "Course complete" chip;
  - 3 stars, with a caption naming the next star's threshold, or "Top marks";
  - the percent, with "{title} · new best" when it improved;
  - the pills, per ruling 7;
  - the actions: "Back to course", "Retry", and the primary "Next lesson" with "Unit {u} · {title}" under it (shown only when a next target exists).
- Drill result: the percent, "Bars {a}–{b} · {song}", "Every pass makes this passage easier.", a "Steps done" row, then "Retry" and the primary "Back to song".

- [ ] Write failing tests:
  - each phase draws its headline;
  - Enter triggers the primary action in every phase;
  - Escape emits Back;
  - the offers' arrow focus order;
  - "Step k of N" for Both hands;
  - the miss headline thresholds;
  - the next-star caption;
  - the drill result copy;
  - mic-only "Play anyway".
- [ ] Snapshots, all at 1920:
  - `lesson-{instruction,between-pass,between-miss,offers,result}-dark.png`;
  - `lesson-drill-result-light.png`;
  - `lesson-mic-dark.png`.
- [ ] Commit `lesson: full-screen cards on the kit`.

### Task 6 (Light): docs, screenshots, cleanup

- [ ] In `design/STUDIO_STAGE.md`, add a short "Learn" section covering:
  - `TodayState` and the why lines;
  - `CourseView`, node states and the unlock rule;
  - `step_strip`;
  - the lesson phases and keys;
  - the 3-star lesson scale.
- [ ] Update `docs/superpowers/notes/2026-12-21-0b-carry-forward.md` with batch 3's deferred items from the ledger.
- [ ] Run the whole test suite, clippy (≤ 178 for the bin) and every ignored snapshot test, then commit any PNGs that changed.
- [ ] Commit `docs: learn guide, batch 3 screenshots`.

## Out of scope for batch 3

- Keyboard diagrams or staff notation on lesson cards, and per-bar feedback for lessons.
- Real durations for session steps, and storing which lessons made up a finished session.
- Changes to the ladder, the unlock rule, scoring or the schedule.
- Course import, and course authoring in Create (batch 4).
