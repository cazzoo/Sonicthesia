# Graph Report - Sonicthesia  (2026-12-22)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 11073 nodes · 35230 edges · 264 communities (246 shown, 18 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 5200 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7fea31a7`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- theme
- AppState
- settings/view.rs
- devices.rs
- song_details/data.rs
- course/view.rs
- learn/view.rs
- overlay.rs
- piano_sound.rs
- song_details/view.rs
- button_width
- library/view.rs
- test_app
- transcribe_view.rs
- overlays.rs
- draw_icon
- score/data.rs
- appearance.rs
- scene/create/mod.rs
- community/view.rs
- Response
- settings/data.rs
- database.rs
- .new
- display.rs
- Request
- design/mod.rs
- reset
- profile/view.rs
- DeviceId
- manager.rs
- ApiErrorCode
- share.rs
- home/view.rs
- progress/engine.rs
- OutputManager
- pathbuf
- library/data.rs
- home/data.rs
- driver.rs
- codec.rs
- WidgetId
- logic.rs
- sidebar.rs
- Config
- create/view.rs
- lesson_view.rs
- Context
- playing/mod.rs
- lumi_probe.rs
- LiveScoreTracker
- flatpak-cargo-generator.py
- create/store.rs
- SongEntry
- popovers.rs
- TextStyle
- profile/data.rs
- src/transcribe.rs
- segmented.rs
- draw_styled_ellipsized
- config/model.rs
- editor.rs
- scene/community/mod.rs
- path
- studio.rs
- capture.rs
- NeothesiaEvent
- course/data.rs
- Icon
- images.rs
- kit/toast.rs
- bank.rs
- learn/data.rs
- Values
- TranscribePanel
- session.rs
- challenges.rs
- containers.rs
- Sonicthesia
- EditDoc
- first_run/view.rs
- community.rs
- SettingsInteraction
- src/admin.rs
- ChipTone
- lesson_data.rs
- config/mod.rs
- RunRecord
- free_play/view.rs
- score/view.rs
- synth_backend.rs
- detector.rs
- client.rs
- community/scores.rs
- Metre
- LessonProgress
- app.rs
- mic_calibration/view.rs
- community/data.rs
- play.rs
- CommunityScene
- EffectsManager
- KeyCode
- PlyPlayingScene
- feedback.rs
- progress/store.rs
- .interact
- PlyScene
- backend.rs
- OutputDescriptor
- mic_filter.rs
- with
- analysis.rs
- props
- src/course/mod.rs
- duration
- ladder.rs
- PianoKeyboardRenderer
- models.rs
- infer.rs
- recorder.rs
- steps
- piano_roll.rs
- folders.rs
- lesson_scene.rs
- advice.rs
- form_modal_rect
- arc
- interact.rs
- LumiSession
- waterfall/mod.rs
- keys
- sound/loader.rs
- tests/transcriptions.rs
- theme.rs
- community-server/src/credits.rs
- SynthConfig
- props
- .new
- SortPreference
- computer_keyboard.rs
- SimDevice
- Route
- piano_keyboard.rs
- mic_calibration/data.rs
- gfx/input.rs
- factory.rs
- midi-file/src/lib.rs
- create/data.rs
- draw
- router.rs
- tests/scores.rs
- src/bars.rs
- track.rs
- TouchV1
- take.rs
- PlayersState
- key_test.rs
- resources.rs
- src/create/transcribe.rs
- OxiEngine
- scene/course/mod.rs
- LibrarySort
- KeyboardRange
- playing/snapshots.rs
- hashset
- f
- courses/mod.rs
- text.rs
- steps
- build_run
- nav.rs
- vh
- settings/audio.rs
- scanner.rs
- Key
- progress/streak.rs
- steps
- mic_calibration.rs
- sound/engine.rs
- Rect
- first_run/mod.rs
- TranscribeState
- xp.rs
- CardModel
- HostMessage
- tags.rs
- frame_stats.rs
- KeyboardTheme
- ListState
- SortPreference
- super
- recording_row
- device_routing.rs
- octave.rs
- background_scan.rs
- ComputerKeyboardLayout
- learn/mod.rs
- Font
- PlyWaterfallRenderer
- Identity
- hud_layout
- fallback.rs
- wav.rs
- PlaybackState
- Step
- LumiSettingsV1
- TextInput
- song_library/mod.rs
- draw_spaced
- .apply
- CalStep
- content
- free_play/data.rs
- Op
- scripts
- steps
- steps
- steps
- instant
- MicSettingsV1
- Calibration
- song.rs
- results.rs
- tone.rs
- ListAction
- Offer
- MouseButton
- InstructionCard
- TxCard
- neothesia
- GalleryPage
- task.rs
- src/audio.rs
- Rgba
- Input
- pointer.rs
- neothesia-core/src/lib.rs
- Item
- CardBody
- share_dialog
- FilterLook
- ReportReason
- ThemePreset
- is_calibration_onset
- SynthSource
- PianoTheme
- font_for
- Family
- TxTick
- args.rs
- vmouse
- is_note_press
- JoinHandle<T>
- instance_fonts.sh

## God Nodes (most connected - your core abstractions)
1. `theme()` - 390 edges
2. `c()` - 374 edges
3. `draw_styled()` - 251 edges
4. `Context` - 220 edges
5. `text_width()` - 203 edges
6. `draw_rounded_rectangle()` - 194 edges
7. `reset()` - 151 edges
8. `Config` - 147 edges
9. `Icon` - 143 edges
10. `WidgetId` - 141 edges

## Surprising Connections (you probably didn't know these)
- `defaults_apply()` --calls--> `parse_course()`  [INFERRED]
  neothesia/src/course/loader.rs → course-model/src/lib.rs
- `about_links_open_the_licence_and_project_pages()` --references--> `url`  [INFERRED]
  neothesia/src/scene/settings/view.rs → .github/workflows/docs.yml
- `presses_with_command_ctrl_or_option_or_without_a_position_are_ignored()` --calls--> `f()`  [INFERRED]
  neothesia/src/computer_keyboard.rs → lumi/src/factory.rs
- `write_text_scale_pngs()` --calls--> `with_text_scale()`  [INFERRED]
  neothesia/src/scene/text_scale.rs → neothesia-core/src/design/studio.rs
- `kind_str()` --references--> `ItemKind`  [EXTRACTED]
  neothesia/src/community/local.rs → community-proto/src/api.rs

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
- 2-file cycle: `neothesia/src/scene/settings/piano_sound.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/piano_sound.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/view.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/nickname_form.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `community-server/src/config.rs -> community-server/src/lib.rs -> community-server/src/config.rs`
- 2-file cycle: `neothesia/src/scene/course/data.rs -> neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/data.rs`
- 2-file cycle: `neothesia/src/scene/settings/about.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/about.rs`
- 2-file cycle: `neothesia/src/scene/settings/community.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/community.rs`
- 2-file cycle: `neothesia/src/scene/settings/folders.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/folders.rs`
- 2-file cycle: `neothesia/src/scene/settings/general.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/general.rs`
- 2-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/text.rs -> neothesia/src/gfx/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/panels.rs -> neothesia/src/scene/play_hud/mod.rs`

## Communities (264 total, 18 thin omitted)

### Community 0 - "theme"
Cohesion: 0.05
Nodes (184): draw_circle(), draw_rounded_rectangle(), draw_rounded_rectangle_lines(), draw_styled(), ellipsize(), ellipsize_degenerate_widths(), ellipsize_trims_and_fits(), text_width() (+176 more)

### Community 1 - "AppState"
Cohesion: 0.04
Nodes (97): Account, ApiError, ItemKind, Course, Song, ItemSummary, ListPage, ListQuery (+89 more)

### Community 2 - "settings/view.rs"
Cohesion: 0.04
Nodes (142): with_text_scale(), toggle_rect(), every_section_has_its_own_icon_and_a_description(), section_description(), SettingsSection, About, Accessibility, .ALL (+134 more)

