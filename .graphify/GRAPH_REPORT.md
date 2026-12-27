# Graph Report - Sonicthesia  (2026-12-27)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 12304 nodes · 39696 edges · 271 communities (255 shown, 16 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 5914 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `4eebe50a`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- theme
- create/view.rs
- draw_styled
- AppState
- settings/view.rs
- learn/view.rs
- community/view.rs
- course/view.rs
- piano_sound.rs
- Context
- score/view.rs
- library/view.rs
- TranscribePanel
- overlay.rs
- profile/view.rs
- display.rs
- WidgetId
- share.rs
- database.rs
- playing/mod.rs
- home/view.rs
- Config
- PianoKeyboardRenderer
- song_details/view.rs
- sidebar.rs
- .new
- MidiTrack
- lesson_view.rs
- app.rs
- score/data.rs
- home/data.rs
- design/mod.rs
- song_details/data.rs
- duration
- shell_layout
- Response
- gfx/input.rs
- NeothesiaEvent
- settings/data.rs
- settings.rs
- OutputManager
- reset
- devices.rs
- test_app
- gfx/mod.rs
- interact.rs
- panels.rs
- ApiErrorCode
- Color
- piano_roll.rs
- ButtonProps
- library/data.rs
- logic.rs
- editor.rs
- codec.rs
- SongEntry
- Icon
- driver.rs
- piano_keyboard.rs
- scene/community/mod.rs
- Metre
- src/transcribe.rs
- Song
- lumi_probe.rs
- appearance.rs
- flatpak-cargo-generator.py
- LiveScoreTracker
- manager.rs
- synth_backend.rs
- config/model.rs
- progress/engine.rs
- switcher.rs
- waterfall/mod.rs
- SettingsInteraction
- text.rs
- Request
- bank.rs
- Identity
- hands.rs
- draw
- client.rs
- kit/toast.rs
- profile/data.rs
- mic_calibration/view.rs
- KeyboardLayout
- course/data.rs
- config/mod.rs
- DeviceSettings
- session.rs
- community/scores.rs
- images.rs
- Route
- challenges.rs
- recorder.rs
- free_play/view.rs
- transcribe_view.rs
- create/store.rs
- lesson_scene.rs
- studio.rs
- routes/scores.rs
- .process_note_hit
- profiles.rs
- super
- lesson_data.rs
- props
- infer.rs
- detector.rs
- analysis.rs
- learn/data.rs
- overlays.rs
- timeline.rs
- containers.rs
- ClientError
- tests/credits.rs
- general.rs
- backend.rs
- progress/store.rs
- text_input.rs
- DeviceId
- .new
- community/data.rs
- generate.rs
- pathbuf
- doc.rs
- button_width
- theme.rs
- popovers.rs
- play.rs
- with
- ladder.rs
- mic_filter.rs
- progress_card.rs
- ItemKind
- KeyboardTheme
- steps
- SynthConfig
- FrameInput
- SettingsScene
- sound/loader.rs
- folders.rs
- resources.rs
- events.rs
- community-server/src/credits.rs
- capture.rs
- LumiSession
- song_details/progress.rs
- textstyle
- .new
- lights.rs
- form.rs
- Hand
- community-server/src/main.rs
- SimDevice
- factory.rs
- drawn_at_scale
- playing/snapshots.rs
- scanner.rs
- HandMap
- advice.rs
- ComputerKeyboardLayout
- ListState
- learn/mod.rs
- SaveForm
- key_test.rs
- router.rs
- NoteNaming
- SortPreference
- take.rs
- transition.rs
- src/bars.rs
- hashset
- MicStatus
- create/data.rs
- LumiSettingsV1
- LibrarySort
- progress/streak.rs
- profile_picker/view.rs
- KeyboardRange
- ShareForm
- mic_calibration.rs
- github.rs
- courses/mod.rs
- steps
- toasts.rs
- results.rs
- achievements.rs
- build.yml
- sound/engine.rs
- xp.rs
- CardModel
- draw
- background_scan.rs
- tests/scores.rs
- smf.rs
- OutputDescriptor
- HostMessage
- tags.rs
- frame_stats.rs
- mic_calibration/data.rs
- Step
- first_run/mod.rs
- space
- midi_backend.rs
- Identity
- ScoreScene
- octave.rs
- run_summary.rs
- scene/course/mod.rs
- fallback.rs
- drill.rs
- wav.rs
- course/loader.rs
- kit_gallery.rs
- SettingsSection
- SortPreference
- Version
- text_scale
- free_play/data.rs
- .new
- SettingsUi
- server_url
- profile_picker/data.rs
- Rect
- TxOutcome
- CalStep
- scripts
- steps
- steps
- steps
- Calibration
- tone.rs
- try-pr/src/args.rs
- AudioTap
- BuildState
- src/local.rs
- Rgba
- Fps
- Offer
- TxCard
- neothesia
- Action
- PickerState
- draw
- task.rs
- try-pr/src/main.rs
- MicSettingsV1
- pointer.rs
- parse_notation
- every_primary_action_reports_its_click
- CalibrationResult
- WeekCell
- AchFilter
- ToneField
- ReportReason
- ThemePreset
- SynthSource
- Move
- PillKind
- Choice
- JoinHandle<T>
- instance_fonts.sh
- try-pr

## God Nodes (most connected - your core abstractions)
1. `theme()` - 425 edges
2. `c()` - 409 edges
3. `draw_styled()` - 277 edges
4. `text_width()` - 261 edges
5. `Context` - 227 edges
6. `draw_rounded_rectangle()` - 211 edges
7. `WidgetId` - 162 edges
8. `Config` - 161 edges
9. `reset()` - 160 edges
10. `Icon` - 146 edges

## Surprising Connections (you probably didn't know these)
- `about_links_open_the_licence_and_project_pages()` --references--> `url`  [INFERRED]
  neothesia/src/scene/settings/view.rs → .github/workflows/docs.yml
- `presses_with_command_ctrl_or_option_or_without_a_position_are_ignored()` --calls--> `f()`  [INFERRED]
  neothesia/src/computer_keyboard.rs → lumi/src/factory.rs
- `write_text_scale_pngs()` --calls--> `with_text_scale()`  [INFERRED]
  neothesia/src/scene/text_scale.rs → neothesia-core/src/design/studio.rs
- `info()` --references--> `DeviceId`  [INFERRED]
  neothesia/src/scene/create/record.rs → devices/src/types.rs
- `dev()` --references--> `DeviceId`  [INFERRED]
  neothesia/src/scene/first_run/steps.rs → devices/src/types.rs

