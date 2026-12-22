# Graph Report - Sonicthesia  (2026-12-22)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 10870 nodes · 34449 edges · 276 communities (255 shown, 21 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 5053 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `d4d91055`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- devices.rs
- theme
- learn/view.rs
- piano_sound.rs
- course/view.rs
- settings/view.rs
- transcribe_view.rs
- overlay.rs
- score/data.rs
- scene/create/mod.rs
- AppState
- community/view.rs
- settings/data.rs
- display.rs
- Context
- design/mod.rs
- button.rs
- lesson_view.rs
- home/view.rs
- keys
- .new
- profile/view.rs
- Signed
- PlyPlayingScene
- scene/community/mod.rs
- lumi_probe.rs
- reset
- progress/engine.rs
- logic.rs
- driver.rs
- Response
- codec.rs
- home/data.rs
- panels.rs
- ButtonProps
- app.rs
- song_details/view.rs
- test_app
- duration
- song_details/data.rs
- editor.rs
- PlyWaterfallRenderer
- create/view.rs
- Request
- generate.rs
- flatpak-cargo-generator.py
- Config
- ApiResult
- config/model.rs
- profile/data.rs
- manager.rs
- create/store.rs
- ApiErrorCode
- OutputManager
- TranscribePanel
- library/data.rs
- Icon
- studio.rs
- kit/toast.rs
- bank.rs
- first_run/view.rs
- gfx/mod.rs
- shell_layout
- images.rs
- session.rs
- NeothesiaEvent
- piano_roll.rs
- library/view.rs
- recorder.rs
- Values
- DeviceId
- gfx/input.rs
- learn/data.rs
- EditDoc
- challenges.rs
- lesson_data.rs
- score/view.rs
- course/data.rs
- SettingsInteraction
- mic_calibration/view.rs
- community/scores.rs
- RunRecord
- segmented.rs
- detector.rs
- text.rs
- PianoKeyboardRenderer
- piano_keyboard.rs
- appearance.rs
- client.rs
- backend.rs
- WidgetId
- props
- lesson_scene.rs
- EffectsManager
- synth_backend.rs
- community/data.rs
- ChipTone
- LessonProgress
- key_test.rs
- steps.rs
- community/tests.rs
- analysis.rs
- progress/store.rs
- create/data.rs
- LibraryQuery
- containers.rs
- config/mod.rs
- PlyScene
- ladder.rs
- Metre
- mic_filter.rs
- with
- CoursePage
- SceneLayout
- advice.rs
- OutputDescriptor
- KeyCode
- capture.rs
- super
- share.rs
- infer.rs
- steps
- props
- sidebar.rs
- Sonicthesia
- routes/scores.rs
- models.rs
- LumiSession
- computer_keyboard.rs
- Rect
- database.rs
- tests/transcriptions.rs
- ItemKind
- ListState
- community-server/src/credits.rs
- SynthConfig
- Result
- sound/loader.rs
- .new
- path
- text_style.rs
- SimDevice
- bar_layout
- theme.rs
- community-server/src/main.rs
- Key
- CommunityScene
- popovers.rs
- midi-file/src/lib.rs
- factory.rs
- Take
- draw
- ComputerKeyboardLayout
- timeline.rs
- tests/credits.rs
- track.rs
- reset_settings_keeps_folders_devices_and_flags
- learn/mod.rs
- draw
- router.rs
- src/bars.rs
- song_details/mod.rs
- SortPreference
- mic_calibration/data.rs
- LibrarySort
- src/create/transcribe.rs
- Identity
- DeviceManager<B>
- KeyboardRange
- courses/mod.rs
- mic_calibration.rs
- CardModel
- f
- first_run/mod.rs
- midi-io/src/lib.rs
- steps
- server_url
- nav.rs
- ProfileState
- achievements.rs
- progress/streak.rs
- steps
- PlanState
- sound/engine.rs
- OxiEngine
- xp.rs
- SaveForm
- midi.rs
- LiveScoreTracker
- SqliteSongRepository
- scanner.rs
- TranscribeState
- community_rows_hold_their_text_at_every_text_size
- .new
- tests/follows.rs
- resources.rs
- HostMessage
- tags.rs
- frame_stats.rs
- feedback.rs
- src/course/mod.rs
- course/loader.rs
- .interact
- SettingsSection
- StarRating
- community-proto/src/auth.rs
- tests/scores.rs
- octave.rs
- background_scan.rs
- TouchV1
- tone.rs
- Identity
- Rect
- HudAction
- wav.rs
- profile/mod.rs
- PlaybackState
- toasts.rs
- StreakTracker
- NavItem
- SortPreference
- TimingQuality
- Op
- .apply
- Rect
- Icon
- scripts
- steps
- steps
- steps
- Offer
- Calibration
- TextInput
- Rgba
- pathbuf
- RecordSettings
- GridLayout
- Confirm
- song.rs
- Fps
- escape_goes_back
- .parse_metadata
- neothesia
- StreakMilestone
- play.rs
- src/audio.rs
- drawn_at_scale
- GalleryPage
- MidiInputManager
- FilterLook
- Cell
- cal_step
- CalStep
- CalibrationResult
- CardBody
- share_dialog
- Playback
- ToneField
- SynthSource
- FormAction
- Debounce
- BoardMode
- args.rs
- Best
- text_scale.rs
- JoinHandle<T>
- instance_fonts.sh

## God Nodes (most connected - your core abstractions)
1. `theme()` - 355 edges
2. `c()` - 340 edges
3. `draw_styled()` - 233 edges
4. `Context` - 220 edges
5. `draw_rounded_rectangle()` - 200 edges
6. `text_width()` - 193 edges
7. `reset()` - 148 edges
8. `Config` - 139 edges
9. `WidgetId` - 133 edges
10. `NeothesiaEvent` - 112 edges

## Surprising Connections (you probably didn't know these)
- `about_links_open_the_licence_and_project_pages()` --references--> `url`  [INFERRED]
  neothesia/src/scene/settings/view.rs → .github/workflows/docs.yml
- `write_text_scale_pngs()` --calls--> `with_text_scale()`  [INFERRED]
  neothesia/src/scene/text_scale.rs → neothesia-core/src/design/studio.rs
- `kind_str()` --references--> `ItemKind`  [EXTRACTED]
  community-server/src/routes/reports.rs → community-proto/src/api.rs
- `ALL_STYLES` --references--> `TextStyle`  [EXTRACTED]
  neothesia/src/gfx/text_style.rs → neothesia-core/src/design/studio.rs
- `CODE_STYLE` --references--> `TextStyle`  [EXTRACTED]
  neothesia/src/scene/community/view.rs → neothesia-core/src/design/studio.rs

