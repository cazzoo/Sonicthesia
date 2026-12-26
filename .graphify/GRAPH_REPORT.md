# Graph Report - Sonicthesia  (2026-12-26)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 11311 nodes · 36312 edges · 254 communities (238 shown, 16 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 5436 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `a8a30b6e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- theme
- learn/view.rs
- devices.rs
- AppState
- settings/view.rs
- text_width
- piano_sound.rs
- community/view.rs
- overlay.rs
- Context
- course/view.rs
- settings/data.rs
- lesson_view.rs
- profile/view.rs
- display.rs
- database.rs
- score/data.rs
- community.rs
- song_details/data.rs
- test_app
- app.rs
- src/transcribe.rs
- design/mod.rs
- keys
- library/view.rs
- gfx/input.rs
- reset
- Color
- generate.rs
- ListState
- Values
- progress/engine.rs
- LiveScoreTracker
- sidebar.rs
- transcribe_view.rs
- create/view.rs
- home/data.rs
- piano_roll.rs
- home/view.rs
- song_details/view.rs
- driver.rs
- gfx/mod.rs
- NeothesiaEvent
- logic.rs
- Identity
- client.rs
- lumi_probe.rs
- library/data.rs
- library/mod.rs
- TranscribePanel
- PianoKeyboardRenderer
- flatpak-cargo-generator.py
- WidgetId
- editor.rs
- create/store.rs
- manager.rs
- Metre
- Response
- containers.rs
- PlyScene
- scene/community/mod.rs
- key_test.rs
- button_width
- Config
- shell_layout
- images.rs
- text.rs
- Request
- kit/toast.rs
- codec.rs
- Icon
- ChipTone
- lesson_scene.rs
- PlyPlayingScene
- profile/data.rs
- config/mod.rs
- KeyboardRange
- output_manager/mod.rs
- appearance.rs
- ApiErrorCode
- session.rs
- challenges.rs
- PlyWaterfallRenderer
- config/model.rs
- course/data.rs
- FrameInput
- studio.rs
- bank.rs
- recorder.rs
- synth_backend.rs
- SettingsInteraction
- infer.rs
- ItemKind
- OutputManager
- gallery.rs
- detector.rs
- community/scores.rs
- lesson_data.rs
- learn/data.rs
- panels.rs
- piano_keyboard.rs
- mic_calibration/view.rs
- ClientError
- play.rs
- DeviceId
- backend.rs
- DeviceSettings
- capture.rs
- duration
- content_rect
- KeyCode
- routes/players.rs
- progress/store.rs
- LessonProgress
- analysis.rs
- doc.rs
- props
- community/data.rs
- segmented.rs
- share.rs
- tests/credits.rs
- community/tests.rs
- .new
- create/data.rs
- text_input.rs
- with
- pathbuf
- mic_filter.rs
- src/course/mod.rs
- ladder.rs
- bar_layout
- steps
- advice.rs
- media.rs
- CoursePage
- free_play/view.rs
- sound/loader.rs
- Rect
- LumiSession
- list.rs
- community-server/src/credits.rs
- router.rs
- reset_settings_keeps_folders_devices_and_flags
- SynthConfig
- RunRecord
- .new
- record.rs
- .new
- OutputDescriptor
- overlays.rs
- achievements.rs
- community-server/src/main.rs
- folders.rs
- SimDevice
- factory.rs
- playing/mod.rs
- PlyFreeplayScene
- popovers.rs
- midi-file/src/lib.rs
- build_run
- timeline.rs
- midi.rs
- theme.rs
- Scope
- super
- SaveForm
- PlayersState
- track.rs
- .from_model_default
- mic_calibration/data.rs
- play_hud/mod.rs
- src/bars.rs
- learn/mod.rs
- src/create/transcribe.rs
- tests/scores.rs
- f
- SortPreference
- mic_calibration.rs
- LibrarySort
- first_run/mod.rs
- playing/snapshots.rs
- results.rs
- resources.rs
- steps
- run_summary.rs
- nav.rs
- OxiEngine
- scanner.rs
- progress/streak.rs
- MidiInputManager
- steps
- xp.rs
- drawn_at_scale
- mic_calibration/mod.rs
- courses/mod.rs
- TranscribeState
- form.rs
- sound/engine.rs
- HostMessage
- tags.rs
- frame_stats.rs
- background_scan.rs
- draw
- Step
- hud_layout
- octave.rs
- Rect
- wav.rs
- PlaybackState
- toasts.rs
- kit_gallery.rs
- SortPreference
- .push
- text_scale
- tone.rs
- CardModel
- .render
- server_url
- scripts
- steps
- steps
- steps
- instant
- Calibration
- Offer
- StarRating
- HudFade
- Pen
- neothesia
- landing_layout
- State
- task.rs
- Leave
- pointer.rs
- CalibrationResult
- WeekCell
- AchFilter
- ThemePreset
- SynthSource
- Action
- FactKind
- PillKind
- Cell
- JoinHandle<T>
- instance_fonts.sh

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
- 1-file cycle: `neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/view.rs`
- 1-file cycle: `neothesia/src/scene/song_details/view.rs -> neothesia/src/scene/song_details/view.rs`
- 1-file cycle: `neothesia/src/scene/playing/mod.rs -> neothesia/src/scene/playing/mod.rs`
- 1-file cycle: `neothesia/src/app.rs -> neothesia/src/app.rs`
- 1-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/mod.rs`
- 1-file cycle: `neothesia/src/ui/kit/input.rs -> neothesia/src/ui/kit/input.rs`
- 1-file cycle: `neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/synth_backend.rs`
- 1-file cycle: `neothesia/src/lumi_driver/lights.rs -> neothesia/src/lumi_driver/lights.rs`
- 1-file cycle: `neothesia-core/src/design/mod.rs -> neothesia-core/src/design/mod.rs`
- 2-file cycle: `neothesia/src/scene/settings/about.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/about.rs`
- 2-file cycle: `neothesia/src/scene/settings/community.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/community.rs`
- 2-file cycle: `neothesia/src/scene/settings/folders.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/folders.rs`
- 2-file cycle: `neothesia/src/scene/settings/general.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/general.rs`
- 2-file cycle: `neothesia/src/scene/settings/piano_sound.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/piano_sound.rs`
- 2-file cycle: `neothesia/src/scene/course/data.rs -> neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/data.rs`
- 2-file cycle: `neothesia/src/render/ply/waterfall/mod.rs -> neothesia/src/render/ply/waterfall/renderer_2d.rs -> neothesia/src/render/ply/waterfall/mod.rs`
- 2-file cycle: `neothesia/src/scene/settings/appearance.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/appearance.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/nickname_form.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/view.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `devices/src/backend.rs -> devices/src/lib.rs -> devices/src/backend.rs`

## Communities (254 total, 16 thin omitted)

### Community 0 - "theme"
Cohesion: 0.04
Nodes (203): draw_circle(), draw_circle_lines(), draw_line(), draw_rounded_rectangle(), draw_rounded_rectangle_lines(), draw_shadow(), draw_styled(), draw_styled_ellipsized() (+195 more)

### Community 1 - "learn/view.rs"
Cohesion: 0.03
Nodes (175): action_props(), action_w(), downloaded_w(), follow_props(), hero_button_rect(), row_follow_props(), skip_props(), props() (+167 more)

### Community 2 - "devices.rs"
Cohesion: 0.02
Nodes (134): ColourModeV1, Night, Piano, Rainbow, Single, ComputerKeyboardChoice, .ALL, Manual (+126 more)

### Community 3 - "AppState"
Cohesion: 0.04
Nodes (83): ApiError, ItemSummary, ListPage, ListQuery, JobCreated, course_server_id(), client_ip_hash(), header() (+75 more)

