# Graph Report - Sonicthesia  (2026-12-27)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 12128 nodes · 39155 edges · 280 communities (262 shown, 18 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 5874 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d806abb6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- theme
- WidgetId
- text_width
- settings/view.rs
- display.rs
- Context
- devices.rs
- community/view.rs
- learn/view.rs
- score/view.rs
- AppState
- piano_sound.rs
- test_app
- course/view.rs
- scene/create/mod.rs
- song_details/view.rs
- Response
- profile/view.rs
- lesson_view.rs
- appearance.rs
- song_details/data.rs
- .new
- design/mod.rs
- Values
- gfx/input.rs
- scene/community/mod.rs
- sidebar.rs
- OutputManager
- score/data.rs
- library/view.rs
- draw_rounded_rectangle_lines
- profile_picker/view.rs
- reset
- overlay.rs
- settings/data.rs
- ApiErrorCode
- FrameInput
- transcribe_view.rs
- TranscribePanel
- button
- app.rs
- codec.rs
- create/view.rs
- driver.rs
- pathbuf
- logic.rs
- Config
- progress/engine.rs
- lumi_probe.rs
- flatpak-cargo-generator.py
- create/store.rs
- config/model.rs
- home/data.rs
- manager.rs
- theme.rs
- overlays.rs
- gfx/mod.rs
- progress_card.rs
- Request
- config/mod.rs
- client.rs
- share.rs
- Config
- piano_roll.rs
- editor.rs
- draw_icon
- first_run/view.rs
- shell_layout
- switcher.rs
- kit/toast.rs
- LiveScoreTracker
- text.rs
- bank.rs
- lesson_scene.rs
- radius
- PlyPlayingScene
- Icon
- studio.rs
- images.rs
- hashmap
- playing/mod.rs
- lesson_data.rs
- profile/data.rs
- course/data.rs
- SettingRow
- SettingsInteraction
- session.rs
- challenges.rs
- with_reduce_motion
- hands.rs
- learn/data.rs
- SortPreference
- draw
- routes/scores.rs
- recorder.rs
- DeviceSettings
- Metre
- profiles.rs
- library/data.rs
- Result
- infer.rs
- synth_backend.rs
- props
- community/data.rs
- path
- src/transcribe.rs
- DeviceId
- detector.rs
- analysis.rs
- mic_calibration/view.rs
- MidiTrack
- events.rs
- song_details/mod.rs
- SettingsScene
- progress/store.rs
- src/course/mod.rs
- MidiNote
- database.rs
- Sonicthesia
- song_details/progress.rs
- EffectsManager
- LessonProgress
- doc.rs
- mic_filter.rs
- piano_keyboard.rs
- timeline.rs
- create/data.rs
- CoursePage
- with
- ladder.rs
- PianoKeyboardRenderer
- LibraryQuery
- capture.rs
- record.rs
- steps
- HandSelection
- SynthConfig
- popovers.rs
- Rect
- free_play/view.rs
- note_map.rs
- Route
- PlanState
- sound/loader.rs
- tests/transcriptions.rs
- ListState
- community-server/src/credits.rs
- LumiSession
- props
- SongEntry
- .new
- OutputDescriptor
- SimDevice
- .build
- library/mod.rs
- Rect
- community-server/src/main.rs
- factory.rs
- SaveForm
- drawn_at_scale
- LibrarySort
- scanner.rs
- Key
- advice.rs
- resources.rs
- mic_calibration/data.rs
- track.rs
- form.rs
- bar_layout
- playing/snapshots.rs
- tests/credits.rs
- src/bars.rs
- router.rs
- courses/mod.rs
- SortPreference
- transition.rs
- src/create/transcribe.rs
- waterfall/mod.rs
- server_url
- take.rs
- results.rs
- achievements.rs
- KeyboardRange
- OxiEngine
- github.rs
- f
- steps
- ShareForm
- nav.rs
- vh
- routes/accounts.rs
- profile/mod.rs
- midi-io/src/lib.rs
- build.yml
- frame_stats.rs
- sound/engine.rs
- routes/players.rs
- DeviceManager<B>
- background_scan.rs
- mic_calibration.rs
- progress/streak.rs
- xp.rs
- ScoreScene
- StarRating
- HostMessage
- tags.rs
- Step
- first_run/mod.rs
- run_summary.rs
- hud_layout
- arc
- octave.rs
- learn/mod.rs
- fallback.rs
- wav.rs
- TextInput
- Version
- hand_roles.rs
- Op
- toasts.rs
- landing_layout
- free_play/data.rs
- SettingsUi
- models.rs
- CardModel
- Control
- super
- CalStep
- scripts
- steps
- steps
- steps
- text_scale
- .apply
- Calibration
- new_player.rs
- song.rs
- tone.rs
- GalleryPage
- try-pr/src/args.rs
- Fps
- GridLayout
- BuildState
- Offer
- neothesia
- try-pr/src/main.rs
- src/local.rs
- HandMap
- task.rs
- neothesia/src/utils/mod.rs
- .from_neothesia_config
- Leave
- row_parts
- CalibrationResult
- share_dialog
- LibraryState
- AchFilter
- ThemePreset
- is_calibration_onset
- SynthSource
- PianoTheme
- Chosen
- FactKind
- MeterTone
- PillKind
- BinTone
- JoinHandle<T>
- Discard
- CardTab
- instance_fonts.sh
- try-pr

## God Nodes (most connected - your core abstractions)
1. `theme()` - 424 edges
2. `c()` - 408 edges
3. `draw_styled()` - 276 edges
4. `text_width()` - 256 edges
5. `Context` - 227 edges
6. `draw_rounded_rectangle()` - 207 edges
7. `WidgetId` - 162 edges
8. `reset()` - 160 edges
9. `Config` - 148 edges
10. `Icon` - 146 edges

## Surprising Connections (you probably didn't know these)
- `about_links_open_the_licence_and_project_pages()` --references--> `url`  [INFERRED]
  neothesia/src/scene/settings/view.rs → .github/workflows/docs.yml
- `write_text_scale_pngs()` --calls--> `with_text_scale()`  [INFERRED]
  neothesia/src/scene/text_scale.rs → neothesia-core/src/design/studio.rs
- `presses_with_command_ctrl_or_option_or_without_a_position_are_ignored()` --calls--> `f()`  [INFERRED]
  neothesia/src/computer_keyboard.rs → lumi/src/factory.rs
- `kind_str()` --references--> `ItemKind`  [EXTRACTED]
  community-server/src/routes/reports.rs → community-proto/src/api.rs
- `info()` --references--> `DeviceId`  [INFERRED]
  neothesia/src/scene/create/record.rs → devices/src/types.rs

