# Graph Report - Sonicthesia  (2026-12-28)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 14592 nodes · 46966 edges · 311 communities (295 shown, 16 thin omitted)
- Extraction: 86% EXTRACTED · 14% INFERRED · 0% AMBIGUOUS · INFERRED: 6671 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `58587f02`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- theme
- text_width
- reset
- settings/view.rs
- Color
- Context
- piano_sound.rs
- course/view.rs
- learn/view.rs
- community/view.rs
- overlay.rs
- light_plugin_editor/view.rs
- AppState
- devices.rs
- .new
- TranscribePanel
- library/view.rs
- song_details/view.rs
- lesson_view.rs
- scene/create/mod.rs
- manager.rs
- settings.rs
- button_width
- PianoKeyboardRenderer
- score/data.rs
- DeviceSettings
- display.rs
- design/mod.rs
- database.rs
- overlays.rs
- profile/view.rs
- playing/mod.rs
- home/view.rs
- sidebar.rs
- KeyCode
- settings/data.rs
- WidgetId
- path
- library/data.rs
- ListState
- plugins_view.rs
- play_hud/logic.rs
- test_app
- app.rs
- sheet.rs
- lumi_driver/driver.rs
- Response
- scene/community/mod.rs
- LiveScoreTracker
- lumi_probe.rs
- progress/engine.rs
- backend.rs
- codec.rs
- appearance.rs
- share.rs
- create/view.rs
- PlyWaterfallRenderer
- Request
- NeothesiaEvent
- recorder.rs
- SettingsInteraction
- progress_card.rs
- song_details/data.rs
- editor.rs
- Config
- Song
- CodeEditorState
- src/admin.rs
- rules.rs
- models.rs
- containers.rs
- profiles.rs
- popovers.rs
- SongEntry
- settings/plugins.rs
- lesson_scene.rs
- config/model.rs
- switcher.rs
- free_play/view.rs
- PlyPlayingScene
- sheet-model/src/lib.rs
- bank.rs
- Icon
- script.rs
- profile/data.rs
- client.rs
- KeyboardLayout
- LightPluginEditorScene
- studio.rs
- hands.rs
- interact.rs
- src/tests.rs
- first_run/view.rs
- home/data.rs
- src/transcribe.rs
- light_plugins/driver.rs
- challenges.rs
- Item
- session.rs
- HudAction
- community.rs
- config/mod.rs
- kit/toast.rs
- Setup
- .interact
- mic_calibration/view.rs
- ButtonProps
- images.rs
- course/data.rs
- Identity
- generate.rs
- create/store.rs
- community/scores.rs
- detector.rs
- OutputManager
- learn/data.rs
- transcribe_view.rs
- shell_layout
- community/data.rs
- DeviceId
- profile_picker/view.rs
- keys.rs
- analysis.rs
- ClientError
- routes/scores.rs
- button.rs
- synth_backend.rs
- gfx/input.rs
- lesson_data.rs
- highway.rs
- infer.rs
- keys_only.rs
- server_url
- EffectsManager
- Visual
- .build
- ladder.rs
- side_scroll.rs
- panels.rs
- segmented.rs
- engrave.rs
- progress/store.rs
- State
- ApiErrorCode
- download.rs
- Route
- LessonProgress
- EditDoc
- output_manager/mod.rs
- Lesson
- engrave
- flatpak-cargo-generator.py
- piano_keyboard.rs
- LightPlugin
- src/engine.rs
- light-plugins/src/model.rs
- timeline.rs
- piano_roll.rs
- profile_picker/data.rs
- light_plugin_editor/model.rs
- with
- theme.rs
- folders.rs
- mic_filter.rs
- github.rs
- Core
- KeyboardTheme
- capture.rs
- steps
- SynthConfig
- scene_tests.rs
- list.rs
- advice.rs
- scanner.rs
- LumiSession
- Hand
- NoteNaming
- sound/loader.rs
- community-server/src/credits.rs
- sheet_layout.rs
- create/data.rs
- f
- computer_keyboard.rs
- props
- .new
- super
- courses/mod.rs
- BarMap
- NoteStyle
- OutputDescriptor
- resources.rs
- hashset
- file.rs
- SimDevice
- track.rs
- kids/logic.rs
- HandMap
- lumi_driver/lights.rs
- kids/mod.rs
- light_plugin_editor/tests.rs
- settings/audio.rs
- gen.py
- tests/credits.rs
- scene/course/mod.rs
- learn/mod.rs
- Rect
- SaveForm
- .press
- router.rs
- duration
- Scope
- events.rs
- src/lights.rs
- Rgb
- SortPreference
- take.rs
- OxiEngine
- key_test.rs
- tests/scores.rs
- LibrarySort
- PlanState
- PlayersState
- draw
- KeyboardRange
- pathbuf
- mic_calibration.rs
- form.rs
- quantise.rs
- achievements.rs
- first_run/mod.rs
- steps
- nav.rs
- Game
- results.rs
- MidiFile
- progress/streak.rs
- build.yml
- vmouse
- KidsScene
- sound/engine.rs
- section_strip
- spell.rs
- tags.rs
- xp.rs
- Rect
- tokens.rs
- mic_calibration/data.rs
- Step
- routes/players.rs
- songs_with_both_hands.rs
- frame_stats.rs
- ShareForm
- octave.rs
- smf.rs
- src/course/mod.rs
- HostMessage
- kit_gallery.rs
- wav.rs
- toasts.rs
- landing_layout
- transition.rs
- PlaybackState
- Rgba
- TxOutcome
- free_play/data.rs
- Version
- course/loader.rs
- Rect
- Screen
- fallback.rs
- scripts
- steps
- steps
- steps
- to_code
- Calibration
- PlyPlayingScene
- RecordSettings
- PlyFreeplayScene
- tone.rs
- neothesia
- kids/snapshots.rs
- CalStep
- TxCard
- .go
- engrave_svg.rs
- Action
- profile/mod.rs
- Leave
- Cell
- Action
- Inputs
- cal_step
- AchFilter
- SynthSource
- Glyph
- Family
- PillKind
- packs_card
- neothesia-ai/src/args.rs
- JoinHandle<T>
- instance_fonts.sh
- try-pr

## God Nodes (most connected - your core abstractions)
1. `theme()` - 496 edges
2. `c()` - 481 edges
3. `draw_styled()` - 294 edges
4. `text_width()` - 278 edges
5. `Context` - 251 edges
6. `draw_rounded_rectangle()` - 232 edges
7. `WidgetId` - 175 edges
8. `Config` - 175 edges
9. `reset()` - 169 edges
10. `Icon` - 153 edges

## Surprising Connections (you probably didn't know these)
- `write_text_scale_pngs()` --calls--> `with_text_scale()`  [INFERRED]
  neothesia/src/scene/text_scale.rs → neothesia-core/src/design/studio.rs
- `about_links_open_the_licence_and_project_pages()` --references--> `url`  [INFERRED]
  neothesia/src/scene/settings/view.rs → .github/workflows/docs.yml
- `presses_with_command_ctrl_or_option_or_without_a_position_are_ignored()` --calls--> `f()`  [INFERRED]
  neothesia/src/computer_keyboard.rs → lumi/src/factory.rs
- `TEXT` --references--> `TextStyle`  [EXTRACTED]
  neothesia/src/ui/kit/choice_grid.rs → neothesia-core/src/design/studio.rs
- `CHIP_LABEL` --references--> `TextStyle`  [EXTRACTED]
  neothesia/src/ui/kit/stage.rs → neothesia-core/src/design/studio.rs