### Community 4 - "settings/view.rs"
Cohesion: 0.05
Nodes (131): with_text_scale(), restore_parts(), slider_parts(), toggle_rect(), toggle_row(), AccountView, a_disabled_lumi_has_no_options_and_the_microphone_rows_follow_its_state(), a_glance_row_opens_its_section_and_setup_runs_again() (+123 more)

### Community 5 - "text_width"
Cohesion: 0.03
Nodes (133): TextStyle, Body, BodyStrong, Caption, Display, H1, H2, H3 (+125 more)

### Community 6 - "piano_sound.rs"
Cohesion: 0.04
Nodes (121): a_bank_is_missing_loading_unreadable_or_normal(), ask_remove(), bank(), bank_message(), bank_message_lines(), BANK_PAD_Y, bank_removable(), bank_row_h() (+113 more)

### Community 7 - "community/view.rs"
Cohesion: 0.02
Nodes (127): a_long_feed_line_wraps_to_at_most_three_lines(), ACTIONS_GAP, BANNER_H, BEST_COL_GAP, best_columns(), BEST_HINT, BEST_ROW_GAP, BEST_ROW_H (+119 more)

### Community 8 - "overlay.rs"
Cohesion: 0.04
Nodes (97): discard_is_the_danger_action_and_keep_editing_has_the_focus(), focus(), a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas(), BODY_MAX_LINES, canvas(), CHECK_W, confirm_focuses_safe_choice(), CONTENT_FROM (+89 more)

### Community 9 - "Context"
Cohesion: 0.05
Nodes (55): esc(), Context, SaveTarget, New, a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_title_change_does_not_overwrite_the_old_file(), a_waiting_draft_after_back_still_blocks_recording(), a_waiting_draft_blocks_the_take_until_it_is_resumed_or_discarded() (+47 more)

### Community 10 - "course/view.rs"
Cohesion: 0.03
Nodes (104): Best, NotPlayed, Skipped, Stars, PanelModel, a_skipped_lesson_gives_the_expected_node_and_unit_states(), ACTIONS_GAP, BACK (+96 more)

### Community 11 - "settings/data.rs"
Cohesion: 0.03
Nodes (78): notice_body(), a_folder_row_has_the_last_component_as_its_name_and_a_home_relative_path(), a_missing_microphone_row_reads_as_off(), a_row_carries_its_chips_and_toggles(), apply(), applying_range_gains_and_the_computer_keyboard_changes_the_config(), back_setup_and_calibration_leave_the_page(), built_in_folders() (+70 more)

### Community 12 - "lesson_view.rs"
Cohesion: 0.05
Nodes (103): InstructionCard, OffersCard, ResultCard, TopBar, Warning, a_click_on_a_tile_picks_that_offer(), a_long_title_is_ellipsized_in_the_top_bar_and_the_cards(), back_props() (+95 more)

### Community 13 - "profile/view.rs"
Cohesion: 0.06
Nodes (99): ach_cap(), ach_cols(), ach_count_text(), ach_shown(), ach_toggle(), PageState, run_cap(), show_all_toggles_the_grid() (+91 more)

### Community 14 - "display.rs"
Cohesion: 0.03
Nodes (97): empty_h(), mic_notice_text(), note_lines(), a_notice_grows_with_its_title_and_wrapped_body_and_paints_inside_its_rect(), badge_caps_at_99_plus(), badge_count(), badge_text(), badge_width() (+89 more)

### Community 15 - "database.rs"
Cohesion: 0.06
Nodes (41): score(), repo(), add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, DatabaseConnection (+33 more)

### Community 16 - "score/data.rs"
Cohesion: 0.04
Nodes (78): downloads_label(), a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_weak_row_reads_percent_and_main_tag(), a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), Badge, FirstRun (+70 more)

### Community 17 - "community.rs"
Cohesion: 0.04
Nodes (87): text_size_row(), a_long_recovery_code_wraps_on_a_group_boundary(), Account, account_row(), BOX_PAD, card_h(), code_box_h(), code_button() (+79 more)

### Community 18 - "song_details/data.rs"
Cohesion: 0.04
Nodes (73): difficulty_tone(), a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip(), a_selection_covers_whole_columns_and_the_loop_agrees(), an_empty_song_has_one_empty_bar(), bar_at_x(), bar_at_x_at_the_edges(), bar_density() (+65 more)

### Community 19 - "test_app"
Cohesion: 0.05
Nodes (65): account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days(), nickname_taken_case_insensitive(), per_key_request_rate_limited(), replayed_signature_rejected(), stale_time_is_clock_skew() (+57 more)

### Community 20 - "app.rs"
Cohesion: 0.04
Nodes (53): a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), a_sliding_page_never_paints_over_the_sidebar(), apply_deep_link(), back_from_empty_history_goes_home(), back_is_noop(), back_on_home_is_a_noop_even_with_history(), back_target(), clear_resume() (+45 more)

### Community 21 - "src/transcribe.rs"
Cohesion: 0.04
Nodes (38): Config, env_secret(), PackConfig, PaddleEnv, Live, Sandbox, parses_packs_and_never_prints_secrets(), Secret (+30 more)

### Community 22 - "design/mod.rs"
Cohesion: 0.02
Nodes (86): BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING, CHIP_HEIGHT (+78 more)

### Community 23 - "keys"
Cohesion: 0.07
Nodes (80): Restore, disabled_icon_button_ignores_click_and_focus(), focused_button_keeps_focus_when_it_starts_loading(), loading_button_ignores_enter(), disabled_tabs_ignore_click_and_focus(), focus_into_view_scrolls(), arrow_keys_move_spatially(), blur() (+72 more)

### Community 24 - "library/view.rs"
Cohesion: 0.06
Nodes (81): a_never_played_song_is_new_and_has_no_score(), card_data(), CardData, format_length(), list_cols(), list_cols_fit(), ListCols, a_covered_card_asks_for_its_cover_once_only_when_visible() (+73 more)

### Community 25 - "gfx/input.rs"
Cohesion: 0.05
Nodes (56): a_key_released_and_pressed_again_inside_one_frame_restarts_its_note(), a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz() (+48 more)

### Community 26 - "reset"
Cohesion: 0.10
Nodes (72): ThemeKind, Dark, HighContrast, Light, begin_frame(), draw_rectangle(), end_frame(), opacity_multiplies_and_nests() (+64 more)

### Community 27 - "Color"
Cohesion: 0.06
Nodes (72): contrast_ratio(), Color, WHITE, draw_arc(), dashed_line(), dashed_rect(), props_of(), spinner() (+64 more)

### Community 28 - "generate.rs"
Cohesion: 0.06
Nodes (65): base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver(), community_song_unresolved_is_error(), degree_pitch() (+57 more)

### Community 29 - "ListState"
Cohesion: 0.08
Nodes (73): list_body(), ListBody, Empty, Loading, Offline, Rows, Unavailable, Tab (+65 more)

### Community 30 - "Values"
Cohesion: 0.05
Nodes (61): height(), HERO_GAP, hero_h(), HERO_PAD, Layout, layout(), licence_rows(), link() (+53 more)

### Community 31 - "progress/engine.rs"
Cohesion: 0.06
Nodes (49): drill_key(), is_song_key(), song_keys_exclude_drills_and_lessons(), local_day(), CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY (+41 more)

### Community 32 - "LiveScoreTracker"
Cohesion: 0.04
Nodes (25): Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, streak_pulse_restarts_only_when_the_streak_grows(), LiveScoreTracker, test_accuracy_calculation(), test_multiplier_effect() (+17 more)

### Community 33 - "sidebar.rs"
Cohesion: 0.05
Nodes (65): sidebar_click_is_reselect(), a_click_on_a_grown_device_card_hits_it_at_130(), a_locked_nav_ignores_clicks_and_unlocks(), a_long_device_name_takes_two_lines_and_ends_in_an_ellipsis(), content_width_at_2560(), device_card_click_is_reported_as_the_card(), device_card_shows_a_short_name_and_detail_in_full_at_every_size(), device_status() (+57 more)