### Community 3 - "devices.rs"
Cohesion: 0.03
Nodes (135): key_labels(), key_labels_follow_the_layout_by_position(), shown(), as_strs(), select_row(), slider_parts(), slider_row(), SLIDER_W (+127 more)

### Community 4 - "song_details/data.rs"
Cohesion: 0.03
Nodes (102): MidiFile, difficulty_tone(), a_run_opens_song_details_for_its_song(), a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip(), a_selection_covers_whole_columns_and_the_loop_agrees(), an_empty_song_has_one_empty_bar(), bar_at_x() (+94 more)

### Community 5 - "course/view.rs"
Cohesion: 0.04
Nodes (120): CoursePage, UiState, a_locked_node_is_not_clickable(), a_mic_only_chord_lesson_says_play_anyway_with_the_warning(), a_perfect_course_has_nothing_to_polish(), a_skipped_lesson_gives_the_expected_node_and_unit_states(), ACTIONS_GAP, an_empty_course_says_so() (+112 more)

### Community 6 - "learn/view.rs"
Cohesion: 0.03
Nodes (125): CourseCardView, CourseTag, BuiltIn, Community, Yours, LearnView, WEEKDAYS, YourCourse (+117 more)

### Community 7 - "overlay.rs"
Cohesion: 0.04
Nodes (105): discard_is_the_danger_action_and_keep_editing_has_the_focus(), discard_spec(), a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas(), BODY_MAX_LINES, canvas(), CHECK_W, confirm_focuses_safe_choice(), CONTENT_FROM (+97 more)

### Community 8 - "piano_sound.rs"
Cohesion: 0.04
Nodes (115): a_bank_is_missing_loading_unreadable_or_normal(), ask_remove(), bank(), bank_message(), BANK_PAD_Y, bank_row_h(), bank_row_title(), bank_rows() (+107 more)

### Community 9 - "song_details/view.rs"
Cohesion: 0.06
Nodes (103): keep_trying_starts_focused_and_the_arrows_move_across_the_two_by_two_grid(), at(), a_click_on_a_sidebar_item_does_not_reach_home(), a_press_just_outside_the_content_area_never_reaches_a_widget(), frames(), home_widgets_do_click(), a_long_title_and_no_composer_still_draw(), an_empty_board_and_many_tracks_draw() (+95 more)

### Community 10 - "button_width"
Cohesion: 0.04
Nodes (103): contrast_ratio(), action_props(), action_w(), follow_props(), footer_bar(), footer_parts(), hero_button_rect(), row_follow_props() (+95 more)

### Community 11 - "library/view.rs"
Cohesion: 0.05
Nodes (105): Catalog, count_line(), Level, .ALL, L0, L1, L2, L3 (+97 more)

### Community 12 - "test_app"
Cohesion: 0.05
Nodes (69): Identity, account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days(), nickname_taken_case_insensitive(), per_key_request_rate_limited(), replayed_signature_rejected() (+61 more)

### Community 13 - "transcribe_view.rs"
Cohesion: 0.06
Nodes (101): Pack, a_failed_upload_that_can_be_retried_can_still_pick_other_audio(), an_unavailable_server_shows_one_message_and_a_way_back(), at_1440_the_link_drops_under_the_button_when_the_row_is_full(), audio_card(), BACK_TO_RECORDING, balance_label(), BOTTOM (+93 more)

### Community 14 - "overlays.rs"
Cohesion: 0.04
Nodes (90): with_opacity(), draw(), draw_popover(), draw_sound_label(), FreePlayView, HudLayout, HudView, a_lesson_pause_card_shows_the_lesson_label() (+82 more)

### Community 15 - "draw_icon"
Cohesion: 0.04
Nodes (66): Color, color_from_rgba(), opacity(), WHITE, YELLOW, arc_points(), clear_background(), corner() (+58 more)

### Community 16 - "score/data.rs"
Cohesion: 0.04
Nodes (77): tag_phrase(), a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_weak_row_reads_percent_and_main_tag(), a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), Badge, FirstRun (+69 more)

### Community 17 - "appearance.rs"
Cohesion: 0.04
Nodes (97): access_layout(), AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, app_tile_h(), BARS, BLACK_LEFTS, contrast_row() (+89 more)

### Community 18 - "scene/create/mod.rs"
Cohesion: 0.05
Nodes (50): SaveTarget, New, Replace, a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_title_change_does_not_overwrite_the_old_file(), a_waiting_draft_after_back_still_blocks_recording(), a_waiting_draft_blocks_everything_until_chosen(), a_waiting_draft_blocks_the_take_until_it_is_resumed_or_discarded() (+42 more)

### Community 19 - "community/view.rs"
Cohesion: 0.02
Nodes (102): ACTIONS_GAP, BANNER_H, BEST_COL_GAP, best_columns(), BEST_HINT, BEST_ROW_GAP, BEST_ROW_H, BEST_SUB (+94 more)

### Community 20 - "Response"
Cohesion: 0.04
Nodes (60): FeedItem, PlayerProfile, OptionalSigned, VISIBLE, BEST_SONGS, count(), escape_like(), feed() (+52 more)

### Community 21 - "settings/data.rs"
Cohesion: 0.04
Nodes (67): notice_body(), a_folder_row_has_the_last_component_as_its_name_and_a_home_relative_path(), a_missing_microphone_row_reads_as_off(), a_row_carries_its_chips_and_toggles(), apply(), applying_range_gains_and_the_computer_keyboard_changes_the_config(), back_setup_and_calibration_leave_the_page(), built_in_folders() (+59 more)

### Community 22 - "database.rs"
Cohesion: 0.06
Nodes (37): repo_with_song(), add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, DatabaseConnection, each_new_sort_orders_a_four_song_fixture() (+29 more)

### Community 23 - ".new"
Cohesion: 0.08
Nodes (88): disabled_icon_button_ignores_click_and_focus(), loading_button_ignores_enter(), small_icon_button_has_44px_hit_area(), small_play_button_has_44px_hit_area(), tap_at(), area(), at_wheel(), disabled_tabs_ignore_click_and_focus() (+80 more)

### Community 24 - "display.rs"
Cohesion: 0.03
Nodes (87): a_notice_grows_with_its_title_and_wrapped_body_and_paints_inside_its_rect(), BODY_MAX_W, BTN_GAP, chip_extras(), CHIP_H, chip_label(), chip_long_label_ellipsized_and_width_capped(), CHIP_MAX_W (+79 more)

### Community 25 - "Request"
Cohesion: 0.04
Nodes (58): Board, BoardEntry, CreateAccount, PlayerStats, Scope, All, Following, CheckoutReq (+50 more)

### Community 26 - "design/mod.rs"
Cohesion: 0.02
Nodes (84): BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING, CHIP_HEIGHT (+76 more)

### Community 27 - "reset"
Cohesion: 0.10
Nodes (78): ThemeKind, Dark, HighContrast, Light, escape_ignored_when_consumed_or_claimed(), begin_frame(), clear_clip(), clipping_applies_to_shapes_drawn_inside_it_only() (+70 more)

### Community 28 - "profile/view.rs"
Cohesion: 0.06
Nodes (82): ach_cap(), ach_cols(), ach_shown(), ach_toggle(), CAL_COLS, CAL_ROWS, NO_RUNS, PageState (+74 more)

### Community 29 - "DeviceId"
Cohesion: 0.05
Nodes (46): MidirBackend, DeviceManager, id(), MIC_ID, DeviceId, DeviceInfo, DeviceKind, Lumi (+38 more)

### Community 30 - "manager.rs"
Cohesion: 0.07
Nodes (59): alsa_suffix_is_stripped_from_ids(), classify_lumi_case_insensitive(), connects_all_enabled_ports(), default_settings_rules(), DeviceManager<B>, disable_closes_device(), duplicate_group_restarts_when_size_changes(), duplicate_names_bind_distinct_physical_ports() (+51 more)

