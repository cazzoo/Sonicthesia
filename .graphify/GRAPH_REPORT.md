# Graph Report - Sonicthesia  (2026-12-22)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 11304 nodes · 36282 edges · 262 communities (243 shown, 19 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 5426 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `84cea180`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- theme
- AppState
- settings/view.rs
- text_width
- draw_styled
- community/view.rs
- song_details/view.rs
- overlay.rs
- song_details/data.rs
- Icon
- transcribe_view.rs
- Context
- piano_sound.rs
- playing/mod.rs
- score/data.rs
- settings/data.rs
- library/view.rs
- profile/view.rs
- devices.rs
- display.rs
- reset
- lesson_view.rs
- scene/create/mod.rs
- test_app
- Values
- DeviceId
- design/mod.rs
- PianoKeyboardRenderer
- app.rs
- gfx/input.rs
- interact.rs
- gfx/mod.rs
- library/data.rs
- Response
- home/view.rs
- piano_roll.rs
- generate.rs
- sidebar.rs
- course/view.rs
- database.rs
- codec.rs
- .new
- scene/community/mod.rs
- create/view.rs
- images.rs
- driver.rs
- progress/engine.rs
- lumi_probe.rs
- Config
- home/data.rs
- logic.rs
- flatpak-cargo-generator.py
- share.rs
- Request
- Result
- manager.rs
- ItemKind
- library/mod.rs
- config/model.rs
- editor.rs
- learn/view.rs
- community.rs
- first_run/view.rs
- FrameInput
- appearance.rs
- key_test.rs
- text.rs
- profile/data.rs
- PlyWaterfallRenderer
- containers.rs
- WidgetId
- mic_calibration/view.rs
- CommunityScene
- NeothesiaEvent
- lesson_data.rs
- bank.rs
- download.rs
- KeyboardRange
- kit/toast.rs
- create/store.rs
- session.rs
- output_manager/mod.rs
- src/course/mod.rs
- ChipTone
- OutputManager
- challenges.rs
- synth_backend.rs
- lesson_scene.rs
- props
- midi.rs
- studio.rs
- src/admin.rs
- SettingsInteraction
- config/mod.rs
- Identity
- Metre
- segmented.rs
- TestApp
- PlyFreeplayScene
- draw_icon
- backend.rs
- detector.rs
- learn/data.rs
- doc.rs
- free_play/view.rs
- panels.rs
- community/scores.rs
- community/data.rs
- progress/store.rs
- course/data.rs
- capture.rs
- LessonProgress
- EffectsManager
- steps.rs
- path
- tests/credits.rs
- .new
- TranscribePanel
- play_hud/mod.rs
- with
- analysis.rs
- mic_filter.rs
- infer.rs
- recorder.rs
- steps
- sound/loader.rs
- advice.rs
- events.rs
- routes/items.rs
- LumiSession
- Rect
- ApiErrorCode
- community-server/src/credits.rs
- router.rs
- SynthConfig
- SortPreference
- .new
- OutputDescriptor
- save_dialog
- media.rs
- overlays.rs
- theme.rs
- midi-io/src/lib.rs
- midi-file/src/lib.rs
- SimDevice
- popovers.rs
- factory.rs
- create/data.rs
- mic_calibration/data.rs
- props
- timeline.rs
- PlayersState
- DeviceEvent
- Scope
- track.rs
- RunRecord
- src/bars.rs
- take.rs
- CoursePage
- courses/mod.rs
- tests/scores.rs
- LearnView
- LibrarySort
- lights.rs
- scene/create/transcribe.rs
- OxiEngine
- draw
- playing/snapshots.rs
- results.rs
- achievements.rs
- first_run/mod.rs
- steps
- src/create/transcribe.rs
- nav.rs
- Rect
- resources.rs
- steps
- TranscribeState
- mic_calibration.rs
- scanner.rs
- routes/players.rs
- HostMessage
- ComputerKeyboardLayout
- TouchV1
- frame_stats.rs
- progress/streak.rs
- xp.rs
- record_parts
- sound/engine.rs
- tags.rs
- background_scan.rs
- LumiSettingsV1
- ShareForm
- hud_layout
- StarRating
- Hand
- smf.rs
- octave.rs
- run_summary.rs
- scene/course/mod.rs
- SortPreference
- StreakTracker
- wav.rs
- PlaybackState
- toasts.rs
- transition.rs
- text_scale
- Op
- context.rs
- CardModel
- course/loader.rs
- CalStep
- SettingsUi
- scripts
- steps
- steps
- steps
- instant
- server_url
- Calibration
- CourseCardView
- LiveScoreTracker
- song.rs
- tone.rs
- TimingQuality
- play.rs
- hashmap
- Feedback
- super
- neothesia
- StreakMilestone
- task.rs
- src/audio.rs
- Leave
- plan_parts
- JobFile
- CalibrationResult
- WeekCell
- AchFilter
- live_score.rs
- ThemePreset
- is_calibration_onset
- SynthSource
- PianoTheme
- NodeState
- Glyph
- UnitState
- TxTick
- args.rs
- Cell
- JoinHandle<T>
- Discard
- instance_fonts.sh

## God Nodes (most connected - your core abstractions)
1. `theme()` - 390 edges
2. `c()` - 374 edges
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
- `write_text_scale_pngs()` --calls--> `with_text_scale()`  [INFERRED]
  neothesia/src/scene/text_scale.rs → neothesia-core/src/design/studio.rs
- `presses_with_command_ctrl_or_option_or_without_a_position_are_ignored()` --calls--> `f()`  [INFERRED]
  neothesia/src/computer_keyboard.rs → lumi/src/factory.rs
- `THEMES` --references--> `ThemeKind`  [EXTRACTED]
  neothesia/src/scene/settings/appearance.rs → neothesia-core/src/design/studio.rs
- `dev()` --references--> `DeviceId`  [INFERRED]
  neothesia/src/scene/first_run/steps.rs → devices/src/types.rs