### Community 34 - "transcribe_view.rs"
Cohesion: 0.05
Nodes (64): Pack, a_failed_upload_that_can_be_retried_can_still_pick_other_audio(), an_unavailable_server_shows_one_message_and_a_way_back(), BACK_TO_RECORDING, balance_label(), BOTTOM, BUSY_STEPS, buy_minutes_toggles_the_packs_and_a_pack_click_names_its_id() (+56 more)

### Community 35 - "create/view.rs"
Cohesion: 0.03
Nodes (71): BANNER_BODY, BANNER_H, BANNER_PAD, BANNER_TITLE, BLOCK_GAP, both(), CHIP_GAP, CLASH_TITLE (+63 more)

### Community 36 - "home/data.rs"
Cohesion: 0.06
Nodes (55): a_resume_record_for_a_deleted_song_is_ignored(), build_hero(), build_recent(), build_today(), build_week(), clock(), clock_formats_minutes_and_seconds(), file_title() (+47 more)

### Community 37 - "piano_roll.rs"
Cohesion: 0.06
Nodes (39): EditDoc, hit(), the_roll_stage_is_dark_unless_the_app_is_high_contrast(), a_click_does_not_drag_but_a_real_drag_does(), a_click_on_an_off_grid_note_changes_nothing(), doc_end(), Drag, Box (+31 more)

### Community 38 - "home/view.rs"
Cohesion: 0.06
Nodes (66): RowState, Current, Done, Todo, TodayRow, a_two_line_hero_title_keeps_the_current_step_and_every_step_that_fits(), ArtLane, btn() (+58 more)

### Community 39 - "song_details/view.rs"
Cohesion: 0.04
Nodes (66): avatar_initials_and_counts(), players_line(), TrackRow, a_long_title_and_no_composer_still_draw(), BACK_GAP, BACK_H, BOARD_HEAD_H, BOARD_MIN_H (+58 more)

### Community 40 - "driver.rs"
Cohesion: 0.07
Nodes (38): auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow(), celebration_notes(), CELEBRATION_SECS, CONFIRM_REQUEST_AFTER, CONFIRM_TIMEOUT, driver_uses_its_target_octave_immediately_then_confirms() (+30 more)

### Community 41 - "gfx/mod.rs"
Cohesion: 0.07
Nodes (51): update_and_render_use_the_same_virtual_mapping(), virtual_width_for_layout(), with_content_clip(), arc_points(), clear_clip(), clear_paint_offset(), clipping_applies_to_shapes_drawn_inside_it_only(), corner() (+43 more)

### Community 42 - "NeothesiaEvent"
Cohesion: 0.04
Nodes (49): DifficultyLevel, Easy, Hard, Medium, learn_mode_enables_wait(), NeothesiaEvent, Back, FinishFirstRun (+41 more)

### Community 43 - "logic.rs"
Cohesion: 0.05
Nodes (68): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), default_loop(), drag_loop_handle() (+60 more)

### Community 44 - "Identity"
Cohesion: 0.09
Nodes (35): canonical(), empty_body_signs_sha_of_empty(), Identity, recovery_code_round_trips(), signature_verifies_and_rejects_tampered_body(), SignedHeaders, verify_request(), multipart() (+27 more)

### Community 45 - "client.rs"
Cohesion: 0.07
Nodes (29): CreateAccount, PlayerStats, Report, ReportReason, Broken, Copyright, Offensive, Other (+21 more)

### Community 46 - "lumi_probe.rs"
Cohesion: 0.06
Nodes (30): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+22 more)

### Community 47 - "library/data.rs"
Cohesion: 0.05
Nodes (62): an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, card_difficulty_length_and_score(), CARD_MIN_W, card_shows_composer_else_folder(), cards_in_rows_stop_at_the_last_card() (+54 more)

### Community 48 - "library/mod.rs"
Cohesion: 0.05
Nodes (43): catalog_without_dirs_puts_everything_in_my_folders(), Debounce, debounce_fires_once_after_150ms_of_quiet(), filter_source(), slot(), a_click_keeps_its_song_when_the_list_reorders(), a_running_scan_with_no_report_shows_the_scanning_state(), entry() (+35 more)

### Community 49 - "TranscribePanel"
Cohesion: 0.06
Nodes (22): Credits, job_file_round_trip(), JobFile, Failed, buy_minutes_toggles_the_packs_and_a_pack_click_sends_checkout(), cancel_sends_cancel_job_for_a_job_the_server_knows(), cancelling_the_nickname_dialog_says_an_account_is_needed_to_transcribe(), choose_other_audio_after_a_lost_upload_drops_the_retry_and_keeps_the_saved_file() (+14 more)

### Community 50 - "PianoKeyboardRenderer"
Cohesion: 0.06
Nodes (16): clear_background(), InputSource, Gamepad, Keyboard, Midi, Mouse, KeyAnimation, PianoKeyboardRenderer (+8 more)

### Community 51 - "flatpak-cargo-generator.py"
Cohesion: 0.06
Nodes (21): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+13 more)

### Community 52 - "WidgetId"
Cohesion: 0.06
Nodes (57): id(), id(), id(), id(), id(), id(), id(), id() (+49 more)

### Community 53 - "editor.rs"
Cohesion: 0.07
Nodes (58): Grid, .ALL, Eighth, Quarter, Sixteenth, TripletEighth, BAR_GAP, base() (+50 more)

### Community 54 - "create/store.rs"
Cohesion: 0.07
Nodes (53): beats_to_ticks(), fixture(), hand_track(), read_single_track_splits_at_middle_c(), read_smf(), render_smf(), render_smf_unchanged_bytes(), render_smf_with() (+45 more)

### Community 55 - "manager.rs"
Cohesion: 0.09
Nodes (50): alsa_suffix_is_stripped_from_ids(), connects_all_enabled_ports(), DeviceManager, disable_closes_device(), duplicate_group_restarts_when_size_changes(), duplicate_names_bind_distinct_physical_ports(), duplicate_names_get_suffix(), feed_sysex() (+42 more)

### Community 56 - "Metre"
Cohesion: 0.07
Nodes (31): clicks_accent_and_six_eight(), clicks_between(), count_in_duration(), interval_secs(), early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes() (+23 more)

### Community 57 - "Response"
Cohesion: 0.05
Nodes (35): AppEvent, Downloaded, Shared, CommunityState, INBOX_LIMIT, JobState, Response, Account (+27 more)

### Community 58 - "containers.rs"
Cohesion: 0.06
Nodes (61): a_queued_tooltip_is_painted_before_what_is_drawn_after_it(), BAR_GUTTER, BAR_H, BAR_INSET, BAR_W, clipped_out_rail_item_shows_no_tooltip(), Drag, DRAG_THRESHOLD (+53 more)

### Community 59 - "PlyScene"
Cohesion: 0.05
Nodes (17): clock_now(), FirstRunScene, PlyScene, SceneLayout, FullFlex, Letterbox, Shell, Stage (+9 more)

### Community 60 - "scene/community/mod.rs"
Cohesion: 0.09
Nodes (42): a_key_without_a_looked_up_account_is_asked_for_first(), a_refused_share_stays_in_the_dialog_with_the_reason(), a_share_in_flight_is_not_dismissed_by_escape(), a_star_change_lands_in_the_difficulty_sent(), api(), body_of(), cancelling_the_nickname_leaves_no_dialog_open(), CommunityDialog (+34 more)

### Community 61 - "key_test.rs"
Cohesion: 0.06
Nodes (45): DARK, h(), HIGH_CONTRAST, LIGHT, Palette, Rgba, black_keys_are_darker_than_white_keys_in_every_theme(), black_keys_are_detected_and_sit_between_whites() (+37 more)

### Community 62 - "button_width"
Cohesion: 0.07
Nodes (51): footer_parts(), DeviceRow, Action, AddFolder, Back, Finish, Next, SelectDevice (+43 more)