### Community 31 - "ApiErrorCode"
Cohesion: 0.04
Nodes (61): ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits, InvalidFile (+53 more)

### Community 32 - "share.rs"
Cohesion: 0.06
Nodes (54): ShareMeta, duplicate(), forget_at(), key_path(), key_path_in(), keystore_round_trip(), load(), load_at() (+46 more)

### Community 33 - "home/view.rs"
Cohesion: 0.06
Nodes (67): draw_shadow(), pop_clip(), push_clip(), ArtLane, btn(), BUTTON_H, card_with_header(), card_with_header_reserving() (+59 more)

### Community 34 - "progress/engine.rs"
Cohesion: 0.06
Nodes (48): is_song_key(), local_day(), CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY, db(), Engine (+40 more)

### Community 35 - "OutputManager"
Cohesion: 0.05
Nodes (27): clear_output(), a_sync_keeps_the_bundled_bank_failure(), BankStatus, Active, Fallback, Idle, Loading, NoBank (+19 more)

### Community 36 - "pathbuf"
Cohesion: 0.07
Nodes (61): base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver(), community_song_unresolved_is_error(), degree_pitch() (+53 more)

### Community 37 - "library/data.rs"
Cohesion: 0.04
Nodes (69): a_never_played_song_is_new_and_has_no_score(), an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, card_data(), card_difficulty_length_and_score(), CARD_MIN_W (+61 more)

### Community 38 - "home/data.rs"
Cohesion: 0.06
Nodes (62): a_resume_record_for_a_deleted_song_is_ignored(), build_hero(), build_recent(), build_today(), build_week(), clock(), clock_formats_minutes_and_seconds(), file_title() (+54 more)

### Community 39 - "driver.rs"
Cohesion: 0.07
Nodes (40): auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow(), celebration_notes(), CELEBRATION_SECS, CONFIRM_REQUEST_AFTER, CONFIRM_TIMEOUT, driver_uses_its_target_octave_immediately_then_confirms() (+32 more)

### Community 40 - "codec.rs"
Cohesion: 0.06
Nodes (58): bit_writer_reader_roundtrip(), BitReader, BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), COALESCE_BELOW, compute_diff() (+50 more)

### Community 41 - "WidgetId"
Cohesion: 0.06
Nodes (65): id(), id(), id(), id(), id(), id(), id(), id() (+57 more)

### Community 42 - "logic.rs"
Cohesion: 0.05
Nodes (72): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), countdown_counts_3_2_1(), countdown_digit() (+64 more)

### Community 43 - "sidebar.rs"
Cohesion: 0.05
Nodes (54): virtual_size(), a_locked_nav_ignores_clicks_and_unlocks(), content_rect(), content_rect_defaults_to_the_canvas_and_follows_the_setter(), content_width_at_2560(), dev(), device_status(), device_status_picks_first_enabled_connected() (+46 more)

### Community 44 - "Config"
Cohesion: 0.04
Nodes (5): Config, reset_settings_keeps_folders_devices_and_flags(), setup_flag_decides_first_run(), text_scale_accepts_only_known_steps(), ui_fields_round_trip_through_file()

### Community 45 - "create/view.rs"
Cohesion: 0.03
Nodes (69): BANNER_BODY, BANNER_H, BANNER_PAD, BANNER_TITLE, BLOCK_GAP, both(), CHIP_GAP, CLASH_TITLE (+61 more)

### Community 46 - "lesson_view.rs"
Cohesion: 0.06
Nodes (65): OffersCard, a_click_on_a_tile_picks_that_offer(), a_long_title_is_ellipsized_in_the_top_bar_and_the_cards(), BODY_MAX_LINES, cards(), COL_W, content(), course() (+57 more)

### Community 47 - "Context"
Cohesion: 0.05
Nodes (11): ranking_on(), scan_directories(), Context, FpsTicker, InputHandler, WindowState, CLICK_NOTE, FirstRunScene (+3 more)

### Community 48 - "playing/mod.rs"
Cohesion: 0.06
Nodes (43): DifficultyLevel, Easy, Hard, Medium, HandSelection, Both, Left, Right (+35 more)

### Community 49 - "lumi_probe.rs"
Cohesion: 0.06
Nodes (30): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+22 more)

### Community 50 - "LiveScoreTracker"
Cohesion: 0.05
Nodes (22): LiveScoreTracker, test_accuracy_calculation(), test_multiplier_effect(), test_reset(), test_score_accumulation(), ScoreResult, StarRating, .FIVE (+14 more)

### Community 51 - "flatpak-cargo-generator.py"
Cohesion: 0.06
Nodes (21): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+13 more)

### Community 52 - "create/store.rs"
Cohesion: 0.07
Nodes (54): beats_to_ticks(), fixture(), hand_track(), read_single_track_splits_at_middle_c(), read_smf(), render_smf(), render_smf_unchanged_bytes(), render_smf_with() (+46 more)

### Community 53 - "SongEntry"
Cohesion: 0.06
Nodes (42): catalog_without_dirs_puts_everything_in_my_folders(), Debounce, filter_source(), slot(), a_click_keeps_its_song_when_the_list_reorders(), a_running_scan_with_no_report_shows_the_scanning_state(), entry(), open_event() (+34 more)

### Community 54 - "popovers.rs"
Cohesion: 0.05
Nodes (56): GAIN_MAX, Modal, None, Pause, Settings, Volume, action_for_shortcut(), Hud (+48 more)

### Community 55 - "TextStyle"
Cohesion: 0.06
Nodes (62): ALL_STYLES, TextStyle, Body, BodyStrong, Caption, Display, H1, H2 (+54 more)

### Community 56 - "profile/data.rs"
Cohesion: 0.07
Nodes (60): achievements_list_shape(), all_achievements(), AchievementView, CalendarDay, ProfileSnapshot, Totals, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today() (+52 more)

### Community 57 - "src/transcribe.rs"
Cohesion: 0.06
Nodes (40): JobCreated, JobState, Done, Failed, Queued, Running, DAY, cancel() (+32 more)

### Community 58 - "segmented.rs"
Cohesion: 0.05
Nodes (50): DARK, Palette, form_modal(), form_modal_body(), FORM_PAD, FormModalResponse, PAGE_BTN, TITLE_GAP (+42 more)

### Community 59 - "draw_styled_ellipsized"
Cohesion: 0.08
Nodes (61): draw_styled_ellipsized(), action_rects(), card_note(), CardParts, danger_banner(), dialog_props(), dlg_id(), downloaded_chip() (+53 more)

### Community 60 - "config/model.rs"
Cohesion: 0.05
Nodes (47): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_animation_offset(), default_animation_speed() (+39 more)

### Community 61 - "editor.rs"
Cohesion: 0.08
Nodes (59): MAX_BPM, MIN_BPM, BAR_GAP, base(), click_at(), content(), content_card(), doc_with_selection() (+51 more)

### Community 62 - "scene/community/mod.rs"
Cohesion: 0.09
Nodes (43): a_key_without_a_looked_up_account_is_asked_for_first(), a_refused_share_stays_in_the_dialog_with_the_reason(), a_share_in_flight_is_not_dismissed_by_escape(), a_star_change_lands_in_the_difficulty_sent(), api(), body_of(), cancelling_the_nickname_leaves_no_dialog_open(), CommunityDialog (+35 more)

### Community 63 - "path"
Cohesion: 0.08
Nodes (36): Config, env_secret(), PackConfig, PaddleEnv, Live, Sandbox, parses_packs_and_never_prints_secrets(), Secret (+28 more)

### Community 64 - "studio.rs"
Cohesion: 0.04
Nodes (50): ALL, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL, CONTROL_COMPACT (+42 more)

### Community 65 - "capture.rs"
Cohesion: 0.06
Nodes (19): FakeCapture, Mic, AudioCapture, AudioSink, AudioTap, cpal_capture_fails_gracefully_without_device(), CpalCapture, mic_tap_never_blocks() (+11 more)