## Import Cycles
- 1-file cycle: `neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/view.rs`
- 1-file cycle: `neothesia/src/scene/song_details/view.rs -> neothesia/src/scene/song_details/view.rs`
- 1-file cycle: `neothesia/src/app.rs -> neothesia/src/app.rs`
- 1-file cycle: `neothesia/src/scene/playing/mod.rs -> neothesia/src/scene/playing/mod.rs`
- 1-file cycle: `neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/synth_backend.rs`
- 1-file cycle: `neothesia/src/ui/kit/input.rs -> neothesia/src/ui/kit/input.rs`
- 1-file cycle: `neothesia/src/lumi_driver/lights.rs -> neothesia/src/lumi_driver/lights.rs`
- 1-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/mod.rs`
- 1-file cycle: `neothesia/src/ui/kit/code_editor/tokens.rs -> neothesia/src/ui/kit/code_editor/tokens.rs`
- 1-file cycle: `neothesia-core/src/design/mod.rs -> neothesia-core/src/design/mod.rs`
- 2-file cycle: `neothesia/src/scene/settings/about.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/about.rs`
- 2-file cycle: `neothesia/src/scene/settings/community.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/community.rs`
- 2-file cycle: `neothesia/src/scene/settings/folders.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/folders.rs`
- 2-file cycle: `neothesia/src/scene/settings/piano_sound.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/piano_sound.rs`
- 2-file cycle: `light-plugins/src/codegen.rs -> light-plugins/src/lib.rs -> light-plugins/src/codegen.rs`
- 2-file cycle: `light-plugins/src/model.rs -> light-plugins/src/rules.rs -> light-plugins/src/model.rs`
- 2-file cycle: `light-plugins/src/engine.rs -> light-plugins/src/script.rs -> light-plugins/src/engine.rs`
- 2-file cycle: `light-plugins/src/engine.rs -> light-plugins/src/lib.rs -> light-plugins/src/engine.rs`
- 2-file cycle: `neothesia/src/scene/settings/general.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/general.rs`
- 2-file cycle: `neothesia/src/scene/course/data.rs -> neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/data.rs`

## Communities (311 total, 16 thin omitted)

### Community 0 - "theme"
Cohesion: 0.04
Nodes (230): draw_line(), draw_rounded_rectangle(), draw_rounded_rectangle_lines(), draw_styled(), draw_styled_ellipsized(), ellipsize(), render(), draw_staff_lines() (+222 more)

### Community 1 - "text_width"
Cohesion: 0.02
Nodes (202): TextStyle, Body, BodyStrong, Caption, Display, H1, H2, H3 (+194 more)

### Community 2 - "reset"
Cohesion: 0.04
Nodes (145): ThemeKind, Dark, HighContrast, Light, canvas_frame(), clips_of_a_page_slide(), esc(), escape_goes_back() (+137 more)

### Community 3 - "settings/view.rs"
Cohesion: 0.04
Nodes (158): with_text_scale(), toggle_rect(), section_description(), SettingsSection, About, Accessibility, .ALL, Appearance (+150 more)

### Community 4 - "Color"
Cohesion: 0.03
Nodes (123): Color, color_from_rgba(), opacity(), WHITE, YELLOW, draw_circle(), draw_circle_lines(), draw_convex() (+115 more)

### Community 5 - "Context"
Cohesion: 0.03
Nodes (41): scan_directories(), stats_due(), stats_push_is_throttled_and_needs_a_change(), Context, CLICK_NOTE, now_secs(), clock_now(), page_sounds_are_registered_with_the_mic_guard() (+33 more)

### Community 6 - "piano_sound.rs"
Cohesion: 0.04
Nodes (126): a_bank_is_missing_loading_unreadable_or_normal(), ask_remove(), bank(), bank_message(), bank_message_lines(), BANK_PAD_Y, bank_removable(), bank_row_h() (+118 more)

### Community 7 - "course/view.rs"
Cohesion: 0.03
Nodes (125): CoursePage, NodeState, Current, Done, Locked, Open, Skipped, NodeView (+117 more)

### Community 8 - "learn/view.rs"
Cohesion: 0.03
Nodes (126): CourseCardView, CourseTag, BuiltIn, Community, Yours, LearnView, PlanItemView, YourCourse (+118 more)

### Community 9 - "community/view.rs"
Cohesion: 0.02
Nodes (127): a_long_feed_line_wraps_to_at_most_three_lines(), ACTIONS_GAP, BANNER_H, BEST_COL_GAP, best_columns(), BEST_HINT, BEST_ROW_GAP, BEST_ROW_H (+119 more)

### Community 10 - "overlay.rs"
Cohesion: 0.04
Nodes (105): virtual_size(), focus(), a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas(), BODY_MAX_LINES, canvas(), CHECK_W, confirm_focuses_safe_choice(), CONTENT_FROM (+97 more)

### Community 11 - "light_plugin_editor/view.rs"
Cohesion: 0.04
Nodes (107): button_row(), buttons(), CELL_GAP, CELL_H, CELL_W, colours(), draw(), FOUND_SHOWN (+99 more)

### Community 12 - "AppState"
Cohesion: 0.05
Nodes (73): ApiError, ItemKind, Course, LightPlugin, Song, ItemSummary, ListPage, ListQuery (+65 more)

### Community 13 - "devices.rs"
Cohesion: 0.03
Nodes (112): ComputerKeyboardChoice, .ALL, Manual, Match, ComputerKeyboardLayout, .ALL, Azerty, Qwerty (+104 more)

### Community 14 - ".new"
Cohesion: 0.07
Nodes (114): Restore, a_link_of_two_lines_is_one_hit_area(), disabled_icon_button_ignores_click_and_focus(), focused_button_keeps_focus_when_it_starts_loading(), loading_button_ignores_enter(), tap_at(), a_click_picks_its_button(), a_nav_item_with_an_avatar_cuts_the_name_and_clicks() (+106 more)

### Community 15 - "TranscribePanel"
Cohesion: 0.04
Nodes (58): transcription_job_persisted_and_resumed(), audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), failure_text(), IMPORT_BPM (+50 more)

### Community 16 - "library/view.rs"
Cohesion: 0.05
Nodes (108): CardData, Catalog, filter_bar_level(), Level, .ALL, L0, L1, L2 (+100 more)

### Community 17 - "song_details/view.rs"
Cohesion: 0.04
Nodes (109): TrackRow, a_drum_row_has_no_menu(), a_hand_is_chosen_through_the_menu_and_reset_brings_the_detected_ones_back(), BACK_GAP, BACK_H, best_line_h(), board_card(), BOARD_HEAD_H (+101 more)

### Community 18 - "lesson_view.rs"
Cohesion: 0.05
Nodes (109): Fact, FactKind, Goal, Hand, Speed, InstructionCard, OffersCard, ResultCard (+101 more)

### Community 19 - "scene/create/mod.rs"
Cohesion: 0.05
Nodes (55): MAX_BPM, MIN_BPM, SaveTarget, New, write_draft(), selection_hand(), a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_title_change_does_not_overwrite_the_old_file() (+47 more)

### Community 20 - "manager.rs"
Cohesion: 0.05
Nodes (66): alsa_suffix_is_stripped_from_ids(), classify_lumi_case_insensitive(), connects_all_enabled_ports(), default_settings_rules(), DeviceManager, DeviceManager<B>, disable_closes_device(), duplicate_group_restarts_when_size_changes() (+58 more)

### Community 21 - "settings.rs"
Cohesion: 0.04
Nodes (93): MicStatus, Off, Running, Starting, Unavailable, app_tile_h(), piano_tile_h(), as_strs() (+85 more)

### Community 22 - "button_width"
Cohesion: 0.05
Nodes (98): action_props(), action_rects(), action_w(), added_w(), dialog_props(), dlg_id(), downloaded_w(), follow_action() (+90 more)

### Community 23 - "PianoKeyboardRenderer"
Cohesion: 0.04
Nodes (29): KeyNames, All, Off, OnlyC, a_key_keeps_the_hand_it_was_last_given(), InputSource, Gamepad, Keyboard (+21 more)

### Community 24 - "score/data.rs"
Cohesion: 0.04
Nodes (73): tag_phrase(), a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_run_with_a_hand_switch_claims_no_best(), a_weak_row_reads_percent_and_main_tag(), a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), Badge (+65 more)

### Community 25 - "DeviceSettings"
Cohesion: 0.04
Nodes (62): DeviceInfo, DeviceKind, Lumi, Microphone, Midi, DeviceSettings, clicks_accent_and_six_eight(), clicks_between() (+54 more)

### Community 26 - "display.rs"
Cohesion: 0.03
Nodes (88): paint_spinner(), BODY_MAX_W, BTN_GAP, CHIP_H, CHIP_MAX_W, CHIP_PAD, CORNER_STEPS, DASH (+80 more)

### Community 27 - "design/mod.rs"
Cohesion: 0.02
Nodes (90): ALL_THEMES, BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING (+82 more)

### Community 28 - "database.rs"
Cohesion: 0.06
Nodes (39): add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, DatabaseConnection, each_new_sort_orders_a_four_song_fixture(), find_song_id_by_path_matches_upserted_song() (+31 more)

### Community 29 - "overlays.rs"
Cohesion: 0.04
Nodes (75): baseline(), BODY, BRAVURA, context(), current_transform(), dimensions(), draw_glyph(), draw_spaced() (+67 more)

### Community 30 - "profile/view.rs"
Cohesion: 0.05
Nodes (89): ach_cap(), ach_cols(), ach_count_text(), ach_shown(), ach_toggle(), PageState, run_cap(), show_all_toggles_the_grid() (+81 more)

### Community 31 - "playing/mod.rs"
Cohesion: 0.06
Nodes (67): hand_or_split(), no_hand_splits_at_middle_c(), tall_keys_chip_top(), a_hit_is_right_and_a_wrong_key_wrong_until_released(), a_hit_on_time_scores_and_builds_the_streak(), a_jump_back_does_not_sound_the_place_just_left(), a_lesson_rung_keeps_its_own_rule_for_sound(), a_mouse_held_key_is_let_go_wherever_the_button_comes_up() (+59 more)

### Community 32 - "home/view.rs"
Cohesion: 0.05
Nodes (80): HomeData, RecentRow, RowState, Current, Done, Todo, TodayCard, TodayRow (+72 more)

### Community 33 - "sidebar.rs"
Cohesion: 0.05
Nodes (78): sidebar_click_is_reselect(), a_locked_nav_ignores_clicks_and_unlocks(), a_long_device_name_takes_two_lines_and_ends_in_an_ellipsis(), a_long_player_name_is_cut_short_of_the_switch_button(), click_at(), content_rect_defaults_to_the_canvas_and_follows_the_setter(), content_width_at_2560(), device_card_shows_a_short_name_and_detail_in_full_at_every_size() (+70 more)

### Community 34 - "KeyCode"
Cohesion: 0.04
Nodes (82): KeyCode, Backspace, Delete, Down, End, Enter, Escape, F3 (+74 more)

### Community 35 - "settings/data.rs"
Cohesion: 0.04
Nodes (75): ColourModeV1, Night, Piano, Rainbow, Single, MicSettingsV1, OctaveModeV1, Auto (+67 more)

### Community 36 - "WidgetId"
Cohesion: 0.04
Nodes (69): validate_name(), id(), id(), id(), id(), id(), id(), id() (+61 more)

### Community 37 - "path"
Cohesion: 0.04
Nodes (27): Config, env_secret(), PackConfig, PaddleEnv, Live, Sandbox, parses_packs_and_never_prints_secrets(), Secret (+19 more)

### Community 38 - "library/data.rs"
Cohesion: 0.04
Nodes (74): a_never_played_song_is_new_and_has_no_score(), an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, card_data(), card_difficulty_length_and_score(), CARD_MIN_W (+66 more)

### Community 39 - "ListState"
Cohesion: 0.08
Nodes (77): list_body(), ListBody, Empty, Loading, Offline, Rows, Unavailable, ListState (+69 more)

### Community 40 - "plugins_view.rs"
Cohesion: 0.04
Nodes (69): ADDED_TOAST, AddForm, check_text(), Fetched, Failed, Ready, Waiting, from_community() (+61 more)

### Community 41 - "play_hud/logic.rs"
Cohesion: 0.04
Nodes (76): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), countdown_counts_3_2_1(), countdown_digit() (+68 more)

### Community 42 - "test_app"
Cohesion: 0.06
Nodes (63): account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days(), nickname_taken_case_insensitive(), per_key_request_rate_limited(), replayed_signature_rejected(), stale_time_is_clock_skew() (+55 more)

### Community 43 - "app.rs"
Cohesion: 0.04
Nodes (60): set_active_profile_dir(), a_failed_switch_keeps_only_the_name_error_in_full(), a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), a_sliding_page_never_paints_over_the_sidebar(), activate_selected_profile(), back_from_empty_history_goes_home(), back_is_noop(), back_on_home_is_a_noop_even_with_history() (+52 more)

### Community 44 - "sheet.rs"
Cohesion: 0.04
Nodes (59): NoteView, .ALL, .BUILT, Falling, Highway, KeysOnly, Sheet, SheetFalling (+51 more)

### Community 45 - "lumi_driver/driver.rs"
Cohesion: 0.06
Nodes (45): LumiSettingsV1, LumiSongColours, ByHand, PerNote, SameAsScreen, auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow() (+37 more)

### Community 46 - "Response"
Cohesion: 0.04
Nodes (42): PlayerProfile, fingerprint_cached_and_recomputed_on_change(), mtime_of(), path_for(), SCHEMA, song_fingerprint(), AppEvent, Downloaded (+34 more)

### Community 47 - "scene/community/mod.rs"
Cohesion: 0.07
Nodes (56): ReportReason, Broken, Copyright, Offensive, Other, a_finished_install_closes_the_add_dialog_and_marks_only_the_plug_in_list(), a_key_without_a_looked_up_account_is_asked_for_first(), a_refused_plug_in_share_or_install_stays_in_its_dialog() (+48 more)

### Community 48 - "LiveScoreTracker"
Cohesion: 0.04
Nodes (28): LiveScoreTracker, test_accuracy_calculation(), test_multiplier_effect(), test_reset(), test_score_accumulation(), ScoreResult, StarRating, .FIVE (+20 more)

### Community 49 - "lumi_probe.rs"
Cohesion: 0.05
Nodes (32): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+24 more)

### Community 50 - "progress/engine.rs"
Cohesion: 0.07
Nodes (49): is_song_key(), local_day(), DayTotals, CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY, db() (+41 more)

### Community 51 - "backend.rs"
Cohesion: 0.05
Nodes (28): MidirBackend, MidirHandle, MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair() (+20 more)

### Community 52 - "codec.rs"
Cohesion: 0.06
Nodes (60): bit_writer_reader_roundtrip(), BitReader, BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), COALESCE_BELOW, compute_diff() (+52 more)

### Community 53 - "appearance.rs"
Cohesion: 0.05
Nodes (69): height(), access_layout(), accessibility_height(), AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, BARS, BLACK_LEFTS (+61 more)

### Community 54 - "share.rs"
Cohesion: 0.06
Nodes (56): ShareMeta, light_plugin_meta(), duplicate(), forget_at(), key_path(), key_path_in(), keystore_round_trip(), load() (+48 more)

### Community 55 - "create/view.rs"
Cohesion: 0.03
Nodes (73): NO_INPUT_HINT, BANNER_BODY, BANNER_H, BANNER_PAD, BANNER_TITLE, BLOCK_GAP, CHIP_GAP, CLASH_TITLE (+65 more)

### Community 56 - "PlyWaterfallRenderer"
Cohesion: 0.05
Nodes (27): MidiNote, NoteList, TrackChannelConfig, test_waterfall_renderer_creation(), test_waterfall_renderer_notes_empty(), a_focus_dims_by_note_else_the_channel_does(), a_name_takes_a_tag_when_the_bar_cannot_hold_it(), DIMMED_OPACITY (+19 more)

### Community 57 - "Request"
Cohesion: 0.04
Nodes (47): Request, Board, CancelJob, Checkout, CreateAccount, Credits, DeleteAccount, Download (+39 more)

### Community 58 - "NeothesiaEvent"
Cohesion: 0.04
Nodes (55): DifficultyLevel, Easy, Hard, Medium, HandSelection, Both, Left, Right (+47 more)

### Community 59 - "recorder.rs"
Cohesion: 0.07
Nodes (52): build_run(), build_run_matches_presses(), disturbed_runs_are_not_timed(), DOUBLED_NOTE_SECS, drill_key(), drill_runs_have_their_own_history(), expected_notes(), expected_notes_only_what_the_player_plays() (+44 more)

### Community 60 - "SettingsInteraction"
Cohesion: 0.03
Nodes (62): SettingsInteraction, AccidentalsSelected, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice (+54 more)

### Community 61 - "progress_card.rs"
Cohesion: 0.07
Nodes (64): coach_text(), coach_text_examples(), main_trouble(), RunPoint, WeakSection, a_weak_passage_keeps_the_newest_eight_runs_oldest_first(), bars(), BAR_GAP (+56 more)

### Community 62 - "song_details/data.rs"
Cohesion: 0.05
Nodes (57): difficulty_tone(), a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip(), a_row_says_when_its_track_starts_and_where_it_plays(), an_empty_song_has_one_empty_bar(), avatar_initials_and_counts(), bar_at_x(), bar_at_x_at_the_edges() (+49 more)

### Community 63 - "editor.rs"
Cohesion: 0.07
Nodes (64): Grid, .ALL, Eighth, Quarter, Sixteenth, TripletEighth, BAR_GAP, base() (+56 more)

### Community 64 - "Config"
Cohesion: 0.04
Nodes (5): Config, config_round_trips_ui_theme(), reset_settings_keeps_folders_devices_and_flags(), setup_flag_decides_first_run(), KnownDeviceV1

### Community 65 - "Song"
Cohesion: 0.05
Nodes (44): an_accompaniment_plays_for_you_and_may_be_hidden(), board_mode(), board_mode_selection(), only_tracks_that_play_for_you_stay_hidden(), Overflow, EditRecording, overflow_item_visibility(), overflow_items() (+36 more)

### Community 66 - "CodeEditorState"
Cohesion: 0.07
Nodes (31): Class, class(), Other, Space, Word, clean(), CodeEditorState, head() (+23 more)

### Community 67 - "src/admin.rs"
Cohesion: 0.05
Nodes (56): account_key(), credits(), credits_grant(), open_db(), open_reports(), OpenReport, ScoreRow, scores() (+48 more)

### Community 68 - "rules.rs"
Cohesion: 0.07
Nodes (57): Applied, apply(), dark_keeps_a_lower_rule_from_lighting_the_key(), default_rules(), each_when_matches_its_states_and_press_matches_all_presses(), event(), every_lights_the_whole_keyboard_except_keys_already_decided(), KeyEvent (+49 more)

### Community 69 - "models.rs"
Cohesion: 0.04
Nodes (51): to_db_maps_fields_and_trims_search(), runs(), DatabaseError, InitializationFailed, PathNotSet, SongNotFound, Sqlite, default_db_path() (+43 more)

### Community 70 - "containers.rs"
Cohesion: 0.06
Nodes (63): action_props(), AVATAR_D, AVATAR_GAP, AVATAR_PAD, BAR_H, BAR_INSET, BAR_W, begin_frame() (+55 more)

### Community 71 - "profiles.rs"
Cohesion: 0.07
Nodes (47): a_child_is_read_from_their_folder_and_default_never_is_one(), a_failed_new_child_leaves_nothing(), a_failed_new_player_leaves_no_phantom(), a_target_whose_database_cannot_open_is_not_selected(), active_and_default_profiles_cannot_be_deleted(), ACTIVE_FILE, corrupt_registry_is_backed_up_and_the_players_on_disk_return(), DATABASE_FILE (+39 more)

### Community 72 - "popovers.rs"
Cohesion: 0.06
Nodes (52): controls(), hud_layout(), hud_layout_grows_with_text_scale(), hud_layout_holds_at_every_text_scale_and_width(), hud_layout_holds_at_every_width(), layout_controls_are_big_enough_and_inside(), layout_controls_do_not_overlap(), Rect (+44 more)

### Community 73 - "SongEntry"
Cohesion: 0.06
Nodes (40): catalog_without_dirs_puts_everything_in_my_folders(), filter_source(), a_click_keeps_its_song_when_the_list_reorders(), a_running_scan_with_no_report_shows_the_scanning_state(), entry(), open_event(), opening_a_missing_file_gives_no_event(), PlySongLibraryScene (+32 more)

### Community 74 - "settings/plugins.rs"
Cohesion: 0.07
Nodes (53): a_lumi_range_off_the_upright_keys_is_still_announced_at_that_end(), BIG_H, BUTTON_H, CARD_GAP_IN, CARD_PAD, card_title(), draw(), empty_line() (+45 more)

### Community 75 - "lesson_scene.rs"
Cohesion: 0.07
Nodes (32): load(), Unit, CardModel, Between, Drill, Instruction, Offers, Result (+24 more)

### Community 76 - "config/model.rs"
Cohesion: 0.05
Nodes (45): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_animation_offset(), default_animation_speed() (+37 more)

### Community 77 - "switcher.rs"
Cohesion: 0.07
Nodes (50): switch_id(), a_row_click_switches_and_a_locked_nav_closes(), AVATAR, BUTTON_GAP, BUTTON_H, Chosen, Dismiss, Manage (+42 more)

### Community 78 - "free_play/view.rs"
Cohesion: 0.08
Nodes (53): the_page_text_stays_inside_its_cards_at_every_text_size(), first_run_text_stays_clear_at_every_text_size(), SoundLabel, the_default_bank_reads_bundled_piano(), a_press_outside_the_open_popover_closes_it(), controls(), DIVIDER_GAP, draw() (+45 more)

### Community 79 - "PlyPlayingScene"
Cohesion: 0.07
Nodes (7): Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, streak_pulse_restarts_only_when_the_streak_grows(), after_a_switch_only_the_notes_due_since_are_measured(), PlyPlayingScene

### Community 80 - "sheet-model/src/lib.rs"
Cohesion: 0.06
Nodes (48): beam(), group_ticks(), secs_in(), Accidental, DoubleFlat, DoubleSharp, Flat, Natural (+40 more)

### Community 81 - "bank.rs"
Cohesion: 0.07
Nodes (40): source_tone(), BankEntry, BankFormat, Sf2, Sf3, BankSource, Bundled, Folder (+32 more)

### Community 82 - "Icon"
Cohesion: 0.03
Nodes (59): every_section_has_its_own_icon_and_a_description(), Icon, Accessibility, Back, Check, ChevronDown, ChevronRight, ChevronUp (+51 more)

### Community 83 - "script.rs"
Cohesion: 0.06
Nodes (27): nearest(), picks_the_closest_and_the_first_on_a_tie(), distance(), edit_distance(), explain(), MAX_NAME_CHARS, MAX_TYPO, OURS (+19 more)

### Community 84 - "profile/data.rs"
Cohesion: 0.07
Nodes (53): achievements_list_shape(), all_achievements(), AchievementView, ProfileSnapshot, Totals, Hold, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today() (+45 more)

### Community 85 - "client.rs"
Cohesion: 0.09
Nodes (18): Board, CreateAccount, PlayerStats, Report, Checkout, CheckoutReq, Client, BadResponse (+10 more)

### Community 86 - "KeyboardLayout"
Cohesion: 0.05
Nodes (18): Box2D, Point, Rect, Size, NoteVisual, Waterfall, WaterfallConfig, WaterfallNote (+10 more)

### Community 87 - "LightPluginEditorScene"
Cohesion: 0.08
Nodes (11): Assignment, keyboards(), LightPluginEditorScene, Shown, Autosave, the_code_is_checked_after_300_ms_and_saved_after_500(), Buttons, Community (+3 more)

### Community 88 - "studio.rs"
Cohesion: 0.04
Nodes (50): ALL, ALL_STYLES, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL (+42 more)

### Community 89 - "hands.rs"
Cohesion: 0.08
Nodes (53): a_busy_track_entering_late_is_left_out_of_an_orchestra(), a_busy_violin_entering_late_is_not_a_hand(), a_left_chord_reaching_past_middle_c_stays_left(), a_piano_covering_the_song_wins_over_a_few_more_instruments(), a_piano_in_just_over_half_the_windows_keeps_the_hands(), a_single_early_track_leaves_all_tracks_eligible(), a_single_line_melody_is_all_right(), a_small_late_piano_is_not_both_hands_over_a_full_orchestra() (+45 more)

### Community 90 - "interact.rs"
Cohesion: 0.09
Nodes (51): code_line_xs(), draw_code_line(), apply(), BLINK_S, CARET_W, clamp_scroll(), code_editor(), col_x() (+43 more)

### Community 91 - "src/tests.rs"
Cohesion: 0.11
Nodes (50): Sheet, a_c_major_scale_has_no_accidentals(), a_chord_on_the_beat_does_not_hide_a_triplet(), a_chord_released_unevenly_is_one_value(), a_dotted_quarter_in_6_8(), a_half_note_over_the_bar_line_is_two_tied_quarters(), a_key_change_takes_effect_at_the_next_bar_line(), a_loosely_played_fur_elise_gives_the_same_sheet() (+42 more)

### Community 92 - "first_run/view.rs"
Cohesion: 0.09
Nodes (53): draw_wrapped(), DeviceRow, Action, AddFolder, Back, Finish, Next, SelectDevice (+45 more)

### Community 93 - "home/data.rs"
Cohesion: 0.08
Nodes (46): a_resume_record_for_a_deleted_song_is_ignored(), at(), build_hero(), build_recent(), build_today(), build_week(), clock(), clock_formats_minutes_and_seconds() (+38 more)

### Community 94 - "src/transcribe.rs"
Cohesion: 0.08
Nodes (37): JobCreated, JobState, Done, Failed, Queued, Running, cancel(), check_room() (+29 more)

### Community 95 - "light_plugins/driver.rs"
Cohesion: 0.11
Nodes (29): a_changed_preview_starts_over_and_a_song_takes_its_place(), a_new_song_first_ends_the_one_before(), a_preview_shows_its_keys_until_stopped(), a_song_starts_lights_and_ends_with_every_key_dark_then_stop(), addressed(), an_error_darkens_and_stops_that_keyboard_with_one_notice(), an_unplugged_keyboard_is_dropped_quietly_and_started_again_when_back(), another_plug_in_counts_from_the_next_song() (+21 more)

### Community 96 - "challenges.rs"
Cohesion: 0.09
Nodes (52): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+44 more)

### Community 97 - "Item"
Cohesion: 0.08
Nodes (39): draw(), accidental_glyph(), Chord, Chord<'a>, draw_beam(), draw_ties(), draw_triplets(), flags() (+31 more)

### Community 98 - "session.rs"
Cohesion: 0.08
Nodes (38): rgb565(), ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload(), BEGIN_RESEND, CHALLENGE_MAGIC (+30 more)

### Community 99 - "HudAction"
Cohesion: 0.06
Nodes (42): a_press_the_hud_uses_is_marked(), action_for_shortcut(), Hud, HudAction, AllSettings, Leave, Restart, Resume (+34 more)

### Community 100 - "community.rs"
Cohesion: 0.09
Nodes (44): a_long_recovery_code_wraps_on_a_group_boundary(), Account, account_row(), BOX_PAD, card_h(), code_box_h(), code_button(), code_lines() (+36 more)

### Community 101 - "config/mod.rs"
Cohesion: 0.06
Nodes (35): config_round_trips_library_prefs(), legacy_fixed_touch_survives_first_bank_pick(), migrate_soundfont_path_to_selection(), migrate_velocity_flag(), old_config_without_known_devices_loads(), old_config_without_mic_loads(), old_config_without_sound_loads(), old_file_without_ui_fields_loads_defaults() (+27 more)

### Community 102 - "kit/toast.rs"
Cohesion: 0.07
Nodes (34): VIRTUAL_H, VIRTUAL_W, hit_rect(), at_most_four_visible(), CLOSE_INSET, CLOSE_SIZE, GAP, Geometry (+26 more)

### Community 103 - "Setup"
Cohesion: 0.10
Nodes (28): Blocks, PaletteColour, a_colour_that_never_changes_and_none_found_make_one_colour(), after_127_numbers_it_is_finished(), another_key_is_tried_instead_from_the_target_or_the_screen(), answers_outside_their_step_do_nothing(), back_with_no_colour_yet_asks_about_the_light_again(), CHANNELS (+20 more)

### Community 104 - ".interact"
Cohesion: 0.07
Nodes (26): hit(), a_running_take_locks_the_landing_links_and_modes(), space_toggles_play_only_when_no_text_field_has_focus(), a_click_does_not_drag_but_a_real_drag_does(), a_click_on_an_off_grid_note_changes_nothing(), Drag, Box, Marker (+18 more)

### Community 105 - "mic_calibration/view.rs"
Cohesion: 0.08
Nodes (45): a_result_buttons_retry_and_accept(), BEAT, BEAT_GAP, beat_gap(), BODY_W, button_row(), C4_KEY, CARD_CHROME (+37 more)

### Community 106 - "ButtonProps"
Cohesion: 0.08
Nodes (39): draw(), HERO_GAP, hero_h(), HERO_PAD, Layout, layout(), licence_rows(), link() (+31 more)

### Community 107 - "images.rs"
Cohesion: 0.08
Nodes (31): a_failed_decode_is_never_retried_even_after_eviction(), a_request_ends_as_missing_when_the_decoder_thread_did_not_start(), cache_broken_png_becomes_missing(), cache_missing_file_becomes_missing(), cache_text_file_becomes_missing(), CANCELLED, cover_seed(), Ready (+23 more)

### Community 108 - "course/data.rs"
Cohesion: 0.10
Nodes (42): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+34 more)

### Community 109 - "Identity"
Cohesion: 0.15
Nodes (27): Identity, multipart(), TestApp, app(), audio_files(), bal(), cancel_queued_refunds(), cost_computed_server_side() (+19 more)

### Community 110 - "generate.rs"
Cohesion: 0.12
Nodes (45): a_drill_leaves_the_accompaniment_out(), a_drill_uses_the_hands_the_player_chose(), base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver() (+37 more)

### Community 111 - "create/store.rs"
Cohesion: 0.09
Nodes (42): read_smf(), render_smf_with(), SmfMeta, a_failed_write_leaves_the_target_intact(), a_stale_sidecar_gives_no_tempo(), clear_draft(), clip(), doc() (+34 more)

### Community 112 - "community/scores.rs"
Cohesion: 0.06
Nodes (39): every_branch(), is_learn(), leaves_out_notes(), NotRanked, Disturbed, FreePlay, HandsChanged, LearnMode (+31 more)

### Community 113 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 114 - "OutputManager"
Cohesion: 0.08
Nodes (8): clear_output(), MidiBackend, Loading, OutputConnection, DummyOutput, Midi, Synth, OutputManager

### Community 115 - "learn/data.rs"
Cohesion: 0.10
Nodes (45): PracticePart, New, Review, WarmUp, CalendarDay, a_brand_new_player_gets_the_first_lesson(), a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state(), a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan() (+37 more)

### Community 116 - "transcribe_view.rs"
Cohesion: 0.05
Nodes (41): BACK_TO_RECORDING, BOTTOM, BUSY_STEPS, COST_NOTE, FILE_H, FILE_TILE, HEADER_GAP, how_card() (+33 more)

### Community 117 - "shell_layout"
Cohesion: 0.17
Nodes (45): a_drag_ends_when_the_window_loses_focus(), a_long_track_list_takes_the_room_of_a_chart_that_does_not_fit(), a_track_that_does_not_fit_is_reached_by_scrolling(), an_empty_board_and_many_tracks_draw(), bar_x(), click(), clicking_a_hand_segment_sets_the_hands(), clicking_a_mode_card_changes_the_plan() (+37 more)

### Community 118 - "community/data.rs"
Cohesion: 0.08
Nodes (43): BestSong, best(), days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), downloads_label(), feed_lines_and_meta(), feed_rows() (+35 more)

### Community 119 - "DeviceId"
Cohesion: 0.09
Nodes (20): id(), MIC_ID, DeviceId, computer_keyboard_has_no_settings_and_still_reaches_scene_and_synth(), connect_toast(), disconnect_toast_names_the_device(), game_sound_off_scores_but_silent(), game_sound_on_plays() (+12 more)

### Community 120 - "profile_picker/view.rs"
Cohesion: 0.08
Nodes (35): a_click_plays_and_a_click_on_nothing_keeps_the_focus(), arrows_and_tab_move_the_focus_with_the_selection(), AVATAR, CARD_GAP, CARD_PAD_BOTTOM, CARD_PAD_X, CARD_RADIUS, CHARACTER_TOP_GAP (+27 more)

### Community 121 - "keys.rs"
Cohesion: 0.09
Nodes (30): KeyState, Pressed, Right, Waiting, Wrong, each_source_holds_and_lets_go_of_its_own_keys(), Held, key_name() (+22 more)

### Community 122 - "analysis.rs"
Cohesion: 0.10
Nodes (41): bars(), Count, counts_for_progress(), course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE, MAX_SECTION_BARS (+33 more)

### Community 123 - "ClientError"
Cohesion: 0.06
Nodes (35): nickname_rules(), validate_nickname(), ClientError, Api, Unreachable, Op, Account, Download (+27 more)

### Community 124 - "routes/scores.rs"
Cohesion: 0.11
Nodes (32): Account, ScoreAck, ServerInfo, account_by_key(), account_by_nickname(), ACCOUNT_COLS, account_row(), AccountRow (+24 more)

### Community 125 - "button.rs"
Cohesion: 0.09
Nodes (39): a_sub_label_widens_the_button_only_when_it_is_the_longer_line(), button_and_paint_button_draw_the_same(), button_width_grows_with_label(), ButtonKind, Danger, DangerOutline, Ghost, InfoLink (+31 more)

### Community 126 - "synth_backend.rs"
Cohesion: 0.10
Nodes (22): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), SAMPLES_SIZE (+14 more)

### Community 127 - "gfx/input.rs"
Cohesion: 0.09
Nodes (31): a_key_without_a_physical_key_falls_back_to_the_logical_one(), a_qwertz_keyboard_plays_by_position_so_its_z_is_not_an_octave_key(), an_azerty_keyboard_plays_c4_from_the_key_in_the_a_position(), azerty_keys_play_by_position_not_by_letter(), capture(), consuming_hides_piano_letters_from_is_key_pressed(), down(), edit_events() (+23 more)

### Community 128 - "lesson_data.rs"
Cohesion: 0.13
Nodes (40): Rung, a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best() (+32 more)

### Community 129 - "highway.rs"
Cohesion: 0.09
Nodes (34): BAR_LINE_ALPHA, BAR_LINE_Z, bar_lines(), draw_road(), fade(), FADE_Z, far_notes_fade_and_small_names_are_not_written(), FAR_Z (+26 more)

### Community 130 - "infer.rs"
Cohesion: 0.08
Nodes (22): TranscribedNote, decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), deframe(), enframe(), get_binarized_output_from_regression(), is_monotonic_neighbour() (+14 more)

### Community 131 - "keys_only.rs"
Cohesion: 0.08
Nodes (38): a_bar_takes_the_colour_of_the_strongest_note_and_the_players_weigh_more(), a_key_fills_over_the_last_second_and_a_bit(), a_key_stays_full_until_the_player_presses_it(), a_long_held_note_is_still_found_far_from_its_start(), a_repeated_note_empties_and_fills_again(), alpha(), Bar, BARS (+30 more)

### Community 132 - "server_url"
Cohesion: 0.06
Nodes (24): base_dir(), built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve() (+16 more)

### Community 133 - "EffectsManager"
Cohesion: 0.07
Nodes (6): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback, flash_alpha(), reduce_motion_skips_the_shake_and_dims_the_flash()

### Community 134 - "Visual"
Cohesion: 0.10
Nodes (36): tween(), choice_grid(), choice_grid_height(), choice_grid_rects(), GAP, ROW_H, TEXT, the_buttons_are_44_high_side_by_side_and_apart() (+28 more)

### Community 135 - ".build"
Cohesion: 0.10
Nodes (20): a_config_with_a_path_saves_there(), a_keyboards_light_plugin_is_saved_and_survives_a_reset(), folders_roundtrip_through_file(), known_devices_roundtrip(), lumi_settings_roundtrip(), mic_settings_roundtrip(), Model, old_file_without_new_fields_keeps_folders() (+12 more)

### Community 136 - "ladder.rs"
Cohesion: 0.10
Nodes (28): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+20 more)

### Community 137 - "side_scroll.rs"
Cohesion: 0.09
Nodes (34): draw_note_name(), note_name_width(), NoteLook, NoteName, draw_box(), draw_name(), NoteBox, shade() (+26 more)

### Community 138 - "panels.rs"
Cohesion: 0.10
Nodes (36): with_opacity(), HudLayout, HudView, action_for_click(), action_for_control(), CARD_PAD, CARD_ROW_GAP, click() (+28 more)

### Community 139 - "segmented.rs"
Cohesion: 0.11
Nodes (38): alpha_of(), centred_top(), DISABLED_ALPHA, FIT_PAD, fit_pad(), FIT_PAD_COMPACT, fit_weights(), fitted_segments_follow_their_labels_and_icons_switch() (+30 more)

### Community 140 - "engrave.rs"
Cohesion: 0.05
Nodes (42): ACCIDENTAL_GAP, ACCIDENTAL_STEPS, AFTER_BAR, BAR_WIDTH, BASS_CROSSES, BASS_FAR, BASS_NEAR, BEAM_RISE (+34 more)

### Community 141 - "progress/store.rs"
Cohesion: 0.12
Nodes (36): database_with_xp(), level_of(), add_xp_event(), clear_resume(), clear_resume_for(), clearing_for_a_song_keeps_the_record_of_another_song(), count_xp_events(), DayRow (+28 more)

### Community 142 - "State"
Cohesion: 0.06
Nodes (37): lesson_play(), over_the_song(), PHRASE_BEATS, phrase_song(), PHRASES, pose(), render_shot(), scene_for() (+29 more)

### Community 143 - "ApiErrorCode"
Cohesion: 0.06
Nodes (29): ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits, InvalidFile (+21 more)

### Community 144 - "download.rs"
Cohesion: 0.08
Nodes (32): course_id_rules(), course_ids(), local_course_prefix(), song_id(), song_id_is_hex_sha256(), validate_course_id(), bad_course_is_refused(), colliding_looking_pairs_get_distinct_files() (+24 more)

### Community 145 - "Route"
Cohesion: 0.07
Nodes (19): apply_deep_link(), clear_resume(), gain_on_leave(), record_resume(), Sonicthesia, with_sounding(), Route, Community (+11 more)

### Community 146 - "LessonProgress"
Cohesion: 0.13
Nodes (29): course(), is_unlocked(), lesson(), LessonProgress, migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews(), skipping_marks_the_lesson_and_keeps_its_record() (+21 more)

### Community 147 - "EditDoc"
Cohesion: 0.11
Nodes (28): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+20 more)

### Community 148 - "output_manager/mod.rs"
Cohesion: 0.08
Nodes (23): a_sync_keeps_the_bundled_bank_failure(), BankStatus, Active, Fallback, Idle, NoBank, Notice, NoticeKind (+15 more)

### Community 149 - "Lesson"
Cohesion: 0.08
Nodes (25): AGAIN_SECS, EAR, HELP_SECS, LEAD_SECS, Lesson, Mark, Alone, Helped (+17 more)

### Community 150 - "engrave"
Cohesion: 0.13
Nodes (35): engrave(), Engraving, Header, interpolate(), staff_distance(), a_change_of_tempo_inside_a_bar_is_followed(), a_doubled_pitch_has_one_head(), a_hand_alone_far_out_crosses_to_the_other_staff() (+27 more)

### Community 151 - "flatpak-cargo-generator.py"
Cohesion: 0.12
Nodes (16): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+8 more)

### Community 152 - "piano_keyboard.rs"
Cohesion: 0.06
Nodes (25): DARK, ACCIDENTAL_W, Accidental, Flat, Natural, Sharp, a_press_on_an_upright_key_finds_what_is_drawn_there(), anchors_stand_right_of_their_upright_key() (+17 more)

### Community 153 - "LightPlugin"
Cohesion: 0.13
Nodes (34): LightPlugin, a_download_is_kept_under_its_uploader_and_updated_in_place(), a_key_is_never_a_path(), a_new_plug_in_never_takes_anothers_place(), checked_text(), delete_in(), export(), export_import_and_delete() (+26 more)

### Community 154 - "src/engine.rs"
Cohesion: 0.13
Nodes (27): a_failed_call_leaves_nothing_behind(), blocks_message(), blocks_send_the_same_bytes_as_their_code(), check(), check_runs_the_templates_and_finds_bad_messages(), code(), colour_and_nearest_are_available(), costly_scripts_end_quickly() (+19 more)

### Community 155 - "light-plugins/src/model.rs"
Cohesion: 0.08
Nodes (33): a_file_without_rules_lights_the_waiting_notes(), Blocks, checks_format_id_name_and_keyboard(), checks_slot_and_palette_limits_also_in_the_code_origin(), Dark, Own, SameWithoutColour, eight_rules_are_accepted_and_nine_refused() (+25 more)

### Community 156 - "timeline.rs"
Cohesion: 0.09
Nodes (28): LoopHandle, End, Start, a_press_on_the_loop_handle_beside_the_track_counts(), Drag, Handle, Seek, END_SLACK (+20 more)

### Community 157 - "piano_roll.rs"
Cohesion: 0.09
Nodes (32): HIGH_CONTRAST, Palette, dashed_line(), dashed_rect(), doc_end(), DRAG_THRESHOLD, EDGE_PX, HIGH_PITCH (+24 more)

### Community 158 - "profile_picker/data.rs"
Cohesion: 0.09
Nodes (25): PlayerCard, Players, a_row_is_scrolled_into_view(), Card, cards_are_tall_up_to_three_players_and_shrink_to_fit(), CardSize, Choice, NewPlayer (+17 more)

### Community 159 - "light_plugin_editor/model.rs"
Cohesion: 0.12
Nodes (20): a_broken_plug_in_is_not_saved_and_says_why(), a_community_plug_in_cannot_be_changed(), a_new_plug_in_lights_in_several_colours_with_the_starting_rules(), a_set_up_replaces_code_written_by_hand(), CHECK_DELAY, clean_name(), code_is_hand_written_until_it_is_typed_back(), Due (+12 more)

### Community 160 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 161 - "theme.rs"
Cohesion: 0.11
Nodes (28): Picker, PickerUi, ACTIVE, apply_frame_prefs(), env_wins(), following_uses_the_system_theme(), following_without_a_system_theme_keeps_the_chosen_one(), frame_prefs() (+20 more)

### Community 162 - "folders.rs"
Cohesion: 0.10
Nodes (33): BuiltIn, Downloads, Recordings, FolderRowView, scan_caption(), scan_fraction(), songs_title(), the_scan_texts_count_songs_and_files() (+25 more)

### Community 163 - "mic_filter.rs"
Cohesion: 0.12
Nodes (27): all_notes_off_and_clear_release_guard(), cc(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay(), guard_tail_secs() (+19 more)

### Community 164 - "github.rs"
Cohesion: 0.11
Nodes (32): branch_names_become_one_path_segment(), branch_sha(), build_state(), build_state_looks_at_this_commit_from_this_repo(), BuildState, Failed, None, Ready (+24 more)

### Community 165 - "Core"
Cohesion: 0.15
Nodes (22): window_focus_lost(), a_c_in_free_play_lights_the_character_of_its_octave(), a_mouse_note_is_released_on_release_panel_leave_and_screen_change(), a_second_press_releases_the_first(), a_sung_note_is_released_when_play_time_ends(), Core, core_on(), dance_notes_end_after_their_time_or_when_the_scene_leaves() (+14 more)

### Community 166 - "KeyboardTheme"
Cohesion: 0.08
Nodes (15): KeyboardTheme, NoteColor, OctaveTheme, ThemeName, Classic, Modern, Neon, Pastel (+7 more)

### Community 167 - "capture.rs"
Cohesion: 0.10
Nodes (8): AudioTap, cpal_capture_fails_gracefully_without_device(), CpalCapture, mic_tap_never_blocks(), open_stream(), Pending, START_TIMEOUT, TapSender

### Community 168 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 169 - "SynthConfig"
Cohesion: 0.12
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 170 - "scene_tests.rs"
Cohesion: 0.15
Nodes (29): delete(), hand_colour(), a_broken_version_never_overwrites_the_good_one_and_leaving_asks(), a_device_press_lights_the_key_and_its_rule(), a_keyboard_unplugged_during_the_set_up_starts_it_over(), a_lumi_press_is_explained(), a_rule_changed_in_the_editor_changes_what_the_keyboard_shows(), a_second_set_up_keeps_the_players_rules() (+21 more)

### Community 171 - "list.rs"
Cohesion: 0.08
Nodes (26): Sort, New, Popular, a_plug_ins_add_opens_its_dialog_and_never_downloads(), answer_for_the_other_tab_is_dropped(), item(), ListAction, Download (+18 more)

### Community 172 - "advice.rs"
Cohesion: 0.12
Nodes (20): Advice, learn_runs_do_not_hide_older_timed_ones(), PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice() (+12 more)

### Community 173 - "scanner.rs"
Cohesion: 0.15
Nodes (21): a_cancelled_scan_keeps_indexed_songs_and_removes_none_it_did_not_reach(), all_songs(), CancelAtFirst, corrupt_midi_is_skipped(), index_adds_midi_files(), missing_dir_is_ignored(), ProgressCallback, recordings_are_titled_from_the_folder_captured_for_the_scan() (+13 more)

### Community 174 - "LumiSession"
Cohesion: 0.12
Nodes (12): LumiSession, Packet, SessionState, Challenging, Ended, Failed, Handshaking, Idle (+4 more)

### Community 175 - "Hand"
Cohesion: 0.12
Nodes (28): Hand, Left, Right, a_note_fills_three_columns_and_the_rows_it_spans(), build(), cells(), COLUMNS, each_hand_is_scaled_to_its_own_range() (+20 more)

### Community 176 - "NoteNaming"
Cohesion: 0.07
Nodes (24): a_config_without_the_note_fields_loads(), lumi_settings_are_clamped(), lumi_settings_default_when_missing(), note_settings_round_trip(), Accidentals, Flats, Sharps, default_lumi_hint_lead_ms() (+16 more)

### Community 177 - "sound/loader.rs"
Cohesion: 0.15
Nodes (22): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank(), load_bank_checked() (+14 more)

### Community 178 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (22): add_entry(), ADMIN, apply_adjustment(), balance(), CHARGEBACK, checkout_of(), credit_purchase(), FREE (+14 more)

### Community 179 - "sheet_layout.rs"
Cohesion: 0.14
Nodes (20): draw_at(), every_view_draws_an_empty_and_a_one_note_song(), a_result_for_hands_no_longer_wanted_is_dropped(), a_stem_lasts_as_long_as_its_head_and_a_low_note_has_it_up(), an_empty_song_and_a_drums_only_song_have_no_sheet(), build(), Built, file() (+12 more)

### Community 180 - "create/data.rs"
Cohesion: 0.12
Nodes (22): a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline(), entry() (+14 more)

### Community 181 - "f"
Cohesion: 0.11
Nodes (29): frame(), BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode, Night (+21 more)

### Community 182 - "computer_keyboard.rs"
Cohesion: 0.15
Nodes (24): a_key_released_and_pressed_again_inside_one_frame_restarts_its_note(), a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz() (+16 more)

### Community 183 - "props"
Cohesion: 0.18
Nodes (30): RecordingRowView, TakeView, CountIn, Recording, a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe(), an_unusable_input_cannot_be_chosen(), click(), count_in() (+22 more)

### Community 184 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 185 - "super"
Cohesion: 0.11
Nodes (20): Args, bad_flag_and_two_targets_are_refused(), flags_and_target_in_any_order(), number_is_a_pr_and_anything_else_a_branch(), parse(), parse_strs(), parse_target(), Target (+12 more)

### Community 186 - "courses/mod.rs"
Cohesion: 0.14
Nodes (20): hit_window_song_secs(), body(), chord_warning(), chord_warning_only_mic_only(), focus(), HandFocus, hit_window_constant_in_real_time(), HIT_WINDOW_SECS (+12 more)

### Community 187 - "BarMap"
Cohesion: 0.13
Nodes (14): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+6 more)

### Community 188 - "NoteStyle"
Cohesion: 0.12
Nodes (21): colours_by_hand(), colours_of_the_piano_theme(), colours_per_note(), DARK_INK_ABOVE, ink_on(), ink_reads_on_both_ramps(), luminance(), names() (+13 more)

### Community 189 - "OutputDescriptor"
Cohesion: 0.08
Nodes (8): ActiveNote, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo, OutputDescriptor, DummyOutput, MidiOut, Synth

### Community 190 - "resources.rs"
Cohesion: 0.13
Nodes (27): Point, Rect, Size, ACTIVE_PROFILE_DIR, bundled_resource_path(), choose_settings_path(), choose_user_dir(), default_profile_can_keep_a_legacy_settings_path_while_new_profiles_are_isolated() (+19 more)

### Community 191 - "hashset"
Cohesion: 0.10
Nodes (21): check_notes(), parse_course(), parse_course_accepts_community_song_without_file(), Course, Hands, Both, Left, Right (+13 more)

### Community 192 - "file.rs"
Cohesion: 0.11
Nodes (23): a_format_0_file_gets_one_track_per_channel(), a_one_channel_format_0_file_is_unchanged(), format_0(), key_signatures_parsed(), KeySignatureEvent, no_key_signature_is_empty(), only_channel_10_is_drums(), parse_key_signatures() (+15 more)

### Community 193 - "SimDevice"
Cohesion: 0.12
Nodes (18): checksum(), misc(), PROGRAM, apply_data_change(), parse_host(), payload_of(), Rx, Begin (+10 more)

### Community 194 - "track.rs"
Cohesion: 0.14
Nodes (9): pulse_to_duration(), TempoEvent, TempoTrack, build(), EventsBuilder, MidiEvent, NoteInfo, ProgramEvent (+1 more)

### Community 195 - "kids/logic.rs"
Cohesion: 0.12
Nodes (25): a_song_takes_the_low_c_in_any_octave_and_the_one_above_is_the_small_one(), a_tune_that_ends_after_the_play_time_is_followed_by_sleep(), a_wrong_key_sways_and_neither_advances_nor_resets(), a_wrong_note_does_not_move_the_octave(), BASE_NOTE, BEAT, DANCE_LEN, DANCE_NOTES (+17 more)

### Community 196 - "HandMap"
Cohesion: 0.12
Nodes (16): HandMap, TrackRole, Auto, Both, Left, Right, CachedMap, ROLES (+8 more)

### Community 197 - "lumi_driver/lights.rs"
Cohesion: 0.17
Nodes (25): SongView, a_key_at_rest_shows_its_colour_softly_under_every_other_state(), BASE_NOTE, brightness_scales(), dim_then_full_then_off(), every_midi_note_has_its_own_light_or_none(), flash_overrides(), inp() (+17 more)

### Community 198 - "kids/mod.rs"
Cohesion: 0.10
Nodes (22): CREAM, NIGHT_BLUE, TALLEST_WITH_CREST, BLACKS, SEMITONES, click_at(), clicks_land_on_what_the_screen_shows(), DANCE_NOTE_SECS (+14 more)

### Community 199 - "light_plugin_editor/tests.rs"
Cohesion: 0.20
Nodes (22): a_click_on_the_screen_keyboard_holds_the_key_until_the_button_is_let_go(), a_word_opens_its_choices_and_a_choice_is_reported(), assistant(), click(), click_on(), draw_shot(), escape_closes_the_choices_before_it_leaves(), found_colours() (+14 more)

### Community 200 - "settings/audio.rs"
Cohesion: 0.14
Nodes (23): device_row(), draw(), Field, Main, Song, FIELDS, Layout, layout() (+15 more)

### Community 201 - "gen.py"
Cohesion: 0.09
Nodes (5): chunk(), list_chunk(), download(), main(), sha256_of()

### Community 202 - "tests/credits.rs"
Cohesion: 0.27
Nodes (23): adjustment(), adjustment_total(), admin_grant(), bal(), chargeback_can_go_negative(), checkout_returns_url_with_custom_data(), free_minutes_granted_once(), hook() (+15 more)

### Community 203 - "scene/course/mod.rs"
Cohesion: 0.16
Nodes (18): a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None, Skip, apply(), CourseScene (+10 more)

### Community 204 - "learn/mod.rs"
Cohesion: 0.14
Nodes (19): LessonKey, TodayState, Done, FirstLesson, Plan, a_session_starts_its_first_step_and_queues_the_rest(), is_start(), key() (+11 more)

### Community 205 - "Rect"
Cohesion: 0.15
Nodes (25): PanelModel, Block, block(), community_props(), draw(), finished_parts(), FinishedParts, Frame (+17 more)

### Community 206 - "SaveForm"
Cohesion: 0.15
Nodes (22): FormAction, Cancel, None, Replace, Save, SaveAsNew, SaveForm, a_long_title_and_artist_fit_the_save_dialog() (+14 more)

### Community 207 - ".press"
Cohesion: 0.26
Nodes (22): a_c_tells_low_from_high_on_the_ear_stone_and_the_first_c_asked_for_is_any_octave(), a_lesson_sings_in_time_and_ignores_keys_meanwhile(), asked(), every_stone_with_help_earns_a_plain_mark_and_still_opens_the_next(), finish(), White, leaving_mid_lesson_keeps_the_marks_and_forgets_the_lesson(), lesson() (+14 more)

### Community 208 - "router.rs"
Cohesion: 0.18
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 209 - "duration"
Cohesion: 0.11
Nodes (6): build_schedule(), connect_midi_out(), main(), pulse_to_duration(), Fps, .DEFAULT_WINDOW_LEN

### Community 210 - "Scope"
Cohesion: 0.17
Nodes (15): BoardEntry, Scope, All, Following, board(), EMPTY_TEXT, entry(), LeaderboardPanel (+7 more)

### Community 211 - "events.rs"
Cohesion: 0.12
Nodes (20): ACTIVE_WINDOW_SECS, ActivityTracker, Feature, Freeplay, ImportedBank, Lumi, Microphone, idle_play_has_no_active_time() (+12 more)

### Community 212 - "src/lights.rs"
Cohesion: 0.18
Nodes (22): a_key_that_changed_back_before_its_turn_sends_nothing(), a_new_colour_is_sent_again(), after_an_error_clear_still_darkens_every_key_that_may_be_lit(), blocks(), brightest_first_then_darks(), BURST_BYTES, BYTES_PER_SECOND, clear_darkens_every_lit_key_without_the_budget() (+14 more)

### Community 213 - "Rgb"
Cohesion: 0.10
Nodes (19): RED, WHITE, Rgb, BLUE, HAND, RED, answers_are_numbered_from_one_and_no_light_is_skipped(), COLOURS (+11 more)

### Community 214 - "SortPreference"
Cohesion: 0.09
Nodes (15): FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc, LastPlayedAsc (+7 more)

### Community 215 - "take.rs"
Cohesion: 0.22
Nodes (15): early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes(), MAX_TAKE, mic_offset_shifts_earlier(), off(), on() (+7 more)

### Community 216 - "OxiEngine"
Cohesion: 0.19
Nodes (4): OxiEngine, Presets, SetGain, BankPayload

### Community 217 - "key_test.rs"
Cohesion: 0.13
Nodes (20): black_keys_are_darker_than_white_keys_in_every_theme(), black_keys_are_detected_and_sit_between_whites(), black_x_fraction(), c3_is_key_zero_and_c4_is_white_key_seven(), FIRST_NOTE, is_black(), key_fills(), KEY_GAP (+12 more)

### Community 218 - "tests/scores.rs"
Cohesion: 0.23
Nodes (20): ScoreSubmit, check_plausible(), max_score(), max_score_is_400_per_note(), ok(), plausibility_rules(), ack(), banned_player_hidden_and_refused() (+12 more)

### Community 219 - "LibrarySort"
Cohesion: 0.09
Nodes (19): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+11 more)

### Community 220 - "PlanState"
Cohesion: 0.13
Nodes (18): BoardMode, Local, Ranked, SignedOut, PlanState, shift_arrows_extend_from_the_first_bar(), SongDetailsData, the_hand_last_chosen_is_kept_on_a_song_with_both() (+10 more)

### Community 221 - "PlayersState"
Cohesion: 0.13
Nodes (16): PlayerSummary, a_failed_load_keeps_the_page_open_with_the_message(), a_profile_answer_is_used_only_while_it_is_the_one_loading(), player(), players_follow_toggle_updates_row(), PlayersAction, CloseProfile, Follow (+8 more)

### Community 222 - "draw"
Cohesion: 0.17
Nodes (23): Pack, an_unavailable_server_shows_one_message_and_a_way_back(), balance_label(), buy_minutes_toggles_the_packs_and_a_pack_click_names_its_id(), cards(), click(), draw(), drawn() (+15 more)

### Community 223 - "KeyboardRange"
Cohesion: 0.12
Nodes (7): KEY_AIS, KEY_CIS, KEY_DIS, KEY_FIS, KEY_GIS, KeyboardRange, KeyId

### Community 224 - "pathbuf"
Cohesion: 0.13
Nodes (11): MAX_TEXT, background_scan_reports_count(), BackgroundScan, dropping_a_scan_cancels_it(), EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), Shared (+3 more)

### Community 225 - "mic_calibration.rs"
Cohesion: 0.13
Nodes (22): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, clicks(), IGNORED_CLICKS, is_calibration_onset(), latency_from_onsets() (+14 more)

### Community 226 - "form.rs"
Cohesion: 0.18
Nodes (22): DialogAction, Cancel, None, Submit, modal_body_w(), share_dialog(), save_body_w(), form_modal() (+14 more)

### Community 227 - "quantise.rs"
Cohesion: 0.20
Nodes (22): Source, choose(), Chord, chords(), GAP_SHARE, GRIDS, is_triplet(), misfit() (+14 more)

### Community 228 - "achievements.rs"
Cohesion: 0.15
Nodes (16): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+8 more)

### Community 229 - "first_run/mod.rs"
Cohesion: 0.15
Nodes (11): escape_closes_the_output_menu_before_going_back(), fixture_folders(), fixture_outputs(), is_note_press(), OUTPUT_REFRESH, rows(), run(), run_with() (+3 more)

### Community 230 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 231 - "nav.rs"
Cohesion: 0.21
Nodes (11): back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), History, history_is_bounded(), History<P>, P, Page (+3 more)

### Community 232 - "Game"
Cohesion: 0.14
Nodes (8): Marks, a_held_lesson_sings_nothing_and_counts_no_wait(), black_keys_light_up_but_never_advance(), Game, Key, Black, lit_character(), the_walker_stands_at_the_first_stone_without_a_mark()

### Community 233 - "results.rs"
Cohesion: 0.16
Nodes (18): MidiFileParser, MidiParser, ParseError, InvalidMidi, IoError, MidiError, a_one_hand_run_updates_stats_but_saves_no_high_score(), a_run_with_a_hand_switch_is_a_play_and_never_a_best() (+10 more)

### Community 234 - "MidiFile"
Cohesion: 0.19
Nodes (17): MidiFile, by_coverage(), coverage(), detect_roles(), file_programs(), first_start(), is_piano(), mean_pitch() (+9 more)

### Community 235 - "progress/streak.rs"
Cohesion: 0.16
Nodes (20): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), day_counts_rules(), days(), freeze_day_does_not_advance_counter(), longest_kept_after_reset() (+12 more)

### Community 236 - "build.yml"
Cohesion: 0.11
Nodes (21): runs-on, steps, runs-on, steps, concurrency, cancel-in-progress, group, jobs (+13 more)

### Community 237 - "vmouse"
Cohesion: 0.19
Nodes (18): is_key_down(), is_mouse_button_down(), is_mouse_button_pressed(), mouse_position(), MouseButton, Left, raw_mouse_button_down(), raw_mouse_button_pressed() (+10 more)

### Community 238 - "KidsScene"
Cohesion: 0.15
Nodes (10): get_time(), start_instant(), KidsScene, jump_height(), PanelAction, Back, Dismiss, Gain (+2 more)

### Community 239 - "sound/engine.rs"
Cohesion: 0.14
Nodes (21): PreviewRun, ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL (+13 more)

### Community 240 - "section_strip"
Cohesion: 0.17
Nodes (18): a_selection_covers_whole_columns_and_the_loop_agrees(), bucket_density(), bucketing(), drag_select(), drag_select_orders_and_clamps(), long_songs_bucket_bars_into_at_most_120_columns(), selection_columns(), selection_columns_use_the_bars_bucketing() (+10 more)

### Community 241 - "spell.rs"
Cohesion: 0.17
Nodes (20): C_MAJOR, correlation(), estimate(), Key, MAJOR, major_fifths(), MIN_WEIGHT, MINOR (+12 more)

### Community 242 - "tags.rs"
Cohesion: 0.22
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 243 - "xp.rs"
Cohesion: 0.24
Nodes (20): counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key(), lesson_xp() (+12 more)

### Community 244 - "Rect"
Cohesion: 0.27
Nodes (20): a_failed_upload_that_can_be_retried_can_still_pick_other_audio(), at_1440_the_link_drops_under_the_button_when_the_row_is_full(), audio_card(), button_w(), cost_card(), every_primary_action_reports_its_click(), failed_other_rect(), inner() (+12 more)

### Community 245 - "tokens.rs"
Cohesion: 0.15
Nodes (20): any_input_is_covered(), block_comment_end(), block_comments_and_back_quoted_strings_span_lines(), comments_strings_numbers_keywords_and_calls(), covers(), digits_inside_names_and_ranges_are_not_numbers(), KEYWORDS, parts() (+12 more)

### Community 246 - "mic_calibration/data.rs"
Cohesion: 0.15
Nodes (14): SILENCE_SECS, a_click_note_ends_after_its_length(), CLICK_LENGTH_SECS, ClickEvents, escape_goes_back_without_accepting_at_every_step(), losing_the_microphone_stops_the_run_and_releases_the_click(), NO_OUTPUT, on_escape() (+6 more)

### Community 247 - "Step"
Cohesion: 0.12
Nodes (12): FirstRun, next_and_back_stop_at_the_ends(), Outcome, Finished, skip_all_finishes_from_any_step(), Step, .ALL, Done (+4 more)

### Community 248 - "routes/players.rs"
Cohesion: 0.19
Nodes (13): FeedItem, VISIBLE, BEST_SONGS, count(), escape_like(), FEED_DAYS, FEED_ITEMS, is_followed() (+5 more)

### Community 249 - "songs_with_both_hands.rs"
Cohesion: 0.22
Nodes (17): course(), course_trains_every_technique(), Features, features(), hands_never_cross_or_collide(), is_on_eighth_grid(), lesson_ids_do_not_clash_with_the_first_course(), load() (+9 more)

### Community 250 - "frame_stats.rs"
Cohesion: 0.18
Nodes (13): Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval(), Summary (+5 more)

### Community 251 - "ShareForm"
Cohesion: 0.21
Nodes (10): course_form_mentions_its_songs(), form(), meta_cleans_tags_and_carries_rights(), needs_a_title(), Payload, Course, Song, RIGHTS_TEXT (+2 more)

### Community 252 - "octave.rs"
Cohesion: 0.22
Nodes (11): ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s(), planner_picks_majority_octave() (+3 more)

### Community 253 - "smf.rs"
Cohesion: 0.15
Nodes (9): beats_to_ticks(), DRUM_CHANNEL, fixture(), hand_track(), read_single_track_splits_at_middle_c(), render_smf_unchanged_bytes(), round_trip(), smf_round_trip_meta_and_hands() (+1 more)

### Community 254 - "src/course/mod.rs"
Cohesion: 0.24
Nodes (11): render_smf(), drill_lesson(), drill_lesson_bar_range_and_hand(), drill_lesson_takes_the_time_signature_of_its_first_bar(), lesson_song(), n(), render_bpm_120_halves_times(), render_roundtrip() (+3 more)

### Community 255 - "HostMessage"
Cohesion: 0.13
Nodes (14): DeviceCommand, BeginApiMode, EndApiMode, Ping, RequestTopology, HostMessage, ConfigRequest, ConfigRequestFactorySync (+6 more)

### Community 256 - "kit_gallery.rs"
Cohesion: 0.12
Nodes (12): KitGalleryScene, next_theme(), theme_cycles_dark_light_high_contrast(), GalleryPage, .ALL, Code, Controls, Display (+4 more)

### Community 257 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 258 - "toasts.rs"
Cohesion: 0.20
Nodes (11): celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS, toast_text() (+3 more)

### Community 259 - "landing_layout"
Cohesion: 0.14
Nodes (17): balance_w(), chip_stacked(), content(), head_block(), header_h(), landing_layout(), link_beside(), max_rows() (+9 more)

### Community 260 - "transition.rs"
Cohesion: 0.19
Nodes (14): ease_out_cubic(), back_slides_in_from_the_left(), Direction, Back, Forward, ends_settled(), only_non_letterbox_pairs_transition(), reduce_motion_is_instant() (+6 more)

### Community 262 - "Rgba"
Cohesion: 0.16
Nodes (13): old_names_alias_studio_dark(), rgb(), contrast_ratio(), h(), HAND_LEFT_SHADES, HAND_RIGHT_SHADES, linear(), luminance() (+5 more)

### Community 263 - "TxOutcome"
Cohesion: 0.36
Nodes (16): not_enough_text(), busy(), cancel_button(), failed(), heading(), icon_tile(), idle(), left_column() (+8 more)

### Community 264 - "free_play/data.rs"
Cohesion: 0.15
Nodes (13): Action, Close, CloseVolume, NextSound, PreviousSound, SetGain, ToggleVolume, DEFAULT_BANK (+5 more)

### Community 265 - "Version"
Cohesion: 0.28
Nodes (3): reset_removes_only_the_data_and_settings(), stamp_needs_the_executable_and_the_same_version(), Version

### Community 266 - "course/loader.rs"
Cohesion: 0.26
Nodes (11): bundled_candidates_cover_all_platforms(), bundled_course_is_valid(), bundled_courses_candidates(), bundled_courses_dir(), dir_with(), duplicate_ids_invalid(), lesson_id_duplicated_across_courses_is_rejected(), load_courses() (+3 more)

### Community 267 - "Rect"
Cohesion: 0.23
Nodes (13): Cols, cols_of(), empty_rect(), first_take_rect(), Landing, library_link_rect(), RecordParts, row_parts() (+5 more)

### Community 268 - "Screen"
Cohesion: 0.13
Nodes (14): Screen, Asleep, Free, Home, Lesson, Path, Shelf, Wake (+6 more)

### Community 269 - "fallback.rs"
Cohesion: 0.34
Nodes (14): a_missing_selection_falls_back_to_the_bundled_bank(), failed_banks_are_skipped(), no_bank_anywhere_is_nothing(), no_selection_plays_the_bundled_bank(), only(), p(), Plan, plan() (+6 more)

### Community 270 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 271 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 272 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 273 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 274 - "to_code"
Cohesion: 0.29
Nodes (11): any_colour_halves_the_channels_and_zeroes_them_when_dark(), colour_number_without_colours_sends_zero(), COLUMNS, list_line(), long_lists_are_wrapped(), number_lines(), other_palette_numbers_are_listed(), own_dark_message() (+3 more)

### Community 275 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 277 - "RecordSettings"
Cohesion: 0.22
Nodes (12): RecordSettings, click_with(), CreateUi, Discard, Confirmed, discard_is_the_danger_action_and_keep_editing_has_the_focus(), Kept, discard_spec() (+4 more)

### Community 279 - "tone.rs"
Cohesion: 0.26
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 280 - "neothesia"
Cohesion: 0.31
Nodes (13): community-proto, community-server, course-model, devices, light-plugins, lumi, midi-file, midi-io (+5 more)

### Community 281 - "kids/snapshots.rs"
Cohesion: 0.33
Nodes (9): CHARACTERS, lesson(), marks(), NOW, render_shot(), Shot, shot(), shots() (+1 more)

### Community 282 - "CalStep"
Cohesion: 0.18
Nodes (10): CalibrationResult, NoNotes, Ok, TooInconsistent, CalStep, GetReady, Quiet, Result (+2 more)

### Community 283 - "TxCard"
Cohesion: 0.18
Nodes (11): failures_split_off_the_refund(), TxCard, Busy, Failed, Idle, NeedAccount, NotEnough, Ready (+3 more)

### Community 284 - ".go"
Cohesion: 0.27
Nodes (5): closed_stones_do_nothing(), every_stone_alone_earns_a_star_and_opens_the_next(), no_limit_never_sleeps_and_a_new_limit_restarts_the_period(), seconds(), sleep_waits_for_the_tune_but_not_beyond_the_grace()

### Community 285 - "engrave_svg.rs"
Cohesion: 0.22
Nodes (3): base64(), main(), S

### Community 286 - "Action"
Cohesion: 0.24
Nodes (10): Action, Accept, Cancel, OpenMidiSettings, Retry, Start, actions(), ActionSpec (+2 more)

### Community 287 - "profile/mod.rs"
Cohesion: 0.33
Nodes (5): a_deleted_song_or_file_opens_nothing(), a_run_opens_song_details_for_its_song(), open_run_event(), repo_with_song(), RUNS_LOADED

### Community 288 - "Leave"
Cohesion: 0.22
Nodes (7): back_names_the_page_the_lesson_was_started_from(), Leave, Back, Course, Home, Learn, Song

### Community 289 - "Cell"
Cohesion: 0.28
Nodes (6): Cell, Current, Done, Rest, Steps, top_bar()

### Community 290 - "Action"
Cohesion: 0.29
Nodes (8): Action, Back, Next, Offer, Retry, Skip, Start, enter_action()

### Community 291 - "Inputs"
Cohesion: 0.39
Nodes (4): Input, Keyboard, Microphone, Inputs

### Community 292 - "cal_step"
Cohesion: 0.36
Nodes (8): a_finished_calibration_is_its_result(), a_result_offers_accept_only_when_calibrated(), a_running_calibration_follows_its_phase(), an_opening_microphone_shows_starting_until_it_runs(), an_unavailable_microphone_shows_its_reason(), cal_step(), Unavailable, running()

### Community 293 - "AchFilter"
Cohesion: 0.33
Nodes (5): AchFilter, All, .LABELS, Locked, Unlocked

### Community 295 - "Glyph"
Cohesion: 0.33
Nodes (6): Glyph, Again, LearnMode, OneHand, SlowDown, OfferTile

### Community 296 - "Family"
Cohesion: 0.40
Nodes (4): Family, Inter, Sora, ts()

### Community 297 - "PillKind"
Cohesion: 0.40
Nodes (5): PillKind, Flame, Muted, Plain, PillModel

### Community 298 - "packs_card"
Cohesion: 0.60
Nodes (5): foot_lines(), note_stacked(), pack_rects(), packs_card(), packs_head_h()

## Knowledge Gaps
- **1302 isolated node(s):** `Body`, `BodyStrong`, `Caption`, `Display`, `H1` (+1297 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3992 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `reset`, `settings/view.rs`, `TranscribePanel`, `scene/create/mod.rs`, `PianoKeyboardRenderer`, `score/data.rs`, `DeviceSettings`, `overlays.rs`, `playing/mod.rs`, `settings/data.rs`, `play_hud/logic.rs`, `app.rs`, `lumi_driver/driver.rs`, `Response`, `scene/community/mod.rs`, `progress/engine.rs`, `Request`, `NeothesiaEvent`, `Config`, `Song`, `profiles.rs`, `SongEntry`, `lesson_scene.rs`, `PlyPlayingScene`, `bank.rs`, `LightPluginEditorScene`, `home/data.rs`, `light_plugins/driver.rs`, `community.rs`, `images.rs`, `OutputManager`, `DeviceId`, `ClientError`, `gfx/input.rs`, `server_url`, `progress/store.rs`, `Route`, `profile_picker/data.rs`, `advice.rs`, `lumi_driver/lights.rs`, `kids/mod.rs`, `scene/course/mod.rs`, `learn/mod.rs`, `pathbuf`, `first_run/mod.rs`, `KidsScene`, `kit_gallery.rs`, `toasts.rs`, `PlyPlayingScene`, `PlyFreeplayScene`, `profile/mod.rs`, `Leave`, `Cell`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Are the 406 inferred relationships involving `theme()` (e.g. with `draw_box()` and `draw_name()`) actually correct?**
  _`theme()` has 406 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Body`, `BodyStrong`, `Caption` to the rest of the system?**
  _1302 weakly-connected nodes found - possible missing edges._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.03751803751803752 - nodes in this community are weakly interconnected._