### Community 63 - "Config"
Cohesion: 0.04
Nodes (3): Config, setup_flag_decides_first_run(), test_configs_never_write()

### Community 64 - "shell_layout"
Cohesion: 0.13
Nodes (57): at(), a_click_on_a_sidebar_item_does_not_reach_home(), a_press_just_outside_the_content_area_never_reaches_a_widget(), frames(), home_widgets_do_click(), a_column_header_sets_the_sort(), clicking_a_list_row_opens_that_song(), run_scene() (+49 more)

### Community 65 - "images.rs"
Cohesion: 0.08
Nodes (39): paint_cover(), a_failed_decode_is_never_retried_even_after_eviction(), a_request_ends_as_missing_when_the_decoder_thread_did_not_start(), cache_broken_png_becomes_missing(), cache_missing_file_becomes_missing(), cache_text_file_becomes_missing(), CANCELLED, cover_seed() (+31 more)

### Community 66 - "text.rs"
Cohesion: 0.07
Nodes (47): baseline(), BODY, context(), dimensions(), draw(), draw_spaced(), draw_text(), draw_text_ex() (+39 more)

### Community 67 - "Request"
Cohesion: 0.05
Nodes (37): Request, Board, CancelJob, Checkout, CreateAccount, Credits, DeleteAccount, Download (+29 more)

### Community 68 - "kit/toast.rs"
Cohesion: 0.06
Nodes (33): VIRTUAL_H, VIRTUAL_W, at_most_four_visible(), CLOSE_INSET, CLOSE_SIZE, GAP, Geometry, geometry() (+25 more)

### Community 69 - "codec.rs"
Cohesion: 0.07
Nodes (49): bit_writer_reader_roundtrip(), BitReader, BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), COALESCE_BELOW, compute_diff() (+41 more)

### Community 70 - "Icon"
Cohesion: 0.04
Nodes (57): Icon, Accessibility, Back, Check, ChevronDown, ChevronRight, Clock, Close (+49 more)

### Community 71 - "ChipTone"
Cohesion: 0.07
Nodes (52): part_tone(), RowData, the_ring_keeps_its_look_on_the_wide_page_and_its_number_clears_the_stroke(), tone_color_of(), ChipTone, Accent, Danger, Info (+44 more)

### Community 72 - "lesson_scene.rs"
Cohesion: 0.08
Nodes (24): drill_result_card(), DrillText, Identity, leave_run(), leaving_a_run_clears_what_it_left_behind(), Steps, the_drill_result_names_the_passage_and_the_steps_climbed(), top_bar() (+16 more)

### Community 73 - "PlyPlayingScene"
Cohesion: 0.07
Nodes (11): HandSelection, Both, Left, Right, HandFocus, LessonPlay, track_active(), LessonRun (+3 more)

### Community 74 - "profile/data.rs"
Cohesion: 0.08
Nodes (51): AchievementView, ProfileSnapshot, Totals, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today(), a_new_player_builds_without_panicking(), a_sunday_calendar_keeps_every_day(), ach() (+43 more)

### Community 75 - "config/mod.rs"
Cohesion: 0.06
Nodes (43): config_round_trips_library_prefs(), legacy_fixed_touch_survives_first_bank_pick(), migrate_soundfont_path_to_selection(), migrate_velocity_flag(), old_config_without_known_devices_loads(), old_config_without_mic_loads(), old_config_without_sound_loads(), old_file_without_ui_fields_loads_defaults() (+35 more)

### Community 76 - "KeyboardRange"
Cohesion: 0.05
Nodes (18): Box2D, Point, Rect, Size, Key, KeyKind, Neutral, Sharp (+10 more)

### Community 77 - "output_manager/mod.rs"
Cohesion: 0.08
Nodes (39): a_sync_keeps_the_bundled_bank_failure(), BankStatus, Active, Fallback, Idle, Loading, NoBank, Notice (+31 more)

### Community 78 - "appearance.rs"
Cohesion: 0.05
Nodes (50): access_layout(), accessibility_height(), AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, app_tile_h(), BARS, BLACK_LEFTS (+42 more)

### Community 79 - "ApiErrorCode"
Cohesion: 0.05
Nodes (45): ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits, InvalidFile (+37 more)

### Community 80 - "session.rs"
Cohesion: 0.08
Nodes (39): misc(), rgb565(), ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload(), BEGIN_RESEND (+31 more)

### Community 81 - "challenges.rs"
Cohesion: 0.09
Nodes (52): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+44 more)

### Community 82 - "PlyWaterfallRenderer"
Cohesion: 0.07
Nodes (14): test_waterfall_renderer_creation(), test_waterfall_renderer_notes_empty(), hidden_tracks_are_not_drawn(), note(), NoteVisual, PlyWaterfallRenderer, RenderConfig, Rgb255 (+6 more)

### Community 83 - "config/model.rs"
Cohesion: 0.06
Nodes (35): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_animation_offset(), default_animation_speed() (+27 more)

### Community 84 - "course/data.rs"
Cohesion: 0.10
Nodes (44): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+36 more)

### Community 85 - "FrameInput"
Cohesion: 0.12
Nodes (49): a_link_of_two_lines_is_one_hit_area(), area(), at_wheel(), home_in_text_field_inside_scroll_area_keeps_offset(), page_down_under_modal_does_not_scroll(), page_keys_scroll_when_no_child_claims_them(), scroll_area(), scroll_clamps_to_content() (+41 more)

### Community 86 - "studio.rs"
Cohesion: 0.04
Nodes (43): ALL, ALL_STYLES, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL (+35 more)

### Community 87 - "bank.rs"
Cohesion: 0.09
Nodes (32): BankEntry, BankFormat, Sf2, Sf3, corrupt_chunk_sizes_are_capped_at_file_length(), entry_for(), format_of(), import_bank() (+24 more)

### Community 88 - "recorder.rs"
Cohesion: 0.08
Nodes (33): hand_for(), two_part_map(), MidiNote, MidiTrack, NoteList, TrackChannelConfig, DOUBLED_NOTE_SECS, expected_notes() (+25 more)

### Community 89 - "synth_backend.rs"
Cohesion: 0.09
Nodes (24): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), SAMPLES_SIZE (+16 more)

### Community 90 - "SettingsInteraction"
Cohesion: 0.04
Nodes (44): SettingsInteraction, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice, DeleteAccount (+36 more)

### Community 91 - "infer.rs"
Cohesion: 0.08
Nodes (24): TranscribedNote, Args, print_help(), decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), deframe(), enframe() (+16 more)

### Community 92 - "ItemKind"
Cohesion: 0.08
Nodes (35): ItemKind, Course, Song, account_key(), credits(), credits_grant(), kind_str(), open_db() (+27 more)

### Community 93 - "OutputManager"
Cohesion: 0.07
Nodes (7): clear_output(), MidiBackend, OutputConnection, DummyOutput, Midi, Synth, OutputManager

### Community 94 - "gallery.rs"
Cohesion: 0.11
Nodes (44): paint_scroll_chrome(), badge_label(), chart_section(), chips_section(), controls_row(), cover_cards_section(), dialogs_section(), draw_gallery() (+36 more)

### Community 95 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 96 - "community/scores.rs"
Cohesion: 0.07
Nodes (38): every_branch(), is_learn(), NotRanked, Disturbed, FreePlay, LearnMode, Lesson, NoHits (+30 more)

### Community 97 - "lesson_data.rs"
Cohesion: 0.12
Nodes (40): Rung, a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best() (+32 more)

### Community 98 - "learn/data.rs"
Cohesion: 0.10
Nodes (43): PracticePart, New, Review, WarmUp, CalendarDay, a_brand_new_player_gets_the_first_lesson(), a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state(), a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan() (+35 more)

### Community 99 - "panels.rs"
Cohesion: 0.08
Nodes (39): with_opacity(), Hud, HudView, action_for_click(), action_for_control(), CARD_PAD, CARD_ROW_GAP, click() (+31 more)