### Community 66 - "NeothesiaEvent"
Cohesion: 0.06
Nodes (37): NeothesiaEvent, Back, FinishFirstRun, FreePlay, LessonRungDone, MidiInput, ResumeFromSettings, ShareToCommunity (+29 more)

### Community 67 - "course/data.rs"
Cohesion: 0.08
Nodes (50): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+42 more)

### Community 68 - "Icon"
Cohesion: 0.04
Nodes (57): Icon, Accessibility, Back, Check, ChevronDown, ChevronRight, Clock, Close (+49 more)

### Community 69 - "images.rs"
Cohesion: 0.08
Nodes (37): a_failed_decode_is_never_retried_even_after_eviction(), cache_broken_png_becomes_missing(), cache_missing_file_becomes_missing(), cache_text_file_becomes_missing(), CANCELLED, cover_seed(), CoverState, Loading (+29 more)

### Community 70 - "kit/toast.rs"
Cohesion: 0.06
Nodes (32): VIRTUAL_H, VIRTUAL_W, at_most_four_visible(), CLOSE_INSET, CLOSE_SIZE, GAP, Geometry, geometry() (+24 more)

### Community 71 - "bank.rs"
Cohesion: 0.08
Nodes (36): BankEntry, BankFormat, Sf2, Sf3, BankSource, Bundled, Folder, Imported (+28 more)

### Community 72 - "learn/data.rs"
Cohesion: 0.08
Nodes (50): PracticePart, New, Review, WarmUp, a_brand_new_player_gets_the_first_lesson(), a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state(), a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan(), a_starter_with_one_pass_gets_a_new_step_with_its_meta() (+42 more)

### Community 73 - "Values"
Cohesion: 0.08
Nodes (42): height(), HERO_GAP, hero_h(), HERO_PAD, Layout, layout(), licence_rows(), link() (+34 more)

### Community 74 - "TranscribePanel"
Cohesion: 0.07
Nodes (19): IMPORT_BPM, Failed, buy_minutes_toggles_the_packs_and_a_pack_click_sends_checkout(), cancel_sends_cancel_job_for_a_job_the_server_knows(), cancelling_the_nickname_dialog_says_an_account_is_needed_to_transcribe(), choose_other_audio_after_a_lost_upload_drops_the_retry_and_keeps_the_saved_file(), credits(), CREDITS_EVERY (+11 more)

### Community 75 - "session.rs"
Cohesion: 0.08
Nodes (39): misc(), rgb565(), ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload(), BEGIN_RESEND (+31 more)

### Community 76 - "challenges.rs"
Cohesion: 0.09
Nodes (51): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+43 more)

### Community 77 - "containers.rs"
Cohesion: 0.06
Nodes (49): BAR_GUTTER, BAR_H, BAR_INSET, BAR_W, Drag, DRAG_THRESHOLD, FADE_H, FADE_STEP (+41 more)

### Community 78 - "Sonicthesia"
Cohesion: 0.06
Nodes (21): apply_deep_link(), clear_resume(), EguiApp, gain_on_leave(), record_resume(), Sonicthesia, skip_all_finishes_from_any_step(), text_focused() (+13 more)

### Community 79 - "EditDoc"
Cohesion: 0.08
Nodes (36): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+28 more)

### Community 80 - "first_run/view.rs"
Cohesion: 0.09
Nodes (47): draw_wrapped(), Action, AddFolder, Back, Finish, Next, SelectDevice, SelectOutput (+39 more)

### Community 81 - "community.rs"
Cohesion: 0.09
Nodes (43): a_long_recovery_code_wraps_on_a_group_boundary(), Account, account_row(), BOX_PAD, card_h(), code_box_h(), code_button(), code_lines() (+35 more)

### Community 82 - "SettingsInteraction"
Cohesion: 0.04
Nodes (44): SettingsInteraction, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice, DeleteAccount (+36 more)

### Community 83 - "src/admin.rs"
Cohesion: 0.06
Nodes (42): account_key(), credits(), credits_grant(), kind_str(), open_db(), open_reports(), OpenReport, ScoreRow (+34 more)

### Community 84 - "ChipTone"
Cohesion: 0.06
Nodes (44): part_tone(), CardData, RowData, card_props(), spinner(), tone_color_of(), paint_spinner(), ChipTone (+36 more)

### Community 85 - "lesson_data.rs"
Cohesion: 0.11
Nodes (43): Rung, a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best() (+35 more)

### Community 86 - "config/mod.rs"
Cohesion: 0.10
Nodes (31): a_config_with_a_path_saves_there(), config_round_trips_library_prefs(), config_round_trips_ui_theme(), folders_roundtrip_through_file(), known_devices_roundtrip(), legacy_fixed_touch_survives_first_bank_pick(), lumi_settings_default_when_missing(), lumi_settings_roundtrip() (+23 more)

### Community 87 - "RunRecord"
Cohesion: 0.08
Nodes (38): NoteOutcome, Hit, Miss, NoteRecord, OKAY_WINDOW_MS, RunRecord, ACTIVE_WINDOW_SECS, ActivityTracker (+30 more)

### Community 88 - "free_play/view.rs"
Cohesion: 0.08
Nodes (40): first_run_text_stays_clear_at_every_text_size(), SoundLabel, a_press_outside_the_open_popover_closes_it(), controls(), DIVIDER_GAP, drawn(), free_play_layout(), free_play_layout_holds_at_every_width() (+32 more)

### Community 89 - "score/view.rs"
Cohesion: 0.09
Nodes (46): bin_tone(), actions(), card_title(), center(), CHIP_GAP, chips_wrap_when_they_do_not_fit(), content(), draw() (+38 more)

### Community 90 - "synth_backend.rs"
Cohesion: 0.09
Nodes (23): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), SAMPLES_SIZE (+15 more)

### Community 91 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 92 - "client.rs"
Cohesion: 0.13
Nodes (13): Report, Client, BadResponse, ClientResult, enc(), kind_path(), MAX_DOWNLOAD, multipart() (+5 more)

### Community 93 - "community/scores.rs"
Cohesion: 0.07
Nodes (34): every_branch(), is_learn(), NotRanked, Disturbed, FreePlay, LearnMode, Lesson, NoHits (+26 more)

### Community 94 - "Metre"
Cohesion: 0.07
Nodes (18): clicks_accent_and_six_eight(), clicks_between(), count_in_duration(), interval_secs(), Metre, .ALL, FourFour, SixEight (+10 more)

### Community 95 - "LessonProgress"
Cohesion: 0.12
Nodes (30): course(), is_unlocked(), lesson(), LessonProgress, migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews(), skipping_marks_the_lesson_and_keeps_its_record() (+22 more)

### Community 96 - "app.rs"
Cohesion: 0.07
Nodes (35): a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), a_sliding_page_never_paints_over_the_sidebar(), back_from_empty_history_goes_home(), back_is_noop(), back_on_home_is_a_noop_even_with_history(), back_target(), clips_of_a_page_slide(), destination() (+27 more)

### Community 97 - "mic_calibration/view.rs"
Cohesion: 0.09
Nodes (36): centred(), a_result_buttons_retry_and_accept(), BEAT, BEAT_GAP, BODY_W, button_row(), C4_KEY, CARD_CHROME (+28 more)

### Community 98 - "community/data.rs"
Cohesion: 0.09
Nodes (40): BestSong, best(), days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), downloads_label(), feed_lines_and_meta(), feed_rows() (+32 more)

### Community 99 - "play.rs"
Cohesion: 0.08
Nodes (15): MidirHandle, build_schedule(), connect_midi_out(), main(), pulse_to_duration(), InitError, MidiInputConnection, MidiInputManager (+7 more)

### Community 100 - "CommunityScene"
Cohesion: 0.08
Nodes (20): built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve(), server_url() (+12 more)

### Community 101 - "EffectsManager"
Cohesion: 0.08
Nodes (4): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback

### Community 102 - "KeyCode"
Cohesion: 0.06
Nodes (40): KeyCode, Backspace, Delete, Down, End, Enter, Escape, F3 (+32 more)

### Community 103 - "PlyPlayingScene"
Cohesion: 0.10
Nodes (6): HandFocus, LessonPlay, LessonRun, PlyPlayingScene, PlyPlayingScene, RunMeta

### Community 104 - "feedback.rs"
Cohesion: 0.07
Nodes (21): each_quality_has_its_own_word_and_colour(), Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, MAX_LABELS, streak_pulse_restarts_only_when_the_streak_grows(), style_for() (+13 more)

### Community 105 - "progress/store.rs"
Cohesion: 0.12
Nodes (34): add_xp_event(), clear_resume(), count_xp_events(), DayRow, decode_kind(), delete_weak_tag(), ensure_schema(), get_state() (+26 more)

### Community 106 - ".interact"
Cohesion: 0.09
Nodes (22): hit(), a_click_does_not_drag_but_a_real_drag_does(), a_click_on_an_off_grid_note_changes_nothing(), Drag, Box, Marker, None, Notes (+14 more)

### Community 107 - "PlyScene"
Cohesion: 0.07
Nodes (11): clock_now(), KitGalleryScene, next_theme(), theme_cycles_dark_light_high_contrast(), PlyScene, a_deleted_song_or_file_opens_nothing(), community_enabled(), open_run_event() (+3 more)

### Community 108 - "backend.rs"
Cohesion: 0.10
Nodes (16): MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair(), strip_winmm_prefix(), v() (+8 more)

### Community 109 - "OutputDescriptor"
Cohesion: 0.06
Nodes (9): ActiveNote, MidiBackend, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo, OutputDescriptor, DummyOutput, MidiOut (+1 more)

### Community 110 - "mic_filter.rs"
Cohesion: 0.12
Nodes (29): all_notes_off_and_clear_release_guard(), cc(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay(), guard_tail_secs() (+21 more)

### Community 111 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 112 - "analysis.rs"
Cohesion: 0.11
Nodes (34): bars(), coach_text(), coach_text_examples(), course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE, MAX_SECTION_BARS (+26 more)

### Community 113 - "props"
Cohesion: 0.15
Nodes (37): a_download_click_sends_the_download_and_downloaded_rows_have_no_button(), a_failed_profile_offers_retry_for_the_same_player(), a_follow_click_asks_to_follow_and_a_following_click_to_unfollow(), a_row_click_opens_that_profile_and_the_button_does_not(), a_tab_click_reports_the_tab_and_switching_sends_one_list_request(), account(), choosing_the_other_sort_asks_for_it(), click_at() (+29 more)

### Community 114 - "src/course/mod.rs"
Cohesion: 0.10
Nodes (22): drill_lesson(), drill_lesson_bar_range_and_hand(), lesson_song(), n(), render_bpm_120_halves_times(), render_roundtrip(), sample(), section() (+14 more)

### Community 115 - "duration"
Cohesion: 0.07
Nodes (7): Ui, PlyFreeplayScene, SceneLayout, FullFlex, Letterbox, Shell, Stage

### Community 116 - "ladder.rs"
Cohesion: 0.12
Nodes (21): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+13 more)

### Community 117 - "PianoKeyboardRenderer"
Cohesion: 0.11
Nodes (9): Vec2, InputSource, Gamepad, Keyboard, Midi, Mouse, KeyAnimation, PianoKeyboardRenderer (+1 more)

### Community 118 - "models.rs"
Cohesion: 0.08
Nodes (28): bands_and_buckets_have_one_source_of_truth(), calculate_difficulty(), difficulty_label(), DifficultyBand, .ALL, Easy, Hard, Medium (+20 more)

### Community 119 - "infer.rs"
Cohesion: 0.11
Nodes (18): TranscribedNote, deframe(), enframe(), get_binarized_output_from_regression(), is_monotonic_neighbour(), join(), note_detection_with_onset_offset_regress(), note_detection_with_onset_offset_regress_inner() (+10 more)

### Community 120 - "recorder.rs"
Cohesion: 0.11
Nodes (26): hand_for(), two_part_map(), MidiNote, MidiTrack, NoteList, TrackChannelConfig, disturbed_runs_are_not_timed(), DOUBLED_NOTE_SECS (+18 more)

### Community 121 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 122 - "piano_roll.rs"
Cohesion: 0.11
Nodes (16): draw_line(), dashed_line(), dashed_rect(), doc_end(), DRAG_THRESHOLD, EDGE_PX, hand_color(), HIGH_PITCH (+8 more)

### Community 123 - "folders.rs"
Cohesion: 0.11
Nodes (29): scan_caption(), scan_fraction(), songs_title(), the_scan_texts_count_songs_and_files(), add_button(), BAR_H, built_in_row(), BUILT_IN_TAG (+21 more)

### Community 124 - "lesson_scene.rs"
Cohesion: 0.10
Nodes (21): user_courses(), lesson_stars(), stars_thresholds(), user_courses_dir(), load(), Steps, top_bar(), next_lesson() (+13 more)

### Community 125 - "advice.rs"
Cohesion: 0.15
Nodes (23): Advice, PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice(), song_sections() (+15 more)

### Community 126 - "form_modal_rect"
Cohesion: 0.11
Nodes (28): MAX_TEXT, modal_body_w(), FormAction, Cancel, None, Replace, Save, SaveAsNew (+20 more)

### Community 127 - "arc"
Cohesion: 0.08
Nodes (7): app(), lock(), serve(), Limiter, ReplayCache, router(), cleanup_expired()

### Community 128 - "interact.rs"
Cohesion: 0.10
Nodes (29): clipped_out_rail_item_shows_no_tooltip(), hidden_row_under_pointer_ignores_click(), register(), Block, block_rect(), blocked(), click_is_press_and_release_inside(), enter_and_space_click_focused_widget() (+21 more)

### Community 129 - "LumiSession"
Cohesion: 0.12
Nodes (12): LumiSession, Packet, SessionState, Challenging, Ended, Failed, Handshaking, Idle (+4 more)

### Community 130 - "waterfall/mod.rs"
Cohesion: 0.11
Nodes (9): hidden_tracks_are_not_drawn(), note(), NoteVisual, Waterfall, WaterfallConfig, WaterfallNote, WaterfallRenderer, Waterfall2D (+1 more)

### Community 131 - "keys"
Cohesion: 0.15
Nodes (31): escape_closes_the_profile_and_is_not_left_for_back(), focused_button_keeps_focus_when_it_starts_loading(), arrow_keys_move_spatially(), blur(), center(), claimed_keys_do_not_navigate(), draw_row(), Entry (+23 more)

### Community 132 - "sound/loader.rs"
Cohesion: 0.15
Nodes (22): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank(), load_bank_checked() (+14 more)

### Community 133 - "tests/transcriptions.rs"
Cohesion: 0.26
Nodes (24): app(), audio_files(), bal(), cancel_queued_refunds(), cost_computed_server_side(), expired_results_are_deleted(), failed_job_refunds_and_deletes_audio(), FakeTranscriber (+16 more)

### Community 134 - "theme.rs"
Cohesion: 0.13
Nodes (26): ACTIVE, active_kind_round_trips(), env_wins(), following_uses_the_system_theme(), following_without_a_system_theme_keeps_the_chosen_one(), frame_prefs(), FramePrefs, high_contrast_ignores_the_system() (+18 more)

### Community 135 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (22): add_entry(), ADMIN, apply_adjustment(), balance(), CHARGEBACK, checkout_of(), credit_purchase(), FREE (+14 more)

### Community 136 - "SynthConfig"
Cohesion: 0.13
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 137 - "props"
Cohesion: 0.16
Nodes (29): TakeView, CountIn, Recording, only_the_chosen_input_is_recorded(), the_count_in_accent_is_never_lost(), a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe(), an_unusable_input_cannot_be_chosen(), balance_w() (+21 more)