- **Why does `c()` connect `theme` to `text_width`, `reset`, `settings/view.rs`, `Color`, `piano_sound.rs`, `course/view.rs`, `learn/view.rs`, `community/view.rs`, `overlay.rs`, `light_plugin_editor/view.rs`, `devices.rs`, `.new`, `library/view.rs`, `song_details/view.rs`, `lesson_view.rs`, `settings.rs`, `button_width`, `PianoKeyboardRenderer`, `display.rs`, `overlays.rs`, `profile/view.rs`, `home/view.rs`, `sidebar.rs`, `WidgetId`, `ListState`, `plugins_view.rs`, `sheet.rs`, `appearance.rs`, `create/view.rs`, `progress_card.rs`, `editor.rs`, `containers.rs`, `popovers.rs`, `settings/plugins.rs`, `switcher.rs`, `free_play/view.rs`, `interact.rs`, `first_run/view.rs`, `community.rs`, `kit/toast.rs`, `mic_calibration/view.rs`, `ButtonProps`, `images.rs`, `learn/data.rs`, `transcribe_view.rs`, `profile_picker/view.rs`, `button.rs`, `highway.rs`, `keys_only.rs`, `Visual`, `side_scroll.rs`, `panels.rs`, `segmented.rs`, `timeline.rs`, `piano_roll.rs`, `theme.rs`, `folders.rs`, `LumiSession`, `Rect`, `key_test.rs`, `draw`, `form.rs`, `section_strip`, `Rect`, `Rgba`, `TxOutcome`, `packs_card`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._
- **Are the 406 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 406 INFERRED edges - model-reasoned connections that need verification._
- **Should `text_width` be split into smaller, more focused modules?**
  _Cohesion score 0.02202680421088234 - nodes in this community are weakly interconnected._