### Community 100 - "piano_keyboard.rs"
Cohesion: 0.06
Nodes (16): KeyboardTheme, NoteColor, OctaveTheme, PianoTheme, ThemeName, Classic, Modern, Neon (+8 more)

### Community 101 - "mic_calibration/view.rs"
Cohesion: 0.09
Nodes (39): draw_wrapped(), centred(), a_result_buttons_retry_and_accept(), BEAT, BEAT_GAP, beat_gap(), BODY_W, button_row() (+31 more)

### Community 102 - "ClientError"
Cohesion: 0.06
Nodes (34): ClientError, Unreachable, Op, Account, Download, Feed, Following, Info (+26 more)

### Community 103 - "play.rs"
Cohesion: 0.07
Nodes (14): build_schedule(), connect_midi_out(), main(), pulse_to_duration(), InitError, MidiInputConnection, MidiInputManager, MidiInputPort (+6 more)

### Community 104 - "DeviceId"
Cohesion: 0.10
Nodes (22): DeviceManager<B>, id(), DeviceEvent, Connected, Disconnected, Midi, SysEx, DeviceId (+14 more)

### Community 105 - "backend.rs"
Cohesion: 0.09
Nodes (18): MidirBackend, MidirHandle, MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair() (+10 more)

### Community 106 - "DeviceSettings"
Cohesion: 0.09
Nodes (36): classify_lumi_case_insensitive(), default_settings_rules(), legacy_input_matches_normalised(), Capabilities, classify(), default_settings(), DeviceInfo, DeviceKind (+28 more)

### Community 107 - "capture.rs"
Cohesion: 0.08
Nodes (11): FakeCapture, AudioCapture, AudioSink, AudioTap, cpal_capture_fails_gracefully_without_device(), CpalCapture, mic_tap_never_blocks(), open_stream() (+3 more)

### Community 108 - "duration"
Cohesion: 0.07
Nodes (4): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback

### Community 109 - "content_rect"
Cohesion: 0.07
Nodes (27): virtual_size(), board_mode(), board_mode_selection(), BoardMode, Local, Ranked, SignedOut, Overflow (+19 more)

### Community 110 - "KeyCode"
Cohesion: 0.06
Nodes (41): KeyCode, Backspace, Delete, Down, End, Enter, Escape, F3 (+33 more)

### Community 111 - "routes/players.rs"
Cohesion: 0.10
Nodes (30): Account, FeedItem, ServerInfo, account_by_key(), account_by_nickname(), ACCOUNT_COLS, account_row(), AccountRow (+22 more)

### Community 112 - "progress/store.rs"
Cohesion: 0.12
Nodes (36): add_xp_event(), clear_resume(), clear_resume_for(), clearing_for_a_song_keeps_the_record_of_another_song(), count_xp_events(), DayRow, decode_kind(), delete_weak_tag() (+28 more)

### Community 113 - "LessonProgress"
Cohesion: 0.12
Nodes (30): course(), is_unlocked(), lesson(), LessonProgress, migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews(), skipping_marks_the_lesson_and_keeps_its_record() (+22 more)

### Community 114 - "analysis.rs"
Cohesion: 0.10
Nodes (37): bars(), coach_text(), coach_text_examples(), Count, course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE (+29 more)

### Community 115 - "doc.rs"
Cohesion: 0.10
Nodes (29): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+21 more)

### Community 116 - "props"
Cohesion: 0.12
Nodes (39): RecordingRowView, TakeView, CountIn, Recording, a_running_take_locks_the_landing_links_and_modes(), a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe(), an_unusable_input_cannot_be_chosen(), chip_stacked() (+31 more)

### Community 117 - "community/data.rs"
Cohesion: 0.10
Nodes (38): BestSong, PlayerProfile, best(), BestRowView, days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), feed_lines_and_meta() (+30 more)

### Community 118 - "segmented.rs"
Cohesion: 0.12
Nodes (35): claim_drag(), a_choice_that_may_be_unset_reports_every_pick(), centred_top(), DISABLED_ALPHA, FIT_PAD, fit_pad(), FIT_PAD_COMPACT, fit_weights() (+27 more)

### Community 119 - "share.rs"
Cohesion: 0.11
Nodes (29): ShareMeta, course_share_rewrites_song_files(), course_share_uploads_songs_first_and_tolerates_already_shared(), course_with_song_file(), course_without_song_files_is_shared_as_written(), CourseShare, default_meta(), file_stem() (+21 more)

### Community 120 - "tests/credits.rs"
Cohesion: 0.16
Nodes (27): CheckoutCreated, CustomData, MockPayments, Payments, adjustment(), adjustment_total(), admin_grant(), bal() (+19 more)

### Community 121 - "community/tests.rs"
Cohesion: 0.12
Nodes (26): duplicate(), forget_at(), key_path(), key_path_in(), keystore_round_trip(), load(), load_at(), save_at() (+18 more)

### Community 122 - ".new"
Cohesion: 0.15
Nodes (37): a_locked_node_is_not_clickable(), a_mic_only_chord_lesson_says_play_anyway_with_the_warning(), a_perfect_course_has_nothing_to_polish(), an_empty_course_says_so(), both_hands_show_every_rung_and_count_them_all(), click(), clicking_a_done_node_shows_play_again(), collapsed_rows_open_on_click() (+29 more)

### Community 123 - "create/data.rs"
Cohesion: 0.09
Nodes (33): a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline(), entry() (+25 more)

### Community 124 - "text_input.rs"
Cohesion: 0.12
Nodes (28): CommunityUi, claim_keys(), is_focused(), a_screen_can_tell_that_a_text_field_has_the_keyboard(), BLINK_S, caret_on(), CARET_W, clear_button_empties_search() (+20 more)

### Community 125 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 126 - "pathbuf"
Cohesion: 0.07
Nodes (29): MAX_TEXT, DatabaseError, InitializationFailed, PathNotSet, SongNotFound, Sqlite, default_db_path(), init_song_library() (+21 more)

### Community 127 - "mic_filter.rs"
Cohesion: 0.12
Nodes (28): all_notes_off_and_clear_release_guard(), cc(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay(), guard_tail_secs() (+20 more)

### Community 128 - "src/course/mod.rs"
Cohesion: 0.10
Nodes (22): downloaded_course_ids_do_not_clash(), drill_lesson(), drill_lesson_bar_range_and_hand(), lesson_song(), n(), render_bpm_120_halves_times(), render_roundtrip(), sample() (+14 more)

### Community 129 - "ladder.rs"
Cohesion: 0.12
Nodes (23): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+15 more)

### Community 130 - "bar_layout"
Cohesion: 0.08
Nodes (34): sort_width(), grid_w(), Catalog, filter_bar_level(), Level, .ALL, L0, L1 (+26 more)

### Community 131 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 132 - "advice.rs"
Cohesion: 0.14
Nodes (21): Advice, PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice(), song_sections() (+13 more)

### Community 133 - "media.rs"
Cohesion: 0.10
Nodes (29): draw_rounded_rectangle_corners(), draw(), draw_accessibility(), flip(), motion_row(), paint_app_preview(), paint_piano_preview(), rgb() (+21 more)

### Community 134 - "CoursePage"
Cohesion: 0.13
Nodes (22): CoursePage, Finish, UiState, a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None (+14 more)

### Community 135 - "free_play/view.rs"
Cohesion: 0.09
Nodes (29): SoundLabel, a_press_outside_the_open_popover_closes_it(), controls(), DIVIDER_GAP, draw(), draw_popover(), free_play_layout(), free_play_layout_holds_at_every_width() (+21 more)

### Community 136 - "sound/loader.rs"
Cohesion: 0.13
Nodes (21): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank_checked(), LoadedBank (+13 more)