## Import Cycles
- 1-file cycle: `neothesia/src/scene/playing/mod.rs -> neothesia/src/scene/playing/mod.rs`
- 1-file cycle: `neothesia/src/app.rs -> neothesia/src/app.rs`
- 1-file cycle: `neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/view.rs`
- 1-file cycle: `neothesia/src/scene/song_details/view.rs -> neothesia/src/scene/song_details/view.rs`
- 1-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/mod.rs`
- 1-file cycle: `neothesia/src/ui/kit/input.rs -> neothesia/src/ui/kit/input.rs`
- 1-file cycle: `neothesia/src/lumi_driver/lights.rs -> neothesia/src/lumi_driver/lights.rs`
- 1-file cycle: `neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/synth_backend.rs`
- 1-file cycle: `neothesia-core/src/design/mod.rs -> neothesia-core/src/design/mod.rs`
- 2-file cycle: `neothesia/src/scene/create/data.rs -> neothesia/src/scene/create/transcribe.rs -> neothesia/src/scene/create/data.rs`
- 2-file cycle: `devices/src/mic/detector.rs -> devices/src/mic/mod.rs -> devices/src/mic/detector.rs`
- 2-file cycle: `neothesia/src/course/progress.rs -> neothesia/src/course/schedule.rs -> neothesia/src/course/progress.rs`
- 2-file cycle: `neothesia/src/course/progress.rs -> neothesia/src/scene/course/view.rs -> neothesia/src/course/progress.rs`
- 2-file cycle: `neothesia/src/scene/course/data.rs -> neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/data.rs`
- 2-file cycle: `neothesia/src/scene/courses/lesson_scene.rs -> neothesia/src/scene/courses/mod.rs -> neothesia/src/scene/courses/lesson_scene.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/timeline.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/popovers.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/panels.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/overlays.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/nickname_form.rs -> neothesia/src/scene/community/mod.rs`

## Communities (271 total, 16 thin omitted)

### Community 0 - "theme"
Cohesion: 0.03
Nodes (214): draw_circle(), draw_circle_lines(), draw_line(), draw_rounded_rectangle(), draw_rounded_rectangle_corners(), draw_rounded_rectangle_lines(), draw_shadow(), draw_wrapped() (+206 more)

### Community 1 - "create/view.rs"
Cohesion: 0.03
Nodes (162): RecordingRowView, TakeView, CountIn, Recording, a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe(), an_unusable_input_cannot_be_chosen(), balance_w(), banner() (+154 more)

### Community 2 - "draw_styled"
Cohesion: 0.04
Nodes (154): TextStyle, Body, BodyStrong, Caption, Display, H1, H2, H3 (+146 more)

### Community 3 - "AppState"
Cohesion: 0.04
Nodes (86): Account, ApiError, ItemSummary, ListPage, ListQuery, PlayerSummary, ServerInfo, client_ip_hash() (+78 more)

### Community 4 - "settings/view.rs"
Cohesion: 0.05
Nodes (136): with_text_scale(), toggle_rect(), a_disabled_lumi_has_no_options_and_the_microphone_rows_follow_its_state(), a_glance_row_opens_its_section_and_setup_runs_again(), a_midi_output_shows_the_note_dims_the_volumes_and_links_to_midi(), a_profile_row_switches_to_that_player_and_the_playing_one_has_no_switch(), about_links_open_the_licence_and_project_pages(), accessibility_switches_and_text_sizes_send_their_choice() (+128 more)

### Community 5 - "learn/view.rs"
Cohesion: 0.03
Nodes (131): CourseCardView, CourseTag, BuiltIn, Community, Yours, LearnView, WEEKDAYS, YourCourse (+123 more)

### Community 6 - "community/view.rs"
Cohesion: 0.02
Nodes (128): a_long_feed_line_wraps_to_at_most_three_lines(), ACTIONS_GAP, BANNER_H, BEST_COL_GAP, best_columns(), BEST_HINT, BEST_ROW_GAP, BEST_ROW_H (+120 more)

### Community 7 - "course/view.rs"
Cohesion: 0.04
Nodes (118): CoursePage, UiState, a_locked_node_is_not_clickable(), a_mic_only_chord_lesson_says_play_anyway_with_the_warning(), a_perfect_course_has_nothing_to_polish(), a_skipped_lesson_gives_the_expected_node_and_unit_states(), ACTIONS_GAP, an_empty_course_says_so() (+110 more)

### Community 8 - "piano_sound.rs"
Cohesion: 0.04
Nodes (113): stack_rows(), PianoValues, a_bank_is_missing_loading_unreadable_or_normal(), ask_remove(), bank(), bank_message(), bank_message_lines(), BANK_PAD_Y (+105 more)

### Community 9 - "Context"
Cohesion: 0.04
Nodes (55): Context, a_running_take_locks_the_landing_links_and_modes(), a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_title_change_does_not_overwrite_the_old_file(), a_waiting_draft_after_back_still_blocks_recording(), a_waiting_draft_blocks_the_take_until_it_is_resumed_or_discarded(), back_from_transcribe_returns_to_the_landing_and_a_running_job_keeps_polling(), back_returns_to_the_landing_and_keeps_edits_as_the_draft() (+47 more)

### Community 10 - "score/view.rs"
Cohesion: 0.04
Nodes (110): bin_tone(), hist_values(), a_link_of_one_line_keeps_its_old_gap(), acc(), ACTION_GAP, actions(), actions_h(), all_three_hardest_bars_show_where_they_did_before_the_cleanup() (+102 more)

### Community 11 - "library/view.rs"
Cohesion: 0.04
Nodes (112): CardData, Catalog, filter_bar_level(), Level, .ALL, L0, L1, L2 (+104 more)

### Community 12 - "TranscribePanel"
Cohesion: 0.04
Nodes (57): audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), failure_text(), IMPORT_BPM, job_answer_is_taken_whatever_the_page_shows() (+49 more)

### Community 13 - "overlay.rs"
Cohesion: 0.04
Nodes (92): discard_is_the_danger_action_and_keep_editing_has_the_focus(), discard_spec(), gallery_draws_every_page_in_every_theme_with_reduce_motion(), a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas(), BODY_MAX_LINES, canvas(), CHECK_W, confirm_focuses_safe_choice() (+84 more)

### Community 14 - "profile/view.rs"
Cohesion: 0.06
Nodes (105): ach_cap(), ach_cols(), ach_count_text(), ach_shown(), ach_toggle(), ordered_achievements(), PageState, run_cap() (+97 more)

### Community 15 - "display.rs"
Cohesion: 0.03
Nodes (101): empty_h(), mic_notice_text(), a_notice_grows_with_its_title_and_wrapped_body_and_paints_inside_its_rect(), BODY_MAX_W, BTN_GAP, card_shadow_only_on_light(), CHIP_H, CHIP_MAX_W (+93 more)

### Community 16 - "WidgetId"
Cohesion: 0.05
Nodes (84): toolbar(), id(), as_strs(), select_row(), slider_parts(), slider_row(), SliderOut, toggle_row() (+76 more)

### Community 17 - "share.rs"
Cohesion: 0.04
Nodes (55): ShareMeta, Config, env_secret(), Limits, PackConfig, parses_packs_and_never_prints_secrets(), Secret, app() (+47 more)

### Community 18 - "database.rs"
Cohesion: 0.06
Nodes (42): add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, DatabaseConnection, each_new_sort_orders_a_four_song_fixture(), find_song_id_by_path_matches_upserted_song() (+34 more)

### Community 19 - "playing/mod.rs"
Cohesion: 0.06
Nodes (50): LessonPlay, a_hit_on_time_scores_and_builds_the_streak(), a_jump_back_does_not_sound_the_place_just_left(), a_lesson_rung_keeps_its_own_rule_for_sound(), a_run_with_a_switch_is_not_ranked_kept_or_a_best(), a_switch_before_the_first_note_leaves_the_run_clean(), a_track_hidden_on_the_song_page_shows_once_it_is_played(), a_wrong_key_scores_nothing_and_leaves_the_streak() (+42 more)

### Community 20 - "home/view.rs"
Cohesion: 0.05
Nodes (83): ArtLane, btn(), BUTTON_H, card_with_header(), card_with_header_reserving(), continue_end(), continue_hero(), continue_pad() (+75 more)

### Community 21 - "Config"
Cohesion: 0.04
Nodes (16): a_config_with_a_path_saves_there(), Config, folders_roundtrip_through_file(), Model, old_file_without_new_fields_keeps_folders(), parallel_saves_never_leave_a_corrupt_file(), reset_keeps_saving_to_the_same_file(), reset_settings_keeps_folders_devices_and_flags() (+8 more)

### Community 22 - "PianoKeyboardRenderer"
Cohesion: 0.04
Nodes (33): KeyNames, All, Off, OnlyC, Vec2, a_key_keeps_the_hand_it_was_last_given(), InputSource, Gamepad (+25 more)

### Community 23 - "song_details/view.rs"
Cohesion: 0.04
Nodes (89): TrackRow, a_drum_row_has_no_menu(), a_hand_is_chosen_through_the_menu_and_reset_brings_the_detected_ones_back(), BACK_GAP, BACK_H, best_line_h(), BOARD_HEAD_H, BOARD_MIN_H (+81 more)

### Community 24 - "sidebar.rs"
Cohesion: 0.05
Nodes (79): sidebar_click_is_reselect(), virtual_size(), paint_sidebar_panel(), tooltip_deferred(), a_long_device_name_takes_two_lines_and_ends_in_an_ellipsis(), click_at(), content_rect(), content_rect_defaults_to_the_canvas_and_follows_the_setter() (+71 more)

### Community 25 - ".new"
Cohesion: 0.08
Nodes (89): a_link_of_two_lines_is_one_hit_area(), click_once(), disabled_icon_button_ignores_click_and_focus(), focused_button_keeps_focus_when_it_starts_loading(), loading_button_ignores_enter(), small_icon_button_has_44px_hit_area(), small_play_button_has_44px_hit_area(), tap_at() (+81 more)

### Community 26 - "MidiTrack"
Cohesion: 0.05
Nodes (45): a_format_0_file_gets_one_track_per_channel(), a_one_channel_format_0_file_is_unchanged(), format_0(), MidiFile, only_channel_10_is_drums(), parse_time_signatures(), splitting_leaves_the_measures_as_they_were(), time_signatures_parsed() (+37 more)

### Community 27 - "lesson_view.rs"
Cohesion: 0.05
Nodes (88): OffersCard, TopBar, a_click_on_a_tile_picks_that_offer(), a_long_title_is_ellipsized_in_the_top_bar_and_the_cards(), BetweenPlan, BODY_MAX_LINES, cards(), click() (+80 more)

### Community 28 - "app.rs"
Cohesion: 0.04
Nodes (57): set_active_profile_dir(), a_failed_switch_keeps_only_the_name_error_in_full(), a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), activate_selected_profile(), apply_deep_link(), back_from_empty_history_goes_home(), back_is_noop(), back_on_home_is_a_noop_even_with_history() (+49 more)

### Community 29 - "score/data.rs"
Cohesion: 0.04
Nodes (73): tag_phrase(), a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_run_with_a_hand_switch_claims_no_best(), a_weak_row_reads_percent_and_main_tag(), a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), Badge (+65 more)

### Community 30 - "home/data.rs"
Cohesion: 0.05
Nodes (73): add_folder_is_clickable_after_the_rows_grow_at_130(), a_resume_record_for_a_deleted_song_is_ignored(), at(), build_hero(), build_recent(), build_today(), build_week(), clock() (+65 more)

### Community 31 - "design/mod.rs"
Cohesion: 0.02
Nodes (84): BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING, CHIP_HEIGHT (+76 more)

### Community 32 - "song_details/data.rs"
Cohesion: 0.04
Nodes (74): a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip(), a_row_says_when_its_track_starts_and_where_it_plays(), a_selection_covers_whole_columns_and_the_loop_agrees(), an_empty_song_has_one_empty_bar(), avatar_initials_and_counts(), bar_at_x(), bar_at_x_at_the_edges() (+66 more)

### Community 33 - "duration"
Cohesion: 0.03
Nodes (23): CLICK_NOTE, now_secs(), CourseScene, read_progress(), page_sounds_are_registered_with_the_mic_guard(), FirstRunScene, clicks_are_audible_unless_the_output_is_none(), clicks_audible() (+15 more)

### Community 34 - "shell_layout"
Cohesion: 0.08
Nodes (76): a_click_on_a_sidebar_item_does_not_reach_home(), a_press_just_outside_the_content_area_never_reaches_a_widget(), frames(), home_widgets_do_click(), BoardMode, Local, Ranked, SignedOut (+68 more)

### Community 35 - "Response"
Cohesion: 0.04
Nodes (48): FeedItem, PlayerProfile, fingerprint_cached_and_recomputed_on_change(), mtime_of(), path_for(), SCHEMA, song_fingerprint(), forget_at() (+40 more)

### Community 36 - "gfx/input.rs"
Cohesion: 0.05
Nodes (59): a_key_released_and_pressed_again_inside_one_frame_restarts_its_note(), a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz() (+51 more)

### Community 37 - "NeothesiaEvent"
Cohesion: 0.04
Nodes (58): disturbed_runs_are_not_timed(), run_timed(), DifficultyLevel, Easy, Hard, Medium, HandSelection, Both (+50 more)

### Community 38 - "settings/data.rs"
Cohesion: 0.04
Nodes (74): ColourModeV1, Night, Piano, Rainbow, Single, OctaveModeV1, Auto, Manual (+66 more)

### Community 39 - "settings.rs"
Cohesion: 0.05
Nodes (76): hero_h(), Layout, layout(), app_tile_h(), piano_tile_h(), card_h(), RANGE_PRESETS, base_row() (+68 more)

### Community 40 - "OutputManager"
Cohesion: 0.05
Nodes (28): clear_output(), MidiBackend, a_sync_keeps_the_bundled_bank_failure(), BankStatus, Active, Fallback, Idle, Loading (+20 more)

### Community 41 - "reset"
Cohesion: 0.10
Nodes (74): ThemeKind, Dark, HighContrast, Light, a_sliding_page_never_paints_over_the_sidebar(), clips_of_a_page_slide(), escape_ignored_when_consumed_or_claimed(), begin_frame() (+66 more)

### Community 42 - "devices.rs"
Cohesion: 0.04
Nodes (79): DeviceRowView, hint_lead_label(), MicView, BACK_GAP, CAL_GAP, CAL_LABEL_MAX_W, calibrate_button(), calibration_parts() (+71 more)

### Community 43 - "test_app"
Cohesion: 0.06
Nodes (63): account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days(), nickname_taken_case_insensitive(), per_key_request_rate_limited(), replayed_signature_rejected(), stale_time_is_clock_skew() (+55 more)

### Community 44 - "gfx/mod.rs"
Cohesion: 0.05
Nodes (57): canvas_frame(), update_and_render_use_the_same_virtual_mapping(), with_content_clip(), color_from_rgba(), opacity(), YELLOW, arc_points(), clear_background() (+49 more)

### Community 45 - "interact.rs"
Cohesion: 0.06
Nodes (75): Cell, Current, Done, Rest, inner_area_under(), scroll_area_on(), begin_frame(), blur() (+67 more)

### Community 46 - "panels.rs"
Cohesion: 0.05
Nodes (60): with_opacity(), controls(), hud_layout(), hud_layout_grows_with_text_scale(), hud_layout_holds_at_every_text_scale_and_width(), hud_layout_holds_at_every_width(), HudLayout, layout_controls_are_big_enough_and_inside() (+52 more)

### Community 47 - "ApiErrorCode"
Cohesion: 0.04
Nodes (57): ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits, InvalidFile (+49 more)

### Community 48 - "Color"
Cohesion: 0.05
Nodes (65): contrast_ratio(), Color, WHITE, draw_arc(), rgb(), FootItem, dashed_line(), dashed_rect() (+57 more)

### Community 49 - "piano_roll.rs"
Cohesion: 0.06
Nodes (39): EditDoc, hit(), the_roll_stage_is_dark_unless_the_app_is_high_contrast(), a_click_does_not_drag_but_a_real_drag_does(), doc_end(), Drag, Box, Marker (+31 more)

### Community 50 - "ButtonProps"
Cohesion: 0.06
Nodes (70): action_props(), follow_action(), follow_props(), hero_button_rect(), player_row(), row_follow_props(), PanelModel, Block (+62 more)

### Community 51 - "library/data.rs"
Cohesion: 0.05
Nodes (66): a_never_played_song_is_new_and_has_no_score(), an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, card_data(), card_difficulty_length_and_score(), CARD_MIN_W (+58 more)

### Community 52 - "logic.rs"
Cohesion: 0.05
Nodes (68): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), default_loop(), DueNote (+60 more)

### Community 53 - "editor.rs"
Cohesion: 0.07
Nodes (64): Hand, Left, Right, Grid, .ALL, Eighth, Quarter, Sixteenth (+56 more)

### Community 54 - "codec.rs"
Cohesion: 0.06
Nodes (57): bit_writer_reader_roundtrip(), BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), COALESCE_BELOW, compute_diff(), config_messages() (+49 more)

### Community 55 - "SongEntry"
Cohesion: 0.05
Nodes (44): catalog_without_dirs_puts_everything_in_my_folders(), Debounce, debounce_fires_once_after_150ms_of_quiet(), filter_source(), a_click_keeps_its_song_when_the_list_reorders(), a_running_scan_with_no_report_shows_the_scanning_state(), entry(), open_event() (+36 more)

### Community 56 - "Icon"
Cohesion: 0.03
Nodes (60): draw_triangle(), every_settings_icon_draws_at_every_size(), Icon, Accessibility, Back, Check, ChevronDown, ChevronRight (+52 more)

### Community 57 - "driver.rs"
Cohesion: 0.07
Nodes (38): auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow(), celebration_notes(), CELEBRATION_SECS, CONFIRM_REQUEST_AFTER, CONFIRM_TIMEOUT, driver_uses_its_target_octave_immediately_then_confirms() (+30 more)

### Community 58 - "piano_keyboard.rs"
Cohesion: 0.05
Nodes (45): DARK, ACCIDENTAL_W, draw_accidental(), draw_note_name(), note_name_width(), Accidental, Flat, Natural (+37 more)

### Community 59 - "scene/community/mod.rs"
Cohesion: 0.07
Nodes (49): a_key_without_a_looked_up_account_is_asked_for_first(), a_refused_share_stays_in_the_dialog_with_the_reason(), a_share_in_flight_is_not_dismissed_by_escape(), a_star_change_lands_in_the_difficulty_sent(), api(), body_of(), cancelling_the_nickname_leaves_no_dialog_open(), CommunityDialog (+41 more)

### Community 60 - "Metre"
Cohesion: 0.05
Nodes (33): MIC_ID, clicks_accent_and_six_eight(), clicks_between(), count_in_duration(), interval_secs(), Metre, .ALL, FourFour (+25 more)

### Community 61 - "src/transcribe.rs"
Cohesion: 0.06
Nodes (41): JobCreated, JobState, Done, Failed, Queued, Running, TranscribedNote, DAY (+33 more)

### Community 62 - "Song"
Cohesion: 0.05
Nodes (46): an_accompaniment_plays_for_you_and_may_be_hidden(), board_mode(), Overflow, EditRecording, Share, song(), sync_visibility(), the_visibility_toggles_reach_the_song_config() (+38 more)

### Community 63 - "lumi_probe.rs"
Cohesion: 0.06
Nodes (30): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+22 more)

### Community 64 - "appearance.rs"
Cohesion: 0.05
Nodes (66): height(), access_layout(), accessibility_height(), AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, BARS, BLACK_LEFTS (+58 more)

### Community 65 - "flatpak-cargo-generator.py"
Cohesion: 0.06
Nodes (21): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+13 more)

### Community 66 - "LiveScoreTracker"
Cohesion: 0.04
Nodes (22): LiveScoreTracker, test_accuracy_calculation(), test_multiplier_effect(), test_reset(), test_score_accumulation(), ScoreResult, StarRating, .FIVE (+14 more)

### Community 67 - "manager.rs"
Cohesion: 0.09
Nodes (49): alsa_suffix_is_stripped_from_ids(), connects_all_enabled_ports(), DeviceManager, disable_closes_device(), duplicate_group_restarts_when_size_changes(), duplicate_names_bind_distinct_physical_ports(), duplicate_names_get_suffix(), feed_sysex() (+41 more)

### Community 68 - "synth_backend.rs"
Cohesion: 0.08
Nodes (25): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), OxiEngine (+17 more)

### Community 69 - "config/model.rs"
Cohesion: 0.05
Nodes (46): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_a4_hz(), default_animation_offset() (+38 more)

### Community 70 - "progress/engine.rs"
Cohesion: 0.08
Nodes (39): local_day(), local_day_uses_offset_and_handles_negatives(), CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY, db(), Engine (+31 more)

### Community 71 - "switcher.rs"
Cohesion: 0.06
Nodes (50): note_text_active(), switch_id(), a_row_click_switches_and_a_locked_nav_closes(), AVATAR, BUTTON_GAP, BUTTON_H, Chosen, Dismiss (+42 more)

### Community 72 - "waterfall/mod.rs"
Cohesion: 0.05
Nodes (23): NoteList, TrackChannelConfig, test_waterfall_renderer_creation(), test_waterfall_renderer_notes_empty(), a_focus_dims_by_note_else_the_channel_does(), a_name_takes_a_tag_when_the_bar_cannot_hold_it(), DIMMED_OPACITY, DimNote (+15 more)

### Community 73 - "SettingsInteraction"
Cohesion: 0.03
Nodes (53): SettingsInteraction, AccidentalsSelected, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice (+45 more)

### Community 74 - "text.rs"
Cohesion: 0.07
Nodes (49): baseline(), BODY, context(), dimensions(), draw(), draw_spaced(), draw_text(), draw_text_ex() (+41 more)

### Community 75 - "Request"
Cohesion: 0.05
Nodes (41): Request, Board, CancelJob, Checkout, CreateAccount, Credits, DeleteAccount, Download (+33 more)

### Community 76 - "bank.rs"
Cohesion: 0.07
Nodes (39): BankEntry, BankFormat, Sf2, Sf3, BankSource, Bundled, Folder, Imported (+31 more)

### Community 77 - "Identity"
Cohesion: 0.12
Nodes (29): Identity, multipart(), T0, test_app_full(), TestApp, app(), audio_files(), bal() (+21 more)

### Community 78 - "hands.rs"
Cohesion: 0.08
Nodes (55): a_busy_track_entering_late_is_left_out_of_an_orchestra(), a_busy_violin_entering_late_is_not_a_hand(), a_left_chord_reaching_past_middle_c_stays_left(), a_piano_covering_the_song_wins_over_a_few_more_instruments(), a_piano_in_just_over_half_the_windows_keeps_the_hands(), a_single_early_track_leaves_all_tracks_eligible(), a_single_line_melody_is_all_right(), a_small_late_piano_is_not_both_hands_over_a_full_orchestra() (+47 more)

### Community 79 - "draw"
Cohesion: 0.07
Nodes (46): ListBody, Empty, Loading, Offline, Rows, Unavailable, Tab, Courses (+38 more)

### Community 80 - "client.rs"
Cohesion: 0.09
Nodes (20): CreateAccount, PlayerStats, Report, Checkout, CheckoutReq, Credits, Pack, Client (+12 more)

### Community 81 - "kit/toast.rs"
Cohesion: 0.07
Nodes (41): VIRTUAL_H, VIRTUAL_W, action_click_reported_once(), at_most_four_visible(), at_time(), bottom_toast_point(), CLOSE_INSET, close_removes_toast() (+33 more)

### Community 82 - "profile/data.rs"
Cohesion: 0.08
Nodes (53): achievements_list_shape(), all_achievements(), AchievementView, ProfileSnapshot, Totals, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today(), a_new_player_builds_without_panicking() (+45 more)

### Community 83 - "mic_calibration/view.rs"
Cohesion: 0.06
Nodes (51): centred(), part_tone(), RowData, a_result_buttons_retry_and_accept(), BEAT, BEAT_GAP, beat_gap(), BODY_W (+43 more)

### Community 84 - "KeyboardLayout"
Cohesion: 0.06
Nodes (18): Box2D, Point, Rect, Size, NoteVisual, Waterfall, WaterfallConfig, WaterfallNote (+10 more)

### Community 85 - "course/data.rs"
Cohesion: 0.08
Nodes (49): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+41 more)

### Community 86 - "config/mod.rs"
Cohesion: 0.07
Nodes (40): a_config_without_the_note_fields_loads(), config_round_trips_library_prefs(), config_round_trips_ui_theme(), known_devices_roundtrip(), legacy_fixed_touch_survives_first_bank_pick(), lumi_settings_are_clamped(), lumi_settings_default_when_missing(), lumi_settings_roundtrip() (+32 more)

### Community 87 - "DeviceSettings"
Cohesion: 0.07
Nodes (42): classify_lumi_case_insensitive(), default_settings_rules(), legacy_input_matches_normalised(), Capabilities, classify(), default_settings(), DeviceInfo, DeviceKind (+34 more)

### Community 88 - "session.rs"
Cohesion: 0.07
Nodes (40): misc(), rgb565(), DEVICE_ID, ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload() (+32 more)

### Community 89 - "community/scores.rs"
Cohesion: 0.06
Nodes (42): ranking_on(), every_branch(), is_learn(), leaves_out_notes(), NotRanked, Disturbed, FreePlay, HandsChanged (+34 more)

### Community 90 - "images.rs"
Cohesion: 0.08
Nodes (35): a_failed_decode_is_never_retried_even_after_eviction(), a_request_ends_as_missing_when_the_decoder_thread_did_not_start(), cache_broken_png_becomes_missing(), cache_missing_file_becomes_missing(), cache_text_file_becomes_missing(), CANCELLED, cover_seed(), Ready (+27 more)

### Community 91 - "Route"
Cohesion: 0.06
Nodes (34): record_resume(), back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), History, history_is_bounded(), History<P>, P (+26 more)

### Community 92 - "challenges.rs"
Cohesion: 0.09
Nodes (52): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+44 more)

### Community 93 - "recorder.rs"
Cohesion: 0.09
Nodes (38): build_run(), build_run_matches_presses(), DOUBLED_NOTE_SECS, drill_key(), DRILL_PREFIX, drill_runs_have_their_own_history(), expected_notes(), expected_notes_only_what_the_player_plays() (+30 more)

### Community 94 - "free_play/view.rs"
Cohesion: 0.06
Nodes (42): controls(), DIVIDER_GAP, draw(), draw_popover(), draw_sound_label(), free_play_layout_holds_at_every_width(), FreePlayLayout, FreePlayView (+34 more)

### Community 95 - "transcribe_view.rs"
Cohesion: 0.04
Nodes (44): BACK_TO_RECORDING, BOTTOM, BUSY_STEPS, COST_NOTE, FILE_H, FILE_TILE, foot_lines(), HEADER_GAP (+36 more)

### Community 96 - "create/store.rs"
Cohesion: 0.09
Nodes (45): read_smf(), render_smf_with(), SmfMeta, a_failed_write_leaves_the_target_intact(), a_stale_sidecar_gives_no_tempo(), clear_draft(), clip(), doc() (+37 more)

### Community 97 - "lesson_scene.rs"
Cohesion: 0.09
Nodes (21): load(), NextLesson, Steps, top_bar(), exit_event(), LessonScene, next_lesson(), Phase (+13 more)

### Community 98 - "studio.rs"
Cohesion: 0.05
Nodes (42): ALL, ALL_STYLES, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL (+34 more)

### Community 99 - "routes/scores.rs"
Cohesion: 0.09
Nodes (29): Board, BoardEntry, Scope, All, Following, board(), BOARD_TOP, BoardQuery (+21 more)

### Community 100 - ".process_note_hit"
Cohesion: 0.07
Nodes (6): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback, flash_alpha(), reduce_motion_skips_the_shake_and_dims_the_flash()

### Community 101 - "profiles.rs"
Cohesion: 0.09
Nodes (33): a_failed_new_player_leaves_no_phantom(), a_target_whose_database_cannot_open_is_not_selected(), active_and_default_profiles_cannot_be_deleted(), ACTIVE_FILE, corrupt_registry_is_backed_up_and_the_players_on_disk_return(), DATABASE_FILE, level_of(), open_data() (+25 more)

### Community 102 - "super"
Cohesion: 0.09
Nodes (30): course(), is_unlocked(), lesson(), migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews(), skipping_marks_the_lesson_and_keeps_its_record(), SqliteSongRepository (+22 more)

### Community 103 - "lesson_data.rs"
Cohesion: 0.12
Nodes (43): Rung, a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best() (+35 more)

### Community 104 - "props"
Cohesion: 0.13
Nodes (46): list_body(), a_download_click_sends_the_download_and_downloaded_rows_have_no_button(), a_failed_profile_offers_retry_for_the_same_player(), a_follow_click_asks_to_follow_and_a_following_click_to_unfollow(), a_row_click_opens_that_profile_and_the_button_does_not(), a_tab_click_reports_the_tab_and_switching_sends_one_list_request(), account(), best_songs() (+38 more)

### Community 105 - "infer.rs"
Cohesion: 0.07
Nodes (23): Args, print_help(), decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), deframe(), enframe(), get_binarized_output_from_regression() (+15 more)

### Community 106 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 107 - "analysis.rs"
Cohesion: 0.11
Nodes (42): bars(), Count, counts_for_progress(), course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE, MAX_SECTION_BARS (+34 more)

### Community 108 - "learn/data.rs"
Cohesion: 0.11
Nodes (43): LessonProgress, passed(), PracticePart, New, Review, WarmUp, todays_practice(), CalendarDay (+35 more)

### Community 109 - "overlays.rs"
Cohesion: 0.06
Nodes (42): countdown_counts_3_2_1(), countdown_digit(), action_for_shortcut(), HudAction, AllSettings, Leave, Restart, Resume (+34 more)

### Community 110 - "timeline.rs"
Cohesion: 0.09
Nodes (35): drag_loop_handle(), LoopHandle, End, Start, HudView, lane_x(), NoteMap, a_press_on_the_loop_handle_beside_the_track_counts() (+27 more)

### Community 111 - "containers.rs"
Cohesion: 0.07
Nodes (44): AVATAR_D, AVATAR_GAP, AVATAR_PAD, BAR_GUTTER, BAR_H, BAR_INSET, BAR_W, begin_frame() (+36 more)

### Community 112 - "ClientError"
Cohesion: 0.06
Nodes (34): ClientError, Unreachable, Op, Account, Download, Feed, Following, Info (+26 more)

### Community 113 - "tests/credits.rs"
Cohesion: 0.12
Nodes (31): PaddleEnv, Live, Sandbox, CheckoutCreated, CustomData, MockPayments, PaddleClient, Payments (+23 more)

### Community 114 - "general.rs"
Cohesion: 0.09
Nodes (33): device_row(), draw(), Field, Main, Song, FIELDS, Layout, layout() (+25 more)

### Community 115 - "backend.rs"
Cohesion: 0.08
Nodes (19): MidirBackend, MidirHandle, MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair() (+11 more)

### Community 116 - "progress/store.rs"
Cohesion: 0.11
Nodes (37): database_with_xp(), add_xp_event(), clear_resume(), clear_resume_for(), clearing_for_a_song_keeps_the_record_of_another_song(), count_xp_events(), DayRow, decode_kind() (+29 more)

### Community 117 - "text_input.rs"
Cohesion: 0.08
Nodes (32): validate_name(), CommunityUi, a_screen_can_tell_that_a_text_field_has_the_keyboard(), BLINK_S, caret_on(), CARET_W, clear_rect(), CLEAR_SIZE (+24 more)

### Community 118 - "DeviceId"
Cohesion: 0.10
Nodes (22): DeviceManager<B>, id(), DeviceEvent, Connected, Disconnected, Midi, SysEx, DeviceId (+14 more)

### Community 119 - ".new"
Cohesion: 0.07
Nodes (17): base_dir(), community_songs_dir(), scan_directories(), disabled_library_path(), disabled_library_path_in(), FpsTicker, InputHandler, read_players() (+9 more)

### Community 120 - "community/data.rs"
Cohesion: 0.09
Nodes (38): BestSong, best(), BestRowView, days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), downloads_label(), feed_lines_and_meta() (+30 more)

### Community 121 - "generate.rs"
Cohesion: 0.13
Nodes (40): a_drill_leaves_the_accompaniment_out(), a_drill_uses_the_hands_the_player_chose(), base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver() (+32 more)

### Community 122 - "pathbuf"
Cohesion: 0.06
Nodes (31): DatabaseError, InitializationFailed, PathNotSet, SongNotFound, Sqlite, default_db_path(), init_song_library(), bands_and_buckets_have_one_source_of_truth() (+23 more)

### Community 123 - "doc.rs"
Cohesion: 0.11
Nodes (30): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+22 more)

### Community 124 - "button_width"
Cohesion: 0.12
Nodes (37): action_w(), a_long_recovery_code_wraps_on_a_group_boundary(), Account, account_row(), BOX_PAD, code_box_h(), code_button(), code_lines() (+29 more)

### Community 125 - "theme.rs"
Cohesion: 0.11
Nodes (30): Players, Picker, ACTIVE, active_kind_round_trips(), apply_frame_prefs(), env_overrides(), env_wins(), following_uses_the_system_theme() (+22 more)

### Community 126 - "popovers.rs"
Cohesion: 0.08
Nodes (36): GAIN_MAX, Modal, None, Pause, Settings, Volume, CHOICE_GAP, CHOICES (+28 more)

### Community 127 - "play.rs"
Cohesion: 0.08
Nodes (13): build_schedule(), connect_midi_out(), main(), pulse_to_duration(), InitError, MidiInputManager, MidiInputPort, MidiOutputConnection (+5 more)

### Community 128 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 129 - "ladder.rs"
Cohesion: 0.11
Nodes (23): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+15 more)

### Community 130 - "mic_filter.rs"
Cohesion: 0.12
Nodes (28): all_notes_off_and_clear_release_guard(), cc(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay(), guard_tail_secs() (+20 more)

### Community 131 - "progress_card.rs"
Cohesion: 0.11
Nodes (34): card_fill(), BAR_GAP, BAR_MAX_W, BAR_MIN_ROOM, chart(), CHART_CAPTION, chart_min_h(), chip_button() (+26 more)

### Community 132 - "ItemKind"
Cohesion: 0.11
Nodes (32): ItemKind, Course, Song, account_key(), credits(), credits_grant(), kind_str(), open_db() (+24 more)

### Community 133 - "KeyboardTheme"
Cohesion: 0.08
Nodes (15): KeyboardTheme, NoteColor, OctaveTheme, ThemeName, Classic, Modern, Neon, Pastel (+7 more)

### Community 134 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 135 - "SynthConfig"
Cohesion: 0.12
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 136 - "FrameInput"
Cohesion: 0.07
Nodes (33): KeyCode, Backspace, Delete, Down, End, Enter, Escape, F3 (+25 more)

### Community 137 - "SettingsScene"
Cohesion: 0.10
Nodes (14): only_devices_and_midi_list_hardware(), reads_hardware(), BankLabel, Enumerations, other_choices_are_not_profile_actions(), profile_action(), ProfileAction, Changed (+6 more)

### Community 138 - "sound/loader.rs"
Cohesion: 0.14
Nodes (22): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank(), load_bank_checked() (+14 more)

### Community 139 - "folders.rs"
Cohesion: 0.12
Nodes (29): BuiltIn, Downloads, Recordings, FolderRowView, scan_caption(), scan_fraction(), songs_title(), the_scan_texts_count_songs_and_files() (+21 more)

### Community 140 - "resources.rs"
Cohesion: 0.12
Nodes (29): settings_present(), settings_present_counts_new_or_legacy_file(), Point, Rect, Size, ACTIVE_PROFILE_DIR, bundled_resource_path(), choose_settings_path() (+21 more)

### Community 141 - "events.rs"
Cohesion: 0.10
Nodes (28): ACTIVE_WINDOW_SECS, ActivityTracker, Feature, Freeplay, ImportedBank, Lumi, Microphone, idle_play_has_no_active_time() (+20 more)

### Community 142 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (21): add_entry(), ADMIN, apply_adjustment(), CHARGEBACK, checkout_of(), credit_purchase(), FREE, grant_free_once() (+13 more)

### Community 143 - "capture.rs"
Cohesion: 0.10
Nodes (9): FakeCapture, AudioCapture, AudioSink, cpal_capture_fails_gracefully_without_device(), CpalCapture, open_stream(), Pending, START_TIMEOUT (+1 more)

### Community 144 - "LumiSession"
Cohesion: 0.12
Nodes (12): LumiSession, Packet, SessionState, Challenging, Ended, Failed, Handshaking, Idle (+4 more)

### Community 145 - "song_details/progress.rs"
Cohesion: 0.14
Nodes (30): coach_text(), coach_text_examples(), main_trouble(), RunPoint, WeakSection, a_weak_passage_keeps_the_newest_eight_runs_oldest_first(), bars(), passage_texts() (+22 more)

### Community 146 - "textstyle"
Cohesion: 0.09
Nodes (17): each_quality_has_its_own_word_and_colour(), Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, MAX_LABELS, streak_pulse_restarts_only_when_the_streak_grows(), style_for() (+9 more)

### Community 147 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 148 - "lights.rs"
Cohesion: 0.15
Nodes (27): clamp_speed(), DriverSettings, notes_to_real_time(), song_time_scales_to_real_time(), a_key_at_rest_shows_its_colour_softly_under_every_other_state(), brightness_scales(), dim_then_full_then_off(), every_midi_note_has_its_own_light_or_none() (+19 more)

### Community 149 - "form.rs"
Cohesion: 0.14
Nodes (27): f(), Restore, modal_body_w(), a_non_dismissable_modal_still_claims_escape(), escape_dismisses_only_when_dismissable(), form_modal(), form_modal_body(), form_modal_rect() (+19 more)

### Community 150 - "Hand"
Cohesion: 0.12
Nodes (27): Hand, Left, Right, a_note_fills_three_columns_and_the_rows_it_spans(), build(), cells(), COLUMNS, each_hand_is_scaled_to_its_own_range() (+19 more)

### Community 151 - "community-server/src/main.rs"
Cohesion: 0.08
Nodes (25): Admin, Ban, Credits, CreditsGrant, Hide, Reports, Scores, ScoresRemove (+17 more)

### Community 152 - "SimDevice"
Cohesion: 0.12
Nodes (17): BitReader, PROGRAM, apply_data_change(), parse_host(), payload_of(), Rx, Begin, Challenge (+9 more)

### Community 153 - "factory.rs"
Cohesion: 0.11
Nodes (28): checksum(), frame(), BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode (+20 more)

### Community 154 - "drawn_at_scale"
Cohesion: 0.22
Nodes (27): course_text_stays_inside_its_boxes_at_every_text_size(), the_page_text_stays_inside_its_cards_at_every_text_size(), first_run_text_stays_clear_at_every_text_size(), texts_stay_inside_their_panels_at_every_text_scale(), home_text_stays_inside_its_boxes_at_every_text_size(), library_text_is_whole_and_apart_at_every_text_size(), beat_labels_keep_apart_and_no_text_is_cut_at_any_text_size(), pause_card_text_stays_inside_its_card_at_every_text_scale() (+19 more)

### Community 155 - "playing/snapshots.rs"
Cohesion: 0.10
Nodes (24): lesson_play(), over_the_song(), PHRASE_BEATS, phrase_song(), PHRASES, pose(), render_shot(), scene_for() (+16 more)

### Community 156 - "scanner.rs"
Cohesion: 0.18
Nodes (17): a_cancelled_scan_keeps_indexed_songs_and_removes_none_it_did_not_reach(), all_songs(), CancelAtFirst, corrupt_midi_is_skipped(), index_adds_midi_files(), missing_dir_is_ignored(), ProgressCallback, recordings_are_titled_from_the_folder_captured_for_the_scan() (+9 more)

### Community 157 - "HandMap"
Cohesion: 0.12
Nodes (15): HandMap, TrackRole, Auto, Both, Left, Right, ROLES, hand_map() (+7 more)

### Community 158 - "advice.rs"
Cohesion: 0.15
Nodes (19): Advice, learn_runs_do_not_hide_older_timed_ones(), PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice() (+11 more)

### Community 159 - "ComputerKeyboardLayout"
Cohesion: 0.10
Nodes (16): ComputerKeyboardChoice, .ALL, Manual, Match, ComputerKeyboardLayout, .ALL, Azerty, Qwerty (+8 more)

### Community 160 - "ListState"
Cohesion: 0.09
Nodes (19): Sort, New, Popular, ListAction, Download, Next, Prev, Report (+11 more)

### Community 161 - "learn/mod.rs"
Cohesion: 0.14
Nodes (19): LessonKey, TodayState, Done, FirstLesson, Plan, a_session_starts_its_first_step_and_queues_the_rest(), is_start(), key() (+11 more)

### Community 162 - "SaveForm"
Cohesion: 0.15
Nodes (21): MAX_TEXT, FormAction, Cancel, None, Replace, Save, SaveAsNew, SaveForm (+13 more)

### Community 163 - "key_test.rs"
Cohesion: 0.14
Nodes (22): black_keys_are_darker_than_white_keys_in_every_theme(), black_keys_are_detected_and_sit_between_whites(), black_x_fraction(), c3_is_key_zero_and_c4_is_white_key_seven(), FIRST_NOTE, is_black(), key_fills(), KEY_GAP (+14 more)

### Community 164 - "router.rs"
Cohesion: 0.18
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 165 - "NoteNaming"
Cohesion: 0.08
Nodes (20): note_settings_round_trip(), Accidentals, Flats, Sharps, NoteColours, ByHand, PerNote, PianoTheme (+12 more)

### Community 166 - "SortPreference"
Cohesion: 0.09
Nodes (15): FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc, LastPlayedAsc (+7 more)

### Community 167 - "take.rs"
Cohesion: 0.22
Nodes (15): early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes(), MAX_TAKE, mic_offset_shifts_earlier(), off(), on() (+7 more)

### Community 168 - "transition.rs"
Cohesion: 0.12
Nodes (21): begin_frame(), ease_out_cubic(), end_frame(), has(), reset(), Tween, Tweens, value() (+13 more)

### Community 169 - "src/bars.rs"
Cohesion: 0.16
Nodes (12): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+4 more)

### Community 170 - "hashset"
Cohesion: 0.10
Nodes (16): check_notes(), parse_course(), parse_course_accepts_community_song_without_file(), Course, NoteSource, Chords, CommunitySong, FiveFinger (+8 more)

### Community 171 - "MicStatus"
Cohesion: 0.12
Nodes (7): MicStatus, Off, Running, Starting, Unavailable, mic_settings_from(), MidiInputManager

### Community 172 - "create/data.rs"
Cohesion: 0.17
Nodes (21): RecordingEntry, a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline() (+13 more)

### Community 173 - "LumiSettingsV1"
Cohesion: 0.09
Nodes (22): default_lumi_hint_lead_ms(), LumiSettingsV1, LumiSongColours, ByHand, PerNote, SameAsScreen, LumiView, lumi_fields() (+14 more)

### Community 174 - "LibrarySort"
Cohesion: 0.09
Nodes (19): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+11 more)

### Community 175 - "progress/streak.rs"
Cohesion: 0.15
Nodes (21): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), day_counts(), day_counts_rules(), days(), freeze_day_does_not_advance_counter() (+13 more)

### Community 176 - "profile_picker/view.rs"
Cohesion: 0.08
Nodes (21): AVATAR, CARD_GAP, CARD_PAD_BOTTOM, CARD_PAD_X, CARD_RADIUS, FOOTER_H, HEADER_H, LOGO (+13 more)

### Community 177 - "KeyboardRange"
Cohesion: 0.12
Nodes (7): KEY_AIS, KEY_CIS, KEY_DIS, KEY_FIS, KEY_GIS, KeyboardRange, KeyId

### Community 178 - "ShareForm"
Cohesion: 0.16
Nodes (15): ShareTarget, Course, Song, user_courses(), prepare_share(), course_form_mentions_its_songs(), form(), meta_cleans_tags_and_carries_rights() (+7 more)

### Community 179 - "mic_calibration.rs"
Cohesion: 0.13
Nodes (22): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, clicks(), IGNORED_CLICKS, is_calibration_onset(), latency_from_onsets() (+14 more)

### Community 180 - "github.rs"
Cohesion: 0.18
Nodes (20): branch_names_become_one_path_segment(), branch_sha(), encode_segment(), fields(), gh(), is_sha(), latest_build(), open_prs() (+12 more)

### Community 181 - "courses/mod.rs"
Cohesion: 0.22
Nodes (17): MidiNote, hit_window_song_secs(), body(), chord_warning_only_mic_only(), focus(), HandFocus, hit_window_constant_in_real_time(), HIT_WINDOW_SECS (+9 more)

### Community 182 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 183 - "toasts.rs"
Cohesion: 0.13
Nodes (12): clock_now(), celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS (+4 more)

### Community 184 - "results.rs"
Cohesion: 0.16
Nodes (18): MidiFileParser, MidiParser, ParseError, InvalidMidi, IoError, MidiError, a_one_hand_run_updates_stats_but_saves_no_high_score(), a_run_with_a_hand_switch_is_a_play_and_never_a_best() (+10 more)

### Community 185 - "achievements.rs"
Cohesion: 0.16
Nodes (16): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+8 more)

### Community 186 - "build.yml"
Cohesion: 0.11
Nodes (21): runs-on, steps, runs-on, steps, concurrency, cancel-in-progress, group, jobs (+13 more)

### Community 187 - "sound/engine.rs"
Cohesion: 0.14
Nodes (21): PreviewRun, ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL (+13 more)

### Community 188 - "xp.rs"
Cohesion: 0.23
Nodes (21): counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key(), lesson_xp() (+13 more)

### Community 189 - "CardModel"
Cohesion: 0.10
Nodes (21): CardModel, Between, Drill, Instruction, Offers, Result, Fact, FactKind (+13 more)

### Community 190 - "draw"
Cohesion: 0.19
Nodes (21): an_unavailable_server_shows_one_message_and_a_way_back(), balance_label(), buy_minutes_toggles_the_packs_and_a_pack_click_names_its_id(), click(), draw(), drawn(), each_card_draws_its_headline_and_its_primary_action(), has() (+13 more)

### Community 191 - "background_scan.rs"
Cohesion: 0.15
Nodes (10): background_scan_reports_count(), BackgroundScan, dropping_a_scan_cancels_it(), EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), Shared, should_emit() (+2 more)

### Community 192 - "tests/scores.rs"
Cohesion: 0.31
Nodes (17): ScoreAck, ScoreSubmit, ack(), banned_player_hidden_and_refused(), board(), board_top_ten_and_me_outside_top(), deleted_account_scores_hidden(), follow() (+9 more)

### Community 193 - "smf.rs"
Cohesion: 0.14
Nodes (11): from_file_reads_tempo_and_signature(), beats_to_ticks(), DRUM_CHANNEL, fixture(), hand_track(), read_single_track_splits_at_middle_c(), render_smf(), render_smf_unchanged_bytes() (+3 more)

### Community 194 - "OutputDescriptor"
Cohesion: 0.11
Nodes (5): OutputDescriptor, DummyOutput, MidiOut, Synth, SynthBackend

### Community 195 - "HostMessage"
Cohesion: 0.12
Nodes (16): dc(), DeviceCommand, BeginApiMode, EndApiMode, Ping, RequestTopology, HostMessage, ConfigRequest (+8 more)

### Community 196 - "tags.rs"
Cohesion: 0.24
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 197 - "frame_stats.rs"
Cohesion: 0.17
Nodes (13): Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval(), Summary (+5 more)

### Community 198 - "mic_calibration/data.rs"
Cohesion: 0.15
Nodes (14): SILENCE_SECS, a_click_note_ends_after_its_length(), CLICK_LENGTH_SECS, ClickEvents, escape_goes_back_without_accepting_at_every_step(), losing_the_microphone_stops_the_run_and_releases_the_click(), NO_OUTPUT, on_escape() (+6 more)

### Community 199 - "Step"
Cohesion: 0.12
Nodes (12): FirstRun, next_and_back_stop_at_the_ends(), Outcome, Finished, skip_all_finishes_from_any_step(), Step, .ALL, Done (+4 more)

### Community 200 - "first_run/mod.rs"
Cohesion: 0.19
Nodes (9): escape_closes_the_output_menu_before_going_back(), fixture_folders(), fixture_outputs(), OUTPUT_REFRESH, rows(), run(), run_with(), text_scale_shots() (+1 more)

### Community 201 - "space"
Cohesion: 0.22
Nodes (13): Palette, BOX_W, card(), draw_fit_card(), draw_notes_card(), draw_palette_card(), draw_specimen(), draw_type_card() (+5 more)

### Community 202 - "midi_backend.rs"
Cohesion: 0.14
Nodes (4): ActiveNote, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo

### Community 203 - "Identity"
Cohesion: 0.15
Nodes (13): back_names_the_page_the_lesson_was_started_from(), drill_result_card(), DrillResultCard, DrillText, Identity, Leave, Back, Course (+5 more)

### Community 204 - "ScoreScene"
Cohesion: 0.14
Nodes (9): Pending, Back, BackToSong, Library, Retry, ScoreScene, VsBest, Delta (+1 more)

### Community 205 - "octave.rs"
Cohesion: 0.22
Nodes (12): BASE_NOTE, ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s() (+4 more)

### Community 206 - "run_summary.rs"
Cohesion: 0.20
Nodes (14): NoteOutcome, Hit, Miss, mmss(), no_hits_means_no_offset(), note(), note_at_the_very_end_lands_in_the_last_slice(), offset_and_timeline_from_the_run() (+6 more)

### Community 207 - "scene/course/mod.rs"
Cohesion: 0.27
Nodes (16): a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None, Skip, apply(), lesson() (+8 more)

### Community 208 - "fallback.rs"
Cohesion: 0.25
Nodes (17): a_missing_selection_falls_back_to_the_bundled_bank(), failed_banks_are_skipped(), no_bank_anywhere_is_nothing(), no_selection_plays_the_bundled_bank(), only(), p(), Plan, plan() (+9 more)

### Community 209 - "drill.rs"
Cohesion: 0.23
Nodes (10): drill_lesson(), drill_lesson_bar_range_and_hand(), drill_lesson_takes_the_time_signature_of_its_first_bar(), lesson_song(), n(), render_bpm_120_halves_times(), render_roundtrip(), sample() (+2 more)

### Community 210 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 211 - "course/loader.rs"
Cohesion: 0.21
Nodes (12): bundled_candidates_cover_all_platforms(), bundled_course_is_valid(), bundled_courses_candidates(), bundled_courses_dir(), dir_with(), duplicate_ids_invalid(), lesson_id_duplicated_across_courses_is_rejected(), load_courses() (+4 more)

### Community 212 - "kit_gallery.rs"
Cohesion: 0.13
Nodes (11): KitGalleryScene, next_theme(), theme_cycles_dark_light_high_contrast(), GalleryPage, .ALL, Controls, Display, Media (+3 more)

### Community 213 - "SettingsSection"
Cohesion: 0.13
Nodes (16): every_section_has_its_own_icon_and_a_description(), section_description(), SettingsSection, About, Accessibility, .ALL, Appearance, Audio (+8 more)

### Community 214 - "SortPreference"
Cohesion: 0.12
Nodes (16): SortPreference, BestScoreDesc, CreatedDesc, DifficultyAsc, DifficultyDesc, DurationAsc, GenreAsc, GenreDesc (+8 more)

### Community 215 - "Version"
Cohesion: 0.25
Nodes (4): download(), reset_removes_only_the_data_and_settings(), stamp_needs_the_executable_and_the_same_version(), Version

### Community 216 - "text_scale"
Cohesion: 0.13
Nodes (14): default_text_scale_leaves_specs_unchanged(), Family, Inter, Sora, set_text_scale(), text_scale(), text_scale_130_scales_size_and_line_height(), text_scale_is_restored_after_a_panic() (+6 more)

### Community 217 - "free_play/data.rs"
Cohesion: 0.15
Nodes (13): Action, Close, CloseVolume, NextSound, PreviousSound, SetGain, ToggleVolume, DEFAULT_BANK (+5 more)

### Community 218 - ".new"
Cohesion: 0.31
Nodes (11): a_click_plays_and_a_click_on_nothing_keeps_the_focus(), arrows_and_tab_move_the_focus_with_the_selection(), enter_or_space_in_the_first_frame_plays_the_last_used_player(), escape_closes_the_form_and_the_tile_gets_the_focus_back(), PickerChoice, Play, play(), Screen (+3 more)

### Community 219 - "SettingsUi"
Cohesion: 0.19
Nodes (8): Confirm, DeleteAccount, DeleteProfile, Forget, RemoveBank, RemoveFolder, Reset, SettingsUi

### Community 220 - "server_url"
Cohesion: 0.20
Nodes (11): built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve(), server_url() (+3 more)

### Community 221 - "profile_picker/data.rs"
Cohesion: 0.19
Nodes (14): PlayerCard, a_row_is_scrolled_into_view(), Card, cards_are_tall_up_to_three_players_and_shrink_to_fit(), COLUMNS, GAP, left_and_right_walk_in_reading_order_and_stop_at_the_ends(), players() (+6 more)

### Community 222 - "Rect"
Cohesion: 0.34
Nodes (13): at_1440_the_link_drops_under_the_button_when_the_row_is_full(), audio_card(), cost_card(), inner(), other_rect(), ready_actions(), ready_cards(), ReadyActions (+5 more)

### Community 223 - "TxOutcome"
Cohesion: 0.43
Nodes (14): busy(), cancel_button(), failed(), heading(), icon_tile(), idle(), left_column(), need_account() (+6 more)

### Community 224 - "CalStep"
Cohesion: 0.19
Nodes (14): a_finished_calibration_is_its_result(), a_result_offers_accept_only_when_calibrated(), a_running_calibration_follows_its_phase(), an_opening_microphone_shows_starting_until_it_runs(), an_unavailable_microphone_shows_its_reason(), cal_step(), CalStep, GetReady (+6 more)

### Community 225 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 226 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 227 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 228 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 229 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 230 - "tone.rs"
Cohesion: 0.26
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 231 - "try-pr/src/args.rs"
Cohesion: 0.29
Nodes (11): Args, bad_flag_and_two_targets_are_refused(), flags_and_target_in_any_order(), number_is_a_pr_and_anything_else_a_branch(), parse(), parse_strs(), parse_target(), Target (+3 more)

### Community 232 - "AudioTap"
Cohesion: 0.23
Nodes (3): AudioTap, mic_tap_never_blocks(), TapSender

### Community 233 - "BuildState"
Cohesion: 0.21
Nodes (11): build_state(), build_state_looks_at_this_commit_from_this_repo(), BuildState, Failed, None, Ready, Running, parse_runs() (+3 more)

### Community 234 - "src/local.rs"
Cohesion: 0.20
Nodes (4): dir_name(), EXE, folder_names_are_safe(), git()

### Community 235 - "Rgba"
Cohesion: 0.20
Nodes (9): old_names_alias_studio_dark(), rgb(), h(), HAND_LEFT_SHADES, HAND_RIGHT_SHADES, linear(), luminance(), NOTE_PALETTE (+1 more)

### Community 237 - "Offer"
Cohesion: 0.18
Nodes (11): Offer, KeepTrying, LearnMode, OneHand, SlowDown, Glyph, Again, LearnMode (+3 more)

### Community 238 - "TxCard"
Cohesion: 0.18
Nodes (11): TxCard, Busy, Failed, Idle, NeedAccount, NotEnough, Ready, Recording (+3 more)

### Community 239 - "neothesia"
Cohesion: 0.35
Nodes (11): community-proto, community-server, course-model, devices, lumi, midi-file, midi-io, neothesia (+3 more)

### Community 240 - "Action"
Cohesion: 0.24
Nodes (10): Action, Accept, Cancel, OpenMidiSettings, Retry, Start, actions(), ActionSpec (+2 more)

### Community 242 - "draw"
Cohesion: 0.36
Nodes (7): draw(), Geometry, keyboard(), Create, PickerUi, scroll_id(), title()

### Community 244 - "try-pr/src/main.rs"
Cohesion: 0.31
Nodes (5): workspace_root(), main(), prompt(), run(), short()

### Community 245 - "MicSettingsV1"
Cohesion: 0.28
Nodes (6): old_config_without_mic_loads(), default_mic_noise_floor_db(), MicSettingsV1, calibration_label(), the_calibration_label_reads_the_settings(), calibration_chip()

### Community 246 - "pointer.rs"
Cohesion: 0.50
Nodes (7): interact(), interact_click_needs_press_inside_and_enabled(), Interaction, Pointer, ptr(), visual(), visual_follows_the_interaction()

### Community 247 - "parse_notation"
Cohesion: 0.50
Nodes (7): notation_accidentals_and_chords(), notation_rejects_garbage(), notation_values_and_rests(), parse_notation(), parse_pitch(), split_note(), value_beats()

### Community 248 - "every_primary_action_reports_its_click"
Cohesion: 0.54
Nodes (8): a_failed_upload_that_can_be_retried_can_still_pick_other_audio(), button_w(), every_primary_action_reports_its_click(), failed_other_rect(), left_rect(), link_rect(), right_rect(), stop_rect()

### Community 249 - "CalibrationResult"
Cohesion: 0.29
Nodes (6): CalibrationResult, NoNotes, Ok, TooInconsistent, ok(), write_mic_pngs()

### Community 250 - "WeekCell"
Cohesion: 0.29
Nodes (7): WeekCell, Future, Missed, Played, TodayDone, TodayOpen, week_note()

### Community 251 - "AchFilter"
Cohesion: 0.33
Nodes (5): AchFilter, All, .LABELS, Locked, Unlocked

### Community 252 - "ToneField"
Cohesion: 0.29
Nodes (7): TONE_FIELDS, ToneField, Preview, Room, Touch, Tuning, Volume

### Community 253 - "ReportReason"
Cohesion: 0.33
Nodes (6): ReportReason, Broken, Copyright, Offensive, Other, REPORT_REASONS

### Community 254 - "ThemePreset"
Cohesion: 0.33
Nodes (6): ALL_THEMES, CLASSIC_LIGHT, DARK_PRO, HIGH_CONTRAST, SONIC_OBSIDIAN, ThemePreset

### Community 256 - "Move"
Cohesion: 0.40
Nodes (5): Move, Down, Left, Right, Up

### Community 257 - "PillKind"
Cohesion: 0.50
Nodes (4): PillKind, Flame, Muted, Plain

### Community 258 - "Choice"
Cohesion: 0.67
Nodes (3): Choice, NewPlayer, Play

## Knowledge Gaps
- **1078 isolated node(s):** `AddFolder`, `Back`, `Finish`, `Next`, `SkipAll` (+1073 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3384 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `TranscribePanel`, `playing/mod.rs`, `Config`, `PianoKeyboardRenderer`, `sidebar.rs`, `app.rs`, `score/data.rs`, `home/data.rs`, `duration`, `Response`, `gfx/input.rs`, `NeothesiaEvent`, `settings/data.rs`, `OutputManager`, `reset`, `logic.rs`, `SongEntry`, `driver.rs`, `scene/community/mod.rs`, `Song`, `progress/engine.rs`, `text.rs`, `Request`, `bank.rs`, `DeviceSettings`, `community/scores.rs`, `images.rs`, `lesson_scene.rs`, `profiles.rs`, `ClientError`, `progress/store.rs`, `.new`, `button_width`, `theme.rs`, `SettingsScene`, `advice.rs`, `learn/mod.rs`, `MicStatus`, `toasts.rs`, `background_scan.rs`, `first_run/mod.rs`, `Identity`, `ScoreScene`, `scene/course/mod.rs`, `kit_gallery.rs`, `SettingsSection`, `server_url`?**
  _High betweenness centrality (0.079) - this node is a cross-community bridge._
- **Are the 347 inferred relationships involving `theme()` (e.g. with `best_card()` and `best_row()`) actually correct?**
  _`theme()` has 347 INFERRED edges - model-reasoned connections that need verification._
- **What connects `AddFolder`, `Back`, `Finish` to the rest of the system?**
  _1078 weakly-connected nodes found - possible missing edges._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.03463203463203463 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Config` to `piano_sound.rs`, `Context`, `playing/mod.rs`, `PianoKeyboardRenderer`, `settings/data.rs`, `piano_keyboard.rs`, `config/model.rs`, `bank.rs`, `config/mod.rs`, `DeviceSettings`, `.new`, `SynthConfig`, `resources.rs`, `ComputerKeyboardLayout`, `NoteNaming`, `SortPreference`, `MicStatus`, `MicSettingsV1`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **Are the 346 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 346 INFERRED edges - model-reasoned connections that need verification._
- **Should `create/view.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.03232090036793882 - nodes in this community are weakly interconnected._