# Graph Report - Sonicthesia  (2026-12-27)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 11395 nodes · 36502 edges · 271 communities (255 shown, 16 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 5448 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `411ea743`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- theme
- display.rs
- piano_sound.rs
- settings/view.rs
- overlay.rs
- devices.rs
- course/view.rs
- transcribe_view.rs
- community/view.rs
- text_width
- lesson_view.rs
- scene/create/mod.rs
- library/view.rs
- database.rs
- score/data.rs
- song_details/data.rs
- keys
- DeviceId
- gfx/input.rs
- design/mod.rs
- lesson_data.rs
- kit/toast.rs
- home/view.rs
- create/view.rs
- playing/mod.rs
- library/data.rs
- Config
- settings.rs
- draw_icon
- button_width
- app.rs
- reset
- src/transcribe.rs
- Values
- MidiTrack
- Response
- pathbuf
- editor.rs
- driver.rs
- score/view.rs
- song_details/view.rs
- containers.rs
- test_app
- AppState
- routes/scores.rs
- logic.rs
- recorder.rs
- flatpak-cargo-generator.py
- Request
- config/model.rs
- lumi_probe.rs
- LiveScoreTracker
- draw_styled_ellipsized
- SongEntry
- sidebar.rs
- learn/view.rs
- scene/community/mod.rs
- share.rs
- shell_layout
- text.rs
- ItemKind
- gfx/mod.rs
- WidgetId
- appearance.rs
- capture.rs
- codec.rs
- Context
- bank.rs
- challenges.rs
- home/data.rs
- settings/data.rs
- Icon
- first_run/view.rs
- images.rs
- generate.rs
- course/data.rs
- studio.rs
- manager.rs
- LessonProgress
- create/store.rs
- Song
- profile/data.rs
- backend.rs
- ChipTone
- play_hud/mod.rs
- NeothesiaEvent
- session.rs
- props
- OutputManager
- output_manager/mod.rs
- key_test.rs
- community/scores.rs
- ListState
- ClientError
- SettingsInteraction
- synth_backend.rs
- lesson_scene.rs
- piano_keyboard.rs
- segmented.rs
- config/mod.rs
- detector.rs
- doc.rs
- client.rs
- ladder.rs
- theme.rs
- community/data.rs
- progress/engine.rs
- progress/store.rs
- learn/data.rs
- FrameInput
- EffectsManager
- .interact
- profile/view.rs
- infer.rs
- PlyWaterfallRenderer
- Rect
- free_play/view.rs
- with
- advice.rs
- text_input.rs
- Metre
- PianoKeyboardRenderer
- mic_filter.rs
- folders.rs
- ApiErrorCode
- piano_roll.rs
- SidebarItem
- steps
- PlyScene
- sound/loader.rs
- PlyFreeplayScene
- LumiSession
- analysis.rs
- TranscribePanel
- play.rs
- HandSelection
- SceneLayout
- panels.rs
- props
- timeline.rs
- tests/transcriptions.rs
- community-server/src/credits.rs
- SynthConfig
- media.rs
- .new
- OutputDescriptor
- community-server/src/main.rs
- create/data.rs
- save_dialog
- models.rs
- popovers.rs
- github.rs
- PlayersState
- smf.rs
- Key
- .render
- mic_calibration/data.rs
- waterfall/mod.rs
- CommunityScene
- overlays.rs
- tests/credits.rs
- Engine
- FirstRunScene
- frame_stats.rs
- factory.rs
- super
- layout
- router.rs
- courses/mod.rs
- src/bars.rs
- resources.rs
- scene/create/transcribe.rs
- SortPreference
- take.rs
- src/create/transcribe.rs
- LibrarySort
- SortPreference
- hashset
- Hand
- first_run/mod.rs
- SimDevice
- hud_layout
- progress/streak.rs
- KeyboardRange
- OxiEngine
- playing/snapshots.rs
- results.rs
- steps
- lights.rs
- routes/accounts.rs
- steps
- vh
- nav.rs
- sound/engine.rs
- xp.rs
- learn/mod.rs
- Rect
- TimingQuality
- scanner.rs
- try-pr/src/main.rs
- background_scan.rs
- TouchV1
- mic_calibration.rs
- form.rs
- content
- TestApp
- tests/follows.rs
- DeviceEvent
- heap_diff_packets
- HostMessage
- tags.rs
- server_url
- TranscribeState
- achievements_card
- Identity
- routes/players.rs
- ShareForm
- tests/scores.rs
- device_routing.rs
- octave.rs
- toasts.rs
- scene/course/mod.rs
- drawn_at_scale
- runs_card
- wav.rs
- Version
- course/loader.rs
- CalStep
- SettingsUi
- scripts
- steps
- steps
- steps
- instant
- text_scale
- Calibration
- tone.rs
- src/local.rs
- hashmap
- MicSettingsV1
- LumiSettingsV1
- CourseCardView
- LearnView
- neothesia
- GalleryPage
- task.rs
- JobFile
- Inputs
- TodayState
- plan_parts
- CalibrationResult
- share_dialog
- AchFilter
- ThemePreset
- is_calibration_onset
- SynthSource
- BuildState
- BinTone
- JoinHandle<T>
- Discard
- instance_fonts.sh
- try-pr

## God Nodes (most connected - your core abstractions)
1. `theme()` - 395 edges
2. `c()` - 379 edges
3. `draw_styled()` - 259 edges
4. `text_width()` - 243 edges
5. `Context` - 224 edges
6. `draw_rounded_rectangle()` - 194 edges
7. `reset()` - 153 edges
8. `Config` - 147 edges
9. `Icon` - 144 edges
10. `WidgetId` - 142 edges

## Surprising Connections (you probably didn't know these)
- `presses_with_command_ctrl_or_option_or_without_a_position_are_ignored()` --calls--> `f()`  [INFERRED]
  neothesia/src/computer_keyboard.rs → lumi/src/factory.rs
- `about_links_open_the_licence_and_project_pages()` --references--> `url`  [INFERRED]
  neothesia/src/scene/settings/view.rs → .github/workflows/docs.yml
- `write_text_scale_pngs()` --calls--> `with_text_scale()`  [INFERRED]
  neothesia/src/scene/text_scale.rs → neothesia-core/src/design/studio.rs
- `defaults_apply()` --calls--> `parse_course()`  [INFERRED]
  neothesia/src/course/loader.rs → course-model/src/lib.rs
- `rejects_lessons_without_notes()` --calls--> `parse_course()`  [INFERRED]
  neothesia/src/course/loader.rs → course-model/src/lib.rs