### Community 137 - "Rect"
Cohesion: 0.20
Nodes (33): at_1440_the_link_drops_under_the_button_when_the_row_is_full(), busy(), button_w(), cancel_button(), cost_card(), every_primary_action_reports_its_click(), failed(), failed_other_rect() (+25 more)

### Community 138 - "LumiSession"
Cohesion: 0.12
Nodes (12): LumiSession, Packet, SessionState, Challenging, Ended, Failed, Handshaking, Idle (+4 more)

### Community 139 - "list.rs"
Cohesion: 0.07
Nodes (24): Sort, New, Popular, answer_for_the_other_tab_is_dropped(), item(), ListAction, Download, Next (+16 more)

### Community 140 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (22): add_entry(), ADMIN, apply_adjustment(), balance(), CHARGEBACK, checkout_of(), credit_purchase(), FREE (+14 more)

### Community 141 - "router.rs"
Cohesion: 0.14
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 142 - "reset_settings_keeps_folders_devices_and_flags"
Cohesion: 0.13
Nodes (14): a_config_with_a_path_saves_there(), folders_roundtrip_through_file(), Model, old_file_without_new_fields_keeps_folders(), parallel_saves_never_leave_a_corrupt_file(), reset_keeps_saving_to_the_same_file(), reset_settings_keeps_folders_devices_and_flags(), ron_options() (+6 more)

### Community 143 - "SynthConfig"
Cohesion: 0.13
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 144 - "RunRecord"
Cohesion: 0.11
Nodes (24): disturbed_runs_are_not_timed(), run_timed(), RunRecord, ACTIVE_WINDOW_SECS, ActivityTracker, Feature, Freeplay, ImportedBank (+16 more)

### Community 145 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 146 - "record.rs"
Cohesion: 0.09
Nodes (21): MicStatus, Off, Running, Starting, Unavailable, bar_beat_and_clock(), CLICK_CHANNEL, CLICK_LEN (+13 more)

### Community 147 - ".new"
Cohesion: 0.09
Nodes (15): base_dir(), ranking_on(), scan_directories(), disabled_library_path(), disabled_library_path_in(), FpsTicker, InputHandler, the_disabled_library_path_is_the_fixed_one_outside_tests() (+7 more)

### Community 148 - "OutputDescriptor"
Cohesion: 0.08
Nodes (8): ActiveNote, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo, OutputDescriptor, DummyOutput, MidiOut, Synth

### Community 149 - "overlays.rs"
Cohesion: 0.09
Nodes (27): countdown_counts_3_2_1(), countdown_digit(), a_lesson_pause_card_shows_the_lesson_label(), BTN_GAP, BTN_H, CARD_PAD, CARD_W, CHIP_DOT (+19 more)

### Community 150 - "achievements.rs"
Cohesion: 0.11
Nodes (23): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+15 more)

### Community 151 - "community-server/src/main.rs"
Cohesion: 0.08
Nodes (25): Admin, Ban, Credits, CreditsGrant, Hide, Reports, Scores, ScoresRemove (+17 more)

### Community 152 - "folders.rs"
Cohesion: 0.14
Nodes (25): scan_caption(), scan_fraction(), songs_title(), the_scan_texts_count_songs_and_files(), add_button(), BAR_H, built_in_row(), BUILT_IN_TAG (+17 more)

### Community 153 - "SimDevice"
Cohesion: 0.12
Nodes (17): checksum(), PROGRAM, apply_data_change(), parse_host(), payload_of(), Rx, Begin, Challenge (+9 more)

### Community 154 - "factory.rs"
Cohesion: 0.11
Nodes (28): frame(), BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode, Night (+20 more)

### Community 155 - "playing/mod.rs"
Cohesion: 0.15
Nodes (26): a_hit_on_time_scores_and_builds_the_streak(), a_wrong_key_scores_nothing_and_leaves_the_streak(), first_note(), first_unhit_match(), flash_alpha(), hands_label(), hud_view_reflects_the_scene(), lessons_lock_the_hud() (+18 more)

### Community 156 - "PlyFreeplayScene"
Cohesion: 0.09
Nodes (15): Action, Close, CloseVolume, NextSound, PreviousSound, SetGain, ToggleVolume, DEFAULT_BANK (+7 more)

### Community 157 - "popovers.rs"
Cohesion: 0.11
Nodes (26): GAIN_MAX, FALL_DEFAULT, fall_from_unit(), FALL_MAX, FALL_MIN, fall_speed_slider_round_trips_in_steps(), FALL_STEP, GAP (+18 more)

### Community 158 - "midi-file/src/lib.rs"
Cohesion: 0.13
Nodes (18): MidiFile, parse_time_signatures(), time_signatures_parsed(), TimeSignatureEvent, a_track_name_that_is_not_utf8_is_read_lossily(), fixture(), general_midi_names(), gm_program_name() (+10 more)

### Community 159 - "build_run"
Cohesion: 0.16
Nodes (16): build_run(), build_run_matches_presses(), drill_runs_have_their_own_history(), learn_mode_run_not_timed(), prune_keeps_20(), recent_run_stars_count_the_longest_streak_like_the_score_screen(), recorder_hits_and_misses(), repo_with_songs() (+8 more)

### Community 160 - "timeline.rs"
Cohesion: 0.14
Nodes (21): LoopHandle, End, Start, Drag, Handle, Seek, enabled(), END_SLACK (+13 more)

### Community 161 - "midi.rs"
Cohesion: 0.12
Nodes (21): as_strs(), SLIDER_W, SliderOut, TOGGLE_W, VALUE_GAP, VALUE_W, RANGE_PRESETS, base_row() (+13 more)

### Community 162 - "theme.rs"
Cohesion: 0.15
Nodes (24): ACTIVE, env_wins(), following_uses_the_system_theme(), following_without_a_system_theme_keeps_the_chosen_one(), frame_prefs(), FramePrefs, high_contrast_ignores_the_system(), light_needs_no_flag() (+16 more)

### Community 163 - "Scope"
Cohesion: 0.16
Nodes (16): Board, BoardEntry, Scope, All, Following, board(), EMPTY_TEXT, entry() (+8 more)

### Community 164 - "super"
Cohesion: 0.10
Nodes (17): color_from_rgba(), opacity(), YELLOW, every_settings_icon_draws_at_every_size(), back_slides_in_from_the_left(), Direction, Back, Forward (+9 more)

### Community 165 - "SaveForm"
Cohesion: 0.14
Nodes (23): FormAction, Cancel, None, Replace, Save, SaveAsNew, SaveForm, a_long_title_and_artist_fit_the_save_dialog() (+15 more)

### Community 166 - "PlayersState"
Cohesion: 0.12
Nodes (17): PlayerSummary, a_failed_load_keeps_the_page_open_with_the_message(), a_profile_answer_is_used_only_while_it_is_the_one_loading(), player(), players_follow_toggle_updates_row(), PlayersAction, CloseProfile, Follow (+9 more)

### Community 167 - "track.rs"
Cohesion: 0.15
Nodes (9): pulse_to_duration(), TempoEvent, TempoTrack, build(), EventsBuilder, MidiEvent, NoteInfo, ProgramEvent (+1 more)

### Community 168 - ".from_model_default"
Cohesion: 0.10
Nodes (13): config_round_trips_ui_theme(), known_devices_roundtrip(), lumi_settings_are_clamped(), lumi_settings_default_when_missing(), lumi_settings_roundtrip(), mic_settings_roundtrip(), sound_defaults(), tone_clamps() (+5 more)

### Community 169 - "mic_calibration/data.rs"
Cohesion: 0.13
Nodes (25): a_finished_calibration_is_its_result(), a_result_offers_accept_only_when_calibrated(), a_running_calibration_follows_its_phase(), actions(), ActionSpec, an_opening_microphone_shows_starting_until_it_runs(), an_unavailable_microphone_shows_its_reason(), cal_step() (+17 more)

### Community 170 - "play_hud/mod.rs"
Cohesion: 0.10
Nodes (24): Modal, None, Pause, Settings, Volume, action_for_shortcut(), HudAction, AllSettings (+16 more)