### Community 138 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 139 - "SortPreference"
Cohesion: 0.08
Nodes (16): test_configs_never_write(), FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc (+8 more)

### Community 140 - "computer_keyboard.rs"
Cohesion: 0.15
Nodes (23): a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz(), is_piano_key() (+15 more)

### Community 141 - "SimDevice"
Cohesion: 0.12
Nodes (17): checksum(), PROGRAM, apply_data_change(), parse_host(), payload_of(), Rx, Begin, Challenge (+9 more)

### Community 142 - "Route"
Cohesion: 0.08
Nodes (22): Route, Community, Courses, Create, FreePlay, Home, Library, Practice (+14 more)

### Community 143 - "piano_keyboard.rs"
Cohesion: 0.09
Nodes (14): NoteColor, OctaveTheme, ThemeName, Classic, Modern, Neon, Pastel, Rainbow (+6 more)

### Community 144 - "mic_calibration/data.rs"
Cohesion: 0.12
Nodes (26): a_finished_calibration_is_its_result(), a_result_offers_accept_only_when_calibrated(), a_running_calibration_follows_its_phase(), Action, Accept, Cancel, OpenMidiSettings, Retry (+18 more)

### Community 145 - "gfx/input.rs"
Cohesion: 0.15
Nodes (18): a_key_without_a_physical_key_falls_back_to_the_logical_one(), a_qwertz_keyboard_plays_by_position_so_its_z_is_not_an_octave_key(), an_azerty_keyboard_plays_c4_from_the_key_in_the_a_position(), azerty_keys_play_by_position_not_by_letter(), consuming_hides_piano_letters_from_is_key_pressed(), down(), every_key_press_feeds_the_layout_detector_without_consuming_it(), feed() (+10 more)

### Community 146 - "factory.rs"
Cohesion: 0.11
Nodes (28): frame(), BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode, Night (+20 more)

### Community 147 - "midi-file/src/lib.rs"
Cohesion: 0.11
Nodes (17): parse_time_signatures(), time_signatures_parsed(), TimeSignatureEvent, a_track_name_that_is_not_utf8_is_read_lossily(), fixture(), general_midi_names(), gm_program_name(), hand_tracks() (+9 more)

### Community 148 - "create/data.rs"
Cohesion: 0.15
Nodes (23): a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline(), entry() (+15 more)

### Community 149 - "draw"
Cohesion: 0.16
Nodes (25): Tab, Courses, Players, Songs, browse(), community_rows_hold_their_text_at_every_text_size(), CommunityUi, controls() (+17 more)

### Community 150 - "router.rs"
Cohesion: 0.18
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 151 - "tests/scores.rs"
Cohesion: 0.21
Nodes (21): ScoreAck, ScoreSubmit, check_plausible(), max_score(), max_score_is_400_per_note(), ok(), plausibility_rules(), ack() (+13 more)

### Community 152 - "src/bars.rs"
Cohesion: 0.15
Nodes (13): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+5 more)

### Community 153 - "track.rs"
Cohesion: 0.16
Nodes (9): pulse_to_duration(), TempoEvent, TempoTrack, build(), EventsBuilder, MidiEvent, NoteInfo, ProgramEvent (+1 more)

### Community 154 - "TouchV1"
Cohesion: 0.10
Nodes (17): tone_clamps(), tone_keyed_by_path(), default_a4_hz(), RoomV1, Dry, Hall, SmallRoom, SoundConfigV1 (+9 more)

### Community 155 - "take.rs"
Cohesion: 0.22
Nodes (15): early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes(), MAX_TAKE, mic_offset_shifts_earlier(), off(), on() (+7 more)

### Community 156 - "PlayersState"
Cohesion: 0.11
Nodes (15): a_failed_load_keeps_the_page_open_with_the_message(), a_profile_answer_is_used_only_while_it_is_the_one_loading(), player(), players_follow_toggle_updates_row(), PlayersAction, CloseProfile, Follow, Open (+7 more)

### Community 157 - "key_test.rs"
Cohesion: 0.13
Nodes (21): black_keys_are_darker_than_white_keys_in_every_theme(), black_keys_are_detected_and_sit_between_whites(), black_x_fraction(), c3_is_key_zero_and_c4_is_white_key_seven(), FIRST_NOTE, is_black(), key_fills(), KEY_GAP (+13 more)

### Community 158 - "resources.rs"
Cohesion: 0.12
Nodes (18): settings_present(), settings_present_counts_new_or_legacy_file(), Point, Rect, Size, bundled_resource_path(), default_sf2(), dev_bank_is_found_above_the_executable() (+10 more)

### Community 159 - "src/create/transcribe.rs"
Cohesion: 0.13
Nodes (23): audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), max_samples(), MAX_SECS, new_upload_id() (+15 more)

### Community 160 - "OxiEngine"
Cohesion: 0.21
Nodes (3): OxiEngine, Presets, BankPayload

### Community 161 - "scene/course/mod.rs"
Cohesion: 0.18
Nodes (18): a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None, Skip, apply(), CourseScene (+10 more)

### Community 162 - "LibrarySort"
Cohesion: 0.09
Nodes (19): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+11 more)

### Community 163 - "KeyboardRange"
Cohesion: 0.12
Nodes (7): KEY_AIS, KEY_CIS, KEY_DIS, KEY_FIS, KEY_GIS, KeyboardRange, KeyId

### Community 164 - "playing/snapshots.rs"
Cohesion: 0.13
Nodes (18): lesson_play(), phrase_song(), pose(), render_shot(), scene_for(), Shot, shots(), State (+10 more)

### Community 165 - "hashset"
Cohesion: 0.15
Nodes (16): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+8 more)

### Community 166 - "f"
Cohesion: 0.20
Nodes (20): f(), clamp_speed(), notes_to_real_time(), song_time_scales_to_real_time(), brightness_scales(), dim_then_full_then_off(), flash_overrides(), inp() (+12 more)

### Community 167 - "courses/mod.rs"
Cohesion: 0.17
Nodes (16): hit_window_song_secs(), recorded_window_matches_live_window_at_speed(), body(), chord_warning(), chord_warning_only_mic_only(), hit_window_constant_in_real_time(), HIT_WINDOW_SECS, lesson() (+8 more)

### Community 168 - "text.rs"
Cohesion: 0.11
Nodes (16): every_character_in_the_ui_has_a_glyph(), fallback_glyphs_have_width(), font_definitions(), INTER, INTER_500, INTER_600, font_bytes!, measure() (+8 more)

### Community 169 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 170 - "build_run"
Cohesion: 0.19
Nodes (12): build_run(), build_run_matches_presses(), drill_runs_have_their_own_history(), learn_mode_run_not_timed(), prune_keeps_20(), recorder_hits_and_misses(), repo_with_songs(), run_meta_round_trip_and_recent_runs_all() (+4 more)

### Community 171 - "nav.rs"
Cohesion: 0.21
Nodes (11): back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), History, history_is_bounded(), History<P>, P, Page (+3 more)

### Community 172 - "vh"
Cohesion: 0.15
Nodes (6): file_name(), keyboard(), render_shot(), write_free_play_pngs(), vh(), vw()

### Community 173 - "settings/audio.rs"
Cohesion: 0.16
Nodes (19): device_row(), draw(), Field, Main, Song, FIELDS, height(), Layout (+11 more)

### Community 174 - "scanner.rs"
Cohesion: 0.21
Nodes (12): corrupt_midi_is_skipped(), index_adds_midi_files(), missing_dir_is_ignored(), ProgressCallback, repo(), rescan_does_not_duplicate(), scan_stores_composer_and_cover(), ScanSummary (+4 more)

### Community 175 - "Key"
Cohesion: 0.12
Nodes (7): Key, KeyKind, Neutral, Sharp, Octave, Sizing, split_range_by_octaves()