## Import Cycles
- 1-file cycle: `neothesia/src/scene/song_details/view.rs -> neothesia/src/scene/song_details/view.rs`
- 1-file cycle: `neothesia/src/app.rs -> neothesia/src/app.rs`
- 1-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/mod.rs`
- 1-file cycle: `neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/view.rs`
- 1-file cycle: `neothesia/src/ui/kit/input.rs -> neothesia/src/ui/kit/input.rs`
- 1-file cycle: `neothesia/src/scene/playing/mod.rs -> neothesia/src/scene/playing/mod.rs`
- 1-file cycle: `neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/synth_backend.rs`
- 1-file cycle: `neothesia/src/lumi_driver/lights.rs -> neothesia/src/lumi_driver/lights.rs`
- 1-file cycle: `neothesia-core/src/design/mod.rs -> neothesia-core/src/design/mod.rs`
- 2-file cycle: `neothesia/src/scene/settings/piano_sound.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/piano_sound.rs`
- 2-file cycle: `neothesia/src/scene/settings/community.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/community.rs`
- 2-file cycle: `devices/src/mic/detector.rs -> devices/src/mic/mod.rs -> devices/src/mic/detector.rs`
- 2-file cycle: `neothesia/src/scene/course/data.rs -> neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/data.rs`
- 2-file cycle: `neothesia/src/scene/courses/lesson_scene.rs -> neothesia/src/scene/courses/mod.rs -> neothesia/src/scene/courses/lesson_scene.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/view.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/nickname_form.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/text.rs -> neothesia/src/gfx/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/timeline.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/popovers.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/panels.rs -> neothesia/src/scene/play_hud/mod.rs`

## Communities (271 total, 16 thin omitted)

### Community 0 - "theme"
Cohesion: 0.05
Nodes (163): draw_rounded_rectangle(), draw_rounded_rectangle_lines(), draw_shadow(), draw_styled(), header(), player_row(), empty_card(), locked_row() (+155 more)

### Community 1 - "display.rs"
Cohesion: 0.03
Nodes (137): draw_triangle(), a_long_recovery_code_wraps_on_a_group_boundary(), Account, account_row(), BOX_PAD, card_h(), code_box_h(), code_button() (+129 more)

### Community 2 - "piano_sound.rs"
Cohesion: 0.04
Nodes (129): RoomV1, Dry, Hall, SmallRoom, PianoValues, a_bank_is_missing_loading_unreadable_or_normal(), bank(), bank_message() (+121 more)

### Community 3 - "settings/view.rs"
Cohesion: 0.05
Nodes (130): with_text_scale(), toggle_rect(), section_description(), SettingsSection, About, Accessibility, .ALL, Appearance (+122 more)

### Community 4 - "overlay.rs"
Cohesion: 0.04
Nodes (113): discard_is_the_danger_action_and_keep_editing_has_the_focus(), discard_spec(), focus(), gallery_draws_every_page_in_every_theme_with_reduce_motion(), a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas(), BODY_MAX_LINES, canvas(), CHECK_W (+105 more)

### Community 5 - "devices.rs"
Cohesion: 0.03
Nodes (116): ComputerKeyboardChoice, .ALL, Manual, Match, ComputerKeyboardLayout, .ALL, Azerty, Qwerty (+108 more)

### Community 6 - "course/view.rs"
Cohesion: 0.04
Nodes (118): CoursePage, UiState, a_locked_node_is_not_clickable(), a_mic_only_chord_lesson_says_play_anyway_with_the_warning(), a_perfect_course_has_nothing_to_polish(), a_skipped_lesson_gives_the_expected_node_and_unit_states(), ACTIONS_GAP, an_empty_course_says_so() (+110 more)

### Community 7 - "transcribe_view.rs"
Cohesion: 0.05
Nodes (115): Pack, TxCard, Busy, Failed, Idle, NeedAccount, NotEnough, Ready (+107 more)

### Community 8 - "community/view.rs"
Cohesion: 0.02
Nodes (120): a_long_feed_line_wraps_to_at_most_three_lines(), ACTIONS_GAP, BANNER_H, BEST_COL_GAP, best_columns(), BEST_HINT, BEST_ROW_GAP, BEST_ROW_H (+112 more)

### Community 9 - "text_width"
Cohesion: 0.04
Nodes (108): TextStyle, Body, BodyStrong, Caption, Display, H1, H2, H3 (+100 more)

### Community 10 - "lesson_view.rs"
Cohesion: 0.04
Nodes (105): Fact, FactKind, Goal, Speed, InstructionCard, TopBar, Warning, a_click_on_a_tile_picks_that_offer() (+97 more)

### Community 11 - "scene/create/mod.rs"
Cohesion: 0.05
Nodes (53): write_draft(), a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_title_change_does_not_overwrite_the_old_file(), a_waiting_draft_after_back_still_blocks_recording(), a_waiting_draft_blocks_everything_until_chosen(), a_waiting_draft_blocks_the_take_until_it_is_resumed_or_discarded(), back_from_transcribe_returns_to_the_landing_and_a_running_job_keeps_polling(), back_returns_to_the_landing_and_keeps_edits_as_the_draft() (+45 more)

### Community 12 - "library/view.rs"
Cohesion: 0.05
Nodes (99): CardData, Catalog, filter_bar_level(), Level, .ALL, L0, L1, L2 (+91 more)

### Community 13 - "database.rs"
Cohesion: 0.06
Nodes (42): recent(), score(), add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, DatabaseConnection (+34 more)

### Community 14 - "score/data.rs"
Cohesion: 0.04
Nodes (72): a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_weak_row_reads_percent_and_main_tag(), a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), Badge, FirstRun, NewBest (+64 more)

### Community 15 - "song_details/data.rs"
Cohesion: 0.05
Nodes (71): show_song_with_loop_records_history_and_sets_a_clamped_practice_loop(), a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip(), a_selection_covers_whole_columns_and_the_loop_agrees(), an_empty_song_has_one_empty_bar(), bar_at_x(), bar_at_x_at_the_edges(), bar_density() (+63 more)

### Community 16 - "keys"
Cohesion: 0.07
Nodes (83): Restore, escape_closes_the_profile_and_is_not_left_for_back(), disabled_icon_button_ignores_click_and_focus(), focused_button_keeps_focus_when_it_starts_loading(), loading_button_ignores_enter(), disabled_tabs_ignore_click_and_focus(), page_down_under_modal_does_not_scroll(), page_keys_scroll_when_no_child_claims_them() (+75 more)

### Community 17 - "DeviceId"
Cohesion: 0.05
Nodes (52): classify_lumi_case_insensitive(), DeviceManager, id(), MIC_ID, Capabilities, classify(), DeviceId, DeviceInfo (+44 more)

### Community 18 - "gfx/input.rs"
Cohesion: 0.05
Nodes (61): a_key_released_and_pressed_again_inside_one_frame_restarts_its_note(), a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz() (+53 more)

### Community 19 - "design/mod.rs"
Cohesion: 0.02
Nodes (86): BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING, CHIP_HEIGHT (+78 more)

### Community 20 - "lesson_data.rs"
Cohesion: 0.06
Nodes (78): Rung, a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best() (+70 more)

### Community 21 - "kit/toast.rs"
Cohesion: 0.05
Nodes (61): VIRTUAL_H, VIRTUAL_W, a_link_of_two_lines_is_one_hit_area(), hidden_row_under_pointer_ignores_click(), slider_inside_scroll_area_keeps_drag(), wheel_scrolls_and_drag_suppresses_click(), empty_state_buttons_report_clicks(), icon_pill_is_44px_and_the_icon_widens_it() (+53 more)

### Community 22 - "home/view.rs"
Cohesion: 0.06
Nodes (78): draw_circle_lines(), wrap_whole(), HomeData, RecentRow, RowState, Current, Done, Todo (+70 more)

### Community 23 - "create/view.rs"
Cohesion: 0.03
Nodes (82): balance_w(), BANNER_BODY, BANNER_H, BANNER_PAD, BANNER_TITLE, BLOCK_GAP, both(), CHIP_GAP (+74 more)

### Community 24 - "playing/mod.rs"
Cohesion: 0.06
Nodes (33): disturbed_runs_are_not_timed(), run_timed(), report_if_played(), LessonPlay, a_hit_on_time_scores_and_builds_the_streak(), a_wrong_key_scores_nothing_and_leaves_the_streak(), first_note(), first_unhit_match() (+25 more)

### Community 25 - "library/data.rs"
Cohesion: 0.04
Nodes (72): a_never_played_song_is_new_and_has_no_score(), an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, card_data(), card_difficulty_length_and_score(), CARD_MIN_W (+64 more)

### Community 26 - "Config"
Cohesion: 0.04
Nodes (8): Config, reset_settings_keeps_folders_devices_and_flags(), setup_flag_decides_first_run(), test_configs_never_write(), text_scale_accepts_only_known_steps(), the_keyboard_layout_choice_and_the_detected_layout_round_trip_with_their_stored_ids(), the_letters_shown_are_the_manual_choice_else_the_detected_layout_else_qwerty(), ui_fields_round_trip_through_file()

### Community 27 - "settings.rs"
Cohesion: 0.05
Nodes (69): as_strs(), select_row(), slider_parts(), SLIDER_W, SliderOut, stack_rows(), toggle_row(), TOGGLE_W (+61 more)

### Community 28 - "draw_icon"
Cohesion: 0.05
Nodes (53): contrast_ratio(), Color, color_from_rgba(), opacity(), WHITE, YELLOW, draw_arc(), props_of() (+45 more)

### Community 29 - "button_width"
Cohesion: 0.06
Nodes (73): action_props(), action_w(), footer_bar(), footer_parts(), loading_w(), PanelModel, Block, block() (+65 more)

### Community 30 - "app.rs"
Cohesion: 0.04
Nodes (47): a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), a_sliding_page_never_paints_over_the_sidebar(), apply_deep_link(), back_from_empty_history_goes_home(), back_is_noop(), back_on_home_is_a_noop_even_with_history(), back_target(), clear_resume() (+39 more)

### Community 31 - "reset"
Cohesion: 0.11
Nodes (69): ThemeKind, Dark, HighContrast, Light, clips_of_a_page_slide(), begin_frame(), draw_rectangle(), end_frame() (+61 more)

### Community 32 - "src/transcribe.rs"
Cohesion: 0.06
Nodes (45): Checkout, CheckoutReq, JobCreated, JobState, Done, Failed, Queued, Running (+37 more)

### Community 33 - "Values"
Cohesion: 0.06
Nodes (60): height(), HERO_GAP, hero_h(), HERO_PAD, Layout, layout(), licence_rows(), link() (+52 more)

### Community 34 - "MidiTrack"
Cohesion: 0.06
Nodes (30): MidiFile, parse_time_signatures(), time_signatures_parsed(), TimeSignatureEvent, a_track_name_that_is_not_utf8_is_read_lossily(), fixture(), general_midi_names(), gm_program_name() (+22 more)

### Community 35 - "Response"
Cohesion: 0.05
Nodes (40): fingerprint_cached_and_recomputed_on_change(), mtime_of(), path_for(), SCHEMA, song_fingerprint(), AppEvent, Downloaded, Shared (+32 more)

### Community 36 - "pathbuf"
Cohesion: 0.04
Nodes (21): Config, env_secret(), PackConfig, PaddleEnv, Live, Sandbox, parses_packs_and_never_prints_secrets(), Secret (+13 more)

### Community 37 - "editor.rs"
Cohesion: 0.07
Nodes (64): mouse_wheel(), sort_width(), BAR_GAP, base(), click_at(), content(), content_card(), doc_with_selection() (+56 more)

### Community 38 - "driver.rs"
Cohesion: 0.07
Nodes (38): auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow(), celebration_notes(), CELEBRATION_SECS, CONFIRM_REQUEST_AFTER, CONFIRM_TIMEOUT, driver_uses_its_target_octave_immediately_then_confirms() (+30 more)

### Community 39 - "score/view.rs"
Cohesion: 0.07
Nodes (66): bin_tone(), a_link_of_one_line_keeps_its_old_gap(), acc(), ACTION_GAP, actions(), actions_h(), all_three_hardest_bars_show_where_they_did_before_the_cleanup(), caption_lines() (+58 more)

### Community 40 - "song_details/view.rs"
Cohesion: 0.04
Nodes (66): avatar_initials_and_counts(), players_line(), SPEED_STEP, TrackRow, a_long_title_and_no_composer_still_draw(), BACK_GAP, BACK_H, BOARD_HEAD_H (+58 more)

### Community 41 - "containers.rs"
Cohesion: 0.05
Nodes (69): a_queued_tooltip_is_painted_before_what_is_drawn_after_it(), action_props(), area(), at_wheel(), BAR_GUTTER, BAR_H, BAR_INSET, BAR_W (+61 more)

### Community 42 - "test_app"
Cohesion: 0.07
Nodes (56): TakedownReason, Copyright, Offensive, Other, account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days() (+48 more)

### Community 43 - "AppState"
Cohesion: 0.08
Nodes (45): ItemSummary, ListPage, ListQuery, course_server_id(), client_ip_hash(), ApiResult, AppState, follow() (+37 more)

### Community 44 - "routes/scores.rs"
Cohesion: 0.07
Nodes (36): ScoreAck, Credits, header(), OptionalSigned, Signed, SignedUpload, SKEW_SECS, Limits (+28 more)

### Community 45 - "logic.rs"
Cohesion: 0.05
Nodes (61): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), default_loop(), DueNote (+53 more)

### Community 46 - "recorder.rs"
Cohesion: 0.08
Nodes (50): build_run(), build_run_matches_presses(), DOUBLED_NOTE_SECS, drill_key(), drill_runs_have_their_own_history(), expected_notes(), expected_notes_only_what_the_player_plays(), expected_notes_respects_scored_filter() (+42 more)

### Community 47 - "flatpak-cargo-generator.py"
Cohesion: 0.06
Nodes (21): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+13 more)

### Community 48 - "Request"
Cohesion: 0.05
Nodes (51): Board, BoardEntry, CreateAccount, PlayerStats, Report, ReportReason, Broken, Copyright (+43 more)

### Community 49 - "config/model.rs"
Cohesion: 0.05
Nodes (49): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_animation_offset(), default_animation_speed() (+41 more)

### Community 50 - "lumi_probe.rs"
Cohesion: 0.06
Nodes (30): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+22 more)

### Community 51 - "LiveScoreTracker"
Cohesion: 0.04
Nodes (22): LiveScoreTracker, test_accuracy_calculation(), test_multiplier_effect(), test_reset(), test_score_accumulation(), ScoreResult, StarRating, .FIVE (+14 more)

### Community 52 - "draw_styled_ellipsized"
Cohesion: 0.08
Nodes (64): draw_circle(), draw_styled_ellipsized(), action_rects(), best_card(), card_note(), CardParts, danger_banner(), dialog_props() (+56 more)

### Community 53 - "SongEntry"
Cohesion: 0.06
Nodes (42): catalog_without_dirs_puts_everything_in_my_folders(), filter_source(), slot(), a_click_keeps_its_song_when_the_list_reorders(), a_running_scan_with_no_report_shows_the_scanning_state(), entry(), open_event(), opening_a_missing_file_gives_no_event() (+34 more)

### Community 54 - "sidebar.rs"
Cohesion: 0.07
Nodes (57): a_click_on_a_grown_device_card_hits_it_at_130(), a_locked_nav_ignores_clicks_and_unlocks(), a_long_device_name_takes_two_lines_and_ends_in_an_ellipsis(), content_width_at_2560(), device_card_click_is_reported_as_the_card(), device_card_shows_a_short_name_and_detail_in_full_at_every_size(), device_status(), device_status_picks_first_enabled_connected() (+49 more)

### Community 55 - "learn/view.rs"
Cohesion: 0.03
Nodes (62): BANNER_BODY, BANNER_H, BANNER_TITLE, BAR_ROW_H, CARD_BAND_H, CARD_COLS, CARD_GAP, CARD_PAD_X (+54 more)

### Community 56 - "scene/community/mod.rs"
Cohesion: 0.09
Nodes (43): a_key_without_a_looked_up_account_is_asked_for_first(), a_refused_share_stays_in_the_dialog_with_the_reason(), a_share_in_flight_is_not_dismissed_by_escape(), a_star_change_lands_in_the_difficulty_sent(), api(), body_of(), cancelling_the_nickname_leaves_no_dialog_open(), CommunityDialog (+35 more)

### Community 57 - "share.rs"
Cohesion: 0.07
Nodes (47): ShareMeta, Course, Unit, duplicate(), forget_at(), key_path(), key_path_in(), keystore_round_trip() (+39 more)

### Community 58 - "shell_layout"
Cohesion: 0.12
Nodes (60): a_click_on_a_sidebar_item_does_not_reach_home(), a_press_just_outside_the_content_area_never_reaches_a_widget(), frames(), home_widgets_do_click(), a_column_header_sets_the_sort(), clicking_a_list_row_opens_that_song(), run_scene(), a_drag_ends_when_the_window_loses_focus() (+52 more)

### Community 59 - "text.rs"
Cohesion: 0.06
Nodes (50): drawing_outside_a_frame_is_a_no_op(), baseline(), BODY, context(), dimensions(), draw(), draw_spaced(), draw_text() (+42 more)

### Community 60 - "ItemKind"
Cohesion: 0.06
Nodes (50): ItemKind, Course, Song, course_id_rules(), course_ids(), local_course_prefix(), song_id(), song_id_is_hex_sha256() (+42 more)

### Community 61 - "gfx/mod.rs"
Cohesion: 0.08
Nodes (43): with_content_clip(), arc_points(), clear_clip(), clear_paint_offset(), clipping_applies_to_shapes_drawn_inside_it_only(), corner(), corners(), cover_uv() (+35 more)

### Community 62 - "WidgetId"
Cohesion: 0.07
Nodes (53): id(), id(), id(), id(), id(), id(), id(), id() (+45 more)

### Community 63 - "appearance.rs"
Cohesion: 0.06
Nodes (55): access_layout(), accessibility_height(), AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, app_tile_h(), BARS, BLACK_LEFTS (+47 more)

### Community 64 - "capture.rs"
Cohesion: 0.06
Nodes (20): FakeCapture, Mic, mic_defaults_off_and_silent(), AudioCapture, AudioSink, AudioTap, cpal_capture_fails_gracefully_without_device(), CpalCapture (+12 more)

### Community 65 - "codec.rs"
Cohesion: 0.07
Nodes (51): bit_writer_reader_roundtrip(), BitReader, BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), checksum(), COALESCE_BELOW (+43 more)

### Community 66 - "Context"
Cohesion: 0.07
Nodes (17): scan_directories(), Context, virtual_size(), CourseScene, read_progress(), apply(), choosing_a_theme_stores_its_id(), high_contrast_off_restores_the_theme_it_replaced() (+9 more)

### Community 67 - "bank.rs"
Cohesion: 0.07
Nodes (39): ask_remove(), remove_spec(), BankEntry, BankFormat, Sf2, Sf3, BankSource, Bundled (+31 more)

### Community 68 - "challenges.rs"
Cohesion: 0.08
Nodes (54): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+46 more)

### Community 69 - "home/data.rs"
Cohesion: 0.08
Nodes (49): a_resume_record_for_a_deleted_song_is_ignored(), at(), build_hero(), build_recent(), build_today(), build_week(), clock(), clock_formats_minutes_and_seconds() (+41 more)

### Community 70 - "settings/data.rs"
Cohesion: 0.06
Nodes (50): notice_body(), a_folder_row_has_the_last_component_as_its_name_and_a_home_relative_path(), a_missing_microphone_row_reads_as_off(), a_row_carries_its_chips_and_toggles(), applying_range_gains_and_the_computer_keyboard_changes_the_config(), back_setup_and_calibration_leave_the_page(), built_in_folders(), built_in_folders_are_the_scanned_ones_the_player_did_not_add() (+42 more)

### Community 71 - "Icon"
Cohesion: 0.03
Nodes (58): every_section_has_its_own_icon_and_a_description(), Icon, Accessibility, Back, Check, ChevronDown, ChevronRight, Clock (+50 more)

### Community 72 - "first_run/view.rs"
Cohesion: 0.08
Nodes (50): DeviceRow, Action, AddFolder, Back, Finish, Next, SelectDevice, SelectOutput (+42 more)

### Community 73 - "images.rs"
Cohesion: 0.08
Nodes (38): a_failed_decode_is_never_retried_even_after_eviction(), a_request_ends_as_missing_when_the_decoder_thread_did_not_start(), cache_broken_png_becomes_missing(), cache_missing_file_becomes_missing(), cache_text_file_becomes_missing(), CANCELLED, cover_seed(), CoverState (+30 more)

### Community 74 - "generate.rs"
Cohesion: 0.09
Nodes (52): base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver(), community_song_unresolved_is_error(), degree_pitch() (+44 more)

### Community 75 - "course/data.rs"
Cohesion: 0.08
Nodes (50): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+42 more)

### Community 76 - "studio.rs"
Cohesion: 0.04
Nodes (49): ALL, ALL_STYLES, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL (+41 more)

### Community 77 - "manager.rs"
Cohesion: 0.11
Nodes (48): alsa_suffix_is_stripped_from_ids(), connects_all_enabled_ports(), default_settings_rules(), disable_closes_device(), duplicate_group_restarts_when_size_changes(), duplicate_names_bind_distinct_physical_ports(), duplicate_names_get_suffix(), feed_sysex() (+40 more)

### Community 78 - "LessonProgress"
Cohesion: 0.09
Nodes (35): course(), is_unlocked(), lesson(), LessonProgress, migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews(), skipping_marks_the_lesson_and_keeps_its_record() (+27 more)

### Community 79 - "create/store.rs"
Cohesion: 0.09
Nodes (47): read_smf(), render_smf_with(), SmfMeta, EditDoc, a_failed_write_leaves_the_target_intact(), a_stale_sidecar_gives_no_tempo(), clear_draft(), clip() (+39 more)

### Community 80 - "Song"
Cohesion: 0.05
Nodes (36): lesson_tracks(), BoardMode, Local, Ranked, SignedOut, Overflow, EditRecording, Share (+28 more)

### Community 81 - "profile/data.rs"
Cohesion: 0.08
Nodes (52): AchievementView, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today(), a_new_player_builds_without_panicking(), a_sunday_calendar_keeps_every_day(), ach(), achievements(), achievements_order_unlocked_then_locked_by_fraction_then_hidden() (+44 more)

### Community 82 - "backend.rs"
Cohesion: 0.07
Nodes (22): MidirBackend, MidirHandle, MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair() (+14 more)

### Community 83 - "ChipTone"
Cohesion: 0.07
Nodes (50): part_tone(), RowData, the_ring_keeps_its_look_on_the_wide_page_and_its_number_clears_the_stroke(), ChipTone, Accent, Danger, Info, Neutral (+42 more)

### Community 84 - "play_hud/mod.rs"
Cohesion: 0.05
Nodes (48): escape_closes_popover_before_pausing(), locked_lessons_keep_only_pause_escape_and_mute(), Modal, None, Pause, Settings, Volume, Shortcut (+40 more)

### Community 85 - "NeothesiaEvent"
Cohesion: 0.05
Nodes (38): NeothesiaEvent, Back, FinishFirstRun, FreePlay, LessonRungDone, MidiInput, ResumeFromSettings, ShareToCommunity (+30 more)

### Community 86 - "session.rs"
Cohesion: 0.08
Nodes (38): HEAP_SIZE, PIXEL_HEAP_OFFSET, DEVICE_ID, ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload() (+30 more)

### Community 87 - "props"
Cohesion: 0.12
Nodes (50): a_download_click_sends_the_download_and_downloaded_rows_have_no_button(), a_failed_profile_offers_retry_for_the_same_player(), a_follow_click_asks_to_follow_and_a_following_click_to_unfollow(), a_row_click_opens_that_profile_and_the_button_does_not(), a_tab_click_reports_the_tab_and_switching_sends_one_list_request(), account(), choosing_the_other_sort_asks_for_it(), click_at() (+42 more)

### Community 88 - "OutputManager"
Cohesion: 0.07
Nodes (7): clear_output(), MidiBackend, OutputConnection, DummyOutput, Midi, Synth, OutputManager

### Community 89 - "output_manager/mod.rs"
Cohesion: 0.08
Nodes (38): a_sync_keeps_the_bundled_bank_failure(), BankStatus, Active, Fallback, Idle, Loading, NoBank, Notice (+30 more)

### Community 90 - "key_test.rs"
Cohesion: 0.08
Nodes (38): h(), Palette, Rgba, black_keys_are_darker_than_white_keys_in_every_theme(), black_keys_are_detected_and_sit_between_whites(), black_x_fraction(), c3_is_key_zero_and_c4_is_white_key_seven(), FIRST_NOTE (+30 more)

### Community 91 - "community/scores.rs"
Cohesion: 0.06
Nodes (39): ranking_on(), every_branch(), is_learn(), NotRanked, Disturbed, FreePlay, LearnMode, Lesson (+31 more)

### Community 92 - "ListState"
Cohesion: 0.06
Nodes (41): Sort, New, Popular, ListBody, Empty, Loading, Offline, Rows (+33 more)

### Community 93 - "ClientError"
Cohesion: 0.05
Nodes (37): nickname_rules(), validate_nickname(), ClientError, Api, Unreachable, Op, Account, Download (+29 more)

### Community 94 - "SettingsInteraction"
Cohesion: 0.04
Nodes (44): SettingsInteraction, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice, DeleteAccount (+36 more)

### Community 95 - "synth_backend.rs"
Cohesion: 0.09
Nodes (23): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), SAMPLES_SIZE (+15 more)

### Community 96 - "lesson_scene.rs"
Cohesion: 0.09
Nodes (19): load(), Steps, top_bar(), exit_event(), LessonScene, next_lesson(), Phase, Between (+11 more)

### Community 97 - "piano_keyboard.rs"
Cohesion: 0.06
Nodes (16): KeyboardTheme, NoteColor, OctaveTheme, PianoTheme, ThemeName, Classic, Modern, Neon (+8 more)

### Community 98 - "segmented.rs"
Cohesion: 0.11
Nodes (42): claim_keys(), a_choice_that_may_be_unset_reports_every_pick(), centred_top(), DISABLED_ALPHA, disabled_segmented_slider_stepper_ignore_input_and_focus(), FIT_PAD, fit_pad(), FIT_PAD_COMPACT (+34 more)

### Community 99 - "config/mod.rs"
Cohesion: 0.10
Nodes (30): a_config_with_a_path_saves_there(), config_round_trips_library_prefs(), config_round_trips_ui_theme(), folders_roundtrip_through_file(), known_devices_roundtrip(), legacy_fixed_touch_survives_first_bank_pick(), lumi_settings_are_clamped(), lumi_settings_default_when_missing() (+22 more)

### Community 100 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 101 - "doc.rs"
Cohesion: 0.09
Nodes (34): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+26 more)

### Community 102 - "client.rs"
Cohesion: 0.13
Nodes (12): Client, BadResponse, ClientResult, enc(), kind_path(), MAX_DOWNLOAD, multipart(), now() (+4 more)

### Community 103 - "ladder.rs"
Cohesion: 0.09
Nodes (28): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+20 more)

### Community 104 - "theme.rs"
Cohesion: 0.09
Nodes (31): disabled_library_path(), disabled_library_path_in(), FpsTicker, InputHandler, the_disabled_library_path_is_the_fixed_one_outside_tests(), ACTIVE, active_kind_round_trips(), env_wins() (+23 more)

### Community 105 - "community/data.rs"
Cohesion: 0.09
Nodes (41): BestSong, PlayerProfile, best(), BestRowView, days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), downloads_label() (+33 more)

### Community 106 - "progress/engine.rs"
Cohesion: 0.10
Nodes (36): is_song_key(), local_day(), CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY, engine_day_rollover_regenerates_and_advances_streak(), engine_first_run_bonus_once_per_day() (+28 more)

### Community 107 - "progress/store.rs"
Cohesion: 0.12
Nodes (34): add_xp_event(), clear_resume(), clear_resume_for(), clearing_for_a_song_keeps_the_record_of_another_song(), count_xp_events(), DayRow, decode_kind(), delete_weak_tag() (+26 more)

### Community 108 - "learn/data.rs"
Cohesion: 0.12
Nodes (38): PracticePart, New, Review, WarmUp, CalendarDay, a_brand_new_player_gets_the_first_lesson(), a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state(), a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan() (+30 more)

### Community 109 - "FrameInput"
Cohesion: 0.06
Nodes (41): KeyCode, Backspace, Delete, Down, End, Enter, Escape, F3 (+33 more)

### Community 110 - "EffectsManager"
Cohesion: 0.08
Nodes (4): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback

### Community 111 - ".interact"
Cohesion: 0.09
Nodes (23): hit(), a_click_does_not_drag_but_a_real_drag_does(), a_click_on_an_off_grid_note_changes_nothing(), Drag, Box, Marker, None, Notes (+15 more)

### Community 112 - "profile/view.rs"
Cohesion: 0.06
Nodes (39): ACH_GAP, ACH_GLYPH, ACH_PAD, BLOCK_GAP, block_h(), BLOCK_H_MIN, BLOCK_PAD, block_rect() (+31 more)

### Community 113 - "infer.rs"
Cohesion: 0.09
Nodes (19): decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), deframe(), enframe(), get_binarized_output_from_regression(), is_monotonic_neighbour(), join() (+11 more)

### Community 114 - "PlyWaterfallRenderer"
Cohesion: 0.08
Nodes (7): NoteList, TrackChannelConfig, test_waterfall_renderer_creation(), test_waterfall_renderer_notes_empty(), PlyWaterfallRenderer, RenderConfig, Rgb255

### Community 115 - "Rect"
Cohesion: 0.13
Nodes (36): RecordingRowView, a_running_take_locks_the_landing_links_and_modes(), RecordSettings, banner(), banner_buttons(), click_with(), Cols, cols_of() (+28 more)

### Community 116 - "free_play/view.rs"
Cohesion: 0.09
Nodes (34): SoundLabel, a_press_outside_the_open_popover_closes_it(), controls(), DIVIDER_GAP, draw(), draw_popover(), draw_sound_label(), drawn() (+26 more)

### Community 117 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 118 - "advice.rs"
Cohesion: 0.12
Nodes (24): Advice, PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice(), song_sections() (+16 more)

### Community 119 - "text_input.rs"
Cohesion: 0.12
Nodes (26): f(), CommunityUi, blur(), note_text_active(), a_screen_can_tell_that_a_text_field_has_the_keyboard(), BLINK_S, caret_on(), CARET_W (+18 more)

### Community 120 - "Metre"
Cohesion: 0.08
Nodes (15): clicks_accent_and_six_eight(), clicks_between(), count_in_duration(), interval_secs(), Metre, .ALL, FourFour, SixEight (+7 more)

### Community 121 - "PianoKeyboardRenderer"
Cohesion: 0.10
Nodes (9): Vec2, InputSource, Gamepad, Keyboard, Midi, Mouse, KeyAnimation, PianoKeyboardRenderer (+1 more)

### Community 122 - "mic_filter.rs"
Cohesion: 0.12
Nodes (28): all_notes_off_and_clear_release_guard(), cc(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay(), guard_tail_secs() (+20 more)

### Community 123 - "folders.rs"
Cohesion: 0.10
Nodes (33): BuiltIn, Downloads, Recordings, FolderRowView, scan_caption(), scan_fraction(), songs_title(), the_scan_texts_count_songs_and_files() (+25 more)

### Community 124 - "ApiErrorCode"
Cohesion: 0.07
Nodes (30): ApiError, ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits (+22 more)

### Community 125 - "piano_roll.rs"
Cohesion: 0.10
Nodes (16): draw_line(), dashed_line(), dashed_rect(), doc_end(), DRAG_THRESHOLD, EDGE_PX, hand_color(), HIGH_PITCH (+8 more)

### Community 126 - "SidebarItem"
Cohesion: 0.08
Nodes (20): sidebar_click_is_reselect(), clock_now(), a_deleted_song_or_file_opens_nothing(), a_run_opens_song_details_for_its_song(), community_enabled(), open_run_event(), ProfileScene, repo_with_song() (+12 more)

### Community 127 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 128 - "PlyScene"
Cohesion: 0.09
Nodes (5): CLICK_NOTE, now_secs(), page_sounds_are_registered_with_the_mic_guard(), MicCalibrationScene, PlyScene

### Community 129 - "sound/loader.rs"
Cohesion: 0.14
Nodes (22): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank(), load_bank_checked() (+14 more)

### Community 130 - "PlyFreeplayScene"
Cohesion: 0.08
Nodes (15): Action, Close, CloseVolume, NextSound, PreviousSound, SetGain, ToggleVolume, DEFAULT_BANK (+7 more)

### Community 131 - "LumiSession"
Cohesion: 0.11
Nodes (14): factory_addressed_replies_count(), LumiSession, Packet, parse_version(), SessionState, Challenging, Ended, Failed (+6 more)

### Community 132 - "analysis.rs"
Cohesion: 0.12
Nodes (30): bars(), course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE, MAX_SECTION_BARS, MAX_SECTIONS, MAX_TAGS (+22 more)

### Community 134 - "play.rs"
Cohesion: 0.09
Nodes (11): build_schedule(), connect_midi_out(), main(), pulse_to_duration(), InitError, MidiOutputConnection, MidiOutputManager, MidiOutputPort (+3 more)

### Community 135 - "HandSelection"
Cohesion: 0.09
Nodes (17): DifficultyLevel, Easy, Hard, Medium, HandSelection, Both, Left, Right (+9 more)

### Community 136 - "SceneLayout"
Cohesion: 0.09
Nodes (25): esc(), escape_goes_back(), escape_goes_back_only_on_shell_scenes(), escape_ignored_when_consumed_or_claimed(), global_escape_skips_the_frame_a_scene_changed(), should_handle_global_escape(), virtual_width_for_layout(), SceneLayout (+17 more)

### Community 137 - "panels.rs"
Cohesion: 0.11
Nodes (26): with_opacity(), each_quality_has_its_own_word_and_colour(), MAX_LABELS, style_for(), label_pose(), HudView, render_countdown(), render_wait_chip() (+18 more)

### Community 138 - "props"
Cohesion: 0.16
Nodes (31): TakeView, CountIn, Recording, a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe(), an_unusable_input_cannot_be_chosen(), chip_stacked(), click(), content() (+23 more)

### Community 139 - "timeline.rs"
Cohesion: 0.13
Nodes (24): drag_loop_handle(), LoopHandle, End, Start, Drag, Handle, Seek, enabled() (+16 more)

### Community 140 - "tests/transcriptions.rs"
Cohesion: 0.26
Nodes (24): app(), audio_files(), bal(), cancel_queued_refunds(), cost_computed_server_side(), expired_results_are_deleted(), failed_job_refunds_and_deletes_audio(), FakeTranscriber (+16 more)

### Community 141 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (22): add_entry(), ADMIN, apply_adjustment(), balance(), CHARGEBACK, checkout_of(), credit_purchase(), FREE (+14 more)

### Community 142 - "SynthConfig"
Cohesion: 0.13
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 143 - "media.rs"
Cohesion: 0.14
Nodes (27): draw_rounded_rectangle_corners(), chip_extras(), chip_label(), chip_long_label_ellipsized_and_width_capped(), chip_width(), skeleton_alpha(), skeleton_pulses_unless_reduce_motion(), paint_generated_cover() (+19 more)

### Community 144 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 145 - "OutputDescriptor"
Cohesion: 0.08
Nodes (8): ActiveNote, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo, OutputDescriptor, DummyOutput, MidiOut, Synth

### Community 146 - "community-server/src/main.rs"
Cohesion: 0.08
Nodes (25): Admin, Ban, Credits, CreditsGrant, Hide, Reports, Scores, ScoresRemove (+17 more)

### Community 147 - "create/data.rs"
Cohesion: 0.13
Nodes (23): a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline(), entry() (+15 more)

### Community 148 - "save_dialog"
Cohesion: 0.15
Nodes (24): FormAction, Cancel, None, Replace, Save, SaveAsNew, SaveForm, a_long_title_and_artist_fit_the_save_dialog() (+16 more)

### Community 149 - "models.rs"
Cohesion: 0.08
Nodes (24): difficulty_tone(), bands_and_buckets_have_one_source_of_truth(), difficulty_label(), DifficultyBand, .ALL, Easy, Hard, Medium (+16 more)

### Community 150 - "popovers.rs"
Cohesion: 0.11
Nodes (26): GAIN_MAX, FALL_DEFAULT, fall_from_unit(), FALL_MAX, FALL_MIN, fall_speed_slider_round_trips_in_steps(), FALL_STEP, GAP (+18 more)

### Community 151 - "github.rs"
Cohesion: 0.15
Nodes (26): branch_names_become_one_path_segment(), branch_sha(), build_state(), build_state_looks_at_this_commit_from_this_repo(), encode_segment(), fields(), gh(), is_sha() (+18 more)

### Community 152 - "PlayersState"
Cohesion: 0.11
Nodes (18): FeedItem, PlayerSummary, a_failed_load_keeps_the_page_open_with_the_message(), a_profile_answer_is_used_only_while_it_is_the_one_loading(), player(), players_follow_toggle_updates_row(), PlayersAction, CloseProfile (+10 more)

### Community 153 - "smf.rs"
Cohesion: 0.10
Nodes (16): song_file_notes(), beats_to_ticks(), fixture(), Hand, hand_for(), Left, Right, hand_track() (+8 more)

### Community 154 - "Key"
Cohesion: 0.09
Nodes (11): Box2D, Point, Rect, Size, Key, KeyKind, Neutral, Sharp (+3 more)

### Community 155 - ".render"
Cohesion: 0.11
Nodes (17): WindowState, mouse_position(), clear_background(), screen_height(), screen_size(), screen_width(), set_default_camera(), begin_frame() (+9 more)

### Community 156 - "mic_calibration/data.rs"
Cohesion: 0.11
Nodes (25): SILENCE_SECS, a_click_note_ends_after_its_length(), Action, Accept, Cancel, OpenMidiSettings, Retry, Start (+17 more)

### Community 157 - "waterfall/mod.rs"
Cohesion: 0.14
Nodes (9): hidden_tracks_are_not_drawn(), note(), NoteVisual, Waterfall, WaterfallConfig, WaterfallNote, WaterfallRenderer, Waterfall2D (+1 more)

### Community 158 - "CommunityScene"
Cohesion: 0.12
Nodes (9): a_failed_feed_or_following_load_is_a_toast_and_leaves_the_page_alone(), a_failed_request_goes_to_the_profile_that_was_loading_else_the_tab(), a_list_that_holds_data_keeps_it_when_a_refresh_fails(), a_row_click_asks_for_that_profile_which_then_shows(), CommunityScene, follow_asks_to_follow_and_the_answer_asks_for_both_lists_again(), players_refresh(), profile() (+1 more)

### Community 159 - "overlays.rs"
Cohesion: 0.09
Nodes (25): countdown_counts_3_2_1(), countdown_digit(), a_lesson_pause_card_shows_the_lesson_label(), BTN_GAP, BTN_H, CARD_PAD, CARD_W, CHIP_DOT (+17 more)

### Community 160 - "tests/credits.rs"
Cohesion: 0.26
Nodes (24): MockPayments, adjustment(), adjustment_total(), admin_grant(), bal(), chargeback_can_go_negative(), checkout_returns_url_with_custom_data(), free_minutes_granted_once() (+16 more)

### Community 161 - "Engine"
Cohesion: 0.12
Nodes (12): db(), Engine, flagged_sections_roundtrip(), line(), open(), resume_record_round_trips_through_the_engine(), Reward, Achievement (+4 more)

### Community 162 - "FirstRunScene"
Cohesion: 0.10
Nodes (13): FirstRunScene, FirstRun, next_and_back_stop_at_the_ends(), Outcome, Finished, skip_all_finishes_from_any_step(), Step, .ALL (+5 more)

### Community 163 - "frame_stats.rs"
Cohesion: 0.12
Nodes (14): EguiApp, Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval() (+6 more)

### Community 164 - "factory.rs"
Cohesion: 0.12
Nodes (26): BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode, Night, Piano (+18 more)

### Community 165 - "super"
Cohesion: 0.12
Nodes (20): ACTIVE_WINDOW_SECS, ActivityTracker, Feature, Freeplay, ImportedBank, Lumi, Microphone, idle_play_has_no_active_time() (+12 more)

### Community 166 - "layout"
Cohesion: 0.17
Nodes (26): a_run_row_reports_its_index(), a_short_filtered_list_has_no_show_all_and_a_shorter_card(), content(), empty(), full(), layout(), layout_for(), profile_draws_in_every_theme_at_both_widths() (+18 more)

### Community 167 - "router.rs"
Cohesion: 0.18
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 168 - "courses/mod.rs"
Cohesion: 0.15
Nodes (16): MidiNote, hit_window_song_secs(), body(), chord_warning_only_mic_only(), HandFocus, hit_window_constant_in_real_time(), HIT_WINDOW_SECS, lesson() (+8 more)

### Community 169 - "src/bars.rs"
Cohesion: 0.15
Nodes (13): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+5 more)

### Community 170 - "resources.rs"
Cohesion: 0.13
Nodes (19): settings_present(), settings_present_counts_new_or_legacy_file(), Point, Rect, Size, bundled_resource_path(), default_sf2(), dev_bank_is_found_above_the_executable() (+11 more)

### Community 171 - "scene/create/transcribe.rs"
Cohesion: 0.16
Nodes (17): IMPORT_BPM, buy_minutes_toggles_the_packs_and_a_pack_click_sends_checkout(), cancel_sends_cancel_job_for_a_job_the_server_knows(), cancelling_the_nickname_dialog_says_an_account_is_needed_to_transcribe(), choose_other_audio_after_a_lost_upload_drops_the_retry_and_keeps_the_saved_file(), credits(), CREDITS_EVERY, job() (+9 more)

### Community 172 - "SortPreference"
Cohesion: 0.09
Nodes (15): FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc, LastPlayedAsc (+7 more)

### Community 173 - "take.rs"
Cohesion: 0.22
Nodes (15): early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes(), MAX_TAKE, mic_offset_shifts_earlier(), off(), on() (+7 more)

### Community 174 - "src/create/transcribe.rs"
Cohesion: 0.13
Nodes (24): audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), failure_text(), max_samples(), MAX_SECS (+16 more)

### Community 175 - "LibrarySort"
Cohesion: 0.08
Nodes (19): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+11 more)

### Community 176 - "SortPreference"
Cohesion: 0.08
Nodes (24): DatabaseError, InitializationFailed, PathNotSet, SongNotFound, Sqlite, default_db_path(), init_song_library(), SortPreference (+16 more)

### Community 177 - "hashset"
Cohesion: 0.14
Nodes (17): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+9 more)

### Community 178 - "Hand"
Cohesion: 0.15
Nodes (20): render_smf(), coach_text(), coach_text_examples(), tag_phrase(), WeakSection, hand_to_i(), drill_lesson(), drill_lesson_bar_range_and_hand() (+12 more)

### Community 179 - "first_run/mod.rs"
Cohesion: 0.15
Nodes (13): escape_closes_the_output_menu_before_going_back(), escape_goes_back_except_on_welcome(), every_step_draws_in_every_theme_without_panic(), fixture_folders(), fixture_outputs(), is_note_press(), OUTPUT_REFRESH, rows() (+5 more)

### Community 180 - "SimDevice"
Cohesion: 0.14
Nodes (13): parse_host(), Rx, Begin, Challenge, ConfigRequest, ConfigSet, Data, End (+5 more)

### Community 181 - "hud_layout"
Cohesion: 0.18
Nodes (16): controls(), hud_layout(), hud_layout_grows_with_text_scale(), hud_layout_holds_at_every_text_scale_and_width(), hud_layout_holds_at_every_width(), HudLayout, layout_controls_are_big_enough_and_inside(), layout_controls_do_not_overlap() (+8 more)

### Community 182 - "progress/streak.rs"
Cohesion: 0.15
Nodes (21): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), day_counts(), day_counts_rules(), days(), freeze_day_does_not_advance_counter() (+13 more)

### Community 183 - "KeyboardRange"
Cohesion: 0.12
Nodes (7): KEY_AIS, KEY_CIS, KEY_DIS, KEY_FIS, KEY_GIS, KeyboardRange, KeyId

### Community 184 - "OxiEngine"
Cohesion: 0.22
Nodes (3): OxiEngine, Presets, BankPayload

### Community 185 - "playing/snapshots.rs"
Cohesion: 0.13
Nodes (18): lesson_play(), phrase_song(), pose(), render_shot(), scene_for(), Shot, shots(), State (+10 more)

### Community 186 - "results.rs"
Cohesion: 0.14
Nodes (19): split_title_composer(), split_title_composer_cases(), MidiFileParser, MidiParser, ParseError, InvalidMidi, IoError, MidiError (+11 more)

### Community 187 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 188 - "lights.rs"
Cohesion: 0.21
Nodes (19): clamp_speed(), notes_to_real_time(), song_time_scales_to_real_time(), brightness_scales(), dim_then_full_then_off(), flash_overrides(), inp(), KEY_COUNT (+11 more)

### Community 189 - "routes/accounts.rs"
Cohesion: 0.21
Nodes (16): Account, ServerInfo, account_by_key(), account_by_nickname(), ACCOUNT_COLS, account_row(), AccountRow, init() (+8 more)

### Community 190 - "steps"
Cohesion: 0.13
Nodes (21): env, runs-on, steps, runs-on, steps, runs-on, steps, MACOSX_DEPLOYMENT_TARGET (+13 more)

### Community 191 - "vh"
Cohesion: 0.17
Nodes (6): file_name(), keyboard(), render_shot(), write_free_play_pngs(), vh(), vw()

### Community 192 - "nav.rs"
Cohesion: 0.22
Nodes (10): back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), history_is_bounded(), History<P>, P, Page, peek_back_names_the_target_without_taking_it() (+2 more)

### Community 193 - "sound/engine.rs"
Cohesion: 0.14
Nodes (21): PreviewRun, ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL (+13 more)

### Community 194 - "xp.rs"
Cohesion: 0.23
Nodes (21): counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key(), lesson_xp() (+13 more)

### Community 195 - "learn/mod.rs"
Cohesion: 0.16
Nodes (14): a_session_starts_its_first_step_and_queues_the_rest(), is_start(), key(), LearnScene, load(), start_lesson(), start_of(), Step (+6 more)

### Community 196 - "Rect"
Cohesion: 0.19
Nodes (21): button_row(), CardParts, course_card_natural_h(), courses_layout(), courses_tab(), CoursesLayout, draw(), empty_layout() (+13 more)

### Community 197 - "TimingQuality"
Cohesion: 0.10
Nodes (10): Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, streak_pulse_restarts_only_when_the_streak_grows(), TimingQuality, Good, Miss (+2 more)

### Community 198 - "scanner.rs"
Cohesion: 0.23
Nodes (12): corrupt_midi_is_skipped(), index_adds_midi_files(), missing_dir_is_ignored(), ProgressCallback, repo(), rescan_does_not_duplicate(), scan_stores_composer_and_cover(), ScanSummary (+4 more)

### Community 199 - "try-pr/src/main.rs"
Cohesion: 0.18
Nodes (15): Args, bad_flag_and_two_targets_are_refused(), flags_and_target_in_any_order(), number_is_a_pr_and_anything_else_a_branch(), parse(), parse_strs(), parse_target(), Target (+7 more)

### Community 200 - "background_scan.rs"
Cohesion: 0.14
Nodes (10): background_scan_reports_count(), BackgroundScan, EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), ScanProgress, Shared, should_emit() (+2 more)

### Community 201 - "TouchV1"
Cohesion: 0.13
Nodes (12): tone_clamps(), tone_keyed_by_path(), default_a4_hz(), SoundConfigV1, tone_key(), ToneV1, TouchV1, Fixed (+4 more)

### Community 202 - "mic_calibration.rs"
Cohesion: 0.15
Nodes (20): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, clicks(), IGNORED_CLICKS, latency_from_onsets(), latency_median_ignores_first_two() (+12 more)

### Community 203 - "form.rs"
Cohesion: 0.24
Nodes (19): modal_body_w(), a_non_dismissable_modal_still_claims_escape(), escape_dismisses_only_when_dismissable(), form_modal(), form_modal_body(), form_modal_rect(), FORM_PAD, FormModal (+11 more)

### Community 204 - "content"
Cohesion: 0.24
Nodes (20): a_card_click_and_its_button_open_the_course_and_share_is_only_on_shareable_ones(), click(), content(), empty_view(), enter_starts_on_today_only(), learn_draws_in_every_theme_at_both_widths(), learn_text_stays_inside_its_boxes_at_every_text_size(), next_text() (+12 more)

### Community 205 - "TestApp"
Cohesion: 0.21
Nodes (4): multipart(), T0, test_app_full(), TestApp

### Community 206 - "tests/follows.rs"
Cohesion: 0.19
Nodes (12): admin_scores_remove(), deleted_account_drops_follows(), feed_only_followed_recent_newest_first(), follow(), follow_limit_500(), follow_unfollow_and_list(), get(), player_search_prefix_first() (+4 more)

### Community 207 - "DeviceEvent"
Cohesion: 0.15
Nodes (6): DeviceManager<B>, DeviceEvent, Connected, Disconnected, Midi, SysEx

### Community 208 - "heap_diff_packets"
Cohesion: 0.21
Nodes (12): compute_diff(), DataChange, FewWithLast, FewWithValue, ManyWithValue, Sequence, SkipFew, SkipMany (+4 more)

### Community 209 - "HostMessage"
Cohesion: 0.12
Nodes (16): dc(), DeviceCommand, BeginApiMode, EndApiMode, Ping, RequestTopology, HostMessage, ConfigRequest (+8 more)

### Community 210 - "tags.rs"
Cohesion: 0.24
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 211 - "server_url"
Cohesion: 0.14
Nodes (14): built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve(), server_url() (+6 more)

### Community 212 - "TranscribeState"
Cohesion: 0.18
Nodes (12): job_answer_is_taken_whatever_the_page_shows(), transcribe_state_transitions(), TranscribeState, Done, Failed, Idle, Preparing, Queued (+4 more)

### Community 213 - "achievements_card"
Cohesion: 0.22
Nodes (20): ach_cap(), ach_cols(), ach_count_text(), ach_shown(), ach_toggle(), show_all_toggles_the_grid(), ach_grid(), ach_grid_h() (+12 more)

### Community 214 - "Identity"
Cohesion: 0.19
Nodes (7): canonical(), empty_body_signs_sha_of_empty(), Identity, recovery_code_round_trips(), signature_verifies_and_rejects_tampered_body(), SignedHeaders, verify_request()

### Community 215 - "routes/players.rs"
Cohesion: 0.20
Nodes (13): VISIBLE, BEST_SONGS, count(), escape_like(), feed(), FEED_DAYS, FEED_ITEMS, is_followed() (+5 more)

### Community 216 - "ShareForm"
Cohesion: 0.21
Nodes (10): course_form_mentions_its_songs(), form(), meta_cleans_tags_and_carries_rights(), needs_a_title(), Payload, Course, Song, RIGHTS_TEXT (+2 more)

### Community 217 - "tests/scores.rs"
Cohesion: 0.36
Nodes (15): ScoreSubmit, ack(), banned_player_hidden_and_refused(), board(), board_top_ten_and_me_outside_top(), deleted_account_scores_hidden(), follow(), following_scope_needs_signature_and_limits_to_followed() (+7 more)

### Community 218 - "device_routing.rs"
Cohesion: 0.24
Nodes (14): computer_keyboard_has_no_settings_and_still_reaches_scene_and_synth(), connect_toast(), disconnect_toast_names_the_device(), game_sound_off_scores_but_silent(), game_sound_on_plays(), keyboard_program_change_is_not_forwarded_to_synth(), mic_events_carry_latency_offset(), note_on() (+6 more)

### Community 219 - "octave.rs"
Cohesion: 0.22
Nodes (12): BASE_NOTE, ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s() (+4 more)

### Community 220 - "toasts.rs"
Cohesion: 0.20
Nodes (12): all_achievements(), celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS (+4 more)

### Community 221 - "scene/course/mod.rs"
Cohesion: 0.27
Nodes (16): a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None, Skip, apply(), lesson() (+8 more)

### Community 222 - "drawn_at_scale"
Cohesion: 0.34
Nodes (16): the_page_text_stays_inside_its_cards_at_every_text_size(), first_run_text_stays_clear_at_every_text_size(), texts_stay_inside_their_panels_at_every_text_scale(), home_text_stays_inside_its_boxes_at_every_text_size(), beat_labels_keep_apart_and_no_text_is_cut_at_any_text_size(), pause_card_text_stays_inside_its_card_at_every_text_scale(), the_wait_chip_names_the_notes_inside_its_pill(), hud_text_stays_inside_its_panels_at_every_text_scale() (+8 more)

### Community 223 - "runs_card"
Cohesion: 0.30
Nodes (16): PageState, card_chrome(), card_title(), challenges_card(), click_with(), draw(), Layout, library_rect() (+8 more)

### Community 224 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 225 - "Version"
Cohesion: 0.25
Nodes (4): download(), reset_removes_only_the_data_and_settings(), stamp_needs_the_executable_and_the_same_version(), Version

### Community 226 - "course/loader.rs"
Cohesion: 0.23
Nodes (12): bundled_candidates_cover_all_platforms(), bundled_courses_candidates(), bundled_courses_dir(), defaults_apply(), dir_with(), duplicate_ids_invalid(), lesson_id_duplicated_across_courses_is_rejected(), load_courses() (+4 more)

### Community 227 - "CalStep"
Cohesion: 0.19
Nodes (14): a_finished_calibration_is_its_result(), a_result_offers_accept_only_when_calibrated(), a_running_calibration_follows_its_phase(), an_opening_microphone_shows_starting_until_it_runs(), an_unavailable_microphone_shows_its_reason(), cal_step(), CalStep, GetReady (+6 more)

### Community 228 - "SettingsUi"
Cohesion: 0.21
Nodes (7): Confirm, DeleteAccount, Forget, RemoveBank, RemoveFolder, Reset, SettingsUi

### Community 229 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 230 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 231 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 232 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 234 - "text_scale"
Cohesion: 0.17
Nodes (11): default_text_scale_leaves_specs_unchanged(), Family, Inter, Sora, text_scale(), text_scale_130_scales_size_and_line_height(), text_scale_is_restored_after_a_panic(), text_scale_override_does_not_leak() (+3 more)

### Community 235 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 236 - "tone.rs"
Cohesion: 0.26
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 237 - "src/local.rs"
Cohesion: 0.18
Nodes (5): dir_name(), EXE, folder_names_are_safe(), git(), workspace_root()

### Community 238 - "hashmap"
Cohesion: 0.21
Nodes (8): begin_frame(), ease_out_cubic(), end_frame(), has(), reset(), Tween, Tweens, value()

### Community 239 - "MicSettingsV1"
Cohesion: 0.20
Nodes (6): default_mic_noise_floor_db(), KnownDeviceV1, MicSettingsV1, calibration_label(), the_calibration_label_reads_the_settings(), calibration_chip()

### Community 240 - "LumiSettingsV1"
Cohesion: 0.18
Nodes (9): ColourModeV1, Night, Piano, Rainbow, Single, LumiSettingsV1, OctaveModeV1, Auto (+1 more)

### Community 241 - "CourseCardView"
Cohesion: 0.29
Nodes (11): CourseCardView, CourseTag, BuiltIn, Community, Yours, card(), cards(), four() (+3 more)

### Community 242 - "LearnView"
Cohesion: 0.20
Nodes (10): LearnView, WeekCell, Future, Missed, Played, TodayDone, TodayOpen, YourCourse (+2 more)

### Community 243 - "neothesia"
Cohesion: 0.35
Nodes (11): community-proto, community-server, course-model, devices, lumi, midi-file, midi-io, neothesia (+3 more)

### Community 244 - "GalleryPage"
Cohesion: 0.20
Nodes (8): GalleryPage, .ALL, Controls, Display, Media, Overlays, Settings, Stage

### Community 246 - "JobFile"
Cohesion: 0.42
Nodes (3): job_file_round_trip(), JobFile, unix_now()

### Community 247 - "Inputs"
Cohesion: 0.39
Nodes (4): Input, Keyboard, Microphone, Inputs

### Community 248 - "TodayState"
Cohesion: 0.29
Nodes (8): PlanItemView, TodayState, Done, FirstLesson, Plan, named_item(), plan_item(), today_has_a_row_per_step_inside_the_content()

### Community 249 - "plan_parts"
Cohesion: 0.29
Nodes (7): bottom_row(), BottomRow, head_h(), plan_parts(), PlanParts, reward_text(), the_start_row_wraps_the_reward_at_the_rail_and_keeps_the_hint_when_wide()

### Community 250 - "CalibrationResult"
Cohesion: 0.29
Nodes (6): CalibrationResult, NoNotes, Ok, TooInconsistent, ok(), write_mic_pngs()

### Community 251 - "share_dialog"
Cohesion: 0.29
Nodes (7): DialogAction, Cancel, None, Submit, error_lines(), error_row_h(), share_dialog()

### Community 252 - "AchFilter"
Cohesion: 0.33
Nodes (5): AchFilter, All, .LABELS, Locked, Unlocked

### Community 253 - "ThemePreset"
Cohesion: 0.33
Nodes (6): ALL_THEMES, CLASSIC_LIGHT, DARK_PRO, HIGH_CONTRAST, SONIC_OBSIDIAN, ThemePreset

### Community 254 - "is_calibration_onset"
Cohesion: 0.33
Nodes (3): is_calibration_onset(), only_middle_c_counts_as_onset(), only_a_microphone_c4_counts_as_an_onset()

### Community 256 - "BuildState"
Cohesion: 0.33
Nodes (5): BuildState, Failed, None, Ready, Running

### Community 257 - "BinTone"
Cohesion: 0.50
Nodes (4): BinTone, Muted, Soft, Strong

### Community 259 - "Discard"
Cohesion: 0.67
Nodes (3): Discard, Confirmed, Kept

## Knowledge Gaps
- **1005 isolated node(s):** `Unavailable`, `Icon`, `None`, `Danger`, `Success` (+1000 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3124 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `display.rs`, `settings/view.rs`, `scene/create/mod.rs`, `score/data.rs`, `song_details/data.rs`, `DeviceId`, `gfx/input.rs`, `lesson_data.rs`, `kit/toast.rs`, `playing/mod.rs`, `Config`, `app.rs`, `reset`, `Response`, `driver.rs`, `logic.rs`, `SongEntry`, `scene/community/mod.rs`, `text.rs`, `bank.rs`, `home/data.rs`, `images.rs`, `Song`, `NeothesiaEvent`, `OutputManager`, `community/scores.rs`, `ClientError`, `lesson_scene.rs`, `ladder.rs`, `theme.rs`, `progress/store.rs`, `advice.rs`, `SidebarItem`, `PlyScene`, `PlyFreeplayScene`, `TranscribePanel`, `HandSelection`, `.render`, `CommunityScene`, `Engine`, `FirstRunScene`, `frame_stats.rs`, `scene/create/transcribe.rs`, `first_run/mod.rs`, `vh`, `learn/mod.rs`, `background_scan.rs`, `server_url`, `toasts.rs`, `scene/course/mod.rs`?**
  _High betweenness centrality (0.067) - this node is a cross-community bridge._
- **Are the 320 inferred relationships involving `theme()` (e.g. with `best_card()` and `best_row()`) actually correct?**
  _`theme()` has 320 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Unavailable`, `Icon`, `None` to the rest of the system?**
  _1005 weakly-connected nodes found - possible missing edges._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.053434601424922706 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Config` to `piano_sound.rs`, `devices.rs`, `DeviceId`, `playing/mod.rs`, `config/model.rs`, `Context`, `bank.rs`, `settings/data.rs`, `piano_keyboard.rs`, `config/mod.rs`, `theme.rs`, `SynthConfig`, `resources.rs`, `SortPreference`, `vh`, `TouchV1`, `MicSettingsV1`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **Are the 319 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 319 INFERRED edges - model-reasoned connections that need verification._
- **Should `display.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.025999440872239307 - nodes in this community are weakly interconnected._