### Community 171 - "src/bars.rs"
Cohesion: 0.15
Nodes (13): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+5 more)

### Community 172 - "learn/mod.rs"
Cohesion: 0.15
Nodes (18): LessonKey, TodayState, Done, FirstLesson, a_session_starts_its_first_step_and_queues_the_rest(), is_start(), key(), LearnScene (+10 more)

### Community 173 - "src/create/transcribe.rs"
Cohesion: 0.13
Nodes (24): audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), IMPORT_BPM, max_samples(), MAX_SECS (+16 more)

### Community 174 - "tests/scores.rs"
Cohesion: 0.23
Nodes (20): ScoreAck, ScoreSubmit, check_plausible(), max_score(), max_score_is_400_per_note(), ok(), plausibility_rules(), ack() (+12 more)

### Community 175 - "f"
Cohesion: 0.18
Nodes (20): f(), clamp_speed(), notes_to_real_time(), song_time_scales_to_real_time(), brightness_scales(), dim_then_full_then_off(), flash_overrides(), inp() (+12 more)

### Community 176 - "SortPreference"
Cohesion: 0.09
Nodes (15): FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc, LastPlayedAsc (+7 more)

### Community 177 - "mic_calibration.rs"
Cohesion: 0.12
Nodes (23): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, clicks(), IGNORED_CLICKS, is_calibration_onset(), latency_from_onsets() (+15 more)

### Community 178 - "LibrarySort"
Cohesion: 0.09
Nodes (19): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+11 more)

### Community 179 - "first_run/mod.rs"
Cohesion: 0.14
Nodes (12): escape_closes_the_output_menu_before_going_back(), escape_goes_back_except_on_welcome(), fixture_folders(), fixture_outputs(), is_note_press(), OUTPUT_REFRESH, rows(), run() (+4 more)

### Community 180 - "playing/snapshots.rs"
Cohesion: 0.13
Nodes (18): lesson_play(), phrase_song(), pose(), render_shot(), scene_for(), Shot, shots(), State (+10 more)

### Community 181 - "results.rs"
Cohesion: 0.14
Nodes (19): split_title_composer(), split_title_composer_cases(), MidiFileParser, MidiParser, ParseError, InvalidMidi, IoError, MidiError (+11 more)

### Community 182 - "resources.rs"
Cohesion: 0.16
Nodes (16): Point, Rect, Size, bundled_resource_path(), default_sf2(), dev_bank_is_found_above_the_executable(), dev_bank_is_none_when_nothing_exists(), dev_bank_prefers_the_working_folder() (+8 more)

### Community 183 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 184 - "run_summary.rs"
Cohesion: 0.15
Nodes (17): NoteOutcome, Hit, Miss, NoteRecord, timing_histogram(), timing_histogram_bins(), mmss(), no_hits_means_no_offset() (+9 more)

### Community 185 - "nav.rs"
Cohesion: 0.21
Nodes (11): back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), History, history_is_bounded(), History<P>, P, Page (+3 more)

### Community 186 - "OxiEngine"
Cohesion: 0.23
Nodes (3): OxiEngine, Presets, BankPayload

### Community 187 - "scanner.rs"
Cohesion: 0.21
Nodes (12): corrupt_midi_is_skipped(), index_adds_midi_files(), missing_dir_is_ignored(), ProgressCallback, repo(), rescan_does_not_duplicate(), scan_stores_composer_and_cover(), ScanSummary (+4 more)

### Community 188 - "progress/streak.rs"
Cohesion: 0.16
Nodes (20): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), day_counts_rules(), days(), freeze_day_does_not_advance_counter(), longest_kept_after_reset() (+12 more)

### Community 189 - "MidiInputManager"
Cohesion: 0.15
Nodes (4): MIC_ID, mic_settings_from(), MidiInputManager, PRESSURE_HISTORY_LEN

### Community 190 - "steps"
Cohesion: 0.13
Nodes (21): env, runs-on, steps, runs-on, steps, runs-on, steps, MACOSX_DEPLOYMENT_TARGET (+13 more)

### Community 191 - "xp.rs"
Cohesion: 0.23
Nodes (21): counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key(), lesson_xp() (+13 more)

### Community 192 - "drawn_at_scale"
Cohesion: 0.29
Nodes (20): course_text_stays_inside_its_boxes_at_every_text_size(), the_page_text_stays_inside_its_cards_at_every_text_size(), first_run_text_stays_clear_at_every_text_size(), drawn(), texts_stay_inside_their_panels_at_every_text_scale(), home_text_stays_inside_its_boxes_at_every_text_size(), learn_text_stays_inside_its_boxes_at_every_text_size(), library_text_is_whole_and_apart_at_every_text_size() (+12 more)

### Community 193 - "mic_calibration/mod.rs"
Cohesion: 0.14
Nodes (6): CLICK_NOTE, now_secs(), page_sounds_are_registered_with_the_mic_guard(), clicks_are_audible_unless_the_output_is_none(), clicks_audible(), MicCalibrationScene

### Community 194 - "courses/mod.rs"
Cohesion: 0.18
Nodes (16): hit_window_song_secs(), recorded_window_matches_live_window_at_speed(), body(), chord_warning(), chord_warning_only_mic_only(), hit_window_constant_in_real_time(), HIT_WINDOW_SECS, lesson() (+8 more)

### Community 195 - "TranscribeState"
Cohesion: 0.15
Nodes (12): failure_text(), job_answer_is_taken_whatever_the_page_shows(), transcribe_state_transitions(), TranscribeState, Done, Idle, Preparing, Queued (+4 more)

### Community 196 - "form.rs"
Cohesion: 0.24
Nodes (19): modal_body_w(), a_non_dismissable_modal_still_claims_escape(), escape_dismisses_only_when_dismissable(), form_modal(), form_modal_body(), form_modal_rect(), FORM_PAD, FormModal (+11 more)

### Community 197 - "sound/engine.rs"
Cohesion: 0.15
Nodes (20): ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL, PreviewEvent (+12 more)

### Community 198 - "HostMessage"
Cohesion: 0.12
Nodes (16): dc(), DeviceCommand, BeginApiMode, EndApiMode, Ping, RequestTopology, HostMessage, ConfigRequest (+8 more)

### Community 199 - "tags.rs"
Cohesion: 0.24
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 200 - "frame_stats.rs"
Cohesion: 0.17
Nodes (13): Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval(), Summary (+5 more)

### Community 201 - "background_scan.rs"
Cohesion: 0.16
Nodes (9): background_scan_reports_count(), BackgroundScan, EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), Shared, should_emit(), Throttled (+1 more)

### Community 202 - "draw"
Cohesion: 0.19
Nodes (17): RecordSettings, banner(), banner_buttons(), click_with(), CreateUi, Discard, Confirmed, Kept (+9 more)

### Community 203 - "Step"
Cohesion: 0.13
Nodes (12): FirstRun, next_and_back_stop_at_the_ends(), Outcome, Finished, skip_all_finishes_from_any_step(), Step, .ALL, Done (+4 more)

### Community 204 - "hud_layout"
Cohesion: 0.24
Nodes (10): controls(), hud_layout(), hud_layout_grows_with_text_scale(), hud_layout_holds_at_every_text_scale_and_width(), hud_layout_holds_at_every_width(), HudLayout, layout_controls_are_big_enough_and_inside(), layout_controls_do_not_overlap() (+2 more)

### Community 205 - "octave.rs"
Cohesion: 0.22
Nodes (12): BASE_NOTE, ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s() (+4 more)

### Community 206 - "Rect"
Cohesion: 0.25
Nodes (16): Cols, cols_of(), empty_recordings(), empty_rect(), first_take_rect(), Landing, library_link_rect(), mid() (+8 more)

### Community 207 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 209 - "toasts.rs"
Cohesion: 0.20
Nodes (11): celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS, toast_text() (+3 more)