## Import Cycles
- 1-file cycle: `neothesia/src/scene/playing/mod.rs -> neothesia/src/scene/playing/mod.rs`
- 1-file cycle: `neothesia/src/scene/song_details/view.rs -> neothesia/src/scene/song_details/view.rs`
- 1-file cycle: `neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/view.rs`
- 1-file cycle: `neothesia/src/app.rs -> neothesia/src/app.rs`
- 1-file cycle: `neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/synth_backend.rs`
- 1-file cycle: `neothesia/src/lumi_driver/lights.rs -> neothesia/src/lumi_driver/lights.rs`
- 1-file cycle: `neothesia/src/ui/kit/input.rs -> neothesia/src/ui/kit/input.rs`
- 1-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/mod.rs`
- 1-file cycle: `neothesia-core/src/design/mod.rs -> neothesia-core/src/design/mod.rs`
- 2-file cycle: `neothesia/src/scene/settings/piano_sound.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/piano_sound.rs`
- 2-file cycle: `neothesia/src/scene/create/data.rs -> neothesia/src/scene/create/transcribe.rs -> neothesia/src/scene/create/data.rs`
- 2-file cycle: `devices/src/lib.rs -> devices/src/manager.rs -> devices/src/lib.rs`
- 2-file cycle: `devices/src/backend.rs -> devices/src/lib.rs -> devices/src/backend.rs`
- 2-file cycle: `devices/src/mic/detector.rs -> devices/src/mic/mod.rs -> devices/src/mic/detector.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/panels.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/popovers.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/timeline.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/overlays.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/community/ranked.rs -> neothesia/src/community/scores.rs -> neothesia/src/community/ranked.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/view.rs -> neothesia/src/scene/community/mod.rs`

## Communities (262 total, 19 thin omitted)

### Community 0 - "theme"
Cohesion: 0.03
Nodes (212): with_opacity(), draw_circle(), draw_circle_lines(), draw_rounded_rectangle_lines(), feed_list(), header(), paint_node(), field_label() (+204 more)

### Community 1 - "AppState"
Cohesion: 0.04
Nodes (93): Account, ServerInfo, Credits, JobCreated, JobState, Done, Failed, Queued (+85 more)

### Community 2 - "settings/view.rs"
Cohesion: 0.05
Nodes (142): with_text_scale(), toggle_rect(), every_section_has_its_own_icon_and_a_description(), section_description(), SettingsSection, About, Accessibility, .ALL (+134 more)

### Community 3 - "text_width"
Cohesion: 0.04
Nodes (131): TextStyle, Body, BodyStrong, Caption, Display, H1, H2, H3 (+123 more)

### Community 4 - "draw_styled"
Cohesion: 0.05
Nodes (126): draw_rounded_rectangle(), draw_styled(), draw_styled_ellipsized(), action_rects(), best_card(), best_row(), card_note(), CardParts (+118 more)

### Community 5 - "community/view.rs"
Cohesion: 0.02
Nodes (128): a_long_feed_line_wraps_to_at_most_three_lines(), ACTIONS_GAP, BANNER_H, BEST_COL_GAP, best_columns(), BEST_HINT, BEST_ROW_GAP, BEST_ROW_H (+120 more)

### Community 6 - "song_details/view.rs"
Cohesion: 0.05
Nodes (121): a_click_on_a_sidebar_item_does_not_reach_home(), a_press_just_outside_the_content_area_never_reaches_a_widget(), escape_in_a_focused_search_clears_then_blurs_and_is_never_back(), frames(), home_widgets_do_click(), key_frame(), returning(), tab_goes_search_then_free_play_then_resume() (+113 more)

### Community 7 - "overlay.rs"
Cohesion: 0.04
Nodes (105): Restore, discard_is_the_danger_action_and_keep_editing_has_the_focus(), discard_spec(), focus(), gallery_draws_every_page_in_every_theme_with_reduce_motion(), a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas(), BODY_MAX_LINES, canvas() (+97 more)

### Community 8 - "song_details/data.rs"
Cohesion: 0.03
Nodes (95): show_song_with_loop_records_history_and_sets_a_clamped_practice_loop(), a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip(), a_selection_covers_whole_columns_and_the_loop_agrees(), an_empty_song_has_one_empty_bar(), avatar_initials_and_counts(), bar_at_x(), bar_at_x_at_the_edges() (+87 more)

### Community 9 - "Icon"
Cohesion: 0.03
Nodes (116): WHITE, action_props(), action_w(), dialog_props(), downloaded_w(), follow_props(), row_follow_props(), primary_props() (+108 more)

### Community 10 - "transcribe_view.rs"
Cohesion: 0.05
Nodes (116): Pack, TxCard, Busy, Failed, Idle, NeedAccount, NotEnough, Ready (+108 more)

### Community 11 - "Context"
Cohesion: 0.03
Nodes (36): scan_directories(), Context, virtual_size(), now_secs(), clock_now(), CourseScene, read_progress(), FirstRunScene (+28 more)

### Community 12 - "piano_sound.rs"
Cohesion: 0.04
Nodes (109): RoomV1, Dry, Hall, SmallRoom, a_bank_is_missing_loading_unreadable_or_normal(), ask_remove(), bank(), bank_message() (+101 more)

### Community 13 - "playing/mod.rs"
Cohesion: 0.04
Nodes (48): DifficultyLevel, Easy, Hard, Medium, HandSelection, Both, Left, Right (+40 more)

### Community 14 - "score/data.rs"
Cohesion: 0.04
Nodes (82): tag_phrase(), ranking_on(), a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_weak_row_reads_percent_and_main_tag(), a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), Badge (+74 more)

### Community 15 - "settings/data.rs"
Cohesion: 0.04
Nodes (74): ColourModeV1, Night, Piano, Rainbow, Single, OctaveModeV1, Auto, Manual (+66 more)

### Community 16 - "library/view.rs"
Cohesion: 0.05
Nodes (98): CardData, Catalog, Level, .ALL, L0, L1, L2, L3 (+90 more)

### Community 17 - "profile/view.rs"
Cohesion: 0.06
Nodes (100): ach_cols(), ach_shown(), ach_toggle(), PageState, run_cap(), a_run_row_reports_its_index(), a_short_filtered_list_has_no_show_all_and_a_shorter_card(), ACH_GAP (+92 more)

### Community 18 - "devices.rs"
Cohesion: 0.04
Nodes (97): slider_parts(), DeviceRowView, LumiView, MicView, BACK_GAP, CAL_GAP, CAL_LABEL_MAX_W, calibrate_button() (+89 more)

### Community 19 - "display.rs"
Cohesion: 0.03
Nodes (96): empty_h(), mic_notice_text(), note_lines(), a_notice_grows_with_its_title_and_wrapped_body_and_paints_inside_its_rect(), badge_caps_at_99_plus(), badge_text(), badge_width(), BODY_MAX_W (+88 more)

### Community 20 - "reset"
Cohesion: 0.08
Nodes (91): ThemeKind, Dark, HighContrast, Light, clips_of_a_page_slide(), esc(), escape_goes_back(), escape_goes_back_only_on_shell_scenes() (+83 more)

### Community 21 - "lesson_view.rs"
Cohesion: 0.05
Nodes (95): Fact, FactKind, Goal, Speed, InstructionCard, OffersCard, TopBar, Warning (+87 more)

### Community 22 - "scene/create/mod.rs"
Cohesion: 0.06
Nodes (44): a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_waiting_draft_after_back_still_blocks_recording(), a_waiting_draft_blocks_everything_until_chosen(), a_waiting_draft_blocks_the_take_until_it_is_resumed_or_discarded(), back_from_transcribe_returns_to_the_landing_and_a_running_job_keeps_polling(), back_returns_to_the_landing_and_keeps_edits_as_the_draft(), back_without_edits_leaves_no_draft_and_discard_drops_the_parked_edits(), Clicks (+36 more)

### Community 23 - "test_app"
Cohesion: 0.06
Nodes (66): account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days(), nickname_taken_case_insensitive(), per_key_request_rate_limited(), replayed_signature_rejected(), stale_time_is_clock_skew() (+58 more)

### Community 24 - "Values"
Cohesion: 0.05
Nodes (74): height(), HERO_GAP, hero_h(), HERO_PAD, Layout, layout(), licence_rows(), link() (+66 more)

### Community 25 - "DeviceId"
Cohesion: 0.05
Nodes (54): id(), MIC_ID, MicStatus, Off, Running, Starting, Unavailable, DeviceId (+46 more)

### Community 26 - "design/mod.rs"
Cohesion: 0.02
Nodes (86): BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING, CHIP_HEIGHT (+78 more)

### Community 27 - "PianoKeyboardRenderer"
Cohesion: 0.04
Nodes (25): Vec2, InputSource, Gamepad, Keyboard, Midi, Mouse, KeyAnimation, KeyboardTheme (+17 more)

### Community 28 - "app.rs"
Cohesion: 0.04
Nodes (44): a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), a_sliding_page_never_paints_over_the_sidebar(), apply_deep_link(), back_from_empty_history_goes_home(), back_is_noop(), back_on_home_is_a_noop_even_with_history(), back_target(), clear_resume() (+36 more)

### Community 29 - "gfx/input.rs"
Cohesion: 0.05
Nodes (58): a_key_released_and_pressed_again_inside_one_frame_restarts_its_note(), a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz() (+50 more)

### Community 30 - "interact.rs"
Cohesion: 0.06
Nodes (69): tween(), a_link_of_two_lines_is_one_hit_area(), link_lines(), play_button(), small_play_button_has_44px_hit_area(), tap_at(), clipped_out_rail_item_shows_no_tooltip(), hidden_row_under_pointer_ignores_click() (+61 more)

### Community 31 - "gfx/mod.rs"
Cohesion: 0.05
Nodes (54): update_and_render_use_the_same_virtual_mapping(), virtual_width_for_layout(), with_content_clip(), color_from_rgba(), YELLOW, mouse_position(), arc_points(), clear_background() (+46 more)

### Community 32 - "library/data.rs"
Cohesion: 0.04
Nodes (72): a_never_played_song_is_new_and_has_no_score(), an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, card_data(), card_difficulty_length_and_score(), CARD_MIN_W (+64 more)

### Community 33 - "Response"
Cohesion: 0.04
Nodes (44): fingerprint_cached_and_recomputed_on_change(), mtime_of(), path_for(), SCHEMA, song_fingerprint(), AppEvent, Downloaded, Shared (+36 more)

### Community 34 - "home/view.rs"
Cohesion: 0.06
Nodes (71): draw_shadow(), RowState, Current, Done, Todo, TodayRow, a_two_line_hero_title_keeps_the_current_step_and_every_step_that_fits(), ArtLane (+63 more)

### Community 35 - "piano_roll.rs"
Cohesion: 0.06
Nodes (40): EditDoc, Sidecar, hit(), the_roll_stage_is_dark_unless_the_app_is_high_contrast(), a_click_does_not_drag_but_a_real_drag_does(), doc_end(), Drag, Box (+32 more)

### Community 36 - "generate.rs"
Cohesion: 0.06
Nodes (62): base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver(), community_song_unresolved_is_error(), degree_pitch() (+54 more)

### Community 37 - "sidebar.rs"
Cohesion: 0.05
Nodes (66): sidebar_click_is_reselect(), a_click_on_a_grown_device_card_hits_it_at_130(), a_locked_nav_ignores_clicks_and_unlocks(), a_long_device_name_takes_two_lines_and_ends_in_an_ellipsis(), content_width_at_2560(), device_card_shows_a_short_name_and_detail_in_full_at_every_size(), device_status(), device_status_picks_first_enabled_connected() (+58 more)

### Community 38 - "course/view.rs"
Cohesion: 0.03
Nodes (68): ACTIONS_GAP, BACK, BACK_GAP, BEST_H, CARD_HEAD_H_MIN, CARD_PAD_X, CARD_PAD_Y, CHIP_GAP (+60 more)

### Community 39 - "database.rs"
Cohesion: 0.06
Nodes (59): score(), add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, DatabaseError, InitializationFailed (+51 more)

### Community 40 - "codec.rs"
Cohesion: 0.06
Nodes (58): bit_writer_reader_roundtrip(), BitReader, BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), COALESCE_BELOW, compute_diff() (+50 more)

### Community 41 - ".new"
Cohesion: 0.08
Nodes (68): f(), click_once(), disabled_button_does_not_click(), disabled_icon_button_ignores_click_and_focus(), enabled_button_clicks(), focused_button_keeps_focus_when_it_starts_loading(), loading_button_does_not_click(), loading_button_ignores_enter() (+60 more)

### Community 42 - "scene/community/mod.rs"
Cohesion: 0.08
Nodes (52): a_key_without_a_looked_up_account_is_asked_for_first(), a_refused_share_stays_in_the_dialog_with_the_reason(), a_share_in_flight_is_not_dismissed_by_escape(), a_star_change_lands_in_the_difficulty_sent(), api(), body_of(), cancelling_the_nickname_leaves_no_dialog_open(), CommunityDialog (+44 more)

### Community 43 - "create/view.rs"
Cohesion: 0.03
Nodes (71): BANNER_BODY, BANNER_H, BANNER_PAD, BANNER_TITLE, BLOCK_GAP, both(), CHIP_GAP, CLASH_TITLE (+63 more)

### Community 44 - "images.rs"
Cohesion: 0.06
Nodes (51): a_covered_card_asks_for_its_cover_once_only_when_visible(), arrow_keys_move_between_cards_including_the_next_row(), clear_filters_resets_everything_but_sort_and_view(), clicking_a_card_opens_that_song(), clicking_free_play_reports_it(), enter_on_a_focused_card_opens_it(), fixture(), key() (+43 more)

### Community 45 - "driver.rs"
Cohesion: 0.07
Nodes (37): auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow(), celebration_notes(), CELEBRATION_SECS, CONFIRM_REQUEST_AFTER, CONFIRM_TIMEOUT, driver_uses_its_target_octave_immediately_then_confirms() (+29 more)

### Community 46 - "progress/engine.rs"
Cohesion: 0.07
Nodes (42): drill_key(), is_song_key(), song_keys_exclude_drills_and_lessons(), local_day(), CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY (+34 more)

### Community 47 - "lumi_probe.rs"
Cohesion: 0.06
Nodes (30): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+22 more)

### Community 48 - "Config"
Cohesion: 0.04
Nodes (5): Config, reset_settings_keeps_folders_devices_and_flags(), setup_flag_decides_first_run(), text_scale_accepts_only_known_steps(), ui_fields_round_trip_through_file()

### Community 49 - "home/data.rs"
Cohesion: 0.07
Nodes (56): a_resume_record_for_a_deleted_song_is_ignored(), at(), build_hero(), build_recent(), build_today(), build_week(), clock(), clock_formats_minutes_and_seconds() (+48 more)

### Community 50 - "logic.rs"
Cohesion: 0.05
Nodes (62): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), default_loop(), drag_loop_handle() (+54 more)

### Community 51 - "flatpak-cargo-generator.py"
Cohesion: 0.06
Nodes (21): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+13 more)

### Community 52 - "share.rs"
Cohesion: 0.06
Nodes (44): ShareMeta, Config, env_secret(), Limits, PackConfig, PaddleEnv, Live, Sandbox (+36 more)

### Community 53 - "Request"
Cohesion: 0.04
Nodes (55): Sort, New, Popular, Request, Board, CancelJob, Checkout, CreateAccount (+47 more)

### Community 54 - "Result"
Cohesion: 0.07
Nodes (11): repo(), DatabaseConnection, migrates_v5_to_progression_schema(), migrates_v8_to_v9_keeping_rows(), migrates_v9_to_v10_old_runs_have_no_mode(), open_connection(), Result, song_from_row() (+3 more)

### Community 55 - "manager.rs"
Cohesion: 0.09
Nodes (50): alsa_suffix_is_stripped_from_ids(), connects_all_enabled_ports(), DeviceManager, disable_closes_device(), duplicate_group_restarts_when_size_changes(), duplicate_names_bind_distinct_physical_ports(), duplicate_names_get_suffix(), feed_sysex() (+42 more)

### Community 56 - "ItemKind"
Cohesion: 0.08
Nodes (27): CreateAccount, ItemKind, Course, Song, PlayerStats, Report, ReportReason, Broken (+19 more)

### Community 57 - "library/mod.rs"
Cohesion: 0.06
Nodes (40): catalog_without_dirs_puts_everything_in_my_folders(), Debounce, debounce_fires_once_after_150ms_of_quiet(), filter_source(), a_click_keeps_its_song_when_the_list_reorders(), entry(), open_event(), opening_a_missing_file_gives_no_event() (+32 more)

### Community 58 - "config/model.rs"
Cohesion: 0.05
Nodes (48): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_animation_offset(), default_animation_speed() (+40 more)

### Community 59 - "editor.rs"
Cohesion: 0.08
Nodes (57): MAX_BPM, MIN_BPM, BAR_GAP, base(), click_at(), content(), content_card(), doc_with_selection() (+49 more)

### Community 60 - "learn/view.rs"
Cohesion: 0.03
Nodes (62): BANNER_BODY, BANNER_H, BANNER_TITLE, BAR_ROW_H, CARD_BAND_H, CARD_COLS, CARD_GAP, CARD_PAD_X (+54 more)

### Community 61 - "community.rs"
Cohesion: 0.07
Nodes (55): a_long_recovery_code_wraps_on_a_group_boundary(), Account, account_row(), BOX_PAD, card_h(), code_box_h(), code_button(), code_lines() (+47 more)

### Community 62 - "first_run/view.rs"
Cohesion: 0.07
Nodes (53): DeviceRow, Action, AddFolder, Back, Finish, Next, SelectDevice, SelectOutput (+45 more)

### Community 63 - "FrameInput"
Cohesion: 0.06
Nodes (58): KeyCode, Backspace, Delete, Down, End, Enter, Escape, F3 (+50 more)

### Community 64 - "appearance.rs"
Cohesion: 0.06
Nodes (55): access_layout(), AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, app_tile_h(), BARS, BLACK_LEFTS, contrast_row() (+47 more)

### Community 65 - "key_test.rs"
Cohesion: 0.07
Nodes (46): contrast_ratio(), DARK, h(), HIGH_CONTRAST, LIGHT, Palette, Rgba, black_keys_are_darker_than_white_keys_in_every_theme() (+38 more)

### Community 66 - "text.rs"
Cohesion: 0.07
Nodes (47): baseline(), BODY, context(), dimensions(), draw(), draw_spaced(), draw_text(), draw_text_ex() (+39 more)

### Community 67 - "profile/data.rs"
Cohesion: 0.08
Nodes (55): all_achievements(), AchievementView, ProfileSnapshot, Totals, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today(), a_new_player_builds_without_panicking(), a_sunday_calendar_keeps_every_day() (+47 more)

### Community 68 - "PlyWaterfallRenderer"
Cohesion: 0.07
Nodes (15): test_waterfall_renderer_creation(), test_waterfall_renderer_notes_empty(), hidden_tracks_are_not_drawn(), note(), NoteVisual, PlyWaterfallRenderer, RenderConfig, Rgb255 (+7 more)

### Community 69 - "containers.rs"
Cohesion: 0.06
Nodes (56): area(), at_wheel(), BAR_GUTTER, BAR_H, BAR_INSET, BAR_W, Drag, DRAG_THRESHOLD (+48 more)

### Community 70 - "WidgetId"
Cohesion: 0.05
Nodes (48): id(), id(), id(), id(), id(), id(), id(), id() (+40 more)

### Community 71 - "mic_calibration/view.rs"
Cohesion: 0.07
Nodes (50): draw_wrapped(), centred(), a_result_buttons_retry_and_accept(), BEAT, BEAT_GAP, beat_gap(), beats(), BODY_W (+42 more)

### Community 72 - "CommunityScene"
Cohesion: 0.06
Nodes (28): ClientError, Unreachable, ShareTarget, Course, Song, error_line(), a_failed_feed_or_following_load_is_a_toast_and_leaves_the_page_alone(), a_failed_list_shows_its_own_card_as_unknown_and_nothing_else() (+20 more)

### Community 73 - "NeothesiaEvent"
Cohesion: 0.05
Nodes (47): NeothesiaEvent, Back, FinishFirstRun, FreePlay, LessonRungDone, MidiInput, ResumeFromSettings, ShareToCommunity (+39 more)

### Community 74 - "lesson_data.rs"
Cohesion: 0.09
Nodes (47): a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best(), between_miss() (+39 more)

### Community 75 - "bank.rs"
Cohesion: 0.08
Nodes (37): source_tag(), BankEntry, BankFormat, Sf2, Sf3, BankSource, Bundled, Folder (+29 more)

### Community 76 - "download.rs"
Cohesion: 0.06
Nodes (40): course_id_rules(), course_ids(), course_server_id(), local_course_prefix(), nickname_rules(), song_id(), song_id_is_hex_sha256(), validate_course_id() (+32 more)

### Community 77 - "KeyboardRange"
Cohesion: 0.05
Nodes (18): Box2D, Point, Rect, Size, Key, KeyKind, Neutral, Sharp (+10 more)

### Community 78 - "kit/toast.rs"
Cohesion: 0.06
Nodes (34): VIRTUAL_H, VIRTUAL_W, hit_rect(), at_most_four_visible(), CLOSE_INSET, CLOSE_SIZE, GAP, Geometry (+26 more)

### Community 79 - "create/store.rs"
Cohesion: 0.09
Nodes (47): read_smf(), render_smf_with(), SmfMeta, a_failed_write_leaves_the_target_intact(), a_stale_sidecar_gives_no_tempo(), clear_draft(), clip(), doc() (+39 more)

### Community 80 - "session.rs"
Cohesion: 0.08
Nodes (39): misc(), rgb565(), ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload(), BEGIN_RESEND (+31 more)

### Community 81 - "output_manager/mod.rs"
Cohesion: 0.08
Nodes (38): a_sync_keeps_the_bundled_bank_failure(), BankStatus, Active, Fallback, Idle, NoBank, Notice, NoticeKind (+30 more)

### Community 82 - "src/course/mod.rs"
Cohesion: 0.08
Nodes (31): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+23 more)

### Community 83 - "ChipTone"
Cohesion: 0.07
Nodes (49): part_tone(), source_tone(), ChipTone, Accent, Danger, Info, Neutral, Success (+41 more)

### Community 84 - "OutputManager"
Cohesion: 0.07
Nodes (8): clear_output(), MidiBackend, Loading, OutputConnection, DummyOutput, Midi, Synth, OutputManager

### Community 85 - "challenges.rs"
Cohesion: 0.09
Nodes (51): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+43 more)

### Community 86 - "synth_backend.rs"
Cohesion: 0.09
Nodes (24): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), SAMPLES_SIZE (+16 more)

### Community 87 - "lesson_scene.rs"
Cohesion: 0.09
Nodes (23): load(), Identity, leave_run(), leaving_a_run_clears_what_it_left_behind(), NextLesson, Steps, top_bar(), exit_event() (+15 more)

### Community 88 - "props"
Cohesion: 0.12
Nodes (49): list_body(), a_download_click_sends_the_download_and_downloaded_rows_have_no_button(), a_failed_profile_offers_retry_for_the_same_player(), a_follow_click_asks_to_follow_and_a_following_click_to_unfollow(), a_row_click_opens_that_profile_and_the_button_does_not(), a_tab_click_reports_the_tab_and_switching_sends_one_list_request(), account(), choosing_the_other_sort_asks_for_it() (+41 more)

### Community 89 - "midi.rs"
Cohesion: 0.08
Nodes (38): device_row(), draw(), Field, Main, Song, FIELDS, Layout, layout() (+30 more)

### Community 90 - "studio.rs"
Cohesion: 0.04
Nodes (43): ALL, ALL_STYLES, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL (+35 more)

### Community 91 - "src/admin.rs"
Cohesion: 0.06
Nodes (42): account_key(), credits(), credits_grant(), kind_str(), open_db(), open_reports(), OpenReport, ScoreRow (+34 more)

### Community 92 - "SettingsInteraction"
Cohesion: 0.04
Nodes (44): SettingsInteraction, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice, DeleteAccount (+36 more)

### Community 93 - "config/mod.rs"
Cohesion: 0.10
Nodes (31): a_config_with_a_path_saves_there(), config_round_trips_library_prefs(), config_round_trips_ui_theme(), folders_roundtrip_through_file(), known_devices_roundtrip(), legacy_fixed_touch_survives_first_bank_pick(), lumi_settings_default_when_missing(), lumi_settings_roundtrip() (+23 more)

### Community 94 - "Identity"
Cohesion: 0.09
Nodes (24): canonical(), empty_body_signs_sha_of_empty(), Identity, recovery_code_round_trips(), signature_verifies_and_rejects_tampered_body(), SignedHeaders, verify_request(), duplicate() (+16 more)

### Community 95 - "Metre"
Cohesion: 0.06
Nodes (20): clicks_accent_and_six_eight(), clicks_between(), count_in_duration(), interval_secs(), Metre, .ALL, FourFour, SixEight (+12 more)

### Community 96 - "segmented.rs"
Cohesion: 0.10
Nodes (43): icon_button(), small_icon_button_has_44px_hit_area(), slider_inside_scroll_area_keeps_drag(), claim_drag(), a_choice_that_may_be_unset_reports_every_pick(), centred_top(), DISABLED_ALPHA, FIT_PAD (+35 more)

### Community 97 - "TestApp"
Cohesion: 0.15
Nodes (26): multipart(), TestApp, app(), audio_files(), bal(), cancel_queued_refunds(), cost_computed_server_side(), expired_results_are_deleted() (+18 more)

### Community 98 - "PlyFreeplayScene"
Cohesion: 0.07
Nodes (22): Action, Close, CloseVolume, NextSound, PreviousSound, SetGain, ToggleVolume, DEFAULT_BANK (+14 more)

### Community 99 - "draw_icon"
Cohesion: 0.10
Nodes (27): Color, opacity(), draw_arc(), draw_line(), draw_triangle(), dashed_line(), dashed_rect(), spinner() (+19 more)

### Community 100 - "backend.rs"
Cohesion: 0.08
Nodes (19): MidirBackend, MidirHandle, MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair() (+11 more)

### Community 101 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 102 - "learn/data.rs"
Cohesion: 0.11
Nodes (41): PracticePart, New, Review, WarmUp, CalendarDay, a_brand_new_player_gets_the_first_lesson(), a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state(), a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan() (+33 more)

### Community 103 - "doc.rs"
Cohesion: 0.09
Nodes (33): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+25 more)

### Community 104 - "free_play/view.rs"
Cohesion: 0.09
Nodes (41): first_run_text_stays_clear_at_every_text_size(), a_press_outside_the_open_popover_closes_it(), controls(), DIVIDER_GAP, drawn(), free_play_layout(), free_play_layout_holds_at_every_width(), FreePlayLayout (+33 more)

### Community 105 - "panels.rs"
Cohesion: 0.08
Nodes (36): Hud, HudView, render_countdown(), action_for_click(), action_for_control(), CARD_PAD, CARD_ROW_GAP, click() (+28 more)

### Community 106 - "community/scores.rs"
Cohesion: 0.07
Nodes (34): every_branch(), is_learn(), NotRanked, Disturbed, FreePlay, LearnMode, Lesson, NoHits (+26 more)

### Community 107 - "community/data.rs"
Cohesion: 0.09
Nodes (40): BestSong, PlayerProfile, best(), BestRowView, days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), downloads_label() (+32 more)

### Community 108 - "progress/store.rs"
Cohesion: 0.12
Nodes (36): add_xp_event(), clear_resume(), clear_resume_for(), clearing_for_a_song_keeps_the_record_of_another_song(), count_xp_events(), DayRow, decode_kind(), delete_weak_tag() (+28 more)

### Community 109 - "course/data.rs"
Cohesion: 0.13
Nodes (37): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+29 more)

### Community 110 - "capture.rs"
Cohesion: 0.09
Nodes (11): FakeCapture, AudioCapture, AudioSink, AudioTap, cpal_capture_fails_gracefully_without_device(), CpalCapture, mic_tap_never_blocks(), open_stream() (+3 more)

### Community 111 - "LessonProgress"
Cohesion: 0.13
Nodes (29): course(), is_unlocked(), lesson(), LessonProgress, migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews(), skipping_marks_the_lesson_and_keeps_its_record() (+21 more)

### Community 112 - "EffectsManager"
Cohesion: 0.08
Nodes (4): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback

### Community 113 - "steps.rs"
Cohesion: 0.07
Nodes (29): dev(), device_rows(), device_status(), DeviceStatus, Connected, NotConnected, ReceivingNotes, FirstRun (+21 more)

### Community 114 - "path"
Cohesion: 0.07
Nodes (9): app(), lock(), serve(), DAY, Limiter, ReplayCache, router(), RtenTranscriber (+1 more)

### Community 115 - "tests/credits.rs"
Cohesion: 0.16
Nodes (28): CheckoutCreated, CustomData, MockPayments, PaddleClient, Payments, adjustment(), adjustment_total(), admin_grant() (+20 more)

### Community 116 - ".new"
Cohesion: 0.15
Nodes (38): a_locked_node_is_not_clickable(), a_mic_only_chord_lesson_says_play_anyway_with_the_warning(), a_perfect_course_has_nothing_to_polish(), a_skipped_lesson_gives_the_expected_node_and_unit_states(), an_empty_course_says_so(), both_hands_show_every_rung_and_count_them_all(), click(), clicking_a_done_node_shows_play_again() (+30 more)

### Community 117 - "TranscribePanel"
Cohesion: 0.08
Nodes (3): cancelling_the_nickname_dialog_says_an_account_is_needed_to_transcribe(), TranscribePanel, unix_now()

### Community 118 - "play_hud/mod.rs"
Cohesion: 0.07
Nodes (36): escape_closes_popover_before_pausing(), locked_lessons_keep_only_pause_escape_and_mute(), Modal, None, Pause, Settings, Volume, Shortcut (+28 more)

### Community 119 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 120 - "analysis.rs"
Cohesion: 0.11
Nodes (34): bars(), coach_text(), coach_text_examples(), course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE, MAX_SECTION_BARS (+26 more)

### Community 121 - "mic_filter.rs"
Cohesion: 0.12
Nodes (28): all_notes_off_and_clear_release_guard(), cc(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay(), guard_tail_secs() (+20 more)

### Community 122 - "infer.rs"
Cohesion: 0.11
Nodes (18): TranscribedNote, deframe(), enframe(), get_binarized_output_from_regression(), is_monotonic_neighbour(), join(), note_detection_with_onset_offset_regress(), note_detection_with_onset_offset_regress_inner() (+10 more)

### Community 123 - "recorder.rs"
Cohesion: 0.11
Nodes (25): hand_for(), two_part_map(), MidiNote, MidiTrack, NoteList, TrackChannelConfig, build_run_matches_presses(), disturbed_runs_are_not_timed() (+17 more)

### Community 124 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 125 - "sound/loader.rs"
Cohesion: 0.13
Nodes (21): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank_checked(), LoadedBank (+13 more)

### Community 126 - "advice.rs"
Cohesion: 0.15
Nodes (23): Advice, PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice(), song_sections() (+15 more)

### Community 127 - "events.rs"
Cohesion: 0.09
Nodes (29): feature_stat(), ACTIVE_WINDOW_SECS, ActivityTracker, Feature, Freeplay, ImportedBank, Lumi, Microphone (+21 more)

### Community 128 - "routes/items.rs"
Cohesion: 0.16
Nodes (21): ItemSummary, ListPage, ListQuery, course_file(), course_path_id(), delete_course(), delete_song(), download() (+13 more)

### Community 129 - "LumiSession"
Cohesion: 0.12
Nodes (12): LumiSession, Packet, SessionState, Challenging, Ended, Failed, Handshaking, Idle (+4 more)

### Community 130 - "Rect"
Cohesion: 0.15
Nodes (30): RecordingRowView, RecordSettings, banner(), banner_buttons(), click_with(), Cols, cols_of(), CreateUi (+22 more)

### Community 131 - "ApiErrorCode"
Cohesion: 0.08
Nodes (26): ApiError, ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits (+18 more)

### Community 132 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (22): add_entry(), ADMIN, apply_adjustment(), balance(), CHARGEBACK, checkout_of(), credit_purchase(), FREE (+14 more)

### Community 133 - "router.rs"
Cohesion: 0.14
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 134 - "SynthConfig"
Cohesion: 0.13
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 135 - "SortPreference"
Cohesion: 0.07
Nodes (16): test_configs_never_write(), FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc (+8 more)

### Community 136 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 137 - "OutputDescriptor"
Cohesion: 0.08
Nodes (8): ActiveNote, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo, OutputDescriptor, DummyOutput, MidiOut, Synth

### Community 138 - "save_dialog"
Cohesion: 0.14
Nodes (25): MAX_TEXT, FormAction, Cancel, None, Replace, Save, SaveAsNew, SaveForm (+17 more)

### Community 139 - "media.rs"
Cohesion: 0.15
Nodes (27): draw_rounded_rectangle_corners(), skeleton_card(), chip_extras(), chip_label(), chip_long_label_ellipsized_and_width_capped(), chip_width(), skeleton_alpha(), paint_generated_cover() (+19 more)

### Community 140 - "overlays.rs"
Cohesion: 0.09
Nodes (27): countdown_counts_3_2_1(), countdown_digit(), a_lesson_pause_card_shows_the_lesson_label(), BTN_GAP, BTN_H, CARD_PAD, CARD_W, CHIP_DOT (+19 more)

### Community 141 - "theme.rs"
Cohesion: 0.14
Nodes (25): ACTIVE, active_kind_round_trips(), env_wins(), following_uses_the_system_theme(), following_without_a_system_theme_keeps_the_chosen_one(), frame_prefs(), FramePrefs, high_contrast_ignores_the_system() (+17 more)

### Community 142 - "midi-io/src/lib.rs"
Cohesion: 0.10
Nodes (9): InitError, MidiInputManager, MidiInputPort, MidiOutputConnection, MidiOutputManager, MidiOutputPort, SendError, InvalidData (+1 more)

### Community 143 - "midi-file/src/lib.rs"
Cohesion: 0.12
Nodes (18): MidiFile, parse_time_signatures(), time_signatures_parsed(), TimeSignatureEvent, a_track_name_that_is_not_utf8_is_read_lossily(), fixture(), general_midi_names(), gm_program_name() (+10 more)

### Community 144 - "SimDevice"
Cohesion: 0.12
Nodes (17): checksum(), PROGRAM, apply_data_change(), parse_host(), payload_of(), Rx, Begin, Challenge (+9 more)

### Community 145 - "popovers.rs"
Cohesion: 0.11
Nodes (26): GAIN_MAX, FALL_DEFAULT, fall_from_unit(), FALL_MAX, FALL_MIN, fall_speed_slider_round_trips_in_steps(), FALL_STEP, GAP (+18 more)

### Community 146 - "factory.rs"
Cohesion: 0.11
Nodes (28): frame(), BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode, Night (+20 more)

### Community 147 - "create/data.rs"
Cohesion: 0.14
Nodes (24): REFUNDED, a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline() (+16 more)

### Community 148 - "mic_calibration/data.rs"
Cohesion: 0.11
Nodes (25): SILENCE_SECS, a_click_note_ends_after_its_length(), a_result_offers_accept_only_when_calibrated(), Action, Accept, Cancel, OpenMidiSettings, Retry (+17 more)

### Community 149 - "props"
Cohesion: 0.18
Nodes (27): TakeView, CountIn, Recording, a_running_take_locks_the_landing_links_and_modes(), a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe(), an_unusable_input_cannot_be_chosen(), click(), count_in() (+19 more)

### Community 150 - "timeline.rs"
Cohesion: 0.14
Nodes (21): LoopHandle, End, Start, Drag, Handle, Seek, enabled(), END_SLACK (+13 more)

### Community 151 - "PlayersState"
Cohesion: 0.11
Nodes (17): PlayerSummary, a_failed_load_keeps_the_page_open_with_the_message(), a_profile_answer_is_used_only_while_it_is_the_one_loading(), player(), players_follow_toggle_updates_row(), PlayersAction, CloseProfile, Follow (+9 more)

### Community 152 - "DeviceEvent"
Cohesion: 0.12
Nodes (13): classify_lumi_case_insensitive(), default_settings_rules(), DeviceManager<B>, legacy_input_matches_normalised(), Capabilities, classify(), default_settings(), DeviceEvent (+5 more)

### Community 153 - "Scope"
Cohesion: 0.17
Nodes (16): Board, BoardEntry, Scope, All, Following, board(), EMPTY_TEXT, entry() (+8 more)

### Community 154 - "track.rs"
Cohesion: 0.15
Nodes (9): pulse_to_duration(), TempoEvent, TempoTrack, build(), EventsBuilder, MidiEvent, NoteInfo, ProgramEvent (+1 more)

### Community 155 - "RunRecord"
Cohesion: 0.20
Nodes (15): build_run(), drill_runs_have_their_own_history(), learn_mode_run_not_timed(), prune_keeps_20(), recent_run_stars_count_the_longest_streak_like_the_score_screen(), recorder_hits_and_misses(), repo_with_songs(), run_meta_round_trip_and_recent_runs_all() (+7 more)

### Community 156 - "src/bars.rs"
Cohesion: 0.15
Nodes (13): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+5 more)

### Community 157 - "take.rs"
Cohesion: 0.22
Nodes (15): early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes(), MAX_TAKE, mic_offset_shifts_earlier(), off(), on() (+7 more)

### Community 158 - "CoursePage"
Cohesion: 0.12
Nodes (19): CoursePage, Finish, UiState, can_polish(), card_head_h(), draw(), finished_sub(), inline_height() (+11 more)

### Community 159 - "courses/mod.rs"
Cohesion: 0.15
Nodes (18): hit_window_song_secs(), recorded_window_matches_live_window_at_speed(), body(), chord_warning(), chord_warning_only_mic_only(), hand_name(), hit_window_constant_in_real_time(), HIT_WINDOW_SECS (+10 more)

### Community 160 - "tests/scores.rs"
Cohesion: 0.23
Nodes (21): ScoreAck, ScoreSubmit, check_plausible(), max_score(), max_score_is_400_per_note(), ok(), plausibility_rules(), ack() (+13 more)

### Community 161 - "LearnView"
Cohesion: 0.20
Nodes (23): LearnView, YourCourse, a_card_click_and_its_button_open_the_course_and_share_is_only_on_shareable_ones(), click(), content(), empty_view(), enter_starts_on_today_only(), learn_draws_in_every_theme_at_both_widths() (+15 more)

### Community 162 - "LibrarySort"
Cohesion: 0.09
Nodes (19): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+11 more)

### Community 163 - "lights.rs"
Cohesion: 0.18
Nodes (19): clamp_speed(), notes_to_real_time(), song_time_scales_to_real_time(), brightness_scales(), dim_then_full_then_off(), flash_overrides(), inp(), KEY_COUNT (+11 more)

### Community 164 - "scene/create/transcribe.rs"
Cohesion: 0.15
Nodes (16): IMPORT_BPM, buy_minutes_toggles_the_packs_and_a_pack_click_sends_checkout(), cancel_sends_cancel_job_for_a_job_the_server_knows(), choose_other_audio_after_a_lost_upload_drops_the_retry_and_keeps_the_saved_file(), credits(), CREDITS_EVERY, job(), panel() (+8 more)

### Community 165 - "OxiEngine"
Cohesion: 0.21
Nodes (3): OxiEngine, Presets, SetGain

### Community 166 - "draw"
Cohesion: 0.14
Nodes (23): ListBody, Empty, Loading, Offline, Rows, Unavailable, Tab, Courses (+15 more)

### Community 167 - "playing/snapshots.rs"
Cohesion: 0.13
Nodes (18): lesson_play(), phrase_song(), pose(), render_shot(), scene_for(), Shot, shots(), State (+10 more)

### Community 168 - "results.rs"
Cohesion: 0.14
Nodes (19): split_title_composer(), split_title_composer_cases(), MidiFileParser, MidiParser, ParseError, InvalidMidi, IoError, MidiError (+11 more)

### Community 169 - "achievements.rs"
Cohesion: 0.15
Nodes (17): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+9 more)

### Community 170 - "first_run/mod.rs"
Cohesion: 0.15
Nodes (11): escape_closes_the_output_menu_before_going_back(), fixture_folders(), fixture_outputs(), is_note_press(), OUTPUT_REFRESH, rows(), run(), run_with() (+3 more)

### Community 171 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 172 - "src/create/transcribe.rs"
Cohesion: 0.15
Nodes (22): audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), max_samples(), MAX_SECS, new_upload_id() (+14 more)

### Community 173 - "nav.rs"
Cohesion: 0.21
Nodes (11): back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), History, history_is_bounded(), History<P>, P, Page (+3 more)

### Community 174 - "Rect"
Cohesion: 0.19
Nodes (22): button_row(), card_h(), CardMetrics, course_card_natural_h(), courses_layout(), courses_tab(), CoursesLayout, draw() (+14 more)

### Community 175 - "resources.rs"
Cohesion: 0.16
Nodes (18): settings_present(), settings_present_counts_new_or_legacy_file(), Point, Rect, Size, bundled_resource_path(), default_sf2(), dev_bank_is_found_above_the_executable() (+10 more)

### Community 176 - "steps"
Cohesion: 0.13
Nodes (21): env, runs-on, steps, runs-on, steps, runs-on, steps, MACOSX_DEPLOYMENT_TARGET (+13 more)

### Community 177 - "TranscribeState"
Cohesion: 0.16
Nodes (13): failure_text(), job_answer_is_taken_whatever_the_page_shows(), transcribe_state_transitions(), TranscribeState, Done, Failed, Idle, Preparing (+5 more)

### Community 178 - "mic_calibration.rs"
Cohesion: 0.14
Nodes (21): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, CLICK_NOTE, clicks(), IGNORED_CLICKS, latency_from_onsets() (+13 more)

### Community 179 - "scanner.rs"
Cohesion: 0.23
Nodes (12): corrupt_midi_is_skipped(), index_adds_midi_files(), missing_dir_is_ignored(), ProgressCallback, repo(), rescan_does_not_duplicate(), scan_stores_composer_and_cover(), ScanSummary (+4 more)

### Community 180 - "routes/players.rs"
Cohesion: 0.18
Nodes (14): FeedItem, VISIBLE, BEST_SONGS, count(), escape_like(), feed(), FEED_DAYS, FEED_ITEMS (+6 more)

### Community 181 - "HostMessage"
Cohesion: 0.11
Nodes (17): dc(), DeviceCommand, BeginApiMode, EndApiMode, Ping, RequestTopology, HostMessage, ConfigRequest (+9 more)

### Community 182 - "ComputerKeyboardLayout"
Cohesion: 0.12
Nodes (9): ComputerKeyboardChoice, .ALL, Manual, Match, ComputerKeyboardLayout, .ALL, Azerty, Qwerty (+1 more)

### Community 183 - "TouchV1"
Cohesion: 0.13
Nodes (12): tone_clamps(), tone_keyed_by_path(), default_a4_hz(), SoundConfigV1, tone_key(), ToneV1, TouchV1, Fixed (+4 more)

### Community 184 - "frame_stats.rs"
Cohesion: 0.16
Nodes (14): Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval(), Summary (+6 more)

### Community 185 - "progress/streak.rs"
Cohesion: 0.18
Nodes (20): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), day_counts_rules(), days(), freeze_day_does_not_advance_counter(), longest_kept_after_reset() (+12 more)

### Community 186 - "xp.rs"
Cohesion: 0.24
Nodes (20): counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key(), lesson_xp() (+12 more)

### Community 187 - "record_parts"
Cohesion: 0.13
Nodes (21): balance_w(), chip_stacked(), content(), head_block(), header_h(), landing_layout(), link_beside(), max_rows() (+13 more)

### Community 188 - "sound/engine.rs"
Cohesion: 0.15
Nodes (20): ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL, PreviewEvent (+12 more)

### Community 189 - "tags.rs"
Cohesion: 0.24
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 190 - "background_scan.rs"
Cohesion: 0.16
Nodes (9): background_scan_reports_count(), BackgroundScan, EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), Shared, should_emit(), Throttled (+1 more)

### Community 191 - "LumiSettingsV1"
Cohesion: 0.12
Nodes (9): lumi_settings_are_clamped(), default_lumi_hint_lead_ms(), default_mic_noise_floor_db(), KnownDeviceV1, LumiSettingsV1, MicSettingsV1, calibration_label(), the_calibration_label_reads_the_settings() (+1 more)

### Community 192 - "ShareForm"
Cohesion: 0.21
Nodes (10): course_form_mentions_its_songs(), form(), meta_cleans_tags_and_carries_rights(), needs_a_title(), Payload, Course, Song, RIGHTS_TEXT (+2 more)

### Community 193 - "hud_layout"
Cohesion: 0.24
Nodes (10): controls(), hud_layout(), hud_layout_grows_with_text_scale(), hud_layout_holds_at_every_text_scale_and_width(), hud_layout_holds_at_every_width(), HudLayout, layout_controls_are_big_enough_and_inside(), layout_controls_do_not_overlap() (+2 more)

### Community 194 - "StarRating"
Cohesion: 0.11
Nodes (8): ScoreResult, StarRating, .FIVE, .FOUR, .ONE, .THREE, .TWO, .ZERO

### Community 195 - "Hand"
Cohesion: 0.22
Nodes (14): render_smf(), hand_from_i(), hand_to_i(), drill_lesson(), drill_lesson_bar_range_and_hand(), lesson_song(), n(), render_bpm_120_halves_times() (+6 more)

### Community 196 - "smf.rs"
Cohesion: 0.15
Nodes (8): beats_to_ticks(), fixture(), hand_track(), read_single_track_splits_at_middle_c(), render_smf_unchanged_bytes(), round_trip(), smf_round_trip_meta_and_hands(), TICKS_PER_QUARTER

### Community 197 - "octave.rs"
Cohesion: 0.22
Nodes (12): BASE_NOTE, ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s() (+4 more)

### Community 198 - "run_summary.rs"
Cohesion: 0.20
Nodes (14): NoteOutcome, Hit, Miss, mmss(), no_hits_means_no_offset(), note(), note_at_the_very_end_lands_in_the_last_slice(), offset_and_timeline_from_the_run() (+6 more)

### Community 199 - "scene/course/mod.rs"
Cohesion: 0.27
Nodes (16): a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None, Skip, apply(), lesson() (+8 more)

### Community 200 - "SortPreference"
Cohesion: 0.11
Nodes (17): to_db_maps_fields_and_trims_search(), SortPreference, BestScoreDesc, CreatedDesc, DifficultyAsc, DifficultyDesc, DurationAsc, GenreAsc (+9 more)

### Community 201 - "StreakTracker"
Cohesion: 0.15
Nodes (3): StreakTracker, test_milestones(), test_streak_progression()

### Community 202 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 204 - "toasts.rs"
Cohesion: 0.20
Nodes (11): celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS, toast_text() (+3 more)

### Community 205 - "transition.rs"
Cohesion: 0.19
Nodes (14): ease_out_cubic(), back_slides_in_from_the_left(), Direction, Back, Forward, ends_settled(), only_non_letterbox_pairs_transition(), reduce_motion_is_instant() (+6 more)

### Community 206 - "text_scale"
Cohesion: 0.13
Nodes (14): default_text_scale_leaves_specs_unchanged(), Family, Inter, Sora, set_text_scale(), text_scale(), text_scale_130_scales_size_and_line_height(), text_scale_is_restored_after_a_panic() (+6 more)

### Community 207 - "Op"
Cohesion: 0.12
Nodes (16): Op, Account, Download, Feed, Following, Info, List, Players (+8 more)

### Community 208 - "context.rs"
Cohesion: 0.14
Nodes (6): disabled_library_path(), disabled_library_path_in(), FpsTicker, InputHandler, the_disabled_library_path_is_the_fixed_one_outside_tests(), WindowState

### Community 209 - "CardModel"
Cohesion: 0.14
Nodes (14): CardModel, Between, Drill, Instruction, Offers, Result, Action, Back (+6 more)

### Community 210 - "course/loader.rs"
Cohesion: 0.27
Nodes (10): bundled_candidates_cover_all_platforms(), bundled_courses_candidates(), bundled_courses_dir(), dir_with(), duplicate_ids_invalid(), lesson_id_duplicated_across_courses_is_rejected(), load_courses(), load_file() (+2 more)

### Community 211 - "CalStep"
Cohesion: 0.19
Nodes (14): a_finished_calibration_is_its_result(), a_running_calibration_follows_its_phase(), an_opening_microphone_shows_starting_until_it_runs(), an_unavailable_microphone_shows_its_reason(), cal_step(), CalStep, GetReady, Quiet (+6 more)

### Community 212 - "SettingsUi"
Cohesion: 0.21
Nodes (7): Confirm, DeleteAccount, Forget, RemoveBank, RemoveFolder, Reset, SettingsUi

### Community 213 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 214 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 215 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 216 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 218 - "server_url"
Cohesion: 0.23
Nodes (10): built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve(), server_url() (+2 more)

### Community 219 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 220 - "CourseCardView"
Cohesion: 0.24
Nodes (13): CourseCardView, CourseTag, BuiltIn, Community, Yours, card(), card_parts(), CardParts (+5 more)

### Community 222 - "song.rs"
Cohesion: 0.21
Nodes (11): ChannelConfig, ChannelMode, Alone, Assist, Listen, PlayMode, Learn, Play (+3 more)

### Community 223 - "tone.rs"
Cohesion: 0.26
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 224 - "TimingQuality"
Cohesion: 0.17
Nodes (5): TimingQuality, Good, Miss, Okay, Perfect

### Community 225 - "play.rs"
Cohesion: 0.27
Nodes (4): build_schedule(), connect_midi_out(), main(), pulse_to_duration()

### Community 226 - "hashmap"
Cohesion: 0.22
Nodes (7): begin_frame(), end_frame(), has(), reset(), Tween, Tweens, value()

### Community 227 - "Feedback"
Cohesion: 0.27
Nodes (5): Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, streak_pulse_restarts_only_when_the_streak_grows()

### Community 228 - "super"
Cohesion: 0.36
Nodes (7): interact(), interact_click_needs_press_inside_and_enabled(), Interaction, Pointer, ptr(), visual(), visual_follows_the_interaction()

### Community 229 - "neothesia"
Cohesion: 0.35
Nodes (11): community-proto, community-server, course-model, devices, lumi, midi-file, midi-io, neothesia (+3 more)

### Community 230 - "StreakMilestone"
Cohesion: 0.20
Nodes (6): StreakMilestone, Legendary, Multiplier2x, Multiplier4x, Multiplier8x, OnFire

### Community 232 - "src/audio.rs"
Cohesion: 0.28
Nodes (4): decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), SAMPLE_RATE

### Community 233 - "Leave"
Cohesion: 0.22
Nodes (6): Leave, Back, Course, Home, Learn, Song

### Community 234 - "plan_parts"
Cohesion: 0.25
Nodes (8): bottom_row(), BottomRow, head_h(), plan_parts(), PlanParts, reward_text(), the_start_row_wraps_the_reward_at_the_rail_and_keeps_the_hint_when_wide(), today_has_a_row_per_step_inside_the_content()

### Community 236 - "CalibrationResult"
Cohesion: 0.29
Nodes (6): CalibrationResult, NoNotes, Ok, TooInconsistent, ok(), write_mic_pngs()

### Community 237 - "WeekCell"
Cohesion: 0.29
Nodes (7): WeekCell, Future, Missed, Played, TodayDone, TodayOpen, week_note()

### Community 238 - "AchFilter"
Cohesion: 0.33
Nodes (5): AchFilter, All, .LABELS, Locked, Unlocked

### Community 239 - "live_score.rs"
Cohesion: 0.57
Nodes (4): test_accuracy_calculation(), test_multiplier_effect(), test_reset(), test_score_accumulation()

### Community 240 - "ThemePreset"
Cohesion: 0.33
Nodes (6): ALL_THEMES, CLASSIC_LIGHT, DARK_PRO, HIGH_CONTRAST, SONIC_OBSIDIAN, ThemePreset

### Community 241 - "is_calibration_onset"
Cohesion: 0.33
Nodes (3): is_calibration_onset(), only_middle_c_counts_as_onset(), only_a_microphone_c4_counts_as_an_onset()

### Community 244 - "NodeState"
Cohesion: 0.33
Nodes (6): NodeState, Current, Done, Locked, Open, Skipped

### Community 245 - "Glyph"
Cohesion: 0.33
Nodes (6): Glyph, Again, LearnMode, OneHand, SlowDown, OfferTile

### Community 246 - "UnitState"
Cohesion: 0.40
Nodes (5): UnitState, Current, Done, Locked, Open

### Community 247 - "TxTick"
Cohesion: 0.40
Nodes (5): TxTick, Balance, Follow, Idle, Page

### Community 249 - "Cell"
Cohesion: 0.50
Nodes (4): Cell, Current, Done, Rest

### Community 251 - "Discard"
Cohesion: 0.67
Nodes (3): Discard, Confirmed, Kept

## Knowledge Gaps
- **1000 isolated node(s):** `Controls`, `Display`, `Media`, `Overlays`, `Settings` (+995 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3106 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **19 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `settings/view.rs`, `song_details/data.rs`, `playing/mod.rs`, `score/data.rs`, `settings/data.rs`, `reset`, `scene/create/mod.rs`, `DeviceId`, `app.rs`, `gfx/input.rs`, `gfx/mod.rs`, `Response`, `scene/community/mod.rs`, `images.rs`, `driver.rs`, `progress/engine.rs`, `Config`, `home/data.rs`, `library/mod.rs`, `community.rs`, `text.rs`, `CommunityScene`, `NeothesiaEvent`, `kit/toast.rs`, `OutputManager`, `lesson_scene.rs`, `PlyFreeplayScene`, `community/scores.rs`, `progress/store.rs`, `steps.rs`, `TranscribePanel`, `advice.rs`, `theme.rs`, `scene/create/transcribe.rs`, `first_run/mod.rs`, `background_scan.rs`, `scene/course/mod.rs`, `toasts.rs`, `context.rs`, `server_url`, `song.rs`, `Leave`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Are the 316 inferred relationships involving `theme()` (e.g. with `best_card()` and `best_row()`) actually correct?**
  _`theme()` has 316 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Controls`, `Display`, `Media` to the rest of the system?**
  _1000 weakly-connected nodes found - possible missing edges._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.0288496213487198 - nodes in this community are weakly interconnected._