### Community 176 - "progress/streak.rs"
Cohesion: 0.16
Nodes (20): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), day_counts_rules(), days(), freeze_day_does_not_advance_counter(), longest_kept_after_reset() (+12 more)

### Community 177 - "steps"
Cohesion: 0.13
Nodes (21): env, runs-on, steps, runs-on, steps, runs-on, steps, MACOSX_DEPLOYMENT_TARGET (+13 more)

### Community 178 - "mic_calibration.rs"
Cohesion: 0.14
Nodes (21): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, clicks(), IGNORED_CLICKS, latency_from_onsets(), latency_median_ignores_first_two() (+13 more)

### Community 179 - "sound/engine.rs"
Cohesion: 0.14
Nodes (21): PreviewRun, ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL (+13 more)

### Community 180 - "Rect"
Cohesion: 0.15
Nodes (21): a_running_take_locks_the_landing_links_and_modes(), banner(), banner_buttons(), content(), empty_recordings(), empty_rect(), first_take_rect(), header_h() (+13 more)

### Community 181 - "first_run/mod.rs"
Cohesion: 0.19
Nodes (10): escape_closes_the_output_menu_before_going_back(), fixture_folders(), fixture_outputs(), OUTPUT_REFRESH, render_png(), rows(), run(), run_with() (+2 more)

### Community 182 - "TranscribeState"
Cohesion: 0.15
Nodes (12): failure_text(), job_answer_is_taken_whatever_the_page_shows(), transcribe_state_transitions(), TranscribeState, Done, Idle, Preparing, Queued (+4 more)

### Community 183 - "xp.rs"
Cohesion: 0.24
Nodes (20): counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key(), lesson_xp() (+12 more)

### Community 184 - "CardModel"
Cohesion: 0.14
Nodes (20): CardModel, Between, Drill, Instruction, Offers, Result, TopBar, Action (+12 more)

### Community 185 - "HostMessage"
Cohesion: 0.12
Nodes (16): dc(), DeviceCommand, BeginApiMode, EndApiMode, Ping, RequestTopology, HostMessage, ConfigRequest (+8 more)

### Community 186 - "tags.rs"
Cohesion: 0.24
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 187 - "frame_stats.rs"
Cohesion: 0.17
Nodes (13): Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval(), Summary (+5 more)

### Community 188 - "KeyboardTheme"
Cohesion: 0.16
Nodes (3): KeyboardTheme, RenderConfig, Rgb255

### Community 189 - "ListState"
Cohesion: 0.16
Nodes (11): ListState, paging_sort_and_query(), row_status_follows_downloaded_version(), opening_players_asks_for_following_and_the_feed_once_each(), switch_tab(), switching_tabs_asks_only_for_what_is_missing(), tab_requests(), course() (+3 more)

### Community 190 - "SortPreference"
Cohesion: 0.10
Nodes (17): to_db_maps_fields_and_trims_search(), SortPreference, BestScoreDesc, CreatedDesc, DifficultyAsc, DifficultyDesc, DurationAsc, GenreAsc (+9 more)

### Community 191 - "super"
Cohesion: 0.17
Nodes (11): celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS, toast_text() (+3 more)

### Community 192 - "recording_row"
Cohesion: 0.23
Nodes (18): RecordingRowView, RecordSettings, click_with(), CreateUi, Discard, Confirmed, Kept, draw() (+10 more)

### Community 193 - "device_routing.rs"
Cohesion: 0.24
Nodes (14): computer_keyboard_has_no_settings_and_still_reaches_scene_and_synth(), connect_toast(), disconnect_toast_names_the_device(), game_sound_off_scores_but_silent(), game_sound_on_plays(), keyboard_program_change_is_not_forwarded_to_synth(), mic_events_carry_latency_offset(), note_on() (+6 more)

### Community 194 - "octave.rs"
Cohesion: 0.22
Nodes (12): BASE_NOTE, ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s() (+4 more)

### Community 195 - "background_scan.rs"
Cohesion: 0.17
Nodes (9): background_scan_reports_count(), BackgroundScan, EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), Shared, should_emit(), Throttled (+1 more)

### Community 196 - "ComputerKeyboardLayout"
Cohesion: 0.13
Nodes (9): ComputerKeyboardChoice, .ALL, Manual, Match, ComputerKeyboardLayout, .ALL, Azerty, Qwerty (+1 more)

### Community 197 - "learn/mod.rs"
Cohesion: 0.22
Nodes (14): LessonKey, a_session_starts_its_first_step_and_queues_the_rest(), is_start(), key(), load(), start_lesson(), start_of(), Step (+6 more)

### Community 198 - "Font"
Cohesion: 0.16
Nodes (16): BODY, Font, Body, Inter500, Inter600, Sora600, Sora700, Sora800 (+8 more)

### Community 199 - "PlyWaterfallRenderer"
Cohesion: 0.15
Nodes (3): test_waterfall_renderer_creation(), test_waterfall_renderer_notes_empty(), PlyWaterfallRenderer

### Community 200 - "Identity"
Cohesion: 0.16
Nodes (12): drill_result_card(), DrillResultCard, DrillText, Identity, Leave, Back, Course, Home (+4 more)

### Community 201 - "hud_layout"
Cohesion: 0.24
Nodes (9): controls(), hud_layout(), hud_layout_grows_with_text_scale(), hud_layout_holds_at_every_text_scale_and_width(), hud_layout_holds_at_every_width(), layout_controls_are_big_enough_and_inside(), layout_controls_do_not_overlap(), Rect (+1 more)

### Community 202 - "fallback.rs"
Cohesion: 0.25
Nodes (17): a_missing_selection_falls_back_to_the_bundled_bank(), failed_banks_are_skipped(), no_bank_anywhere_is_nothing(), no_selection_plays_the_bundled_bank(), only(), p(), Plan, plan() (+9 more)

### Community 203 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 205 - "Step"
Cohesion: 0.14
Nodes (11): FirstRun, next_and_back_stop_at_the_ends(), Outcome, Finished, Step, .ALL, Done, Keyboard (+3 more)

### Community 206 - "LumiSettingsV1"
Cohesion: 0.13
Nodes (11): lumi_settings_are_clamped(), ColourModeV1, Night, Piano, Rainbow, Single, default_lumi_hint_lead_ms(), LumiSettingsV1 (+3 more)

### Community 207 - "TextInput"
Cohesion: 0.19
Nodes (9): CommunityUi, field_frame(), focus_field(), max_chars_and_allow_filter(), text_field(), TextInput, type_in_edge_cases(), typed() (+1 more)

### Community 208 - "song_library/mod.rs"
Cohesion: 0.14
Nodes (12): DatabaseError, InitializationFailed, PathNotSet, SongNotFound, Sqlite, default_db_path(), init_song_library(), LengthBucket (+4 more)

### Community 209 - "draw_spaced"
Cohesion: 0.26
Nodes (13): baseline(), context(), dimensions(), draw(), draw_spaced(), draw_text(), draw_text_ex(), layout() (+5 more)

### Community 210 - ".apply"
Cohesion: 0.23
Nodes (4): job_file_round_trip(), JobFile, has_saved_job(), unix_now()

### Community 211 - "CalStep"
Cohesion: 0.13
Nodes (14): CalibrationResult, NoNotes, Ok, TooInconsistent, CalStep, GetReady, Quiet, Result (+6 more)

### Community 212 - "content"
Cohesion: 0.15
Nodes (15): list_body(), list_body_branches(), ListBody, Empty, Loading, Offline, Rows, Unavailable (+7 more)

### Community 213 - "free_play/data.rs"
Cohesion: 0.15
Nodes (13): Action, Close, CloseVolume, NextSound, PreviousSound, SetGain, ToggleVolume, DEFAULT_BANK (+5 more)

### Community 214 - "Op"
Cohesion: 0.14
Nodes (14): Op, Account, Download, Info, List, Players, Report, Share (+6 more)