### Community 210 - "kit_gallery.rs"
Cohesion: 0.13
Nodes (11): KitGalleryScene, next_theme(), theme_cycles_dark_light_high_contrast(), GalleryPage, .ALL, Controls, Display, Media (+3 more)

### Community 211 - "SortPreference"
Cohesion: 0.12
Nodes (16): SortPreference, BestScoreDesc, CreatedDesc, DifficultyAsc, DifficultyDesc, DurationAsc, GenreAsc, GenreDesc (+8 more)

### Community 212 - ".push"
Cohesion: 0.26
Nodes (9): DataChange, FewWithLast, FewWithValue, ManyWithValue, Sequence, SkipFew, SkipMany, encode_limited() (+1 more)

### Community 213 - "text_scale"
Cohesion: 0.13
Nodes (14): default_text_scale_leaves_specs_unchanged(), Family, Inter, Sora, set_text_scale(), text_scale(), text_scale_130_scales_size_and_line_height(), text_scale_is_restored_after_a_panic() (+6 more)

### Community 214 - "tone.rs"
Cohesion: 0.22
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 215 - "CardModel"
Cohesion: 0.13
Nodes (15): CardModel, Between, Drill, Instruction, Offers, Result, DrillResultCard, Action (+7 more)

### Community 216 - ".render"
Cohesion: 0.21
Nodes (11): mouse_position(), set_default_camera(), begin_frame(), clear_letterbox(), fills(), KINDS, screen_to_virtual(), setup_camera() (+3 more)

### Community 217 - "server_url"
Cohesion: 0.21
Nodes (10): built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve(), server_url() (+2 more)

### Community 218 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 219 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 220 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 221 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 223 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 224 - "Offer"
Cohesion: 0.17
Nodes (12): Offer, KeepTrying, LearnMode, OneHand, SlowDown, Glyph, Again, LearnMode (+4 more)

### Community 225 - "StarRating"
Cohesion: 0.17
Nodes (7): StarRating, .FIVE, .FOUR, .ONE, .THREE, .TWO, .ZERO

### Community 226 - "HudFade"
Cohesion: 0.25
Nodes (6): fade_stays_at_floor_without_pointer_motion(), fade_waits_then_dims_then_wakes(), HudFade, label_fades_out_and_streak_pulse_settles(), reduce_motion_keeps_the_fade_and_drops_the_movement(), streak_pulse()

### Community 228 - "neothesia"
Cohesion: 0.35
Nodes (11): community-proto, community-server, course-model, devices, lumi, midi-file, midi-io, neothesia (+3 more)

### Community 229 - "landing_layout"
Cohesion: 0.20
Nodes (10): balance_w(), head_block(), header_h(), landing_layout(), link_beside(), max_rows(), record_need(), recordings_body_h() (+2 more)

### Community 230 - "State"
Cohesion: 0.22
Nodes (6): a_click_note_ends_after_its_length(), ClickEvents, losing_the_microphone_stops_the_run_and_releases_the_click(), only_a_microphone_c4_counts_as_an_onset(), start_and_retry_begin_a_fresh_calibration_from_quiet(), State

### Community 232 - "Leave"
Cohesion: 0.22
Nodes (6): Leave, Back, Course, Home, Learn, Song

### Community 233 - "pointer.rs"
Cohesion: 0.50
Nodes (7): interact(), interact_click_needs_press_inside_and_enabled(), Interaction, Pointer, ptr(), visual(), visual_follows_the_interaction()

### Community 234 - "CalibrationResult"
Cohesion: 0.29
Nodes (6): CalibrationResult, NoNotes, Ok, TooInconsistent, ok(), write_mic_pngs()

### Community 235 - "WeekCell"
Cohesion: 0.29
Nodes (7): WeekCell, Future, Missed, Played, TodayDone, TodayOpen, week_note()

### Community 236 - "AchFilter"
Cohesion: 0.33
Nodes (5): AchFilter, All, .LABELS, Locked, Unlocked

### Community 237 - "ThemePreset"
Cohesion: 0.33
Nodes (6): ALL_THEMES, CLASSIC_LIGHT, DARK_PRO, HIGH_CONTRAST, SONIC_OBSIDIAN, ThemePreset

### Community 239 - "Action"
Cohesion: 0.33
Nodes (6): Action, Accept, Cancel, OpenMidiSettings, Retry, Start

### Community 240 - "FactKind"
Cohesion: 0.40
Nodes (5): Fact, FactKind, Goal, Speed, fact_icon()

### Community 241 - "PillKind"
Cohesion: 0.40
Nodes (5): PillKind, Flame, Muted, Plain, PillModel

### Community 242 - "Cell"
Cohesion: 0.50
Nodes (4): Cell, Current, Done, Rest

## Knowledge Gaps
- **1000 isolated node(s):** `BuiltIn`, `Community`, `Yours`, `Large`, `Medium` (+995 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3108 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `settings/data.rs`, `score/data.rs`, `community.rs`, `song_details/data.rs`, `app.rs`, `library/view.rs`, `gfx/input.rs`, `reset`, `progress/engine.rs`, `home/data.rs`, `driver.rs`, `gfx/mod.rs`, `NeothesiaEvent`, `logic.rs`, `library/mod.rs`, `TranscribePanel`, `PianoKeyboardRenderer`, `Response`, `PlyScene`, `scene/community/mod.rs`, `Config`, `images.rs`, `text.rs`, `Request`, `kit/toast.rs`, `lesson_scene.rs`, `PlyPlayingScene`, `bank.rs`, `recorder.rs`, `OutputManager`, `DeviceSettings`, `content_rect`, `progress/store.rs`, `advice.rs`, `CoursePage`, `RunRecord`, `.new`, `playing/mod.rs`, `PlyFreeplayScene`, `learn/mod.rs`, `first_run/mod.rs`, `run_summary.rs`, `MidiInputManager`, `mic_calibration/mod.rs`, `background_scan.rs`, `toasts.rs`, `kit_gallery.rs`, `server_url`, `Leave`?**
  _High betweenness centrality (0.051) - this node is a cross-community bridge._
- **Are the 320 inferred relationships involving `theme()` (e.g. with `best_card()` and `best_row()`) actually correct?**
  _`theme()` has 320 INFERRED edges - model-reasoned connections that need verification._
- **What connects `BuiltIn`, `Community`, `Yours` to the rest of the system?**
  _1000 weakly-connected nodes found - possible missing edges._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.04432156172761929 - nodes in this community are weakly interconnected._
- **Why does `c()` connect `theme` to `learn/view.rs`, `devices.rs`, `settings/view.rs`, `text_width`, `piano_sound.rs`, `community/view.rs`, `overlay.rs`, `course/view.rs`, `lesson_view.rs`, `profile/view.rs`, `display.rs`, `community.rs`, `song_details/data.rs`, `library/view.rs`, `reset`, `Color`, `Values`, `sidebar.rs`, `transcribe_view.rs`, `create/view.rs`, `piano_roll.rs`, `home/view.rs`, `song_details/view.rs`, `PianoKeyboardRenderer`, `WidgetId`, `editor.rs`, `containers.rs`, `key_test.rs`, `button_width`, `images.rs`, `kit/toast.rs`, `ChipTone`, `appearance.rs`, `FrameInput`, `gallery.rs`, `learn/data.rs`, `panels.rs`, `mic_calibration/view.rs`, `props`, `segmented.rs`, `text_input.rs`, `media.rs`, `free_play/view.rs`, `Rect`, `LumiSession`, `overlays.rs`, `folders.rs`, `popovers.rs`, `timeline.rs`, `midi.rs`, `theme.rs`, `super`, `form.rs`, `draw`, `Rect`, `.render`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **Are the 319 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 319 INFERRED edges - model-reasoned connections that need verification._
- **Should `learn/view.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.030886196246139225 - nodes in this community are weakly interconnected._