## Import Cycles
- 1-file cycle: `neothesia/src/scene/song_details/view.rs -> neothesia/src/scene/song_details/view.rs`
- 1-file cycle: `neothesia/src/app.rs -> neothesia/src/app.rs`
- 1-file cycle: `neothesia/src/scene/ply_scene.rs -> neothesia/src/scene/ply_scene.rs`
- 1-file cycle: `neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/view.rs`
- 1-file cycle: `neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/synth_backend.rs`
- 1-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/mod.rs`
- 1-file cycle: `neothesia/src/ui/kit/input.rs -> neothesia/src/ui/kit/input.rs`
- 1-file cycle: `neothesia/src/lumi_driver/lights.rs -> neothesia/src/lumi_driver/lights.rs`
- 1-file cycle: `neothesia-core/src/design/mod.rs -> neothesia-core/src/design/mod.rs`
- 2-file cycle: `neothesia/src/scene/settings/community.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/community.rs`
- 2-file cycle: `neothesia/src/scene/settings/folders.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/folders.rs`
- 2-file cycle: `neothesia/src/scene/settings/about.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/about.rs`
- 2-file cycle: `neothesia/src/scene/settings/appearance.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/appearance.rs`
- 2-file cycle: `neothesia/src/scene/settings/general.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/general.rs`
- 2-file cycle: `neothesia/src/scene/settings/piano_sound.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/piano_sound.rs`
- 2-file cycle: `community-server/src/config.rs -> community-server/src/lib.rs -> community-server/src/config.rs`
- 2-file cycle: `neothesia/src/scene/create/data.rs -> neothesia/src/scene/create/transcribe.rs -> neothesia/src/scene/create/data.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/nickname_form.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/view.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/courses/lesson_scene.rs -> neothesia/src/scene/courses/mod.rs -> neothesia/src/scene/courses/lesson_scene.rs`

## Communities (276 total, 21 thin omitted)

### Community 0 - "devices.rs"
Cohesion: 0.02
Nodes (218): draw(), HERO_GAP, HERO_PAD, Layout, licence_rows(), link(), LINK_PAD, LinkRow (+210 more)

### Community 1 - "theme"
Cohesion: 0.04
Nodes (228): draw_rounded_rectangle(), draw_rounded_rectangle_lines(), draw_styled(), draw_styled_ellipsized(), ellipsize(), ellipsize_degenerate_widths(), ellipsize_trims_and_fits(), text_width() (+220 more)

### Community 2 - "learn/view.rs"
Cohesion: 0.03
Nodes (152): wrap_breaks_long_words(), wrap_lines(), wrap_max_lines_ellipsizes(), wrap_respects_width(), CourseCardView, CourseTag, BuiltIn, Community (+144 more)

### Community 3 - "piano_sound.rs"
Cohesion: 0.04
Nodes (121): RoomV1, Dry, Hall, SmallRoom, stack_rows(), a_bank_is_missing_loading_unreadable_or_normal(), ask_remove(), bank() (+113 more)

### Community 4 - "course/view.rs"
Cohesion: 0.04
Nodes (117): a_locked_node_is_not_clickable(), a_mic_only_chord_lesson_says_play_anyway_with_the_warning(), a_perfect_course_has_nothing_to_polish(), a_skipped_lesson_gives_the_expected_node_and_unit_states(), ACTIONS_GAP, an_empty_course_says_so(), BACK, BACK_GAP (+109 more)

### Community 5 - "settings/view.rs"
Cohesion: 0.06
Nodes (111): with_text_scale(), toggle_rect(), a_disabled_lumi_has_no_options_and_the_microphone_rows_follow_its_state(), a_glance_row_opens_its_section_and_setup_runs_again(), a_midi_output_shows_the_note_dims_the_volumes_and_links_to_midi(), about_links_open_the_licence_and_project_pages(), accessibility_switches_and_text_sizes_send_their_choice(), account() (+103 more)

### Community 6 - "transcribe_view.rs"
Cohesion: 0.05
Nodes (111): Pack, button(), a_failed_upload_that_can_be_retried_can_still_pick_other_audio(), an_unavailable_server_shows_one_message_and_a_way_back(), at_1440_the_link_drops_under_the_button_when_the_row_is_full(), audio_card(), BACK_TO_RECORDING, balance_label() (+103 more)

### Community 7 - "overlay.rs"
Cohesion: 0.04
Nodes (95): VIRTUAL_H, VIRTUAL_W, discard_is_the_danger_action_and_keep_editing_has_the_focus(), BODY_MAX_LINES, canvas(), CHECK_W, confirm_focuses_safe_choice(), CONTENT_FROM (+87 more)

### Community 8 - "score/data.rs"
Cohesion: 0.03
Nodes (81): downloads_label(), a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_weak_row_reads_percent_and_main_tag(), a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), Badge, FirstRun (+73 more)

### Community 9 - "scene/create/mod.rs"
Cohesion: 0.05
Nodes (56): MAX_BPM, MIN_BPM, SaveTarget, New, a_running_take_locks_the_landing_links_and_modes(), a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_title_change_does_not_overwrite_the_old_file(), a_waiting_draft_after_back_still_blocks_recording() (+48 more)

### Community 10 - "AppState"
Cohesion: 0.04
Nodes (49): JobCreated, JobState, Done, Failed, Queued, Running, Config, app() (+41 more)

### Community 11 - "community/view.rs"
Cohesion: 0.02
Nodes (104): ACTIONS_GAP, BANNER_H, BEST_COL_GAP, best_columns(), BEST_HINT, BEST_ROW_GAP, BEST_ROW_H, BEST_SUB (+96 more)

### Community 12 - "settings/data.rs"
Cohesion: 0.03
Nodes (94): ColourModeV1, Night, Piano, Rainbow, Single, LumiSettingsV1, OctaveModeV1, Auto (+86 more)

### Community 13 - "display.rs"
Cohesion: 0.03
Nodes (91): empty_page(), tip_height(), tip_words(), a_notice_grows_with_its_title_and_wrapped_body_and_paints_inside_its_rect(), badge_caps_at_99_plus(), badge_text(), badge_width(), BODY_MAX_W (+83 more)

### Community 14 - "Context"
Cohesion: 0.05
Nodes (21): base_dir(), community_songs_dir(), is_community_file(), scan_directories(), Context, FpsTicker, InputHandler, WindowState (+13 more)

### Community 15 - "design/mod.rs"
Cohesion: 0.02
Nodes (90): ALL_THEMES, BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING (+82 more)

### Community 16 - "button.rs"
Cohesion: 0.04
Nodes (62): TextStyle, Body, BodyStrong, Caption, Display, H1, H2, H3 (+54 more)

### Community 17 - "lesson_view.rs"
Cohesion: 0.05
Nodes (86): TopBar, Warning, a_click_on_a_tile_picks_that_offer(), a_long_title_is_ellipsized_in_the_top_bar_and_the_cards(), BetweenPlan, BODY_MAX_LINES, cards(), click() (+78 more)

### Community 18 - "home/view.rs"
Cohesion: 0.05
Nodes (71): corner(), corners(), draw_image_cover_corners(), draw_rectangle_lines(), draw_rounded_rectangle_corners(), draw_shadow(), paint(), push_clip() (+63 more)

### Community 19 - "keys"
Cohesion: 0.06
Nodes (80): escape_closes_the_profile_and_is_not_left_for_back(), header(), disabled_icon_button_ignores_click_and_focus(), focused_button_keeps_focus_when_it_starts_loading(), inner_area_under(), scroll_area_on(), arrow_keys_move_spatially(), begin_frame() (+72 more)

### Community 20 - ".new"
Cohesion: 0.08
Nodes (83): click_once(), loading_button_ignores_enter(), area(), at_wheel(), clipped_out_rail_item_shows_no_tooltip(), disabled_tabs_ignore_click_and_focus(), focus_into_view_scrolls(), hidden_row_under_pointer_ignores_click() (+75 more)

### Community 21 - "profile/view.rs"
Cohesion: 0.06
Nodes (81): ach_cap(), ach_cols(), ach_count_text(), ach_shown(), ach_toggle(), PageState, run_cap(), show_all_toggles_the_grid() (+73 more)

### Community 22 - "Signed"
Cohesion: 0.06
Nodes (48): Account, FeedItem, PlayerProfile, PlayerSummary, ServerInfo, client_ip_hash(), header(), OptionalSigned (+40 more)

### Community 23 - "PlyPlayingScene"
Cohesion: 0.05
Nodes (29): DifficultyLevel, Easy, Hard, Medium, learn_mode_enables_wait(), play_mode_forces_full_speed(), PlaybackSettings, PlayMode (+21 more)

### Community 24 - "scene/community/mod.rs"
Cohesion: 0.07
Nodes (51): ClientError, Api, Unreachable, error_line(), a_key_without_a_looked_up_account_is_asked_for_first(), a_refused_share_stays_in_the_dialog_with_the_reason(), a_share_in_flight_is_not_dismissed_by_escape(), a_star_change_lands_in_the_difficulty_sent() (+43 more)

### Community 25 - "lumi_probe.rs"
Cohesion: 0.05
Nodes (32): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+24 more)

### Community 26 - "reset"
Cohesion: 0.11
Nodes (70): ThemeKind, Dark, HighContrast, Light, clips_of_a_page_slide(), begin_frame(), draw_rectangle(), end_frame() (+62 more)

### Community 27 - "progress/engine.rs"
Cohesion: 0.07
Nodes (48): is_song_key(), local_day(), local_day_uses_offset_and_handles_negatives(), CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY, db() (+40 more)

### Community 28 - "logic.rs"
Cohesion: 0.05
Nodes (71): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), countdown_counts_3_2_1(), countdown_digit() (+63 more)

### Community 29 - "driver.rs"
Cohesion: 0.07
Nodes (41): auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow(), celebration_notes(), CELEBRATION_SECS, CONFIRM_REQUEST_AFTER, CONFIRM_TIMEOUT, driver_uses_its_target_octave_immediately_then_confirms() (+33 more)

### Community 30 - "Response"
Cohesion: 0.05
Nodes (40): fingerprint_cached_and_recomputed_on_change(), mtime_of(), path_for(), SCHEMA, song_fingerprint(), AppEvent, Downloaded, Shared (+32 more)

### Community 31 - "codec.rs"
Cohesion: 0.06
Nodes (58): bit_writer_reader_roundtrip(), BitReader, BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), COALESCE_BELOW, compute_diff() (+50 more)

### Community 32 - "home/data.rs"
Cohesion: 0.06
Nodes (63): a_resume_record_for_a_deleted_song_is_ignored(), at(), build_hero(), build_recent(), build_today(), build_week(), clock(), clock_formats_minutes_and_seconds() (+55 more)

### Community 33 - "panels.rs"
Cohesion: 0.08
Nodes (56): measure_text(), hud_layout(), HudLayout, Hud, HudView, TOOLTIP_DELAY_SECS, countdown_pose(), countdown_pose_scales_in_each_digit() (+48 more)

### Community 34 - "ButtonProps"
Cohesion: 0.06
Nodes (67): action_props(), action_w(), downloaded_w(), follow_props(), row_follow_props(), PanelModel, Block, block() (+59 more)

### Community 35 - "app.rs"
Cohesion: 0.04
Nodes (51): a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), a_sliding_page_never_paints_over_the_sidebar(), apply_deep_link(), back_from_empty_history_goes_home(), back_is_noop(), back_on_home_is_a_noop_even_with_history(), back_target(), clear_resume() (+43 more)

### Community 36 - "song_details/view.rs"
Cohesion: 0.04
Nodes (59): HandSelection, Both, Left, Right, avatar_initials_and_counts(), only_tracks_that_play_for_you_stay_hidden(), players_line(), TrackRow (+51 more)

### Community 37 - "test_app"
Cohesion: 0.07
Nodes (57): TakedownReason, Copyright, Offensive, Other, account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days() (+49 more)

### Community 38 - "duration"
Cohesion: 0.05
Nodes (51): classify_lumi_case_insensitive(), default_settings_rules(), legacy_input_matches_normalised(), MicStatus, Off, Running, Starting, Unavailable (+43 more)

### Community 39 - "song_details/data.rs"
Cohesion: 0.06
Nodes (58): difficulty_tone(), a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip(), a_selection_covers_whole_columns_and_the_loop_agrees(), an_empty_song_has_one_empty_bar(), bar_at_x(), bar_at_x_at_the_edges(), bar_density() (+50 more)

### Community 40 - "editor.rs"
Cohesion: 0.07
Nodes (60): Hand, Left, Right, BAR_GAP, base(), click_at(), content(), content_card() (+52 more)

### Community 41 - "PlyWaterfallRenderer"
Cohesion: 0.05
Nodes (16): NoteList, TrackChannelConfig, test_waterfall_renderer_creation(), test_waterfall_renderer_notes_empty(), hidden_tracks_are_not_drawn(), note(), NoteVisual, PlyWaterfallRenderer (+8 more)

### Community 42 - "create/view.rs"
Cohesion: 0.03
Nodes (67): NO_INPUT_HINT, BANNER_BODY, BANNER_H, BANNER_PAD, BANNER_TITLE, BLOCK_GAP, both(), CHIP_GAP (+59 more)

### Community 43 - "Request"
Cohesion: 0.05
Nodes (52): Board, BoardEntry, CreateAccount, PlayerStats, Report, ReportReason, Broken, Copyright (+44 more)

### Community 44 - "generate.rs"
Cohesion: 0.07
Nodes (58): base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver(), community_song_unresolved_is_error(), degree_pitch() (+50 more)

### Community 45 - "flatpak-cargo-generator.py"
Cohesion: 0.06
Nodes (21): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+13 more)

### Community 46 - "Config"
Cohesion: 0.03
Nodes (5): Config, setup_flag_decides_first_run(), default_mic_noise_floor_db(), KnownDeviceV1, MicSettingsV1

### Community 47 - "ApiResult"
Cohesion: 0.09
Nodes (42): ApiError, ItemSummary, ListPage, ListQuery, Limits, ApiFail, ApiResult, status_for() (+34 more)

### Community 48 - "config/model.rs"
Cohesion: 0.05
Nodes (48): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_animation_offset(), default_animation_speed() (+40 more)

### Community 49 - "profile/data.rs"
Cohesion: 0.07
Nodes (59): achievements_list_shape(), all_achievements(), AchievementView, CalendarDay, ProfileSnapshot, Totals, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today() (+51 more)

### Community 50 - "manager.rs"
Cohesion: 0.09
Nodes (49): alsa_suffix_is_stripped_from_ids(), connects_all_enabled_ports(), DeviceManager, disable_closes_device(), duplicate_group_restarts_when_size_changes(), duplicate_names_bind_distinct_physical_ports(), duplicate_names_get_suffix(), feed_sysex() (+41 more)

### Community 51 - "create/store.rs"
Cohesion: 0.06
Nodes (50): beats_to_ticks(), fixture(), hand_track(), read_single_track_splits_at_middle_c(), read_smf(), render_smf_unchanged_bytes(), render_smf_with(), round_trip() (+42 more)

### Community 52 - "ApiErrorCode"
Cohesion: 0.05
Nodes (50): ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits, InvalidFile (+42 more)

### Community 53 - "OutputManager"
Cohesion: 0.06
Nodes (14): clear_output(), BankStatus, Active, Failed, Idle, Loading, OutputConnection, DummyOutput (+6 more)

### Community 54 - "TranscribePanel"
Cohesion: 0.07
Nodes (20): IMPORT_BPM, Failed, panel(), buy_minutes_toggles_the_packs_and_a_pack_click_sends_checkout(), cancel_sends_cancel_job_for_a_job_the_server_knows(), cancelling_the_nickname_dialog_says_an_account_is_needed_to_transcribe(), choose_other_audio_after_a_lost_upload_drops_the_retry_and_keeps_the_saved_file(), credits() (+12 more)

### Community 55 - "library/data.rs"
Cohesion: 0.05
Nodes (57): a_never_played_song_is_new_and_has_no_score(), an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, card_data(), card_difficulty_length_and_score(), CARD_MIN_W (+49 more)

### Community 56 - "Icon"
Cohesion: 0.04
Nodes (57): Icon, Accessibility, Back, Check, ChevronDown, ChevronRight, Clock, Close (+49 more)

### Community 57 - "studio.rs"
Cohesion: 0.04
Nodes (49): ALL, ALL_STYLES, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL (+41 more)

### Community 58 - "kit/toast.rs"
Cohesion: 0.07
Nodes (32): hit_rect(), at_most_four_visible(), CLOSE_INSET, CLOSE_SIZE, GAP, Geometry, geometry(), grow() (+24 more)

### Community 59 - "bank.rs"
Cohesion: 0.07
Nodes (37): source_tone(), BankEntry, BankFormat, Sf2, Sf3, BankSource, Bundled, Folder (+29 more)

### Community 60 - "first_run/view.rs"
Cohesion: 0.09
Nodes (51): draw_circle(), draw_circle_lines(), draw_wrapped(), DeviceRow, Action, AddFolder, Back, Finish (+43 more)

### Community 61 - "gfx/mod.rs"
Cohesion: 0.07
Nodes (39): update_and_render_use_the_same_virtual_mapping(), virtual_width_for_layout(), with_content_clip(), color_from_rgba(), YELLOW, arc_points(), clear_clip(), clear_paint_offset() (+31 more)

### Community 62 - "shell_layout"
Cohesion: 0.15
Nodes (50): an_empty_board_and_many_tracks_draw(), bar_x(), centre(), click(), clicking_a_hand_segment_sets_the_hands(), clicking_a_mode_card_changes_the_plan(), data(), details_text_stays_inside_its_boxes_at_every_text_size() (+42 more)

### Community 63 - "images.rs"
Cohesion: 0.08
Nodes (34): a_failed_decode_is_never_retried_even_after_eviction(), cache_broken_png_becomes_missing(), cache_missing_file_becomes_missing(), cache_text_file_becomes_missing(), CANCELLED, cover_seed(), Ready, decode() (+26 more)

### Community 64 - "session.rs"
Cohesion: 0.08
Nodes (39): misc(), rgb565(), ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload(), BEGIN_RESEND (+31 more)

### Community 65 - "NeothesiaEvent"
Cohesion: 0.05
Nodes (37): NeothesiaEvent, Back, FinishFirstRun, FreePlay, LessonRungDone, MidiInput, ResumeFromSettings, ShareToCommunity (+29 more)

### Community 66 - "piano_roll.rs"
Cohesion: 0.08
Nodes (27): draw_line(), hit(), a_click_on_an_off_grid_note_changes_nothing(), dashed_line(), dashed_rect(), doc_end(), DRAG_THRESHOLD, EDGE_PX (+19 more)

### Community 67 - "library/view.rs"
Cohesion: 0.07
Nodes (50): hash(), mix(), list_cols(), list_columns_do_not_overlap_and_leave_the_title_room(), ListCols, a_column_header_sets_the_sort(), bach(), BAR_GAP (+42 more)

### Community 68 - "recorder.rs"
Cohesion: 0.09
Nodes (37): hand_for(), two_part_map(), MidiNote, MidiTrack, build_run(), build_run_matches_presses(), disturbed_runs_are_not_timed(), DOUBLED_NOTE_SECS (+29 more)

### Community 69 - "Values"
Cohesion: 0.08
Nodes (43): height(), hero_h(), layout(), access_layout(), accessibility_height(), height(), layout(), toggle_rect() (+35 more)

### Community 70 - "DeviceId"
Cohesion: 0.08
Nodes (24): id(), MIC_ID, DeviceEvent, Connected, Disconnected, Midi, SysEx, DeviceId (+16 more)

### Community 71 - "gfx/input.rs"
Cohesion: 0.09
Nodes (33): a_key_without_a_physical_key_falls_back_to_the_logical_one(), a_qwertz_keyboard_plays_by_position_so_its_z_is_not_an_octave_key(), an_azerty_keyboard_plays_c4_from_the_key_in_the_a_position(), azerty_keys_play_by_position_not_by_letter(), capture(), consuming_hides_piano_letters_from_is_key_pressed(), down(), every_key_press_feeds_the_layout_detector_without_consuming_it() (+25 more)

### Community 72 - "learn/data.rs"
Cohesion: 0.09
Nodes (47): LessonKey, PracticePart, New, Review, WarmUp, a_brand_new_player_gets_the_first_lesson(), a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state(), a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan() (+39 more)

### Community 73 - "EditDoc"
Cohesion: 0.09
Nodes (36): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+28 more)

### Community 74 - "challenges.rs"
Cohesion: 0.09
Nodes (49): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+41 more)

### Community 75 - "lesson_data.rs"
Cohesion: 0.11
Nodes (44): a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best(), between_miss() (+36 more)

### Community 76 - "score/view.rs"
Cohesion: 0.10
Nodes (47): bin_tone(), actions(), card_chrome(), card_title(), center(), CHIP_GAP, chips_wrap_when_they_do_not_fit(), content() (+39 more)

### Community 77 - "course/data.rs"
Cohesion: 0.10
Nodes (44): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+36 more)

### Community 78 - "SettingsInteraction"
Cohesion: 0.04
Nodes (44): SettingsInteraction, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice, DeleteAccount (+36 more)

### Community 79 - "mic_calibration/view.rs"
Cohesion: 0.09
Nodes (41): centred(), a_result_buttons_retry_and_accept(), BEAT, BEAT_GAP, beats(), BODY_W, button_row(), C4_KEY (+33 more)

### Community 80 - "community/scores.rs"
Cohesion: 0.07
Nodes (38): ScoreAck, every_branch(), is_learn(), NotRanked, Disturbed, FreePlay, LearnMode, NoHits (+30 more)

### Community 81 - "RunRecord"
Cohesion: 0.08
Nodes (38): NoteOutcome, Hit, Miss, NoteRecord, OKAY_WINDOW_MS, RunRecord, timing_histogram(), ACTIVE_WINDOW_SECS (+30 more)

### Community 82 - "segmented.rs"
Cohesion: 0.10
Nodes (42): a_choice_that_may_be_unset_reports_every_pick(), centred_top(), DISABLED_ALPHA, disabled_segmented_slider_stepper_ignore_input_and_focus(), FIT_PAD, fit_pad(), FIT_PAD_COMPACT, fit_weights() (+34 more)

### Community 83 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 84 - "text.rs"
Cohesion: 0.08
Nodes (36): baseline(), context(), dimensions(), draw(), draw_spaced(), draw_text(), draw_text_ex(), every_character_in_the_ui_has_a_glyph() (+28 more)

### Community 85 - "PianoKeyboardRenderer"
Cohesion: 0.09
Nodes (9): Vec2, InputSource, Gamepad, Keyboard, Midi, Mouse, KeyAnimation, PianoKeyboardRenderer (+1 more)

### Community 86 - "piano_keyboard.rs"
Cohesion: 0.06
Nodes (16): KeyboardTheme, NoteColor, OctaveTheme, PianoTheme, ThemeName, Classic, Modern, Neon (+8 more)

### Community 87 - "appearance.rs"
Cohesion: 0.06
Nodes (43): AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, BARS, BLACK_LEFTS, contrast_row(), draw(), draw_accessibility() (+35 more)

### Community 88 - "client.rs"
Cohesion: 0.13
Nodes (12): Client, BadResponse, ClientResult, enc(), kind_path(), MAX_DOWNLOAD, multipart(), now() (+4 more)

### Community 89 - "backend.rs"
Cohesion: 0.09
Nodes (19): MidirBackend, MidirHandle, MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair() (+11 more)

### Community 90 - "WidgetId"
Cohesion: 0.06
Nodes (37): id(), id(), id(), id(), id(), id(), id(), id() (+29 more)

### Community 91 - "props"
Cohesion: 0.12
Nodes (42): a_download_click_sends_the_download_and_downloaded_rows_have_no_button(), a_failed_profile_offers_retry_for_the_same_player(), a_follow_click_asks_to_follow_and_a_following_click_to_unfollow(), a_row_click_opens_that_profile_and_the_button_does_not(), a_tab_click_reports_the_tab_and_switching_sends_one_list_request(), account(), CardParts, choosing_the_other_sort_asks_for_it() (+34 more)

### Community 92 - "lesson_scene.rs"
Cohesion: 0.10
Nodes (18): leave_run(), leaving_a_run_clears_what_it_left_behind(), exit_event(), LessonScene, next_lesson(), Phase, Between, Instruction (+10 more)

### Community 93 - "EffectsManager"
Cohesion: 0.08
Nodes (4): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback

### Community 94 - "synth_backend.rs"
Cohesion: 0.11
Nodes (24): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), SAMPLES_SIZE (+16 more)

### Community 95 - "community/data.rs"
Cohesion: 0.09
Nodes (39): BestSong, best(), BestRowView, days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), feed_lines_and_meta(), feed_rows() (+31 more)

### Community 96 - "ChipTone"
Cohesion: 0.07
Nodes (37): part_tone(), CardData, RowData, card_props(), ChipTone, Accent, Danger, Info (+29 more)

### Community 97 - "LessonProgress"
Cohesion: 0.13
Nodes (28): course(), is_unlocked(), lesson(), LessonProgress, migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews(), skipping_marks_the_lesson_and_keeps_its_record() (+20 more)

### Community 98 - "key_test.rs"
Cohesion: 0.10
Nodes (34): HIGH_CONTRAST, Palette, black_keys_are_darker_than_white_keys_in_every_theme(), black_keys_are_detected_and_sit_between_whites(), black_x_fraction(), c3_is_key_zero_and_c4_is_white_key_seven(), FIRST_NOTE, is_black() (+26 more)

### Community 99 - "steps.rs"
Cohesion: 0.07
Nodes (29): dev(), device_rows(), device_status(), DeviceStatus, Connected, NotConnected, ReceivingNotes, FirstRun (+21 more)

### Community 100 - "community/tests.rs"
Cohesion: 0.12
Nodes (27): duplicate(), forget_at(), key_path(), key_path_in(), keystore_round_trip(), load(), load_at(), save_at() (+19 more)

### Community 101 - "analysis.rs"
Cohesion: 0.10
Nodes (36): bars(), coach_text(), coach_text_examples(), Count, course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE (+28 more)

### Community 102 - "progress/store.rs"
Cohesion: 0.12
Nodes (34): add_xp_event(), clear_resume(), count_xp_events(), DayRow, decode_kind(), delete_weak_tag(), ensure_schema(), get_state() (+26 more)

### Community 103 - "create/data.rs"
Cohesion: 0.09
Nodes (35): RecordingEntry, a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline() (+27 more)

### Community 104 - "LibraryQuery"
Cohesion: 0.09
Nodes (26): catalog_without_dirs_puts_everything_in_my_folders(), filter_source(), slot(), a_pending_source_is_read_once(), a_symlinked_config_dir_still_matches_canonical_song_paths(), apply_source(), counts_and_apply_source(), dirs() (+18 more)

### Community 105 - "containers.rs"
Cohesion: 0.09
Nodes (34): BAR_GUTTER, BAR_H, BAR_INSET, BAR_W, Drag, DRAG_THRESHOLD, FADE_H, FADE_STEP (+26 more)

### Community 106 - "config/mod.rs"
Cohesion: 0.10
Nodes (27): config_round_trips_library_prefs(), config_round_trips_ui_theme(), known_devices_roundtrip(), legacy_fixed_touch_survives_first_bank_pick(), lumi_settings_are_clamped(), lumi_settings_default_when_missing(), lumi_settings_roundtrip(), mic_settings_roundtrip() (+19 more)

### Community 107 - "PlyScene"
Cohesion: 0.08
Nodes (11): a_click_keeps_its_song_when_the_list_reorders(), a_running_scan_with_no_report_shows_the_scanning_state(), entry(), open_event(), opening_a_missing_file_gives_no_event(), PlySongLibraryScene, request_open(), SCAN_REFRESH_SECS (+3 more)

### Community 108 - "ladder.rs"
Cohesion: 0.12
Nodes (24): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+16 more)

### Community 109 - "Metre"
Cohesion: 0.12
Nodes (22): early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes(), MAX_TAKE, Metre, .ALL, FourFour (+14 more)

### Community 110 - "mic_filter.rs"
Cohesion: 0.12
Nodes (29): all_notes_off_and_clear_release_guard(), cc(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay(), guard_tail_secs() (+21 more)

### Community 111 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 112 - "CoursePage"
Cohesion: 0.12
Nodes (27): CoursePage, Finish, UiState, a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None (+19 more)

### Community 113 - "SceneLayout"
Cohesion: 0.07
Nodes (20): CLICK_NOTE, CLICK_LENGTH_SECS, SceneLayout, FullFlex, Letterbox, Shell, ease_out_cubic(), back_slides_in_from_the_left() (+12 more)

### Community 114 - "advice.rs"
Cohesion: 0.13
Nodes (22): Advice, PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice(), song_sections() (+14 more)

### Community 115 - "OutputDescriptor"
Cohesion: 0.07
Nodes (9): ActiveNote, MidiBackend, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo, OutputDescriptor, DummyOutput, MidiOut (+1 more)

### Community 116 - "KeyCode"
Cohesion: 0.06
Nodes (34): KeyCode, Backspace, Delete, Down, End, Enter, Escape, F3 (+26 more)

### Community 117 - "capture.rs"
Cohesion: 0.10
Nodes (9): AudioTap, cpal_capture_fails_gracefully_without_device(), CpalCapture, mic_tap_never_blocks(), open_stream(), Pending, START_TIMEOUT, TapSender (+1 more)

### Community 118 - "super"
Cohesion: 0.10
Nodes (17): BODY, HEADLINE, draw(), next_theme(), theme_cycles_dark_light_high_contrast(), body_font(), draw(), draw_body() (+9 more)

### Community 119 - "share.rs"
Cohesion: 0.13
Nodes (26): ShareMeta, course_share_rewrites_song_files(), course_share_uploads_songs_first_and_tolerates_already_shared(), course_with_song_file(), course_without_song_files_is_shared_as_written(), CourseShare, default_meta(), file_stem() (+18 more)

### Community 120 - "infer.rs"
Cohesion: 0.11
Nodes (18): TranscribedNote, deframe(), enframe(), get_binarized_output_from_regression(), is_monotonic_neighbour(), join(), note_detection_with_onset_offset_regress(), note_detection_with_onset_offset_regress_inner() (+10 more)

### Community 121 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 122 - "props"
Cohesion: 0.15
Nodes (33): RecordingRowView, TakeView, CountIn, Recording, a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe(), an_unusable_input_cannot_be_chosen(), balance_w(), click() (+25 more)

### Community 123 - "sidebar.rs"
Cohesion: 0.11
Nodes (31): paint_sidebar_panel(), ShellLayout, SidebarHit, DeviceCard, Item, bottom_item_rect(), CARD_GAP_BELOW, CARD_H (+23 more)

### Community 124 - "Sonicthesia"
Cohesion: 0.10
Nodes (14): EguiApp, Sonicthesia, clear_background(), drawing_outside_a_frame_is_a_no_op(), get_time(), screen_height(), screen_size(), screen_width() (+6 more)

### Community 125 - "routes/scores.rs"
Cohesion: 0.12
Nodes (19): Checkout, CheckoutReq, Credits, checkout(), get(), board(), BOARD_TOP, BoardQuery (+11 more)

### Community 126 - "models.rs"
Cohesion: 0.08
Nodes (25): to_db_maps_fields_and_trims_search(), DifficultyBand, .ALL, Easy, Hard, Medium, FilterState, HighScoreEntry (+17 more)

### Community 127 - "LumiSession"
Cohesion: 0.12
Nodes (12): LumiSession, Packet, SessionState, Challenging, Ended, Failed, Handshaking, Idle (+4 more)

### Community 128 - "computer_keyboard.rs"
Cohesion: 0.13
Nodes (25): a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz(), is_piano_key() (+17 more)

### Community 129 - "Rect"
Cohesion: 0.13
Nodes (30): action_rects(), dialog_props(), dlg_id(), footer_bar(), footer_parts(), hero_button_rect(), loading_w(), modal_body_w() (+22 more)

### Community 130 - "database.rs"
Cohesion: 0.16
Nodes (27): add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, each_new_sort_orders_a_four_song_fixture(), find_song_id_by_path_matches_upserted_song(), fresh_database_is_v10_with_new_columns() (+19 more)

### Community 131 - "tests/transcriptions.rs"
Cohesion: 0.26
Nodes (24): app(), audio_files(), bal(), cancel_queued_refunds(), cost_computed_server_side(), expired_results_are_deleted(), failed_job_refunds_and_deletes_audio(), FakeTranscriber (+16 more)

### Community 132 - "ItemKind"
Cohesion: 0.13
Nodes (27): ItemKind, Course, Song, account_key(), credits(), credits_grant(), kind_str(), open_db() (+19 more)

### Community 133 - "ListState"
Cohesion: 0.08
Nodes (23): Sort, New, Popular, ListAction, Download, Next, Prev, Report (+15 more)

### Community 134 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (21): add_entry(), ADMIN, apply_adjustment(), CHARGEBACK, checkout_of(), credit_purchase(), FREE, grant_free_once() (+13 more)

### Community 135 - "SynthConfig"
Cohesion: 0.13
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 136 - "Result"
Cohesion: 0.13
Nodes (4): DatabaseConnection, Result, song_from_row(), SongRepository

### Community 137 - "sound/loader.rs"
Cohesion: 0.15
Nodes (21): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank_checked(), LoadedBank (+13 more)

### Community 138 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 139 - "path"
Cohesion: 0.10
Nodes (12): env_secret(), PackConfig, PaddleEnv, Live, Sandbox, parses_packs_and_never_prints_secrets(), Secret, CheckoutCreated (+4 more)

### Community 140 - "text_style.rs"
Cohesion: 0.10
Nodes (26): Family, Inter, Sora, ts(), TypeSpec, font_for(), font_for_maps_weights(), row_height() (+18 more)

### Community 141 - "SimDevice"
Cohesion: 0.12
Nodes (18): checksum(), PROGRAM, apply_data_change(), parse_host(), payload_of(), Rx, Begin, Challenge (+10 more)

### Community 142 - "bar_layout"
Cohesion: 0.12
Nodes (29): Catalog, filter_bar_level(), Level, .ALL, L0, L1, L2, L3 (+21 more)

### Community 143 - "theme.rs"
Cohesion: 0.13
Nodes (24): ACTIVE, active_kind_round_trips(), env_wins(), following_uses_the_system_theme(), following_without_a_system_theme_keeps_the_chosen_one(), frame_prefs(), FramePrefs, high_contrast_ignores_the_system() (+16 more)

### Community 144 - "community-server/src/main.rs"
Cohesion: 0.08
Nodes (25): Admin, Ban, Credits, CreditsGrant, Hide, Reports, Scores, ScoresRemove (+17 more)

### Community 145 - "Key"
Cohesion: 0.09
Nodes (11): Box2D, Point, Rect, Size, Key, KeyKind, Neutral, Sharp (+3 more)

### Community 146 - "CommunityScene"
Cohesion: 0.11
Nodes (10): ShareTarget, Course, Song, a_failed_request_goes_to_the_profile_that_was_loading_else_the_tab(), a_row_click_asks_for_that_profile_which_then_shows(), CommunityScene, follow_asks_to_follow_and_the_answer_asks_for_both_lists_again(), players_refresh() (+2 more)

### Community 147 - "popovers.rs"
Cohesion: 0.11
Nodes (23): GAIN_MAX, Modal, None, Pause, Settings, Volume, FALL_DEFAULT, fall_from_unit() (+15 more)

### Community 148 - "midi-file/src/lib.rs"
Cohesion: 0.13
Nodes (18): MidiFile, parse_time_signatures(), time_signatures_parsed(), TimeSignatureEvent, a_track_name_that_is_not_utf8_is_read_lossily(), fixture(), general_midi_names(), gm_program_name() (+10 more)

### Community 149 - "factory.rs"
Cohesion: 0.11
Nodes (28): frame(), BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode, Night (+20 more)

### Community 150 - "Take"
Cohesion: 0.10
Nodes (9): clock(), Input, Keyboard, Microphone, Inputs, only_the_chosen_input_is_recorded(), Take, take_clicks_are_not_recorded_and_stop_after_50ms() (+1 more)

### Community 151 - "draw"
Cohesion: 0.15
Nodes (27): a_covered_card_asks_for_its_cover_once_only_when_visible(), arrow_keys_move_between_cards_including_the_next_row(), catalog_of(), Change, Filter, Sort, Source, View (+19 more)

### Community 152 - "ComputerKeyboardLayout"
Cohesion: 0.10
Nodes (16): ComputerKeyboardChoice, .ALL, Manual, Match, ComputerKeyboardLayout, .ALL, Azerty, Qwerty (+8 more)

### Community 153 - "timeline.rs"
Cohesion: 0.17
Nodes (21): drag_loop_handle(), LoopHandle, End, Start, Drag, Handle, Seek, enabled() (+13 more)

### Community 154 - "tests/credits.rs"
Cohesion: 0.27
Nodes (23): adjustment(), adjustment_total(), admin_grant(), bal(), chargeback_can_go_negative(), checkout_returns_url_with_custom_data(), free_minutes_granted_once(), hook() (+15 more)

### Community 155 - "track.rs"
Cohesion: 0.15
Nodes (9): pulse_to_duration(), TempoEvent, TempoTrack, build(), EventsBuilder, MidiEvent, NoteInfo, ProgramEvent (+1 more)

### Community 156 - "reset_settings_keeps_folders_devices_and_flags"
Cohesion: 0.13
Nodes (10): folders_roundtrip_through_file(), Model, old_file_without_new_fields_keeps_folders(), reset_settings_keeps_folders_devices_and_flags(), temp_dir(), text_scale_accepts_only_known_steps(), the_keyboard_layout_choice_and_the_detected_layout_round_trip_with_their_stored_ids(), the_letters_shown_are_the_manual_choice_else_the_detected_layout_else_qwerty() (+2 more)

### Community 157 - "learn/mod.rs"
Cohesion: 0.13
Nodes (18): TodayState, Done, FirstLesson, Plan, a_session_starts_its_first_step_and_queues_the_rest(), is_start(), key(), LearnScene (+10 more)

### Community 158 - "draw"
Cohesion: 0.17
Nodes (23): Tab, Courses, Players, Songs, PlayersState, browse(), click_pl(), CommunityUi (+15 more)

### Community 159 - "router.rs"
Cohesion: 0.18
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 160 - "src/bars.rs"
Cohesion: 0.15
Nodes (13): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+5 more)

### Community 161 - "song_details/mod.rs"
Cohesion: 0.10
Nodes (22): Overflow, EditRecording, overflow_item_visibility(), overflow_items(), Share, ResumeInfo, ScoreLine, SongDetailsData (+14 more)

### Community 162 - "SortPreference"
Cohesion: 0.09
Nodes (15): FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc, LastPlayedAsc (+7 more)

### Community 163 - "mic_calibration/data.rs"
Cohesion: 0.12
Nodes (20): SILENCE_SECS, Action, Accept, Cancel, OpenMidiSettings, Retry, Start, actions() (+12 more)

### Community 164 - "LibrarySort"
Cohesion: 0.08
Nodes (19): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+11 more)

### Community 165 - "src/create/transcribe.rs"
Cohesion: 0.13
Nodes (23): audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), max_samples(), MAX_SECS, new_upload_id() (+15 more)

### Community 166 - "Identity"
Cohesion: 0.18
Nodes (4): Identity, multipart(), T0, TestApp

### Community 167 - "DeviceManager<B>"
Cohesion: 0.13
Nodes (4): DeviceManager<B>, FakeCapture, AudioCapture, AudioSink

### Community 168 - "KeyboardRange"
Cohesion: 0.12
Nodes (7): KEY_AIS, KEY_CIS, KEY_DIS, KEY_FIS, KEY_GIS, KeyboardRange, KeyId

### Community 169 - "courses/mod.rs"
Cohesion: 0.17
Nodes (17): hit_window_song_secs(), recorded_window_matches_live_window_at_speed(), chord_warning(), chord_warning_only_mic_only(), hand_name(), HandFocus, hit_window_constant_in_real_time(), HIT_WINDOW_SECS (+9 more)

### Community 170 - "mic_calibration.rs"
Cohesion: 0.13
Nodes (22): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, clicks(), IGNORED_CLICKS, is_calibration_onset(), latency_from_onsets() (+14 more)

### Community 171 - "CardModel"
Cohesion: 0.09
Nodes (21): CardModel, Between, Drill, Instruction, Offers, Result, Fact, FactKind (+13 more)

### Community 172 - "f"
Cohesion: 0.20
Nodes (20): f(), clamp_speed(), notes_to_real_time(), song_time_scales_to_real_time(), brightness_scales(), dim_then_full_then_off(), flash_overrides(), inp() (+12 more)

### Community 173 - "first_run/mod.rs"
Cohesion: 0.15
Nodes (11): escape_closes_the_output_menu_before_going_back(), fixture_folders(), fixture_outputs(), is_note_press(), OUTPUT_REFRESH, rows(), run(), run_with() (+3 more)

### Community 174 - "midi-io/src/lib.rs"
Cohesion: 0.13
Nodes (7): InitError, MidiOutputConnection, MidiOutputManager, MidiOutputPort, SendError, InvalidData, Other

### Community 175 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 176 - "server_url"
Cohesion: 0.12
Nodes (15): built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve(), server_url() (+7 more)

### Community 177 - "nav.rs"
Cohesion: 0.21
Nodes (11): back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), History, history_is_bounded(), History<P>, P, Page (+3 more)

### Community 178 - "ProfileState"
Cohesion: 0.12
Nodes (14): a_failed_load_keeps_the_page_open_with_the_message(), a_profile_answer_is_used_only_while_it_is_the_one_loading(), player(), players_follow_toggle_updates_row(), PlayersAction, CloseProfile, Follow, Open (+6 more)

### Community 179 - "achievements.rs"
Cohesion: 0.16
Nodes (16): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+8 more)

### Community 180 - "progress/streak.rs"
Cohesion: 0.16
Nodes (20): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), day_counts_rules(), days(), freeze_day_does_not_advance_counter(), longest_kept_after_reset() (+12 more)

### Community 181 - "steps"
Cohesion: 0.13
Nodes (21): env, runs-on, steps, runs-on, steps, runs-on, steps, MACOSX_DEPLOYMENT_TARGET (+13 more)

### Community 182 - "PlanState"
Cohesion: 0.15
Nodes (12): show_song_with_loop_records_history_and_sets_a_clamped_practice_loop(), drag_select(), drag_select_orders_and_clamps(), PlanState, session_for_each_mode(), shift_arrows_extend_from_the_first_bar(), speed_is_clamped_to_the_slider_range(), centre_caption() (+4 more)

### Community 183 - "sound/engine.rs"
Cohesion: 0.14
Nodes (21): PreviewRun, ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL (+13 more)

### Community 185 - "xp.rs"
Cohesion: 0.23
Nodes (21): counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key(), lesson_xp() (+13 more)

### Community 186 - "SaveForm"
Cohesion: 0.20
Nodes (17): SaveForm, a_long_title_and_artist_fit_the_save_dialog(), a_name_clash_offers_save_as_new_and_replace(), cancel_escape_and_the_scrim_close_the_save_dialog(), clash_detail(), form_frame(), label_h(), save_body_w() (+9 more)

### Community 187 - "midi.rs"
Cohesion: 0.17
Nodes (17): as_strs(), SLIDER_W, RANGE_PRESETS, base_row(), CAPTION_GAP, caption_h(), draw(), height() (+9 more)

### Community 188 - "LiveScoreTracker"
Cohesion: 0.16
Nodes (5): LiveScoreTracker, test_accuracy_calculation(), test_multiplier_effect(), test_reset(), test_score_accumulation()

### Community 190 - "scanner.rs"
Cohesion: 0.23
Nodes (12): corrupt_midi_is_skipped(), index_adds_midi_files(), missing_dir_is_ignored(), ProgressCallback, repo(), rescan_does_not_duplicate(), scan_stores_composer_and_cover(), ScanSummary (+4 more)

### Community 191 - "TranscribeState"
Cohesion: 0.15
Nodes (12): failure_text(), job_answer_is_taken_whatever_the_page_shows(), transcribe_state_transitions(), TranscribeState, Done, Idle, Preparing, Queued (+4 more)

### Community 192 - "community_rows_hold_their_text_at_every_text_size"
Cohesion: 0.13
Nodes (21): list_body(), list_body_branches(), ListBody, Empty, Loading, Offline, Rows, Unavailable (+13 more)

### Community 193 - ".new"
Cohesion: 0.19
Nodes (14): migrates_v5_to_progression_schema(), migrates_v8_to_v9_keeping_rows(), migrates_v9_to_v10_old_runs_have_no_mode(), a_one_hand_run_updates_stats_but_saves_no_high_score(), counts_as_high_score(), only_both_hands_runs_count_as_high_scores(), record_result(), record_result_saves_high_score() (+6 more)

### Community 194 - "tests/follows.rs"
Cohesion: 0.19
Nodes (12): admin_scores_remove(), deleted_account_drops_follows(), feed_only_followed_recent_newest_first(), follow(), follow_limit_500(), follow_unfollow_and_list(), get(), player_search_prefix_first() (+4 more)

### Community 195 - "resources.rs"
Cohesion: 0.15
Nodes (12): Point, Rect, Size, bundled_resource_path(), default_sf2(), home(), legacy_bundled_settings_ron(), macos_settings_path_is_user_writable_and_independent_of_bundle() (+4 more)

### Community 196 - "HostMessage"
Cohesion: 0.12
Nodes (16): dc(), DeviceCommand, BeginApiMode, EndApiMode, Ping, RequestTopology, HostMessage, ConfigRequest (+8 more)

### Community 197 - "tags.rs"
Cohesion: 0.24
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 198 - "frame_stats.rs"
Cohesion: 0.17
Nodes (13): Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval(), Summary (+5 more)

### Community 199 - "feedback.rs"
Cohesion: 0.16
Nodes (12): each_quality_has_its_own_word_and_colour(), Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, MAX_LABELS, streak_pulse_restarts_only_when_the_streak_grows(), style_for() (+4 more)

### Community 200 - "src/course/mod.rs"
Cohesion: 0.21
Nodes (12): Lesson, drill_lesson(), drill_lesson_bar_range_and_hand(), lesson_song(), n(), render_bpm_120_halves_times(), render_roundtrip(), sample() (+4 more)

### Community 201 - "course/loader.rs"
Cohesion: 0.19
Nodes (15): parse_course(), parse_course_accepts_community_song_without_file(), bundled_candidates_cover_all_platforms(), bundled_course_is_valid(), bundled_courses_candidates(), bundled_courses_dir(), defaults_apply(), dir_with() (+7 more)

### Community 202 - ".interact"
Cohesion: 0.15
Nodes (10): a_click_does_not_drag_but_a_real_drag_does(), Drag, Box, Marker, None, Notes, DragGate, RollInput (+2 more)

### Community 203 - "SettingsSection"
Cohesion: 0.12
Nodes (16): every_section_has_its_own_icon_and_a_description(), section_description(), SettingsSection, About, Accessibility, .ALL, Appearance, Audio (+8 more)

### Community 204 - "StarRating"
Cohesion: 0.11
Nodes (8): ScoreResult, StarRating, .FIVE, .FOUR, .ONE, .THREE, .TWO, .ZERO

### Community 205 - "community-proto/src/auth.rs"
Cohesion: 0.17
Nodes (6): canonical(), empty_body_signs_sha_of_empty(), recovery_code_round_trips(), signature_verifies_and_rejects_tampered_body(), SignedHeaders, verify_request()

### Community 206 - "tests/scores.rs"
Cohesion: 0.36
Nodes (15): ScoreSubmit, ack(), banned_player_hidden_and_refused(), board(), board_top_ten_and_me_outside_top(), deleted_account_scores_hidden(), follow(), following_scope_needs_signature_and_limits_to_followed() (+7 more)

### Community 207 - "octave.rs"
Cohesion: 0.22
Nodes (12): BASE_NOTE, ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s() (+4 more)

### Community 208 - "background_scan.rs"
Cohesion: 0.17
Nodes (9): background_scan_reports_count(), BackgroundScan, EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), Shared, should_emit(), Throttled (+1 more)

### Community 209 - "TouchV1"
Cohesion: 0.14
Nodes (10): default_a4_hz(), SoundConfigV1, tone_key(), ToneV1, TouchV1, Fixed, Hard, Normal (+2 more)

### Community 210 - "tone.rs"
Cohesion: 0.18
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 211 - "Identity"
Cohesion: 0.16
Nodes (12): drill_result_card(), DrillResultCard, DrillText, Identity, Leave, Back, Course, Home (+4 more)

### Community 212 - "Rect"
Cohesion: 0.16
Nodes (17): banner_buttons(), content(), empty_rect(), first_take_rect(), header_h(), Landing, landing_layout(), library_link_rect() (+9 more)

### Community 213 - "HudAction"
Cohesion: 0.13
Nodes (18): action_for_shortcut(), HudAction, AllSettings, Leave, Restart, Resume, Seek, SetFallSpeed (+10 more)

### Community 214 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 215 - "profile/mod.rs"
Cohesion: 0.18
Nodes (7): a_deleted_song_or_file_opens_nothing(), a_run_opens_song_details_for_its_song(), open_run_event(), ProfileScene, repo_with_song(), RUNS_LOADED, today_weekday()

### Community 217 - "toasts.rs"
Cohesion: 0.20
Nodes (11): celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS, toast_text() (+3 more)

### Community 218 - "StreakTracker"
Cohesion: 0.16
Nodes (3): StreakTracker, test_milestones(), test_streak_progression()

### Community 219 - "NavItem"
Cohesion: 0.15
Nodes (12): Header, NavItem, Back, Community, Courses, Create, FreePlay, Home (+4 more)

### Community 220 - "SortPreference"
Cohesion: 0.12
Nodes (16): SortPreference, BestScoreDesc, CreatedDesc, DifficultyAsc, DifficultyDesc, DurationAsc, GenreAsc, GenreDesc (+8 more)

### Community 221 - "TimingQuality"
Cohesion: 0.13
Nodes (5): TimingQuality, Good, Miss, Okay, Perfect

### Community 222 - "Op"
Cohesion: 0.14
Nodes (14): Op, Account, Download, Info, List, Players, Report, Share (+6 more)

### Community 223 - ".apply"
Cohesion: 0.25
Nodes (4): job_file_round_trip(), JobFile, has_saved_job(), unix_now()

### Community 224 - "Rect"
Cohesion: 0.24
Nodes (6): controls(), KEYBOARD_H, layout_controls_are_big_enough_and_inside(), layout_controls_do_not_overlap(), Rect, rect_contains_edges()

### Community 225 - "Icon"
Cohesion: 0.14
Nodes (14): every_icon_draws_something(), Icon, Close, Gear, Leave, Loop, Minus, Muted (+6 more)

### Community 226 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 227 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 228 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 229 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 230 - "Offer"
Cohesion: 0.15
Nodes (13): Offer, KeepTrying, LearnMode, OneHand, SlowDown, Glyph, Again, LearnMode (+5 more)

### Community 231 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 232 - "TextInput"
Cohesion: 0.21
Nodes (6): CommunityUi, note_text_active(), field_response(), text_field(), TextInput, type_in_edge_cases()

### Community 233 - "Rgba"
Cohesion: 0.20
Nodes (9): old_names_alias_studio_dark(), rgb(), contrast_ratio(), h(), linear(), luminance(), NOTE_PALETTE, Rgba (+1 more)

### Community 234 - "pathbuf"
Cohesion: 0.20
Nodes (8): MAX_TEXT, DatabaseError, InitializationFailed, PathNotSet, SongNotFound, Sqlite, default_db_path(), init_song_library()

### Community 235 - "RecordSettings"
Cohesion: 0.20
Nodes (11): RecordSettings, click_with(), CreateUi, Discard, Confirmed, Kept, discard_spec(), mid() (+3 more)

### Community 236 - "GridLayout"
Cohesion: 0.26
Nodes (7): cards_in_rows_stop_at_the_last_card(), fit_gives_the_scrollbar_gutter_only_when_scrolling(), five_thousand_songs_only_show_a_screenful(), GridLayout, layout(), layout_fills_the_width_and_counts_rows(), visible_rows_follow_the_scroll_offset()

### Community 237 - "Confirm"
Cohesion: 0.18
Nodes (6): Confirm, DeleteAccount, Forget, RemoveBank, RemoveFolder, Reset

### Community 238 - "song.rs"
Cohesion: 0.23
Nodes (11): ChannelConfig, ChannelMode, Alone, Assist, Listen, PlayMode, Learn, Play (+3 more)

### Community 240 - "escape_goes_back"
Cohesion: 0.25
Nodes (10): esc(), escape_goes_back(), escape_goes_back_only_on_shell_scenes(), escape_ignored_when_consumed_or_claimed(), global_escape_skips_the_frame_a_scene_changed(), should_handle_global_escape(), escape_goes_back_except_on_welcome(), escape_in_a_focused_search_clears_then_blurs_and_is_never_back() (+2 more)

### Community 241 - ".parse_metadata"
Cohesion: 0.24
Nodes (8): split_title_composer(), split_title_composer_cases(), MidiFileParser, MidiParser, ParseError, InvalidMidi, IoError, MidiError

### Community 242 - "neothesia"
Cohesion: 0.35
Nodes (11): community-proto, community-server, course-model, devices, lumi, midi-file, midi-io, neothesia (+3 more)

### Community 243 - "StreakMilestone"
Cohesion: 0.20
Nodes (6): StreakMilestone, Legendary, Multiplier2x, Multiplier4x, Multiplier8x, OnFire

### Community 244 - "play.rs"
Cohesion: 0.36
Nodes (4): build_schedule(), connect_midi_out(), main(), pulse_to_duration()

### Community 245 - "src/audio.rs"
Cohesion: 0.28
Nodes (4): decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), SAMPLE_RATE

### Community 246 - "drawn_at_scale"
Cohesion: 0.42
Nodes (7): first_run_text_stays_clear_at_every_text_size(), home_text_stays_inside_its_boxes_at_every_text_size(), score_text_stays_inside_its_boxes_at_every_text_size(), assert_no_problems(), drawn_at_scale(), texts_crossing(), texts_overlapping()

### Community 247 - "GalleryPage"
Cohesion: 0.22
Nodes (7): GalleryPage, .ALL, Controls, Display, Media, Overlays, Settings

### Community 249 - "FilterLook"
Cohesion: 0.29
Nodes (6): sort_width(), filter_select_width(), FilterLook, Compact, Full, Icon

### Community 250 - "Cell"
Cohesion: 0.32
Nodes (6): Cell, Current, Done, Rest, Steps, top_bar()

### Community 251 - "cal_step"
Cohesion: 0.36
Nodes (8): a_finished_calibration_is_its_result(), a_result_offers_accept_only_when_calibrated(), a_running_calibration_follows_its_phase(), an_opening_microphone_shows_starting_until_it_runs(), an_unavailable_microphone_shows_its_reason(), cal_step(), Unavailable, running()

### Community 252 - "CalStep"
Cohesion: 0.25
Nodes (8): CalStep, GetReady, Quiet, Result, Starting, Timing, step_index(), the_strip_has_four_steps_and_none_while_starting_or_unavailable()

### Community 253 - "CalibrationResult"
Cohesion: 0.29
Nodes (6): CalibrationResult, NoNotes, Ok, TooInconsistent, ok(), write_mic_pngs()

### Community 254 - "CardBody"
Cohesion: 0.29
Nodes (7): card_body(), CardBody, Empty, Loading, Rows, Unknown, the_cards_say_loading_empty_or_nothing_when_the_request_failed()

### Community 255 - "share_dialog"
Cohesion: 0.29
Nodes (7): DialogAction, Cancel, None, Submit, error_lines(), error_row_h(), share_dialog()

### Community 257 - "ToneField"
Cohesion: 0.29
Nodes (7): TONE_FIELDS, ToneField, Preview, Room, Touch, Tuning, Volume

### Community 259 - "FormAction"
Cohesion: 0.33
Nodes (6): FormAction, Cancel, None, Replace, Save, SaveAsNew

### Community 261 - "BoardMode"
Cohesion: 0.40
Nodes (4): BoardMode, Local, Ranked, SignedOut

### Community 263 - "Best"
Cohesion: 0.50
Nodes (4): Best, NotPlayed, Skipped, Stars

## Knowledge Gaps
- **991 isolated node(s):** `Unavailable`, `Accent`, `Neutral`, `Reserved`, `Done` (+986 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3006 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `devices.rs`, `score/data.rs`, `scene/create/mod.rs`, `PlyPlayingScene`, `scene/community/mod.rs`, `reset`, `progress/engine.rs`, `driver.rs`, `Response`, `home/data.rs`, `app.rs`, `Config`, `OutputManager`, `TranscribePanel`, `kit/toast.rs`, `images.rs`, `NeothesiaEvent`, `DeviceId`, `gfx/input.rs`, `text.rs`, `lesson_scene.rs`, `steps.rs`, `progress/store.rs`, `LibraryQuery`, `PlyScene`, `CoursePage`, `SceneLayout`, `advice.rs`, `super`, `Sonicthesia`, `CommunityScene`, `learn/mod.rs`, `song_details/mod.rs`, `first_run/mod.rs`, `server_url`, `SettingsSection`, `background_scan.rs`, `Identity`, `profile/mod.rs`, `toasts.rs`, `song.rs`?**
  _High betweenness centrality (0.062) - this node is a cross-community bridge._
- **Are the 292 inferred relationships involving `theme()` (e.g. with `best_card()` and `best_row()`) actually correct?**
  _`theme()` has 292 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Unavailable`, `Accent`, `Neutral` to the rest of the system?**
  _991 weakly-connected nodes found - possible missing edges._
- **Should `devices.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.020175875228140037 - nodes in this community are weakly interconnected._
- **Why does `Config` connect `Config` to `piano_sound.rs`, `settings/data.rs`, `Context`, `config/model.rs`, `DeviceId`, `PianoKeyboardRenderer`, `piano_keyboard.rs`, `config/mod.rs`, `SynthConfig`, `ComputerKeyboardLayout`, `reset_settings_keeps_folders_devices_and_flags`, `SortPreference`, `resources.rs`, `TouchV1`?**
  _High betweenness centrality (0.040) - this node is a cross-community bridge._
- **Are the 292 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 292 INFERRED edges - model-reasoned connections that need verification._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.04273858921161826 - nodes in this community are weakly interconnected._