### Community 215 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 216 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 217 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 218 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 220 - "MicSettingsV1"
Cohesion: 0.17
Nodes (7): default_mic_noise_floor_db(), DevicesConfigV1, KnownDeviceV1, MicSettingsV1, calibration_label(), the_calibration_label_reads_the_settings(), calibration_chip()

### Community 221 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 222 - "song.rs"
Cohesion: 0.21
Nodes (11): ChannelConfig, ChannelMode, Alone, Assist, Listen, PlayMode, Learn, Play (+3 more)

### Community 223 - "results.rs"
Cohesion: 0.31
Nodes (11): a_one_hand_run_updates_stats_but_saves_no_high_score(), counts_as_high_score(), only_both_hands_runs_count_as_high_scores(), record_result(), record_result_saves_high_score(), record_result_updates_play_count(), repo_with_song(), resolve_song_id() (+3 more)

### Community 224 - "tone.rs"
Cohesion: 0.26
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 225 - "ListAction"
Cohesion: 0.17
Nodes (12): Sort, New, Popular, ListAction, Download, Next, Prev, Report (+4 more)

### Community 226 - "Offer"
Cohesion: 0.17
Nodes (12): Offer, KeepTrying, LearnMode, OneHand, SlowDown, Glyph, Again, LearnMode (+4 more)

### Community 227 - "MouseButton"
Cohesion: 0.33
Nodes (9): is_key_down(), is_mouse_button_down(), is_mouse_button_pressed(), MouseButton, Left, raw_mouse_button_down(), raw_mouse_button_pressed(), suppress_pointer() (+1 more)

### Community 228 - "InstructionCard"
Cohesion: 0.16
Nodes (11): Fact, FactKind, Goal, Speed, InstructionCard, PillKind, Flame, Muted (+3 more)

### Community 229 - "TxCard"
Cohesion: 0.18
Nodes (11): TxCard, Busy, Failed, Idle, NeedAccount, NotEnough, Ready, Recording (+3 more)

### Community 230 - "neothesia"
Cohesion: 0.35
Nodes (11): community-proto, community-server, course-model, devices, lumi, midi-file, midi-io, neothesia (+3 more)

### Community 231 - "GalleryPage"
Cohesion: 0.20
Nodes (8): GalleryPage, .ALL, Controls, Display, Media, Overlays, Settings, Stage

### Community 233 - "src/audio.rs"
Cohesion: 0.28
Nodes (4): decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), SAMPLE_RATE

### Community 234 - "Rgba"
Cohesion: 0.25
Nodes (7): old_names_alias_studio_dark(), rgb(), h(), linear(), luminance(), NOTE_PALETTE, Rgba

### Community 235 - "Input"
Cohesion: 0.25
Nodes (5): capture(), feed_with(), Input, releases_shortcuts_and_keys_without_a_position_do_not_feed_the_detector(), take_detected_layout()

### Community 236 - "pointer.rs"
Cohesion: 0.50
Nodes (7): interact(), interact_click_needs_press_inside_and_enabled(), Interaction, Pointer, ptr(), visual(), visual_follows_the_interaction()

### Community 237 - "neothesia-core/src/lib.rs"
Cohesion: 0.29
Nodes (4): Box2D, Point, Rect, Size

### Community 238 - "Item"
Cohesion: 0.29
Nodes (6): Item, Collapsed, Empty, Finished, Locked, Unit

### Community 239 - "CardBody"
Cohesion: 0.29
Nodes (7): card_body(), CardBody, Empty, Loading, Rows, Unknown, the_cards_say_loading_empty_or_nothing_when_the_request_failed()

### Community 240 - "share_dialog"
Cohesion: 0.29
Nodes (7): DialogAction, Cancel, None, Submit, error_lines(), error_row_h(), share_dialog()

### Community 241 - "FilterLook"
Cohesion: 0.33
Nodes (6): sort_width(), filter_select_width(), FilterLook, Compact, Full, Icon

### Community 242 - "ReportReason"
Cohesion: 0.33
Nodes (6): ReportReason, Broken, Copyright, Offensive, Other, REPORT_REASONS

### Community 243 - "ThemePreset"
Cohesion: 0.33
Nodes (6): ALL_THEMES, CLASSIC_LIGHT, DARK_PRO, HIGH_CONTRAST, SONIC_OBSIDIAN, ThemePreset

### Community 244 - "is_calibration_onset"
Cohesion: 0.33
Nodes (3): is_calibration_onset(), only_middle_c_counts_as_onset(), only_a_microphone_c4_counts_as_an_onset()

### Community 247 - "font_for"
Cohesion: 0.50
Nodes (4): font_for(), font_for_maps_weights(), countdown_digit_uses_the_display_font_at_a_fixed_size(), countdown_font()

### Community 248 - "Family"
Cohesion: 0.40
Nodes (4): Family, Inter, Sora, ts()

### Community 249 - "TxTick"
Cohesion: 0.40
Nodes (5): TxTick, Balance, Follow, Idle, Page

### Community 251 - "vmouse"
Cohesion: 0.83
Nodes (3): mouse_position(), screen_to_virtual(), vmouse()

## Knowledge Gaps
- **997 isolated node(s):** `Course`, `Song`, `Download`, `Downloaded`, `Update` (+992 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3072 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **18 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `theme`, `settings/view.rs`, `song_details/data.rs`, `score/data.rs`, `scene/create/mod.rs`, `Response`, `settings/data.rs`, `Request`, `reset`, `DeviceId`, `progress/engine.rs`, `OutputManager`, `home/data.rs`, `driver.rs`, `logic.rs`, `sidebar.rs`, `Config`, `playing/mod.rs`, `SongEntry`, `scene/community/mod.rs`, `NeothesiaEvent`, `images.rs`, `kit/toast.rs`, `bank.rs`, `TranscribePanel`, `Sonicthesia`, `community.rs`, `app.rs`, `CommunityScene`, `PlyPlayingScene`, `PlyScene`, `duration`, `recorder.rs`, `lesson_scene.rs`, `advice.rs`, `mic_calibration/data.rs`, `scene/course/mod.rs`, `text.rs`, `first_run/mod.rs`, `super`, `background_scan.rs`, `learn/mod.rs`, `Identity`, `song.rs`, `Input`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Are the 316 inferred relationships involving `theme()` (e.g. with `best_card()` and `best_row()`) actually correct?**
  _`theme()` has 316 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Course`, `Song`, `Download` to the rest of the system?**
  _997 weakly-connected nodes found - possible missing edges._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.051900963431057705 - nodes in this community are weakly interconnected._
- **Why does `theme()` connect `theme` to `settings/view.rs`, `devices.rs`, `song_details/data.rs`, `course/view.rs`, `learn/view.rs`, `overlay.rs`, `piano_sound.rs`, `song_details/view.rs`, `button_width`, `library/view.rs`, `transcribe_view.rs`, `overlays.rs`, `draw_icon`, `appearance.rs`, `community/view.rs`, `.new`, `display.rs`, `reset`, `profile/view.rs`, `home/view.rs`, `sidebar.rs`, `create/view.rs`, `lesson_view.rs`, `popovers.rs`, `TextStyle`, `segmented.rs`, `draw_styled_ellipsized`, `editor.rs`, `images.rs`, `kit/toast.rs`, `Values`, `containers.rs`, `first_run/view.rs`, `community.rs`, `ChipTone`, `free_play/view.rs`, `score/view.rs`, `app.rs`, `mic_calibration/view.rs`, `feedback.rs`, `duration`, `piano_roll.rs`, `folders.rs`, `interact.rs`, `theme.rs`, `draw`, `key_test.rs`, `vh`, `Rect`, `first_run/mod.rs`, `recording_row`?**
  _High betweenness centrality (0.029) - this node is a cross-community bridge._
- **Are the 315 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 315 INFERRED edges - model-reasoned connections that need verification._
- **Should `AppState` be split into smaller, more focused modules?**
  _Cohesion score 0.03862758463985458 - nodes in this community are weakly interconnected._