## Import Cycles
- 1-file cycle: `neothesia/src/app.rs -> neothesia/src/app.rs`
- 1-file cycle: `neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/view.rs`
- 1-file cycle: `neothesia/src/scene/song_details/view.rs -> neothesia/src/scene/song_details/view.rs`
- 1-file cycle: `neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/synth_backend.rs`
- 1-file cycle: `neothesia/src/scene/playing/mod.rs -> neothesia/src/scene/playing/mod.rs`
- 1-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/mod.rs`
- 1-file cycle: `neothesia/src/lumi_driver/lights.rs -> neothesia/src/lumi_driver/lights.rs`
- 1-file cycle: `neothesia/src/ui/kit/input.rs -> neothesia/src/ui/kit/input.rs`
- 1-file cycle: `neothesia-core/src/design/mod.rs -> neothesia-core/src/design/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/nickname_form.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/view.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/ui/kit/focus.rs -> neothesia/src/ui/kit/interact.rs -> neothesia/src/ui/kit/focus.rs`
- 2-file cycle: `community-server/src/config.rs -> community-server/src/lib.rs -> community-server/src/config.rs`
- 2-file cycle: `neothesia-ai/src/infer.rs -> neothesia-ai/src/lib.rs -> neothesia-ai/src/infer.rs`
- 2-file cycle: `neothesia/src/output_manager/mod.rs -> neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/mod.rs`
- 2-file cycle: `devices/src/backend.rs -> devices/src/lib.rs -> devices/src/backend.rs`
- 2-file cycle: `devices/src/mic/detector.rs -> devices/src/mic/mod.rs -> devices/src/mic/detector.rs`
- 2-file cycle: `neothesia/src/scene/settings/piano_sound.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/piano_sound.rs`
- 2-file cycle: `midi-file/src/file.rs -> midi-file/src/lib.rs -> midi-file/src/file.rs`
- 2-file cycle: `midi-file/src/hands.rs -> midi-file/src/lib.rs -> midi-file/src/hands.rs`

## Communities (280 total, 18 thin omitted)

### Community 0 - "theme"
Cohesion: 0.04
Nodes (207): draw_circle(), draw_rounded_rectangle(), draw_rounded_rectangle_corners(), draw_styled(), draw_styled_ellipsized(), best_card(), best_row(), card_note() (+199 more)

### Community 1 - "WidgetId"
Cohesion: 0.03
Nodes (146): action_props(), AVATAR_D, AVATAR_GAP, AVATAR_PAD, BAR_H, BAR_INSET, BAR_W, Drag (+138 more)

### Community 2 - "text_width"
Cohesion: 0.03
Nodes (149): TextStyle, Body, BodyStrong, Caption, Display, H1, H2, H3 (+141 more)

### Community 3 - "settings/view.rs"
Cohesion: 0.05
Nodes (150): with_text_scale(), toggle_rect(), every_section_has_its_own_icon_and_a_description(), section_description(), SettingsSection, About, Accessibility, .ALL (+142 more)

### Community 4 - "display.rs"
Cohesion: 0.03
Nodes (146): action_props(), action_w(), downloaded_w(), follow_action(), follow_props(), footer_bar(), footer_parts(), hero_button_rect() (+138 more)

### Community 5 - "Context"
Cohesion: 0.02
Nodes (53): NeothesiaEvent, Back, FinishFirstRun, FreePlay, LessonRungDone, MidiInput, ResumeFromSettings, ShareToCommunity (+45 more)

### Community 6 - "devices.rs"
Cohesion: 0.03
Nodes (120): ComputerKeyboardChoice, .ALL, Manual, Match, ComputerKeyboardLayout, .ALL, Azerty, Qwerty (+112 more)

### Community 7 - "community/view.rs"
Cohesion: 0.02
Nodes (134): a_long_feed_line_wraps_to_at_most_three_lines(), ACTIONS_GAP, BANNER_H, BEST_COL_GAP, best_columns(), BEST_HINT, BEST_ROW_GAP, BEST_ROW_H (+126 more)

### Community 8 - "learn/view.rs"
Cohesion: 0.04
Nodes (127): CourseCardView, CourseTag, BuiltIn, Community, Yours, LearnView, YourCourse, a_card_click_and_its_button_open_the_course_and_share_is_only_on_shareable_ones() (+119 more)

### Community 9 - "score/view.rs"
Cohesion: 0.03
Nodes (121): part_tone(), RowData, a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), bin_tone(), hist_values(), a_link_of_one_line_keeps_its_old_gap(), acc() (+113 more)

### Community 10 - "AppState"
Cohesion: 0.05
Nodes (70): ApiError, ItemSummary, ListPage, ListQuery, PlayerSummary, Credits, JobCreated, course_server_id() (+62 more)

### Community 11 - "piano_sound.rs"
Cohesion: 0.03
Nodes (118): RoomV1, Dry, Hall, SmallRoom, TouchV1, Fixed, Hard, Normal (+110 more)

### Community 12 - "test_app"
Cohesion: 0.05
Nodes (84): ScoreSubmit, Identity, account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days(), nickname_taken_case_insensitive(), per_key_request_rate_limited() (+76 more)

### Community 13 - "course/view.rs"
Cohesion: 0.04
Nodes (117): a_locked_node_is_not_clickable(), a_mic_only_chord_lesson_says_play_anyway_with_the_warning(), a_perfect_course_has_nothing_to_polish(), a_skipped_lesson_gives_the_expected_node_and_unit_states(), ACTIONS_GAP, an_empty_course_says_so(), BACK, BACK_GAP (+109 more)

### Community 14 - "scene/create/mod.rs"
Cohesion: 0.04
Nodes (61): EditDoc, SaveTarget, New, Replace, Sidecar, selection_hand(), a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_title_change_does_not_overwrite_the_old_file() (+53 more)

### Community 15 - "song_details/view.rs"
Cohesion: 0.04
Nodes (111): TrackRole, Auto, Both, Left, Right, fit_rows(), TrackRow, a_drum_row_has_no_menu() (+103 more)

### Community 16 - "Response"
Cohesion: 0.03
Nodes (77): AppEvent, Downloaded, Shared, CommunityState, INBOX_LIMIT, ranking_on(), JobState, Response (+69 more)

### Community 17 - "profile/view.rs"
Cohesion: 0.05
Nodes (109): ach_cap(), ach_cols(), ach_count_text(), ach_shown(), ach_toggle(), CAL_COLS, CAL_ROWS, NO_RUNS (+101 more)

### Community 18 - "lesson_view.rs"
Cohesion: 0.05
Nodes (94): Identity, InstructionCard, OffersCard, TopBar, Warning, a_click_on_a_tile_picks_that_offer(), a_long_title_is_ellipsized_in_the_top_bar_and_the_cards(), BetweenPlan (+86 more)

### Community 19 - "appearance.rs"
Cohesion: 0.03
Nodes (94): access_layout(), accessibility_height(), AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, app_tile_h(), BARS, BLACK_LEFTS (+86 more)

### Community 20 - "song_details/data.rs"
Cohesion: 0.05
Nodes (77): show_song_with_loop_records_history_and_sets_a_clamped_practice_loop(), a_never_played_song_is_new_and_has_no_score(), card_data(), difficulty_tone(), format_length(), a_run_opens_song_details_for_its_song(), a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip() (+69 more)

### Community 21 - ".new"
Cohesion: 0.08
Nodes (88): id(), a_link_of_two_lines_is_one_hit_area(), disabled_icon_button_ignores_click_and_focus(), focused_button_keeps_focus_when_it_starts_loading(), loading_button_ignores_enter(), small_icon_button_has_44px_hit_area(), small_play_button_has_44px_hit_area(), tap_at() (+80 more)

### Community 22 - "design/mod.rs"
Cohesion: 0.02
Nodes (86): BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING, CHIP_HEIGHT (+78 more)

### Community 23 - "Values"
Cohesion: 0.05
Nodes (73): draw(), height(), HERO_GAP, hero_h(), HERO_PAD, Layout, layout(), licence_rows() (+65 more)

### Community 24 - "gfx/input.rs"
Cohesion: 0.05
Nodes (62): a_key_released_and_pressed_again_inside_one_frame_restarts_its_note(), a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz() (+54 more)

### Community 25 - "scene/community/mod.rs"
Cohesion: 0.06
Nodes (57): ReportReason, Broken, Copyright, Offensive, Other, ClientError, Api, Unreachable (+49 more)

### Community 26 - "sidebar.rs"
Cohesion: 0.05
Nodes (74): sidebar_click_is_reselect(), a_click_on_a_grown_device_card_hits_it_at_130(), a_locked_nav_ignores_clicks_and_unlocks(), a_long_device_name_takes_two_lines_and_ends_in_an_ellipsis(), a_long_player_name_is_cut_short_of_the_switch_button(), click_at(), device_card_click_is_reported_as_the_card(), device_card_shows_a_short_name_and_detail_in_full_at_every_size() (+66 more)

### Community 27 - "OutputManager"
Cohesion: 0.05
Nodes (27): MidiBackend, a_sync_keeps_the_bundled_bank_failure(), BankStatus, Active, Fallback, Idle, Loading, NoBank (+19 more)

### Community 28 - "score/data.rs"
Cohesion: 0.05
Nodes (66): tag_phrase(), a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_run_with_a_hand_switch_claims_no_best(), a_weak_row_reads_percent_and_main_tag(), Badge, FirstRun, NewBest (+58 more)

### Community 29 - "library/view.rs"
Cohesion: 0.05
Nodes (75): draw_image_cover(), draw_image_cover_corners(), ImageHandle, CardData, BAR_GAP, card_props(), card_template(), clear_all() (+67 more)

### Community 30 - "draw_rounded_rectangle_lines"
Cohesion: 0.06
Nodes (71): with_opacity(), draw_rounded_rectangle_lines(), draw_shadow(), draw(), draw_popover(), FreePlayView, hero_section(), card_chrome() (+63 more)

### Community 31 - "profile_picker/view.rs"
Cohesion: 0.05
Nodes (61): PlayerCard, a_row_is_scrolled_into_view(), Card, cards_are_tall_up_to_three_players_and_shrink_to_fit(), CardSize, Choice, NewPlayer, Play (+53 more)

### Community 32 - "reset"
Cohesion: 0.10
Nodes (72): ThemeKind, Dark, HighContrast, Light, escape_ignored_when_consumed_or_claimed(), begin_frame(), draw_rectangle(), end_frame() (+64 more)

### Community 33 - "overlay.rs"
Cohesion: 0.04
Nodes (73): VIRTUAL_H, VIRTUAL_W, part_width(), a_key_cap_is_as_wide_as_its_label_and_as_tall_as_a_line(), kbd_width(), a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas(), BODY_MAX_LINES, canvas() (+65 more)

### Community 34 - "settings/data.rs"
Cohesion: 0.05
Nodes (70): notice_body(), a_folder_row_has_the_last_component_as_its_name_and_a_home_relative_path(), a_missing_microphone_row_reads_as_off(), apply(), applying_range_gains_and_the_computer_keyboard_changes_the_config(), back_setup_and_calibration_leave_the_page(), built_in_folders(), built_in_folders_are_the_scanned_ones_the_player_did_not_add() (+62 more)

### Community 35 - "ApiErrorCode"
Cohesion: 0.04
Nodes (56): ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits, InvalidFile (+48 more)

### Community 36 - "FrameInput"
Cohesion: 0.04
Nodes (70): KeyCode, Backspace, Delete, Down, End, Enter, Escape, F3 (+62 more)

### Community 37 - "transcribe_view.rs"
Cohesion: 0.05
Nodes (69): Pack, a_failed_upload_that_can_be_retried_can_still_pick_other_audio(), an_unavailable_server_shows_one_message_and_a_way_back(), BACK_TO_RECORDING, balance_label(), BOTTOM, BUSY_STEPS, buy_minutes_toggles_the_packs_and_a_pack_click_names_its_id() (+61 more)

### Community 38 - "TranscribePanel"
Cohesion: 0.05
Nodes (30): failure_text(), job_answer_is_taken_whatever_the_page_shows(), transcribe_state_transitions(), TranscribeState, Done, Failed, Idle, Preparing (+22 more)

### Community 39 - "button"
Cohesion: 0.06
Nodes (61): contrast_ratio(), Color, color_from_rgba(), opacity(), WHITE, YELLOW, draw_arc(), props_of() (+53 more)

### Community 40 - "app.rs"
Cohesion: 0.05
Nodes (53): set_active_profile_dir(), a_failed_switch_keeps_only_the_name_error_in_full(), a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), a_sliding_page_never_paints_over_the_sidebar(), activate_selected_profile(), apply_deep_link(), back_from_empty_history_goes_home(), back_is_noop() (+45 more)

### Community 41 - "codec.rs"
Cohesion: 0.06
Nodes (58): bit_writer_reader_roundtrip(), BitReader, BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), COALESCE_BELOW, compute_diff() (+50 more)

### Community 42 - "create/view.rs"
Cohesion: 0.03
Nodes (71): BANNER_BODY, BANNER_H, BANNER_PAD, BANNER_TITLE, BLOCK_GAP, both(), CHIP_GAP, CLASH_TITLE (+63 more)

### Community 43 - "driver.rs"
Cohesion: 0.07
Nodes (38): auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow(), celebration_notes(), CELEBRATION_SECS, CONFIRM_REQUEST_AFTER, CONFIRM_TIMEOUT, driver_uses_its_target_octave_immediately_then_confirms() (+30 more)

### Community 44 - "pathbuf"
Cohesion: 0.07
Nodes (62): a_drill_leaves_the_accompaniment_out(), a_drill_uses_the_hands_the_player_chose(), base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver() (+54 more)

### Community 45 - "logic.rs"
Cohesion: 0.05
Nodes (61): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), default_loop(), DueNote (+53 more)

### Community 46 - "Config"
Cohesion: 0.04
Nodes (3): Config, reset_settings_keeps_folders_devices_and_flags(), setup_flag_decides_first_run()

### Community 47 - "progress/engine.rs"
Cohesion: 0.08
Nodes (40): local_day(), CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY, db(), Engine, engine_day_rollover_regenerates_and_advances_streak() (+32 more)

### Community 48 - "lumi_probe.rs"
Cohesion: 0.06
Nodes (30): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+22 more)

### Community 49 - "flatpak-cargo-generator.py"
Cohesion: 0.06
Nodes (21): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+13 more)

### Community 50 - "create/store.rs"
Cohesion: 0.07
Nodes (52): beats_to_ticks(), DRUM_CHANNEL, fixture(), hand_track(), read_single_track_splits_at_middle_c(), read_smf(), render_smf(), render_smf_unchanged_bytes() (+44 more)

### Community 51 - "config/model.rs"
Cohesion: 0.05
Nodes (49): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_a4_hz(), default_animation_offset() (+41 more)

### Community 52 - "home/data.rs"
Cohesion: 0.07
Nodes (55): a_resume_record_for_a_deleted_song_is_ignored(), build_hero(), build_recent(), build_today(), build_week(), clock(), clock_formats_minutes_and_seconds(), file_title() (+47 more)

### Community 53 - "manager.rs"
Cohesion: 0.09
Nodes (50): alsa_suffix_is_stripped_from_ids(), connects_all_enabled_ports(), DeviceManager, disable_closes_device(), duplicate_group_restarts_when_size_changes(), duplicate_names_bind_distinct_physical_ports(), duplicate_names_get_suffix(), feed_sysex() (+42 more)

### Community 54 - "theme.rs"
Cohesion: 0.06
Nodes (38): disabled_library_path(), disabled_library_path_in(), FpsTicker, InputHandler, read_players(), the_disabled_library_path_is_the_fixed_one_outside_tests(), Players, Picker (+30 more)

### Community 55 - "overlays.rs"
Cohesion: 0.04
Nodes (58): countdown_counts_3_2_1(), countdown_digit(), escape_closes_popover_before_pausing(), locked_lessons_keep_only_pause_escape_and_mute(), Shortcut, Escape, shortcut_for(), SeekBars (+50 more)

### Community 56 - "gfx/mod.rs"
Cohesion: 0.07
Nodes (48): update_and_render_use_the_same_virtual_mapping(), virtual_width_for_layout(), with_content_clip(), arc_points(), clear_background(), clear_clip(), clear_paint_offset(), clipping_applies_to_shapes_drawn_inside_it_only() (+40 more)

### Community 57 - "progress_card.rs"
Cohesion: 0.06
Nodes (53): centred(), device_toggle(), BAR_GAP, BAR_MAX_W, BAR_MIN_ROOM, chart(), CHART_CAPTION, chart_min_h() (+45 more)

### Community 58 - "Request"
Cohesion: 0.05
Nodes (43): Request, Board, CancelJob, Checkout, CreateAccount, Credits, DeleteAccount, Download (+35 more)

### Community 59 - "config/mod.rs"
Cohesion: 0.06
Nodes (40): config_round_trips_library_prefs(), config_round_trips_ui_theme(), known_devices_roundtrip(), legacy_fixed_touch_survives_first_bank_pick(), lumi_settings_are_clamped(), lumi_settings_default_when_missing(), lumi_settings_roundtrip(), mic_settings_roundtrip() (+32 more)

### Community 60 - "client.rs"
Cohesion: 0.08
Nodes (22): CreateAccount, PlayerStats, Report, Checkout, CheckoutReq, JobState, Done, Failed (+14 more)

### Community 61 - "share.rs"
Cohesion: 0.07
Nodes (45): ShareMeta, Course, duplicate(), forget_at(), key_path(), key_path_in(), keystore_round_trip(), load() (+37 more)

### Community 62 - "Config"
Cohesion: 0.05
Nodes (19): Config, env_secret(), PackConfig, PaddleEnv, Live, Sandbox, parses_packs_and_never_prints_secrets(), Secret (+11 more)

### Community 63 - "piano_roll.rs"
Cohesion: 0.06
Nodes (36): hit(), the_roll_stage_is_dark_unless_the_app_is_high_contrast(), a_click_does_not_drag_but_a_real_drag_does(), doc_end(), Drag, Box, Marker, None (+28 more)

### Community 64 - "editor.rs"
Cohesion: 0.08
Nodes (57): MAX_BPM, MIN_BPM, BAR_GAP, base(), click_at(), content(), content_card(), doc_with_selection() (+49 more)

### Community 65 - "draw_icon"
Cohesion: 0.07
Nodes (32): draw_line(), draw_triangle(), action_rects(), dialog_props(), dlg_id(), draw_share(), field_label(), label_h() (+24 more)

### Community 66 - "first_run/view.rs"
Cohesion: 0.08
Nodes (56): draw_circle_lines(), draw_wrapped(), DeviceRow, Action, AddFolder, Back, Finish, Next (+48 more)

### Community 67 - "shell_layout"
Cohesion: 0.13
Nodes (57): add_folder_is_clickable_after_the_rows_grow_at_130(), at(), a_click_on_a_sidebar_item_does_not_reach_home(), a_press_just_outside_the_content_area_never_reaches_a_widget(), frames(), home_widgets_do_click(), a_column_header_sets_the_sort(), clicking_a_card_opens_that_song() (+49 more)

### Community 68 - "switcher.rs"
Cohesion: 0.07
Nodes (45): note_text_active(), NewPlayerDialog, switch_id(), a_row_click_switches_and_a_locked_nav_closes(), AVATAR, BUTTON_GAP, BUTTON_H, escape_and_a_click_outside_close_without_reaching_the_page() (+37 more)

### Community 69 - "kit/toast.rs"
Cohesion: 0.07
Nodes (44): the_player_list_messages_fit_their_toast(), tween_reaches_target_and_snaps_with_reduce_motion(), action_click_reported_once(), at_most_four_visible(), at_time(), bottom_toast_point(), CLOSE_INSET, close_removes_toast() (+36 more)

### Community 70 - "LiveScoreTracker"
Cohesion: 0.05
Nodes (19): LiveScoreTracker, test_accuracy_calculation(), test_multiplier_effect(), test_reset(), test_score_accumulation(), StreakMilestone, Legendary, Multiplier2x (+11 more)

### Community 71 - "text.rs"
Cohesion: 0.07
Nodes (46): baseline(), BODY, context(), dimensions(), draw(), draw_spaced(), draw_text_ex(), every_character_in_the_ui_has_a_glyph() (+38 more)

### Community 72 - "bank.rs"
Cohesion: 0.07
Nodes (39): source_tag(), BankEntry, BankFormat, Sf2, Sf3, BankSource, Bundled, Folder (+31 more)

### Community 73 - "lesson_scene.rs"
Cohesion: 0.07
Nodes (26): Unit, Cell, Current, Done, Rest, NextLesson, Steps, the_top_bar_carries_the_identity_and_the_strip() (+18 more)

### Community 74 - "radius"
Cohesion: 0.07
Nodes (43): DARK, HIGH_CONTRAST, LIGHT, Palette, Rgba, black_keys_are_darker_than_white_keys_in_every_theme(), black_keys_are_detected_and_sit_between_whites(), black_x_fraction() (+35 more)

### Community 75 - "PlyPlayingScene"
Cohesion: 0.08
Nodes (11): Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, streak_pulse_restarts_only_when_the_streak_grows(), a_hit_on_time_scores_and_builds_the_streak(), a_wrong_key_scores_nothing_and_leaves_the_streak(), after_a_switch_only_the_notes_due_since_are_measured() (+3 more)

### Community 76 - "Icon"
Cohesion: 0.04
Nodes (56): Icon, Accessibility, Back, Check, ChevronDown, ChevronRight, Clock, Close (+48 more)

### Community 77 - "studio.rs"
Cohesion: 0.04
Nodes (47): ALL, ALL_STYLES, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL (+39 more)

### Community 78 - "images.rs"
Cohesion: 0.08
Nodes (35): a_failed_decode_is_never_retried_even_after_eviction(), a_request_ends_as_missing_when_the_decoder_thread_did_not_start(), cache_broken_png_becomes_missing(), cache_missing_file_becomes_missing(), cache_text_file_becomes_missing(), CANCELLED, cover_seed(), Ready (+27 more)

### Community 79 - "hashmap"
Cohesion: 0.07
Nodes (21): MidirBackend, MidirHandle, MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair() (+13 more)

### Community 80 - "playing/mod.rs"
Cohesion: 0.10
Nodes (40): a_jump_back_does_not_sound_the_place_just_left(), a_lesson_rung_keeps_its_own_rule_for_sound(), a_run_with_a_switch_is_not_ranked_kept_or_a_best(), a_switch_before_the_first_note_leaves_the_run_clean(), a_track_hidden_on_the_song_page_shows_once_it_is_played(), both_hands_leave_the_violins_to_the_game(), first_unhit_match(), flash_alpha() (+32 more)

### Community 81 - "lesson_data.rs"
Cohesion: 0.10
Nodes (46): Rung, a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best() (+38 more)

### Community 82 - "profile/data.rs"
Cohesion: 0.09
Nodes (50): all_achievements(), AchievementView, CalendarDay, ProfileSnapshot, Totals, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today(), a_new_player_builds_without_panicking() (+42 more)

### Community 83 - "course/data.rs"
Cohesion: 0.09
Nodes (48): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+40 more)

### Community 84 - "SettingRow"
Cohesion: 0.08
Nodes (41): device_row(), draw(), Field, Main, Song, FIELDS, height(), Layout (+33 more)

### Community 85 - "SettingsInteraction"
Cohesion: 0.04
Nodes (48): SettingsInteraction, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice, CreateLocalProfile (+40 more)

### Community 86 - "session.rs"
Cohesion: 0.08
Nodes (38): rgb565(), ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload(), BEGIN_RESEND, CHALLENGE_MAGIC (+30 more)

### Community 87 - "challenges.rs"
Cohesion: 0.09
Nodes (52): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+44 more)

### Community 88 - "with_reduce_motion"
Cohesion: 0.09
Nodes (38): home_draws_with_reduce_motion(), gallery_draws_every_page_in_every_theme_with_reduce_motion(), confirm_focuses_safe_choice(), danger_dialog_ignores_scrim_click(), danger_dialog_without_secondary_gets_cancel_and_focuses_it(), dialog(), dialog_blocks_page_pointer_and_tab(), dialog_buttons_ignore_pointer_until_content_is_drawn() (+30 more)

### Community 89 - "hands.rs"
Cohesion: 0.09
Nodes (49): a_busy_track_entering_late_is_left_out_of_an_orchestra(), a_busy_violin_entering_late_is_not_a_hand(), a_left_chord_reaching_past_middle_c_stays_left(), a_piano_covering_the_song_wins_over_a_few_more_instruments(), a_piano_in_just_over_half_the_windows_keeps_the_hands(), a_single_early_track_leaves_all_tracks_eligible(), a_single_line_melody_is_all_right(), a_small_late_piano_is_not_both_hands_over_a_full_orchestra() (+41 more)

### Community 90 - "learn/data.rs"
Cohesion: 0.09
Nodes (48): PracticePart, New, Review, WarmUp, a_brand_new_player_gets_the_first_lesson(), a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state(), a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan(), a_starter_with_one_pass_gets_a_new_step_with_its_meta() (+40 more)

### Community 91 - "SortPreference"
Cohesion: 0.05
Nodes (40): user_courses_dir(), to_db_maps_fields_and_trims_search(), DatabaseError, PathNotSet, SongNotFound, Sqlite, default_db_path(), init_song_library() (+32 more)

### Community 92 - "draw"
Cohesion: 0.07
Nodes (37): Tab, Courses, Players, Songs, a_failed_load_keeps_the_page_open_with_the_message(), a_profile_answer_is_used_only_while_it_is_the_one_loading(), player(), players_follow_toggle_updates_row() (+29 more)

### Community 93 - "routes/scores.rs"
Cohesion: 0.09
Nodes (30): Board, BoardEntry, Scope, All, Following, ScoreAck, board(), BOARD_TOP (+22 more)

### Community 94 - "recorder.rs"
Cohesion: 0.10
Nodes (36): build_run(), build_run_matches_presses(), DOUBLED_NOTE_SECS, drill_key(), DRILL_PREFIX, drill_runs_have_their_own_history(), expected_notes(), expected_notes_only_what_the_player_plays() (+28 more)

### Community 95 - "DeviceSettings"
Cohesion: 0.08
Nodes (39): classify_lumi_case_insensitive(), default_settings_rules(), legacy_input_matches_normalised(), Capabilities, classify(), default_settings(), DeviceInfo, DeviceKind (+31 more)

### Community 96 - "Metre"
Cohesion: 0.06
Nodes (20): clicks_accent_and_six_eight(), clicks_between(), count_in_duration(), interval_secs(), Metre, .ALL, FourFour, SixEight (+12 more)

### Community 97 - "profiles.rs"
Cohesion: 0.09
Nodes (33): a_failed_new_player_leaves_no_phantom(), a_target_whose_database_cannot_open_is_not_selected(), active_and_default_profiles_cannot_be_deleted(), ACTIVE_FILE, corrupt_registry_is_backed_up_and_the_players_on_disk_return(), DATABASE_FILE, level_of(), open_data() (+25 more)

### Community 98 - "library/data.rs"
Cohesion: 0.06
Nodes (47): an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, card_difficulty_length_and_score(), CARD_MIN_W, card_shows_composer_else_folder(), catalog() (+39 more)

### Community 99 - "Result"
Cohesion: 0.10
Nodes (4): DatabaseConnection, Result, SongRepository, SqliteSongRepository

### Community 100 - "infer.rs"
Cohesion: 0.08
Nodes (24): TranscribedNote, Args, print_help(), decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), deframe(), enframe() (+16 more)

### Community 101 - "synth_backend.rs"
Cohesion: 0.09
Nodes (23): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), SAMPLES_SIZE (+15 more)

### Community 102 - "props"
Cohesion: 0.13
Nodes (46): a_download_click_sends_the_download_and_downloaded_rows_have_no_button(), a_failed_profile_offers_retry_for_the_same_player(), a_follow_click_asks_to_follow_and_a_following_click_to_unfollow(), a_row_click_opens_that_profile_and_the_button_does_not(), a_tab_click_reports_the_tab_and_switching_sends_one_list_request(), account(), CardParts, choosing_the_other_sort_asks_for_it() (+38 more)

### Community 103 - "community/data.rs"
Cohesion: 0.08
Nodes (45): BestSong, best(), BestRowView, days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), downloads_label(), feed_lines_and_meta() (+37 more)

### Community 104 - "path"
Cohesion: 0.08
Nodes (36): ItemKind, Course, Song, account_key(), credits(), credits_grant(), kind_str(), open_db() (+28 more)

### Community 105 - "src/transcribe.rs"
Cohesion: 0.08
Nodes (27): DAY, RtenTranscriber, sha_mismatch_refuses_load(), cleanup_expired(), cost_minutes(), db(), fail_and_refund(), job_row() (+19 more)

### Community 106 - "DeviceId"
Cohesion: 0.09
Nodes (23): id(), DeviceEvent, Connected, Disconnected, Midi, SysEx, DeviceId, computer_keyboard_has_no_settings_and_still_reaches_scene_and_synth() (+15 more)

### Community 107 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 108 - "analysis.rs"
Cohesion: 0.11
Nodes (42): bars(), Count, counts_for_progress(), course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE, MAX_SECTION_BARS (+34 more)

### Community 109 - "mic_calibration/view.rs"
Cohesion: 0.08
Nodes (40): a_result_buttons_retry_and_accept(), BEAT, BEAT_GAP, beat_gap(), beats(), BODY_W, button_row(), C4_KEY (+32 more)

### Community 110 - "MidiTrack"
Cohesion: 0.09
Nodes (34): a_format_0_file_gets_one_track_per_channel(), a_one_channel_format_0_file_is_unchanged(), format_0(), MidiFile, only_channel_10_is_drums(), parse_time_signatures(), splitting_leaves_the_measures_as_they_were(), time_signatures_parsed() (+26 more)

### Community 111 - "events.rs"
Cohesion: 0.07
Nodes (31): disturbed_runs_are_not_timed(), run_timed(), ACTIVE_WINDOW_SECS, ActivityTracker, Feature, Freeplay, ImportedBank, Lumi (+23 more)

### Community 112 - "song_details/mod.rs"
Cohesion: 0.08
Nodes (30): board_mode(), board_mode_selection(), Overflow, EditRecording, overflow_item_visibility(), overflow_items(), Share, sync_visibility() (+22 more)

### Community 113 - "SettingsScene"
Cohesion: 0.09
Nodes (18): base_dir(), community_songs_dir(), scan_directories(), recordings_dir(), BankLabel, Enumerations, other_choices_are_not_profile_actions(), profile_action() (+10 more)

### Community 114 - "progress/store.rs"
Cohesion: 0.11
Nodes (37): database_with_xp(), add_xp_event(), clear_resume(), clear_resume_for(), clearing_for_a_song_keeps_the_record_of_another_song(), count_xp_events(), DayRow, decode_kind() (+29 more)

### Community 115 - "src/course/mod.rs"
Cohesion: 0.09
Nodes (27): parse_course(), parse_course_accepts_community_song_without_file(), drill_lesson(), drill_lesson_bar_range_and_hand(), drill_lesson_takes_the_time_signature_of_its_first_bar(), lesson_song(), n(), render_bpm_120_halves_times() (+19 more)

### Community 116 - "MidiNote"
Cohesion: 0.08
Nodes (14): split_hands(), split_points(), State, step(), MidiNote, NoteList, TrackChannelConfig, test_waterfall_renderer_creation() (+6 more)

### Community 117 - "database.rs"
Cohesion: 0.13
Nodes (34): add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, InitializationFailed, each_new_sort_orders_a_four_song_fixture(), find_song_id_by_path_matches_upserted_song() (+26 more)

### Community 118 - "Sonicthesia"
Cohesion: 0.08
Nodes (22): canvas_frame(), Sonicthesia, WindowState, mouse_position(), get_time(), screen_height(), screen_size(), screen_width() (+14 more)

### Community 119 - "song_details/progress.rs"
Cohesion: 0.10
Nodes (39): coach_text(), coach_text_examples(), main_trouble(), RunPoint, WeakSection, weak(), a_weak_passage_keeps_the_newest_eight_runs_oldest_first(), bars() (+31 more)

### Community 120 - "EffectsManager"
Cohesion: 0.08
Nodes (4): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback

### Community 121 - "LessonProgress"
Cohesion: 0.13
Nodes (29): course(), is_unlocked(), lesson(), LessonProgress, migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews(), skipping_marks_the_lesson_and_keeps_its_record() (+21 more)

### Community 122 - "doc.rs"
Cohesion: 0.10
Nodes (32): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+24 more)

### Community 123 - "mic_filter.rs"
Cohesion: 0.11
Nodes (30): all_notes_off_and_clear_release_guard(), cc(), clear_output(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay() (+22 more)

### Community 124 - "piano_keyboard.rs"
Cohesion: 0.07
Nodes (15): KeyboardTheme, NoteColor, OctaveTheme, ThemeName, Classic, Modern, Neon, Pastel (+7 more)

### Community 125 - "timeline.rs"
Cohesion: 0.10
Nodes (30): drag_loop_handle(), LoopHandle, End, Start, a_press_on_the_loop_handle_beside_the_track_counts(), Drag, Handle, Seek (+22 more)

### Community 126 - "create/data.rs"
Cohesion: 0.09
Nodes (34): a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline(), entry() (+26 more)

### Community 127 - "CoursePage"
Cohesion: 0.11
Nodes (28): CoursePage, Finish, UiState, a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None (+20 more)

### Community 128 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 129 - "ladder.rs"
Cohesion: 0.11
Nodes (23): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+15 more)

### Community 130 - "PianoKeyboardRenderer"
Cohesion: 0.10
Nodes (9): Vec2, InputSource, Gamepad, Keyboard, Midi, Mouse, KeyAnimation, PianoKeyboardRenderer (+1 more)

### Community 131 - "LibraryQuery"
Cohesion: 0.10
Nodes (26): catalog_without_dirs_puts_everything_in_my_folders(), filter_source(), slot(), a_pending_source_is_read_once(), a_symlinked_config_dir_still_matches_canonical_song_paths(), apply_source(), counts_and_apply_source(), dirs() (+18 more)

### Community 132 - "capture.rs"
Cohesion: 0.10
Nodes (8): AudioTap, cpal_capture_fails_gracefully_without_device(), CpalCapture, mic_tap_never_blocks(), open_stream(), Pending, START_TIMEOUT, TapSender

### Community 133 - "record.rs"
Cohesion: 0.07
Nodes (22): MIC_ID, MicStatus, Off, Running, Starting, Unavailable, PRESSURE_HISTORY_LEN, bar_beat() (+14 more)

### Community 134 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 135 - "HandSelection"
Cohesion: 0.09
Nodes (20): DifficultyLevel, Easy, Hard, Medium, HandSelection, Both, Left, Right (+12 more)

### Community 136 - "SynthConfig"
Cohesion: 0.12
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 137 - "popovers.rs"
Cohesion: 0.09
Nodes (31): GAIN_MAX, Modal, None, Pause, Settings, Volume, FALL_DEFAULT, fall_from_unit() (+23 more)

### Community 138 - "Rect"
Cohesion: 0.22
Nodes (33): at_1440_the_link_drops_under_the_button_when_the_row_is_full(), audio_card(), busy(), button_w(), cancel_button(), cost_card(), every_primary_action_reports_its_click(), failed() (+25 more)

### Community 139 - "free_play/view.rs"
Cohesion: 0.09
Nodes (30): SoundLabel, the_default_bank_reads_bundled_piano(), a_press_outside_the_open_popover_closes_it(), controls(), DIVIDER_GAP, drawn(), free_play_layout(), free_play_layout_holds_at_every_width() (+22 more)

### Community 140 - "note_map.rs"
Cohesion: 0.12
Nodes (28): Hand, Left, Right, a_note_fills_three_columns_and_the_rows_it_spans(), build(), cells(), COLUMNS, each_hand_is_scaled_to_its_own_range() (+20 more)

### Community 141 - "Route"
Cohesion: 0.07
Nodes (22): Route, Community, Courses, Create, FreePlay, Home, Library, Practice (+14 more)

### Community 142 - "PlanState"
Cohesion: 0.09
Nodes (21): BoardMode, Local, Ranked, SignedOut, leaving_play_restores_the_new_modes_speed(), PlanState, session_for_each_mode(), set_loop_clamps_to_the_song_and_switches_to_practice() (+13 more)

### Community 143 - "sound/loader.rs"
Cohesion: 0.15
Nodes (22): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank(), load_bank_checked() (+14 more)

### Community 144 - "tests/transcriptions.rs"
Cohesion: 0.26
Nodes (24): app(), audio_files(), bal(), cancel_queued_refunds(), cost_computed_server_side(), expired_results_are_deleted(), failed_job_refunds_and_deletes_audio(), FakeTranscriber (+16 more)

### Community 145 - "ListState"
Cohesion: 0.08
Nodes (23): Sort, New, Popular, ListAction, Download, Next, Prev, Report (+15 more)

### Community 146 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (22): add_entry(), ADMIN, apply_adjustment(), balance(), CHARGEBACK, checkout_of(), credit_purchase(), FREE (+14 more)

### Community 147 - "LumiSession"
Cohesion: 0.12
Nodes (12): LumiSession, Packet, SessionState, Challenging, Ended, Failed, Handshaking, Idle (+4 more)

### Community 148 - "props"
Cohesion: 0.13
Nodes (31): RecordingRowView, TakeView, CountIn, Recording, a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe(), banner(), banner_buttons(), content() (+23 more)

### Community 149 - "SongEntry"
Cohesion: 0.14
Nodes (29): a_covered_card_asks_for_its_cover_once_only_when_visible(), arrow_keys_move_between_cards_including_the_next_row(), bach(), catalog_of(), clear_filters_resets_everything_but_sort_and_view(), click_at(), empty_buttons(), enter_on_a_focused_card_opens_it() (+21 more)

### Community 150 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 151 - "OutputDescriptor"
Cohesion: 0.08
Nodes (8): ActiveNote, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo, OutputDescriptor, DummyOutput, MidiOut, Synth

### Community 152 - "SimDevice"
Cohesion: 0.12
Nodes (18): checksum(), misc(), PROGRAM, apply_data_change(), parse_host(), payload_of(), Rx, Begin (+10 more)

### Community 153 - ".build"
Cohesion: 0.13
Nodes (13): a_config_with_a_path_saves_there(), folders_roundtrip_through_file(), Model, old_file_without_new_fields_keeps_folders(), parallel_saves_never_leave_a_corrupt_file(), reset_keeps_saving_to_the_same_file(), temp_dir(), test_configs_never_write() (+5 more)

### Community 154 - "library/mod.rs"
Cohesion: 0.09
Nodes (17): Debounce, debounce_fires_once_after_150ms_of_quiet(), a_click_keeps_its_song_when_the_list_reorders(), a_running_scan_with_no_report_shows_the_scanning_state(), entry(), open_event(), opening_a_missing_file_gives_no_event(), PlySongLibraryScene (+9 more)

### Community 155 - "Rect"
Cohesion: 0.18
Nodes (27): a_running_take_locks_the_landing_links_and_modes(), RecordSettings, an_unusable_input_cannot_be_chosen(), click(), click_with(), CreateUi, discard_is_the_danger_action_and_keep_editing_has_the_focus(), discard_spec() (+19 more)

### Community 156 - "community-server/src/main.rs"
Cohesion: 0.08
Nodes (25): Admin, Ban, Credits, CreditsGrant, Hide, Reports, Scores, ScoresRemove (+17 more)

### Community 157 - "factory.rs"
Cohesion: 0.11
Nodes (28): frame(), BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode, Night (+20 more)

### Community 158 - "SaveForm"
Cohesion: 0.13
Nodes (24): MAX_TEXT, FormAction, Cancel, None, Replace, Save, SaveAsNew, SaveForm (+16 more)

### Community 159 - "drawn_at_scale"
Cohesion: 0.21
Nodes (27): the_page_text_stays_inside_its_cards_at_every_text_size(), first_run_text_stays_clear_at_every_text_size(), texts_stay_inside_their_panels_at_every_text_scale(), home_text_stays_inside_its_boxes_at_every_text_size(), page_states(), tab_goes_search_then_free_play_then_resume(), today_practice_shows_the_current_step_at_every_text_size(), library_text_is_whole_and_apart_at_every_text_size() (+19 more)

### Community 160 - "LibrarySort"
Cohesion: 0.08
Nodes (24): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+16 more)

### Community 161 - "scanner.rs"
Cohesion: 0.18
Nodes (17): a_cancelled_scan_keeps_indexed_songs_and_removes_none_it_did_not_reach(), all_songs(), CancelAtFirst, corrupt_midi_is_skipped(), index_adds_midi_files(), missing_dir_is_ignored(), ProgressCallback, recordings_are_titled_from_the_folder_captured_for_the_scan() (+9 more)

### Community 162 - "Key"
Cohesion: 0.09
Nodes (11): Box2D, Point, Rect, Size, Key, KeyKind, Neutral, Sharp (+3 more)

### Community 163 - "advice.rs"
Cohesion: 0.15
Nodes (19): Advice, learn_runs_do_not_hide_older_timed_ones(), PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice() (+11 more)

### Community 164 - "resources.rs"
Cohesion: 0.15
Nodes (26): settings_present(), settings_present_counts_new_or_legacy_file(), ACTIVE_PROFILE_DIR, bundled_resource_path(), choose_settings_path(), choose_user_dir(), default_profile_can_keep_a_legacy_settings_path_while_new_profiles_are_isolated(), default_sf2() (+18 more)

### Community 165 - "mic_calibration/data.rs"
Cohesion: 0.11
Nodes (25): SILENCE_SECS, a_click_note_ends_after_its_length(), Action, Accept, Cancel, OpenMidiSettings, Retry, Start (+17 more)

### Community 166 - "track.rs"
Cohesion: 0.16
Nodes (9): pulse_to_duration(), TempoEvent, TempoTrack, build(), EventsBuilder, MidiEvent, NoteInfo, ProgramEvent (+1 more)

### Community 167 - "form.rs"
Cohesion: 0.16
Nodes (25): Restore, modal_body_w(), a_non_dismissable_modal_still_claims_escape(), escape_dismisses_only_when_dismissable(), form_modal(), form_modal_body(), form_modal_rect(), FORM_PAD (+17 more)

### Community 168 - "bar_layout"
Cohesion: 0.11
Nodes (27): Catalog, filter_bar_level(), Level, .ALL, L0, L1, L2, L3 (+19 more)

### Community 169 - "playing/snapshots.rs"
Cohesion: 0.11
Nodes (22): lesson_play(), over_the_song(), PHRASE_BEATS, phrase_song(), PHRASES, pose(), render_shot(), scene_for() (+14 more)

### Community 170 - "tests/credits.rs"
Cohesion: 0.27
Nodes (23): adjustment(), adjustment_total(), admin_grant(), bal(), chargeback_can_go_negative(), checkout_returns_url_with_custom_data(), free_minutes_granted_once(), hook() (+15 more)

### Community 171 - "src/bars.rs"
Cohesion: 0.15
Nodes (13): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+5 more)

### Community 172 - "router.rs"
Cohesion: 0.18
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 173 - "courses/mod.rs"
Cohesion: 0.18
Nodes (18): hit_window_song_secs(), body(), chord_warning_only_mic_only(), focus(), HandFocus, hit_window_constant_in_real_time(), HIT_WINDOW_SECS, keys_outside_the_keyboard_are_not_expected() (+10 more)

### Community 174 - "SortPreference"
Cohesion: 0.09
Nodes (15): FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc, LastPlayedAsc (+7 more)

### Community 175 - "transition.rs"
Cohesion: 0.12
Nodes (21): begin_frame(), ease_out_cubic(), end_frame(), has(), reset(), Tween, Tweens, value() (+13 more)

### Community 176 - "src/create/transcribe.rs"
Cohesion: 0.13
Nodes (24): audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), IMPORT_BPM, max_samples(), MAX_SECS (+16 more)

### Community 177 - "waterfall/mod.rs"
Cohesion: 0.16
Nodes (7): NoteVisual, Waterfall, WaterfallConfig, WaterfallNote, WaterfallRenderer, Waterfall2D, KeyboardLayout

### Community 178 - "server_url"
Cohesion: 0.11
Nodes (16): built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve(), server_url() (+8 more)

### Community 179 - "take.rs"
Cohesion: 0.24
Nodes (15): early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes(), MAX_TAKE, mic_offset_shifts_earlier(), off(), on() (+7 more)

### Community 180 - "results.rs"
Cohesion: 0.15
Nodes (19): ScoreData, MidiFileParser, MidiParser, ParseError, InvalidMidi, IoError, MidiError, a_one_hand_run_updates_stats_but_saves_no_high_score() (+11 more)

### Community 181 - "achievements.rs"
Cohesion: 0.14
Nodes (17): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+9 more)

### Community 182 - "KeyboardRange"
Cohesion: 0.12
Nodes (7): KEY_AIS, KEY_CIS, KEY_DIS, KEY_FIS, KEY_GIS, KeyboardRange, KeyId

### Community 183 - "OxiEngine"
Cohesion: 0.22
Nodes (3): OxiEngine, Presets, BankPayload

### Community 184 - "github.rs"
Cohesion: 0.18
Nodes (20): branch_names_become_one_path_segment(), branch_sha(), encode_segment(), fields(), gh(), is_sha(), latest_build(), open_prs() (+12 more)

### Community 185 - "f"
Cohesion: 0.20
Nodes (20): f(), clamp_speed(), notes_to_real_time(), song_time_scales_to_real_time(), brightness_scales(), dim_then_full_then_off(), flash_overrides(), inp() (+12 more)

### Community 186 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 187 - "ShareForm"
Cohesion: 0.17
Nodes (14): ShareTarget, Course, Song, prepare_share(), course_form_mentions_its_songs(), form(), meta_cleans_tags_and_carries_rights(), needs_a_title() (+6 more)

### Community 188 - "nav.rs"
Cohesion: 0.21
Nodes (11): back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), History, history_is_bounded(), History<P>, P, Page (+3 more)

### Community 189 - "vh"
Cohesion: 0.16
Nodes (6): file_name(), keyboard(), render_shot(), write_free_play_pngs(), vh(), vw()

### Community 190 - "routes/accounts.rs"
Cohesion: 0.21
Nodes (16): Account, ServerInfo, account_by_key(), account_by_nickname(), ACCOUNT_COLS, account_row(), AccountRow, init() (+8 more)

### Community 191 - "profile/mod.rs"
Cohesion: 0.13
Nodes (8): clock_now(), a_deleted_song_or_file_opens_nothing(), community_enabled(), open_run_event(), ProfileScene, repo_with_song(), RUNS_LOADED, today_weekday()

### Community 192 - "midi-io/src/lib.rs"
Cohesion: 0.13
Nodes (6): InitError, MidiOutputManager, MidiOutputPort, SendError, InvalidData, Other

### Community 193 - "build.yml"
Cohesion: 0.11
Nodes (21): runs-on, steps, runs-on, steps, concurrency, cancel-in-progress, group, jobs (+13 more)

### Community 194 - "frame_stats.rs"
Cohesion: 0.15
Nodes (15): Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval(), Summary (+7 more)

### Community 195 - "sound/engine.rs"
Cohesion: 0.14
Nodes (21): PreviewRun, ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL (+13 more)

### Community 196 - "routes/players.rs"
Cohesion: 0.19
Nodes (15): FeedItem, PlayerProfile, VISIBLE, BEST_SONGS, count(), escape_like(), feed(), FEED_DAYS (+7 more)

### Community 197 - "DeviceManager<B>"
Cohesion: 0.15
Nodes (4): DeviceManager<B>, FakeCapture, AudioCapture, AudioSink

### Community 198 - "background_scan.rs"
Cohesion: 0.15
Nodes (10): background_scan_reports_count(), BackgroundScan, dropping_a_scan_cancels_it(), EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), Shared, should_emit() (+2 more)

### Community 199 - "mic_calibration.rs"
Cohesion: 0.15
Nodes (20): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, clicks(), IGNORED_CLICKS, latency_from_onsets(), latency_median_ignores_first_two() (+12 more)

### Community 200 - "progress/streak.rs"
Cohesion: 0.18
Nodes (20): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), day_counts_rules(), days(), freeze_day_does_not_advance_counter(), longest_kept_after_reset() (+12 more)

### Community 201 - "xp.rs"
Cohesion: 0.24
Nodes (20): counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key(), lesson_xp() (+12 more)

### Community 202 - "ScoreScene"
Cohesion: 0.12
Nodes (10): Pending, Back, BackToSong, Library, Retry, ScoreScene, song_title(), VsBest (+2 more)

### Community 203 - "StarRating"
Cohesion: 0.10
Nodes (8): ScoreResult, StarRating, .FIVE, .FOUR, .ONE, .THREE, .TWO, .ZERO

### Community 204 - "HostMessage"
Cohesion: 0.12
Nodes (16): dc(), DeviceCommand, BeginApiMode, EndApiMode, Ping, RequestTopology, HostMessage, ConfigRequest (+8 more)

### Community 205 - "tags.rs"
Cohesion: 0.24
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 206 - "Step"
Cohesion: 0.12
Nodes (12): FirstRun, next_and_back_stop_at_the_ends(), Outcome, Finished, skip_all_finishes_from_any_step(), Step, .ALL, Done (+4 more)

### Community 207 - "first_run/mod.rs"
Cohesion: 0.22
Nodes (10): escape_closes_the_output_menu_before_going_back(), fixture_folders(), fixture_outputs(), OUTPUT_REFRESH, render_png(), rows(), run(), run_with() (+2 more)

### Community 208 - "run_summary.rs"
Cohesion: 0.20
Nodes (14): NoteOutcome, Hit, Miss, NoteRecord, mmss(), no_hits_means_no_offset(), note(), note_at_the_very_end_lands_in_the_last_slice() (+6 more)

### Community 209 - "hud_layout"
Cohesion: 0.23
Nodes (10): controls(), hud_layout(), hud_layout_grows_with_text_scale(), hud_layout_holds_at_every_text_scale_and_width(), hud_layout_holds_at_every_width(), layout_controls_are_big_enough_and_inside(), layout_controls_do_not_overlap(), Rect (+2 more)

### Community 211 - "octave.rs"
Cohesion: 0.22
Nodes (12): BASE_NOTE, ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s() (+4 more)

### Community 212 - "learn/mod.rs"
Cohesion: 0.23
Nodes (15): LessonKey, TodayState, Done, FirstLesson, a_session_starts_its_first_step_and_queues_the_rest(), is_start(), key(), start_lesson() (+7 more)

### Community 213 - "fallback.rs"
Cohesion: 0.25
Nodes (17): a_missing_selection_falls_back_to_the_bundled_bank(), failed_banks_are_skipped(), no_bank_anywhere_is_nothing(), no_selection_plays_the_bundled_bank(), only(), p(), Plan, plan() (+9 more)

### Community 214 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 215 - "TextInput"
Cohesion: 0.21
Nodes (10): CommunityUi, a_screen_can_tell_that_a_text_field_has_the_keyboard(), click_focused_field_shows_ring(), field_frame(), focus_field(), max_chars_and_allow_filter(), TextInput, type_in_edge_cases() (+2 more)

### Community 216 - "Version"
Cohesion: 0.25
Nodes (4): download(), reset_removes_only_the_data_and_settings(), stamp_needs_the_executable_and_the_same_version(), Version

### Community 217 - "hand_roles.rs"
Cohesion: 0.21
Nodes (8): hand_map(), letter(), parse(), roles_for_another_number_of_tracks_fall_back_to_detection(), saved_roles_come_back_when_the_song_is_loaded_again(), SCHEMA, song(), SqliteSongRepository

### Community 218 - "Op"
Cohesion: 0.12
Nodes (16): Op, Account, Download, Feed, Following, Info, List, Players (+8 more)

### Community 219 - "toasts.rs"
Cohesion: 0.21
Nodes (10): celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS, toast_text() (+2 more)

### Community 220 - "landing_layout"
Cohesion: 0.17
Nodes (16): balance_w(), chip_stacked(), head_block(), header_h(), landing_layout(), link_beside(), max_rows(), record_need() (+8 more)

### Community 221 - "free_play/data.rs"
Cohesion: 0.15
Nodes (13): Action, Close, CloseVolume, NextSound, PreviousSound, SetGain, ToggleVolume, DEFAULT_BANK (+5 more)

### Community 222 - "SettingsUi"
Cohesion: 0.19
Nodes (8): Confirm, DeleteAccount, DeleteProfile, Forget, RemoveBank, RemoveFolder, Reset, SettingsUi

### Community 223 - "models.rs"
Cohesion: 0.23
Nodes (11): HighScoreEntry, RecentRun, RecentSong, relative_time(), relative_times(), run(), run_meta(), run_meta_examples() (+3 more)

### Community 224 - "CardModel"
Cohesion: 0.14
Nodes (14): CardModel, Between, Drill, Instruction, Offers, Result, Action, Back (+6 more)

### Community 225 - "Control"
Cohesion: 0.14
Nodes (12): Hud, Control, Close, Hands, Loop, Play, Settings, SpeedMinus (+4 more)

### Community 226 - "super"
Cohesion: 0.21
Nodes (5): build_schedule(), connect_midi_out(), main(), pulse_to_duration(), MidiOutputConnection

### Community 227 - "CalStep"
Cohesion: 0.19
Nodes (14): a_finished_calibration_is_its_result(), a_result_offers_accept_only_when_calibrated(), a_running_calibration_follows_its_phase(), an_opening_microphone_shows_starting_until_it_runs(), an_unavailable_microphone_shows_its_reason(), cal_step(), CalStep, GetReady (+6 more)

### Community 228 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 229 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 230 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 231 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 232 - "text_scale"
Cohesion: 0.17
Nodes (11): default_text_scale_leaves_specs_unchanged(), Family, Inter, Sora, text_scale(), text_scale_130_scales_size_and_line_height(), text_scale_is_restored_after_a_panic(), text_scale_override_does_not_leak() (+3 more)

### Community 233 - ".apply"
Cohesion: 0.28
Nodes (3): job_file_round_trip(), JobFile, unix_now()

### Community 234 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 235 - "new_player.rs"
Cohesion: 0.23
Nodes (11): validate_name(), body_h(), cancel_id(), create_id(), field_id(), NAME_ERROR, NAME_MAX_CHARS, NewPlayerAction (+3 more)

### Community 236 - "song.rs"
Cohesion: 0.21
Nodes (11): ChannelConfig, ChannelMode, Alone, Assist, Listen, PlayMode, Learn, Play (+3 more)

### Community 237 - "tone.rs"
Cohesion: 0.26
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 238 - "GalleryPage"
Cohesion: 0.17
Nodes (10): GalleryPage, .ALL, Controls, Display, Media, Overlays, Settings, Stage (+2 more)

### Community 239 - "try-pr/src/args.rs"
Cohesion: 0.29
Nodes (11): Args, bad_flag_and_two_targets_are_refused(), flags_and_target_in_any_order(), number_is_a_pr_and_anything_else_a_branch(), parse(), parse_strs(), parse_target(), Target (+3 more)

### Community 241 - "GridLayout"
Cohesion: 0.26
Nodes (7): cards_in_rows_stop_at_the_last_card(), fit_gives_the_scrollbar_gutter_only_when_scrolling(), five_thousand_songs_only_show_a_screenful(), GridLayout, layout(), layout_fills_the_width_and_counts_rows(), visible_rows_follow_the_scroll_offset()

### Community 242 - "BuildState"
Cohesion: 0.21
Nodes (11): build_state(), build_state_looks_at_this_commit_from_this_repo(), BuildState, Failed, None, Ready, Running, parse_runs() (+3 more)

### Community 243 - "Offer"
Cohesion: 0.18
Nodes (11): Offer, KeepTrying, LearnMode, OneHand, SlowDown, Glyph, Again, LearnMode (+3 more)

### Community 244 - "neothesia"
Cohesion: 0.35
Nodes (11): community-proto, community-server, course-model, devices, lumi, midi-file, midi-io, neothesia (+3 more)

### Community 245 - "try-pr/src/main.rs"
Cohesion: 0.27
Nodes (5): workspace_root(), main(), prompt(), run(), short()

### Community 246 - "src/local.rs"
Cohesion: 0.22
Nodes (4): dir_name(), EXE, folder_names_are_safe(), git()

### Community 247 - "HandMap"
Cohesion: 0.29
Nodes (3): HandMap, key(), NoteKey

### Community 249 - "neothesia/src/utils/mod.rs"
Cohesion: 0.22
Nodes (4): Point, Rect, Size, BoxFuture

### Community 251 - "Leave"
Cohesion: 0.22
Nodes (7): back_names_the_page_the_lesson_was_started_from(), Leave, Back, Course, Home, Learn, Song

### Community 252 - "row_parts"
Cohesion: 0.36
Nodes (7): Cols, cols_of(), row_parts(), row_parts_with(), RowParts, the_rail_hides_the_tempo_and_edited_columns_and_the_text_gets_the_room(), the_recordings_cap_at_three_and_two_on_the_rail()

### Community 253 - "CalibrationResult"
Cohesion: 0.29
Nodes (6): CalibrationResult, NoNotes, Ok, TooInconsistent, ok(), write_mic_pngs()

### Community 254 - "share_dialog"
Cohesion: 0.29
Nodes (7): DialogAction, Cancel, None, Submit, error_lines(), error_row_h(), share_dialog()

### Community 255 - "LibraryState"
Cohesion: 0.29
Nodes (7): library_state(), LibraryState, NoFolders, NoResults, Scanning, Songs, state_order_is_scanning_then_empty_then_no_results_then_songs()

### Community 256 - "AchFilter"
Cohesion: 0.33
Nodes (5): AchFilter, All, .LABELS, Locked, Unlocked

### Community 257 - "ThemePreset"
Cohesion: 0.33
Nodes (6): ALL_THEMES, CLASSIC_LIGHT, DARK_PRO, HIGH_CONTRAST, SONIC_OBSIDIAN, ThemePreset

### Community 258 - "is_calibration_onset"
Cohesion: 0.33
Nodes (3): is_calibration_onset(), only_middle_c_counts_as_onset(), only_a_microphone_c4_counts_as_an_onset()

### Community 261 - "Chosen"
Cohesion: 0.33
Nodes (6): song_from_row(), Chosen, Dismiss, Manage, New, Row

### Community 262 - "FactKind"
Cohesion: 0.40
Nodes (5): Fact, FactKind, Goal, Speed, fact_icon()

### Community 263 - "MeterTone"
Cohesion: 0.40
Nodes (5): MeterTone, Danger, Success, Track, Warning

### Community 264 - "PillKind"
Cohesion: 0.50
Nodes (4): PillKind, Flame, Muted, Plain

### Community 265 - "BinTone"
Cohesion: 0.50
Nodes (4): BinTone, Muted, Soft, Strong

### Community 267 - "Discard"
Cohesion: 0.67
Nodes (3): Discard, Confirmed, Kept

### Community 268 - "CardTab"
Cohesion: 0.67
Nodes (3): CardTab, Board, Progress

## Knowledge Gaps
- **1046 isolated node(s):** `PreviewEnd`, `SetTone`, `Empty`, `Loading`, `Offline` (+1041 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3316 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `settings/view.rs`, `display.rs`, `scene/create/mod.rs`, `Response`, `gfx/input.rs`, `scene/community/mod.rs`, `OutputManager`, `score/data.rs`, `reset`, `TranscribePanel`, `app.rs`, `driver.rs`, `logic.rs`, `Config`, `progress/engine.rs`, `home/data.rs`, `theme.rs`, `Request`, `text.rs`, `bank.rs`, `lesson_scene.rs`, `PlyPlayingScene`, `images.rs`, `playing/mod.rs`, `DeviceSettings`, `profiles.rs`, `DeviceId`, `events.rs`, `song_details/mod.rs`, `SettingsScene`, `progress/store.rs`, `Sonicthesia`, `CoursePage`, `LibraryQuery`, `HandSelection`, `library/mod.rs`, `advice.rs`, `form.rs`, `server_url`, `vh`, `profile/mod.rs`, `background_scan.rs`, `ScoreScene`, `first_run/mod.rs`, `learn/mod.rs`, `toasts.rs`, `song.rs`, `Leave`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._
- **Are the 346 inferred relationships involving `theme()` (e.g. with `best_card()` and `best_row()`) actually correct?**
  _`theme()` has 346 INFERRED edges - model-reasoned connections that need verification._
- **What connects `PreviewEnd`, `SetTone`, `Empty` to the rest of the system?**
  _1046 weakly-connected nodes found - possible missing edges._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.04344183318671191 - nodes in this community are weakly interconnected._
- **Why does `Icon` connect `Icon` to `theme`, `WidgetId`, `text_width`, `settings/view.rs`, `display.rs`, `devices.rs`, `community/view.rs`, `learn/view.rs`, `score/view.rs`, `piano_sound.rs`, `course/view.rs`, `song_details/view.rs`, `profile/view.rs`, `lesson_view.rs`, `appearance.rs`, `Values`, `sidebar.rs`, `library/view.rs`, `draw_rounded_rectangle_lines`, `profile_picker/view.rs`, `overlay.rs`, `settings/data.rs`, `transcribe_view.rs`, `button`, `create/view.rs`, `overlays.rs`, `progress_card.rs`, `editor.rs`, `draw_icon`, `first_run/view.rs`, `kit/toast.rs`, `SettingRow`, `mic_calibration/view.rs`, `popovers.rs`, `Rect`, `free_play/view.rs`, `mic_calibration/data.rs`, `SettingsUi`, `FactKind`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Are the 345 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 345 INFERRED edges - model-reasoned connections that need verification._
- **Should `WidgetId` be split into smaller, more focused modules?**
  _Cohesion score 0.03154435925520263 - nodes in this community are weakly interconnected._