- **Why does `c()` connect `theme` to `settings/view.rs`, `text_width`, `draw_styled`, `community/view.rs`, `song_details/view.rs`, `overlay.rs`, `song_details/data.rs`, `Icon`, `transcribe_view.rs`, `piano_sound.rs`, `playing/mod.rs`, `settings/data.rs`, `library/view.rs`, `profile/view.rs`, `devices.rs`, `display.rs`, `reset`, `lesson_view.rs`, `Values`, `home/view.rs`, `piano_roll.rs`, `sidebar.rs`, `course/view.rs`, `scene/community/mod.rs`, `create/view.rs`, `images.rs`, `editor.rs`, `learn/view.rs`, `community.rs`, `first_run/view.rs`, `FrameInput`, `appearance.rs`, `key_test.rs`, `containers.rs`, `mic_calibration/view.rs`, `kit/toast.rs`, `ChipTone`, `midi.rs`, `segmented.rs`, `PlyFreeplayScene`, `draw_icon`, `learn/data.rs`, `free_play/view.rs`, `panels.rs`, `LumiSession`, `Rect`, `save_dialog`, `media.rs`, `overlays.rs`, `theme.rs`, `popovers.rs`, `timeline.rs`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._
- **Are the 315 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 315 INFERRED edges - model-reasoned connections that need verification._
- **Should `AppState` be split into smaller, more focused modules?**
  _Cohesion score 0.03770423125261835 - nodes in this community are weakly interconnected._