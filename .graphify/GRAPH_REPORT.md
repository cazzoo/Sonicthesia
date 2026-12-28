# Graph Report - Sonicthesia  (2026-12-27)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 12732 nodes · 41091 edges · 284 communities (264 shown, 20 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 6023 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `bb704915`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- theme
- settings/view.rs
- Color
- devices.rs
- create/view.rs
- community/view.rs
- overlay.rs
- AppState
- learn/view.rs
- settings.rs
- interact.rs
- piano_sound.rs
- text_width
- library/view.rs
- scene/community/mod.rs
- ButtonProps
- lesson_view.rs
- profile/view.rs
- course/view.rs
- display.rs
- scene/create/mod.rs
- score/data.rs
- song_details/view.rs
- database.rs
- test_app
- lesson_data.rs
- design/mod.rs
- gallery.rs
- app.rs
- popovers.rs
- OutputManager
- panels.rs
- .new
- sidebar.rs
- lumi_probe.rs
- kids/mod.rs
- reset
- gfx/mod.rs
- transcribe_view.rs
- generate.rs
- score/view.rs
- song_details/data.rs
- editor.rs
- library/data.rs
- appearance.rs
- driver.rs
- kids/logic.rs
- play_hud/logic.rs
- Song
- ListState
- library/mod.rs
- progress/engine.rs
- flatpak-cargo-generator.py
- Identity
- Response
- Metre
- TranscribePanel
- manager.rs
- create/store.rs
- client.rs
- config/model.rs
- synth_backend.rs
- ChipTone
- Config
- SettingsInteraction
- codec.rs
- kit/toast.rs
- LiveScoreTracker
- switcher.rs
- share.rs
- src/transcribe.rs
- NeothesiaEvent
- DeviceSettings
- profile/data.rs
- shell_layout
- settings/data.rs
- Icon
- studio.rs
- text.rs
- playing/mod.rs
- recorder.rs
- home/view.rs
- community/data.rs
- duration
- learn/data.rs
- waterfall/mod.rs
- images.rs
- SettingsScene
- pathbuf
- profiles.rs
- super
- home/data.rs
- first_run/view.rs
- hands.rs
- LessonProgress
- PianoKeyboardRenderer
- bank.rs
- lesson_scene.rs
- session.rs
- FrameInput
- community.rs
- config/mod.rs
- Context
- infer.rs
- segmented.rs
- free_play/view.rs
- gfx/input.rs
- challenges.rs
- mic_calibration/view.rs
- EditDoc
- .process_note_hit
- Route
- course/data.rs
- ItemKind
- detector.rs
- capture.rs
- backend.rs
- profile_picker/view.rs
- MidiTrack
- src/create/transcribe.rs
- ApiErrorCode
- tests/credits.rs
- create/data.rs
- events.rs
- ladder.rs
- theme.rs
- Lesson
- progress/store.rs
- CoursePage
- models.rs
- DeviceId
- PlyPlayingScene
- Config
- advice.rs
- timeline.rs
- with
- folders.rs
- analysis.rs
- media.rs
- mic_filter.rs
- NoteStyle
- containers.rs
- resources.rs
- song_details/progress.rs
- Rect
- steps
- piano_keyboard.rs
- profile_picker/data.rs
- .interact
- Hand
- piano_roll.rs
- sound/loader.rs
- f
- LumiSession
- WidgetId
- HandMap
- community-server/src/credits.rs
- take.rs
- SynthConfig
- computer_keyboard.rs
- Game
- .new
- .build
- Request
- community-server/src/main.rs
- Key
- midi-io/src/lib.rs
- factory.rs
- track.rs
- text_input.rs
- KeyboardTheme
- playing/snapshots.rs
- github.rs
- Scope
- mic_calibration/data.rs
- KeyboardLayout
- download.rs
- feedback.rs
- about.rs
- src/bars.rs
- NoteNaming
- SortPreference
- SaveForm
- drawn_at_scale
- path
- router.rs
- content_rect
- section_strip
- courses/mod.rs
- ProfileState
- tests/scores.rs
- hashmap
- key_test.rs
- LibrarySort
- achievements.rs
- KeyboardRange
- SimDevice
- steps
- ShareForm
- xp.rs
- build.yml
- sound/engine.rs
- HomeAction
- routes/scores.rs
- progress/streak.rs
- heap_diff_packets
- TouchV1
- mic_calibration.rs
- nickname_dialog
- StarRating
- ProfileStore
- first_run/mod.rs
- songs_with_both_hands.rs
- OutputDescriptor
- HostMessage
- tags.rs
- frame_stats.rs
- run_summary.rs
- form.rs
- midi_backend.rs
- .new
- course/loader.rs
- hud_layout
- octave.rs
- transition.rs
- SortPreference
- fallback.rs
- wav.rs
- toasts.rs
- Version
- drill.rs
- PlaybackState
- Op
- free_play/data.rs
- Screen
- pointer.rs
- MidiNote
- common.rs
- HandSelection
- server_url
- CalStep
- scripts
- steps
- steps
- steps
- SessionConfig
- Calibration
- tone.rs
- try-pr/src/args.rs
- Rgba
- src/local.rs
- ToastManager
- Fps
- render_side_png
- Pen
- neothesia
- try-pr/src/main.rs
- draw_bank_card
- play.rs
- JobFile
- CalibrationResult
- CardBody
- FilterLook
- Greeting
- AchFilter
- ThemePreset
- is_calibration_onset
- SynthSource
- BuildState
- Family
- UnitState
- TxTick
- JoinHandle<T>
- instance_fonts.sh
- try-pr

## God Nodes (most connected - your core abstractions)
1. `theme()` - 441 edges
2. `c()` - 426 edges
3. `draw_styled()` - 279 edges
4. `text_width()` - 263 edges
5. `Context` - 236 edges
6. `draw_rounded_rectangle()` - 217 edges
7. `WidgetId` - 165 edges
8. `reset()` - 162 edges
9. `Config` - 161 edges
10. `Icon` - 148 edges

## Surprising Connections (you probably didn't know these)
- `write_text_scale_pngs()` --calls--> `with_text_scale()`  [INFERRED]
  neothesia/src/scene/text_scale.rs → neothesia-core/src/design/studio.rs
- `about_links_open_the_licence_and_project_pages()` --references--> `url`  [INFERRED]
  neothesia/src/scene/settings/view.rs → .github/workflows/docs.yml
- `presses_with_command_ctrl_or_option_or_without_a_position_are_ignored()` --calls--> `f()`  [INFERRED]
  neothesia/src/computer_keyboard.rs → lumi/src/factory.rs
- `defaults_apply()` --calls--> `parse_course()`  [INFERRED]
  neothesia/src/course/loader.rs → course-model/src/lib.rs
- `rejects_lessons_without_notes()` --calls--> `parse_course()`  [INFERRED]
  neothesia/src/course/loader.rs → course-model/src/lib.rs

## Import Cycles
- 1-file cycle: `neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/view.rs`
- 1-file cycle: `neothesia/src/app.rs -> neothesia/src/app.rs`
- 1-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/mod.rs`
- 1-file cycle: `neothesia/src/scene/song_details/view.rs -> neothesia/src/scene/song_details/view.rs`
- 1-file cycle: `neothesia/src/ui/kit/input.rs -> neothesia/src/ui/kit/input.rs`
- 1-file cycle: `neothesia/src/scene/playing/mod.rs -> neothesia/src/scene/playing/mod.rs`
- 1-file cycle: `neothesia/src/lumi_driver/lights.rs -> neothesia/src/lumi_driver/lights.rs`
- 1-file cycle: `neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/synth_backend.rs`
- 1-file cycle: `neothesia-core/src/design/mod.rs -> neothesia-core/src/design/mod.rs`
- 2-file cycle: `neothesia/src/scene/course/data.rs -> neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/data.rs`
- 2-file cycle: `neothesia/src/scene/settings/piano_sound.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/piano_sound.rs`
- 2-file cycle: `neothesia/src/scene/settings/community.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/community.rs`
- 2-file cycle: `neothesia/src/scene/settings/folders.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/folders.rs`
- 2-file cycle: `neothesia/src/scene/settings/general.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/general.rs`
- 2-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/text_style.rs -> neothesia/src/gfx/mod.rs`
- 2-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/text.rs -> neothesia/src/gfx/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/nickname_form.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/view.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/timeline.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/panels.rs -> neothesia/src/scene/play_hud/mod.rs`

## Communities (284 total, 20 thin omitted)

### Community 0 - "theme"
Cohesion: 0.04
Nodes (216): draw_circle(), draw_rounded_rectangle(), draw_rounded_rectangle_lines(), draw_shadow(), draw_styled(), draw_styled_ellipsized(), BestRowView, best_card() (+208 more)

### Community 1 - "settings/view.rs"
Cohesion: 0.04
Nodes (165): with_text_scale(), every_section_has_its_own_icon_and_a_description(), section_description(), SettingsSection, About, Accessibility, .ALL, Appearance (+157 more)

### Community 2 - "Color"
Cohesion: 0.03
Nodes (136): Color, color_from_rgba(), opacity(), WHITE, YELLOW, corner(), corners(), draw_circle_lines() (+128 more)

### Community 3 - "devices.rs"
Cohesion: 0.02
Nodes (149): MicStatus, Off, Running, Starting, Unavailable, ColourModeV1, Night, Piano (+141 more)

### Community 4 - "create/view.rs"
Cohesion: 0.03
Nodes (160): RecordingRowView, TakeView, CountIn, Recording, a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe(), an_unusable_input_cannot_be_chosen(), balance_w(), banner() (+152 more)

### Community 5 - "community/view.rs"
Cohesion: 0.02
Nodes (156): a_download_click_sends_the_download_and_downloaded_rows_have_no_button(), a_failed_profile_offers_retry_for_the_same_player(), a_follow_click_asks_to_follow_and_a_following_click_to_unfollow(), a_long_feed_line_wraps_to_at_most_three_lines(), a_row_click_opens_that_profile_and_the_button_does_not(), a_tab_click_reports_the_tab_and_switching_sends_one_list_request(), account(), ACTIONS_GAP (+148 more)

### Community 6 - "overlay.rs"
Cohesion: 0.04
Nodes (110): discard_is_the_danger_action_and_keep_editing_has_the_focus(), discard_spec(), focus(), a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas(), BODY_MAX_LINES, canvas(), CHECK_W, confirm_focuses_safe_choice() (+102 more)

### Community 7 - "AppState"
Cohesion: 0.05
Nodes (76): Account, ListPage, ListQuery, ServerInfo, Credits, client_ip_hash(), header(), OptionalSigned (+68 more)

### Community 8 - "learn/view.rs"
Cohesion: 0.04
Nodes (127): CourseCardView, CourseTag, BuiltIn, Community, Yours, LearnView, YourCourse, a_card_click_and_its_button_open_the_course_and_share_is_only_on_shareable_ones() (+119 more)

### Community 9 - "settings.rs"
Cohesion: 0.04
Nodes (109): device_row(), draw(), Field, Main, Song, FIELDS, height(), Layout (+101 more)

### Community 10 - "interact.rs"
Cohesion: 0.03
Nodes (109): Restore, KeyCode, Backspace, Delete, Down, End, Enter, Escape (+101 more)

### Community 11 - "piano_sound.rs"
Cohesion: 0.03
Nodes (111): RoomV1, Dry, Hall, SmallRoom, a_bank_is_missing_loading_unreadable_or_normal(), ask_remove(), bank(), bank_message() (+103 more)

### Community 12 - "text_width"
Cohesion: 0.04
Nodes (100): TextStyle, Body, BodyStrong, Caption, Display, H1, H2, H3 (+92 more)

### Community 13 - "library/view.rs"
Cohesion: 0.05
Nodes (102): hash(), mix(), Catalog, Level, .ALL, L0, L1, L2 (+94 more)

### Community 14 - "scene/community/mod.rs"
Cohesion: 0.05
Nodes (63): ClientError, Api, Unreachable, error_line(), a_failed_feed_or_following_load_is_a_toast_and_leaves_the_page_alone(), a_failed_list_shows_its_own_card_as_unknown_and_nothing_else(), a_failed_request_goes_to_the_profile_that_was_loading_else_the_tab(), a_key_without_a_looked_up_account_is_asked_for_first() (+55 more)

### Community 15 - "ButtonProps"
Cohesion: 0.04
Nodes (98): contrast_ratio(), action_props(), action_w(), downloaded_w(), follow_props(), footer_parts(), hero_button_rect(), row_follow_props() (+90 more)

### Community 16 - "lesson_view.rs"
Cohesion: 0.05
Nodes (99): TopBar, a_click_on_a_tile_picks_that_offer(), a_long_title_is_ellipsized_in_the_top_bar_and_the_cards(), Action, Back, Next, Offer, Retry (+91 more)

### Community 17 - "profile/view.rs"
Cohesion: 0.06
Nodes (100): wrap_parts(), CAL_COLS, CAL_ROWS, NO_RUNS, PageState, run_cap(), a_run_row_reports_its_index(), a_short_filtered_list_has_no_show_all_and_a_shorter_card() (+92 more)

### Community 18 - "course/view.rs"
Cohesion: 0.04
Nodes (96): a_mic_only_chord_lesson_says_play_anyway_with_the_warning(), a_perfect_course_has_nothing_to_polish(), a_skipped_lesson_gives_the_expected_node_and_unit_states(), ACTIONS_GAP, an_empty_course_says_so(), BACK, BACK_GAP, BEST_H (+88 more)

### Community 19 - "display.rs"
Cohesion: 0.03
Nodes (96): nav_layout(), NavLayout, rail_badge_does_not_cover_icon(), a_notice_grows_with_its_title_and_wrapped_body_and_paints_inside_its_rect(), badge_caps_at_99_plus(), badge_count(), badge_text(), badge_width() (+88 more)

### Community 20 - "scene/create/mod.rs"
Cohesion: 0.05
Nodes (46): SaveTarget, New, Replace, a_running_take_locks_the_landing_links_and_modes(), a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_title_change_does_not_overwrite_the_old_file(), a_waiting_draft_after_back_still_blocks_recording(), a_waiting_draft_blocks_everything_until_chosen() (+38 more)

### Community 21 - "score/data.rs"
Cohesion: 0.04
Nodes (71): a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_run_with_a_hand_switch_claims_no_best(), a_weak_row_reads_percent_and_main_tag(), a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), bar_labels_for_one_bar_and_a_range(), BarRow (+63 more)

### Community 22 - "song_details/view.rs"
Cohesion: 0.04
Nodes (92): drop_parts(), best_line(), LocalRun, TrackRow, a_long_title_and_no_composer_still_draw(), actions(), BACK_GAP, BACK_H (+84 more)

### Community 23 - "database.rs"
Cohesion: 0.06
Nodes (40): add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, DatabaseConnection, each_new_sort_orders_a_four_song_fixture(), find_song_id_by_path_matches_upserted_song() (+32 more)

### Community 24 - "test_app"
Cohesion: 0.05
Nodes (64): account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days(), nickname_taken_case_insensitive(), per_key_request_rate_limited(), replayed_signature_rejected(), stale_time_is_clock_skew() (+56 more)

### Community 25 - "lesson_data.rs"
Cohesion: 0.05
Nodes (80): Rung, a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best() (+72 more)

### Community 26 - "design/mod.rs"
Cohesion: 0.02
Nodes (84): BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING, CHIP_HEIGHT (+76 more)

### Community 27 - "gallery.rs"
Cohesion: 0.06
Nodes (79): draw_wrapped(), paint_button(), paint_icon_button(), paint_play_button(), nav_avatar_layout(), paint_fade(), paint_page_header(), paint_scroll_chrome() (+71 more)

### Community 28 - "app.rs"
Cohesion: 0.04
Nodes (57): a_failed_switch_keeps_only_the_name_error_in_full(), a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), a_sliding_page_never_paints_over_the_sidebar(), apply_deep_link(), back_from_empty_history_goes_home(), back_is_noop(), back_on_home_is_a_noop_even_with_history(), back_target() (+49 more)

### Community 29 - "popovers.rs"
Cohesion: 0.04
Nodes (75): GAIN_MAX, Modal, None, Pause, Settings, Volume, action_for_shortcut(), Hud (+67 more)

### Community 30 - "OutputManager"
Cohesion: 0.05
Nodes (28): clear_output(), MidiBackend, a_sync_keeps_the_bundled_bank_failure(), BankStatus, Active, Fallback, Idle, Loading (+20 more)

### Community 31 - "panels.rs"
Cohesion: 0.04
Nodes (70): with_opacity(), draw(), draw_popover(), FreePlayView, HudLayout, HudView, a_lesson_pause_card_shows_the_lesson_label(), BTN_GAP (+62 more)

### Community 32 - ".new"
Cohesion: 0.09
Nodes (80): a_link_of_two_lines_is_one_hit_area(), disabled_icon_button_ignores_click_and_focus(), focused_button_keeps_focus_when_it_starts_loading(), loading_button_ignores_enter(), small_icon_button_has_44px_hit_area(), small_play_button_has_44px_hit_area(), tap_at(), a_nav_item_with_an_avatar_cuts_the_name_and_clicks() (+72 more)

### Community 33 - "sidebar.rs"
Cohesion: 0.05
Nodes (72): sidebar_click_is_reselect(), a_long_device_name_takes_two_lines_and_ends_in_an_ellipsis(), click_at(), content_width_at_2560(), dev(), device_card_shows_a_short_name_and_detail_in_full_at_every_size(), device_status(), device_status_picks_first_enabled_connected() (+64 more)

### Community 34 - "lumi_probe.rs"
Cohesion: 0.05
Nodes (32): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+24 more)

### Community 35 - "kids/mod.rs"
Cohesion: 0.07
Nodes (46): window_focus_lost(), CREAM, NIGHT_BLUE, TALLEST_WITH_CREST, BLACKS, Hold, SEMITONES, a_c_in_free_play_lights_the_character_of_its_octave() (+38 more)

### Community 36 - "reset"
Cohesion: 0.11
Nodes (68): ThemeKind, Dark, HighContrast, Light, clips_of_a_page_slide(), escape_ignored_when_consumed_or_claimed(), begin_frame(), draw_rectangle() (+60 more)

### Community 37 - "gfx/mod.rs"
Cohesion: 0.05
Nodes (52): canvas_frame(), update_and_render_use_the_same_virtual_mapping(), virtual_width_for_layout(), with_content_clip(), mouse_position(), arc_points(), clear_background(), clear_clip() (+44 more)

### Community 38 - "transcribe_view.rs"
Cohesion: 0.05
Nodes (69): Pack, a_failed_upload_that_can_be_retried_can_still_pick_other_audio(), an_unavailable_server_shows_one_message_and_a_way_back(), BACK_TO_RECORDING, balance_label(), BOTTOM, BUSY_STEPS, buy_minutes_toggles_the_packs_and_a_pack_click_names_its_id() (+61 more)

### Community 39 - "generate.rs"
Cohesion: 0.07
Nodes (62): a_drill_leaves_the_accompaniment_out(), a_drill_uses_the_hands_the_player_chose(), base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver() (+54 more)

### Community 40 - "score/view.rs"
Cohesion: 0.06
Nodes (70): bin_tone(), BinTone, Muted, Soft, Strong, NO_XP_TEXT, RUNS_FOR_BARS, TIMELINE_WEAK (+62 more)

### Community 41 - "song_details/data.rs"
Cohesion: 0.05
Nodes (56): a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip(), a_row_says_when_its_track_starts_and_where_it_plays(), an_empty_song_has_one_empty_bar(), avatar_initials_and_counts(), bar_at_x(), bar_at_x_at_the_edges(), bar_density() (+48 more)

### Community 42 - "editor.rs"
Cohesion: 0.07
Nodes (65): Grid, .ALL, Eighth, Quarter, Sixteenth, TripletEighth, BAR_GAP, base() (+57 more)

### Community 43 - "library/data.rs"
Cohesion: 0.05
Nodes (66): a_never_played_song_is_new_and_has_no_score(), an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, card_data(), card_difficulty_length_and_score(), CARD_MIN_W (+58 more)

### Community 44 - "appearance.rs"
Cohesion: 0.05
Nodes (70): height(), access_layout(), accessibility_height(), AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, app_tile_h(), BARS (+62 more)

### Community 45 - "driver.rs"
Cohesion: 0.07
Nodes (38): auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow(), celebration_notes(), CELEBRATION_SECS, CONFIRM_REQUEST_AFTER, CONFIRM_TIMEOUT, driver_uses_its_target_octave_immediately_then_confirms() (+30 more)

### Community 46 - "kids/logic.rs"
Cohesion: 0.10
Nodes (56): a_c_tells_low_from_high_on_the_ear_stone_and_the_first_c_asked_for_is_any_octave(), a_held_lesson_sings_nothing_and_counts_no_wait(), a_lesson_sings_in_time_and_ignores_keys_meanwhile(), a_song_takes_the_low_c_in_any_octave_and_the_one_above_is_the_small_one(), a_tune_that_ends_after_the_play_time_is_followed_by_sleep(), a_wrong_key_sways_and_neither_advances_nor_resets(), a_wrong_note_does_not_move_the_octave(), asked() (+48 more)

### Community 47 - "play_hud/logic.rs"
Cohesion: 0.05
Nodes (69): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), countdown_counts_3_2_1(), countdown_digit() (+61 more)

### Community 48 - "Song"
Cohesion: 0.05
Nodes (45): an_accompaniment_plays_for_you_and_may_be_hidden(), Overflow, EditRecording, overflow_item_visibility(), overflow_items(), Share, sync_visibility(), the_visibility_toggles_reach_the_song_config() (+37 more)

### Community 49 - "ListState"
Cohesion: 0.07
Nodes (55): Sort, New, Popular, Tab, Courses, Players, Songs, answer_for_the_other_tab_is_dropped() (+47 more)

### Community 50 - "library/mod.rs"
Cohesion: 0.05
Nodes (42): catalog_without_dirs_puts_everything_in_my_folders(), Debounce, debounce_fires_once_after_150ms_of_quiet(), filter_source(), slot(), a_click_keeps_its_song_when_the_list_reorders(), a_running_scan_with_no_report_shows_the_scanning_state(), entry() (+34 more)

### Community 51 - "progress/engine.rs"
Cohesion: 0.07
Nodes (41): local_day(), DayTotals, CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY, db(), Engine (+33 more)

### Community 52 - "flatpak-cargo-generator.py"
Cohesion: 0.06
Nodes (21): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+13 more)

### Community 53 - "Identity"
Cohesion: 0.10
Nodes (35): canonical(), empty_body_signs_sha_of_empty(), Identity, recovery_code_round_trips(), signature_verifies_and_rejects_tampered_body(), SignedHeaders, verify_request(), multipart() (+27 more)

### Community 54 - "Response"
Cohesion: 0.05
Nodes (36): FeedItem, AppEvent, Downloaded, Shared, CommunityState, INBOX_LIMIT, JobState, Response (+28 more)

### Community 55 - "Metre"
Cohesion: 0.05
Nodes (33): clicks_accent_and_six_eight(), clicks_between(), count_in_duration(), interval_secs(), Metre, .ALL, FourFour, SixEight (+25 more)

### Community 56 - "TranscribePanel"
Cohesion: 0.06
Nodes (23): only_unanswered_or_busy_uploads_retry(), start_retryable(), Failed, panel(), panel(), buy_minutes_toggles_the_packs_and_a_pack_click_sends_checkout(), cancel_sends_cancel_job_for_a_job_the_server_knows(), cancelling_the_nickname_dialog_says_an_account_is_needed_to_transcribe() (+15 more)

### Community 57 - "manager.rs"
Cohesion: 0.09
Nodes (50): alsa_suffix_is_stripped_from_ids(), connects_all_enabled_ports(), DeviceManager, disable_closes_device(), duplicate_group_restarts_when_size_changes(), duplicate_names_bind_distinct_physical_ports(), duplicate_names_get_suffix(), feed_sysex() (+42 more)

### Community 58 - "create/store.rs"
Cohesion: 0.07
Nodes (52): beats_to_ticks(), DRUM_CHANNEL, fixture(), hand_track(), read_single_track_splits_at_middle_c(), read_smf(), render_smf(), render_smf_unchanged_bytes() (+44 more)

### Community 59 - "client.rs"
Cohesion: 0.07
Nodes (23): CreateAccount, PlayerStats, Report, ReportReason, Broken, Copyright, Offensive, Other (+15 more)

### Community 60 - "config/model.rs"
Cohesion: 0.05
Nodes (47): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_animation_offset(), default_animation_speed() (+39 more)

### Community 61 - "synth_backend.rs"
Cohesion: 0.08
Nodes (25): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), OxiEngine (+17 more)

### Community 62 - "ChipTone"
Cohesion: 0.06
Nodes (58): draw_arc(), part_tone(), RowData, spinner(), source_tone(), tone_color_of(), paint_spinner(), ChipTone (+50 more)

### Community 64 - "SettingsInteraction"
Cohesion: 0.03
Nodes (54): SettingsInteraction, AccidentalsSelected, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice (+46 more)

### Community 65 - "codec.rs"
Cohesion: 0.07
Nodes (52): bit_writer_reader_roundtrip(), BitReader, BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), checksum(), COALESCE_BELOW (+44 more)

### Community 66 - "kit/toast.rs"
Cohesion: 0.07
Nodes (46): VIRTUAL_H, VIRTUAL_W, hit_rect(), at(), action_click_reported_once(), at_most_four_visible(), at_time(), bottom_toast_point() (+38 more)

### Community 67 - "LiveScoreTracker"
Cohesion: 0.05
Nodes (19): LiveScoreTracker, test_accuracy_calculation(), test_multiplier_effect(), test_reset(), test_score_accumulation(), StreakMilestone, Legendary, Multiplier2x (+11 more)

### Community 68 - "switcher.rs"
Cohesion: 0.07
Nodes (51): note_text_active(), switch_id(), a_row_click_switches_and_a_locked_nav_closes(), AVATAR, BUTTON_GAP, BUTTON_H, Chosen, Dismiss (+43 more)

### Community 69 - "share.rs"
Cohesion: 0.08
Nodes (46): ShareMeta, Course, duplicate(), forget_at(), key_path(), key_path_in(), keystore_round_trip(), load() (+38 more)

### Community 70 - "src/transcribe.rs"
Cohesion: 0.07
Nodes (39): JobCreated, JobState, Done, Failed, Queued, Running, DAY, cancel() (+31 more)

### Community 71 - "NeothesiaEvent"
Cohesion: 0.05
Nodes (50): NeothesiaEvent, Back, FinishFirstRun, FreePlay, LeaveKids, LessonRungDone, MidiInput, ResumeFromSettings (+42 more)

### Community 72 - "DeviceSettings"
Cohesion: 0.06
Nodes (45): classify_lumi_case_insensitive(), default_settings_rules(), legacy_input_matches_normalised(), Capabilities, classify(), default_settings(), DeviceInfo, DeviceKind (+37 more)

### Community 73 - "profile/data.rs"
Cohesion: 0.08
Nodes (56): AchievementView, CalendarDay, ProfileSnapshot, Totals, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today(), a_new_player_builds_without_panicking(), a_sunday_calendar_keeps_every_day() (+48 more)

### Community 74 - "shell_layout"
Cohesion: 0.14
Nodes (57): a_column_header_sets_the_sort(), clicking_a_list_row_opens_that_song(), run_scene(), a_drag_ends_when_the_window_loses_focus(), a_drum_row_has_no_menu(), a_hand_is_chosen_through_the_menu_and_reset_brings_the_detected_ones_back(), a_track_that_does_not_fit_is_reached_by_scrolling(), an_empty_board_and_many_tracks_draw() (+49 more)

### Community 75 - "settings/data.rs"
Cohesion: 0.06
Nodes (51): notice_body(), a_folder_row_has_the_last_component_as_its_name_and_a_home_relative_path(), a_missing_microphone_row_reads_as_off(), a_row_carries_its_chips_and_toggles(), apply(), applying_range_gains_and_the_computer_keyboard_changes_the_config(), back_setup_and_calibration_leave_the_page(), built_in_folders() (+43 more)

### Community 76 - "Icon"
Cohesion: 0.03
Nodes (60): NoticeLead, Icon, Spinner, Icon, Accessibility, Back, Check, ChevronDown (+52 more)

### Community 77 - "studio.rs"
Cohesion: 0.04
Nodes (51): ALL, ALL_STYLES, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL (+43 more)

### Community 78 - "text.rs"
Cohesion: 0.07
Nodes (47): baseline(), BODY, context(), dimensions(), draw(), draw_spaced(), draw_text(), draw_text_ex() (+39 more)

### Community 79 - "playing/mod.rs"
Cohesion: 0.09
Nodes (48): a_hit_on_time_scores_and_builds_the_streak(), a_jump_back_does_not_sound_the_place_just_left(), a_lesson_rung_keeps_its_own_rule_for_sound(), a_run_with_a_switch_is_not_ranked_kept_or_a_best(), a_switch_before_the_first_note_leaves_the_run_clean(), a_track_hidden_on_the_song_page_shows_once_it_is_played(), a_wrong_key_scores_nothing_and_leaves_the_streak(), after_a_switch_only_the_notes_due_since_are_measured() (+40 more)

### Community 80 - "recorder.rs"
Cohesion: 0.09
Nodes (42): counts_for_progress(), build_run(), build_run_matches_presses(), DOUBLED_NOTE_SECS, drill_key(), drill_runs_have_their_own_history(), expected_notes(), expected_notes_only_what_the_player_plays() (+34 more)

### Community 81 - "home/view.rs"
Cohesion: 0.08
Nodes (50): HomeData, a_click_on_a_sidebar_item_does_not_reach_home(), a_press_just_outside_the_content_area_never_reaches_a_widget(), ArtLane, BUTTON_H, continue_end(), continue_pad(), CONTINUE_PAD_LEAST (+42 more)

### Community 82 - "community/data.rs"
Cohesion: 0.06
Nodes (54): BestSong, ItemSummary, PlayerProfile, best(), days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), downloads_label() (+46 more)

### Community 83 - "duration"
Cohesion: 0.05
Nodes (18): clock_now(), KitGalleryScene, next_theme(), theme_cycles_dark_light_high_contrast(), PlyScene, SceneLayout, FullFlex, Letterbox (+10 more)

### Community 84 - "learn/data.rs"
Cohesion: 0.08
Nodes (52): PracticePart, New, Review, WarmUp, hand_name(), a_brand_new_player_gets_the_first_lesson(), a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state(), a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan() (+44 more)

### Community 85 - "waterfall/mod.rs"
Cohesion: 0.06
Nodes (24): test_waterfall_renderer_creation(), test_waterfall_renderer_notes_empty(), a_focus_dims_by_note_else_the_channel_does(), a_name_takes_a_tag_when_the_bar_cannot_hold_it(), DIMMED_OPACITY, DimNote, draw_note_bar(), draw_note_label() (+16 more)

### Community 86 - "images.rs"
Cohesion: 0.08
Nodes (35): a_failed_decode_is_never_retried_even_after_eviction(), a_request_ends_as_missing_when_the_decoder_thread_did_not_start(), cache_broken_png_becomes_missing(), cache_missing_file_becomes_missing(), cache_text_file_becomes_missing(), CANCELLED, cover_seed(), Ready (+27 more)

### Community 87 - "SettingsScene"
Cohesion: 0.06
Nodes (23): base_dir(), community_songs_dir(), scan_directories(), user_courses_dir(), recordings_dir(), only_devices_and_midi_list_hardware(), reads_hardware(), BankLabel (+15 more)

### Community 88 - "pathbuf"
Cohesion: 0.08
Nodes (27): background_scan_reports_count(), BackgroundScan, dropping_a_scan_cancels_it(), EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), Shared, should_emit() (+19 more)

### Community 89 - "profiles.rs"
Cohesion: 0.07
Nodes (42): a_child_is_read_from_their_folder_and_default_never_is_one(), child_minutes(), a_failed_new_child_leaves_nothing(), a_failed_new_player_leaves_no_phantom(), a_target_whose_database_cannot_open_is_not_selected(), active_and_default_profiles_cannot_be_deleted(), ACTIVE_FILE, corrupt_registry_is_backed_up_and_the_players_on_disk_return() (+34 more)

### Community 90 - "super"
Cohesion: 0.06
Nodes (41): every_branch(), is_learn(), leaves_out_notes(), NotRanked, Disturbed, FreePlay, HandsChanged, LearnMode (+33 more)

### Community 91 - "home/data.rs"
Cohesion: 0.09
Nodes (45): ResumeRecord, a_resume_record_for_a_deleted_song_is_ignored(), at(), build_hero(), build_recent(), build_today(), build_week(), clock() (+37 more)

### Community 92 - "first_run/view.rs"
Cohesion: 0.08
Nodes (50): DeviceRow, Action, AddFolder, Back, Finish, Next, SelectDevice, SelectOutput (+42 more)

### Community 93 - "hands.rs"
Cohesion: 0.09
Nodes (49): a_busy_track_entering_late_is_left_out_of_an_orchestra(), a_busy_violin_entering_late_is_not_a_hand(), a_left_chord_reaching_past_middle_c_stays_left(), a_piano_covering_the_song_wins_over_a_few_more_instruments(), a_piano_in_just_over_half_the_windows_keeps_the_hands(), a_single_early_track_leaves_all_tracks_eligible(), a_single_line_melody_is_all_right(), a_small_late_piano_is_not_both_hands_over_a_full_orchestra() (+41 more)

### Community 94 - "LessonProgress"
Cohesion: 0.09
Nodes (35): suggest_lessons(), course(), is_unlocked(), lesson(), LessonProgress, migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews() (+27 more)

### Community 95 - "PianoKeyboardRenderer"
Cohesion: 0.08
Nodes (14): KeyNames, All, Off, OnlyC, InputSource, Gamepad, Keyboard, Midi (+6 more)

### Community 96 - "bank.rs"
Cohesion: 0.08
Nodes (34): BankEntry, BankFormat, Sf2, Sf3, corrupt_chunk_sizes_are_capped_at_file_length(), entry_for(), format_of(), import_bank() (+26 more)

### Community 97 - "lesson_scene.rs"
Cohesion: 0.09
Nodes (23): load(), leave_run(), leaving_a_run_clears_what_it_left_behind(), NextLesson, Steps, top_bar(), exit_event(), LessonScene (+15 more)

### Community 98 - "session.rs"
Cohesion: 0.08
Nodes (38): rgb565(), ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload(), BEGIN_RESEND, CHALLENGE_MAGIC (+30 more)

### Community 99 - "FrameInput"
Cohesion: 0.08
Nodes (39): validate_name(), CommunityUi, is_focused(), FrameInput, a_screen_can_tell_that_a_text_field_has_the_keyboard(), click_focused_field_shows_ring(), field_frame(), field_response() (+31 more)

### Community 100 - "community.rs"
Cohesion: 0.09
Nodes (43): a_long_recovery_code_wraps_on_a_group_boundary(), Account, account_row(), BOX_PAD, code_box_h(), code_button(), code_lines(), CODE_MAX_CHARS (+35 more)

### Community 101 - "config/mod.rs"
Cohesion: 0.08
Nodes (35): a_config_without_the_note_fields_loads(), config_round_trips_library_prefs(), config_round_trips_ui_theme(), known_devices_roundtrip(), legacy_fixed_touch_survives_first_bank_pick(), lumi_settings_are_clamped(), lumi_settings_default_when_missing(), lumi_settings_roundtrip() (+27 more)

### Community 102 - "Context"
Cohesion: 0.07
Nodes (6): Context, CourseScene, read_progress(), FirstRunScene, PlyFreeplayScene, HomeScene

### Community 103 - "infer.rs"
Cohesion: 0.07
Nodes (24): TranscribedNote, Args, print_help(), decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), deframe(), enframe() (+16 more)

### Community 104 - "segmented.rs"
Cohesion: 0.09
Nodes (44): claim_drag(), DISABLED_ALPHA, FIT_PAD, fit_pad(), FIT_PAD_COMPACT, fit_weights(), fitted_segments_follow_their_labels_and_icons_switch(), focus_it() (+36 more)

### Community 105 - "free_play/view.rs"
Cohesion: 0.07
Nodes (34): SoundLabel, the_default_bank_reads_bundled_piano(), file_name(), keyboard(), render_shot(), write_free_play_pngs(), a_press_outside_the_open_popover_closes_it(), controls() (+26 more)

### Community 106 - "gfx/input.rs"
Cohesion: 0.09
Nodes (32): a_key_without_a_physical_key_falls_back_to_the_logical_one(), a_qwertz_keyboard_plays_by_position_so_its_z_is_not_an_octave_key(), an_azerty_keyboard_plays_c4_from_the_key_in_the_a_position(), azerty_keys_play_by_position_not_by_letter(), capture(), consuming_hides_piano_letters_from_is_key_pressed(), down(), every_key_press_feeds_the_layout_detector_without_consuming_it() (+24 more)

### Community 107 - "challenges.rs"
Cohesion: 0.10
Nodes (48): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+40 more)

### Community 108 - "mic_calibration/view.rs"
Cohesion: 0.08
Nodes (43): centred(), a_result_buttons_retry_and_accept(), BEAT, BEAT_GAP, beat_gap(), BODY_W, button_row(), C4_KEY (+35 more)

### Community 109 - "EditDoc"
Cohesion: 0.09
Nodes (34): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+26 more)

### Community 110 - ".process_note_hit"
Cohesion: 0.07
Nodes (6): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback, flash_alpha(), reduce_motion_skips_the_shake_and_dims_the_flash()

### Community 111 - "Route"
Cohesion: 0.07
Nodes (32): back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), history_is_bounded(), History<P>, P, Page, peek_back_names_the_target_without_taking_it() (+24 more)

### Community 112 - "course/data.rs"
Cohesion: 0.10
Nodes (42): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+34 more)

### Community 113 - "ItemKind"
Cohesion: 0.08
Nodes (36): ItemKind, Course, Song, account_key(), credits(), credits_grant(), kind_str(), open_db() (+28 more)

### Community 114 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 115 - "capture.rs"
Cohesion: 0.07
Nodes (11): FakeCapture, AudioCapture, AudioSink, AudioTap, cpal_capture_fails_gracefully_without_device(), CpalCapture, mic_tap_never_blocks(), open_stream() (+3 more)

### Community 116 - "backend.rs"
Cohesion: 0.08
Nodes (19): MidirBackend, MidirHandle, MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair() (+11 more)

### Community 117 - "profile_picker/view.rs"
Cohesion: 0.08
Nodes (35): a_click_plays_and_a_click_on_nothing_keeps_the_focus(), arrows_and_tab_move_the_focus_with_the_selection(), AVATAR, CARD_GAP, CARD_PAD_BOTTOM, CARD_PAD_X, CARD_RADIUS, CHARACTER_TOP_GAP (+27 more)

### Community 118 - "MidiTrack"
Cohesion: 0.09
Nodes (34): a_format_0_file_gets_one_track_per_channel(), a_one_channel_format_0_file_is_unchanged(), format_0(), MidiFile, only_channel_10_is_drums(), parse_time_signatures(), splitting_leaves_the_measures_as_they_were(), time_signatures_parsed() (+26 more)

### Community 119 - "src/create/transcribe.rs"
Cohesion: 0.08
Nodes (34): audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), failure_text(), IMPORT_BPM, job_answer_is_taken_whatever_the_page_shows() (+26 more)

### Community 120 - "ApiErrorCode"
Cohesion: 0.07
Nodes (34): ApiError, ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits (+26 more)

### Community 121 - "tests/credits.rs"
Cohesion: 0.14
Nodes (29): Secret, CheckoutCreated, CustomData, MockPayments, PaddleClient, Payments, adjustment(), adjustment_total() (+21 more)

### Community 122 - "create/data.rs"
Cohesion: 0.08
Nodes (33): a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline(), entry() (+25 more)

### Community 123 - "events.rs"
Cohesion: 0.08
Nodes (32): disturbed_runs_are_not_timed(), run_timed(), ACTIVE_WINDOW_SECS, ActivityTracker, Feature, Freeplay, ImportedBank, Lumi (+24 more)

### Community 124 - "ladder.rs"
Cohesion: 0.10
Nodes (28): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+20 more)

### Community 125 - "theme.rs"
Cohesion: 0.10
Nodes (30): Players, Picker, PickerUi, ACTIVE, active_kind_round_trips(), apply_frame_prefs(), env_wins(), following_uses_the_system_theme() (+22 more)

### Community 126 - "Lesson"
Cohesion: 0.07
Nodes (25): AGAIN_SECS, EAR, HELP_SECS, LEAD_SECS, Lesson, Mark, Alone, Helped (+17 more)

### Community 127 - "progress/store.rs"
Cohesion: 0.13
Nodes (35): add_xp_event(), clear_resume(), clear_resume_for(), clearing_for_a_song_keeps_the_record_of_another_song(), count_xp_events(), DayRow, decode_kind(), delete_weak_tag() (+27 more)

### Community 128 - "CoursePage"
Cohesion: 0.13
Nodes (33): CoursePage, UiState, a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None, Skip (+25 more)

### Community 129 - "models.rs"
Cohesion: 0.06
Nodes (31): difficulty_tone(), DatabaseError, InitializationFailed, PathNotSet, SongNotFound, Sqlite, default_db_path(), init_song_library() (+23 more)

### Community 130 - "DeviceId"
Cohesion: 0.11
Nodes (22): DeviceManager<B>, id(), DeviceEvent, Connected, Disconnected, Midi, SysEx, DeviceId (+14 more)

### Community 132 - "Config"
Cohesion: 0.07
Nodes (12): Config, env_secret(), PackConfig, PaddleEnv, Live, Sandbox, parses_packs_and_never_prints_secrets(), app() (+4 more)

### Community 133 - "advice.rs"
Cohesion: 0.11
Nodes (25): Advice, learn_runs_do_not_hide_older_timed_ones(), PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice() (+17 more)

### Community 134 - "timeline.rs"
Cohesion: 0.09
Nodes (28): LoopHandle, End, Start, a_press_on_the_loop_handle_beside_the_track_counts(), Drag, Handle, Seek, END_SLACK (+20 more)

### Community 135 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 136 - "folders.rs"
Cohesion: 0.10
Nodes (33): BuiltIn, Downloads, Recordings, FolderRowView, scan_caption(), scan_fraction(), songs_title(), the_scan_texts_count_songs_and_files() (+25 more)

### Community 137 - "analysis.rs"
Cohesion: 0.12
Nodes (36): bars(), coach_text(), coach_text_examples(), course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE, main_trouble() (+28 more)

### Community 138 - "media.rs"
Cohesion: 0.10
Nodes (33): draw_rounded_rectangle_corners(), CardData, card_props(), card_template(), every_grid_card_fits_its_cell_at_every_text_size(), grid(), skeleton_card(), chip_extras() (+25 more)

### Community 139 - "mic_filter.rs"
Cohesion: 0.12
Nodes (28): all_notes_off_and_clear_release_guard(), cc(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay(), guard_tail_secs() (+20 more)

### Community 140 - "NoteStyle"
Cohesion: 0.10
Nodes (25): colours_by_hand(), colours_of_the_piano_theme(), colours_per_note(), DARK_INK_ABOVE, hand_or_split(), ink_on(), ink_reads_on_both_ramps(), luminance() (+17 more)

### Community 141 - "containers.rs"
Cohesion: 0.07
Nodes (35): a_queued_tooltip_is_painted_before_what_is_drawn_after_it(), AVATAR_D, AVATAR_GAP, AVATAR_PAD, BAR_H, BAR_INSET, BAR_W, clipped_out_rail_item_shows_no_tooltip() (+27 more)

### Community 142 - "resources.rs"
Cohesion: 0.11
Nodes (32): settings_present(), settings_present_counts_new_or_legacy_file(), Point, Rect, Size, ACTIVE_PROFILE_DIR, bundled_resource_path(), choose_settings_path() (+24 more)

### Community 143 - "song_details/progress.rs"
Cohesion: 0.13
Nodes (33): RunPoint, timed_song_runs(), WeakSection, a_weak_passage_keeps_the_newest_eight_runs_oldest_first(), bars(), passage_texts(), CHANGE_POINTS, locked_under_three_timed_runs() (+25 more)

### Community 144 - "Rect"
Cohesion: 0.20
Nodes (35): at_1440_the_link_drops_under_the_button_when_the_row_is_full(), audio_card(), busy(), button_w(), cancel_button(), cost_card(), every_primary_action_reports_its_click(), failed() (+27 more)

### Community 145 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 146 - "piano_keyboard.rs"
Cohesion: 0.06
Nodes (20): DARK, ACCIDENTAL_W, a_key_keeps_the_hand_it_was_last_given(), BLACK_NAME_BOTTOM, BLACK_NAME_LINE, keyboard(), NAME_BOTTOM, PianoTheme (+12 more)

### Community 147 - "profile_picker/data.rs"
Cohesion: 0.10
Nodes (24): PlayerCard, a_row_is_scrolled_into_view(), Card, cards_are_tall_up_to_three_players_and_shrink_to_fit(), CardSize, Choice, NewPlayer, Play (+16 more)

### Community 148 - ".interact"
Cohesion: 0.10
Nodes (19): a_click_does_not_drag_but_a_real_drag_does(), Drag, Box, Marker, None, Notes, DragGate, Hit (+11 more)

### Community 149 - "Hand"
Cohesion: 0.11
Nodes (29): Hand, Left, Right, a_note_fills_three_columns_and_the_rows_it_spans(), build(), cells(), COLUMNS, each_hand_is_scaled_to_its_own_range() (+21 more)

### Community 150 - "piano_roll.rs"
Cohesion: 0.12
Nodes (17): draw_line(), hit(), dashed_line(), dashed_rect(), doc_end(), DRAG_THRESHOLD, EDGE_PX, HIGH_PITCH (+9 more)

### Community 151 - "sound/loader.rs"
Cohesion: 0.14
Nodes (22): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank(), load_bank_checked() (+14 more)

### Community 152 - "f"
Cohesion: 0.14
Nodes (29): f(), clamp_speed(), DriverSettings, notes_to_real_time(), song_time_scales_to_real_time(), a_key_at_rest_shows_its_colour_softly_under_every_other_state(), BASE_NOTE, brightness_scales() (+21 more)

### Community 153 - "LumiSession"
Cohesion: 0.12
Nodes (12): LumiSession, Packet, SessionState, Challenging, Ended, Failed, Handshaking, Idle (+4 more)

### Community 154 - "WidgetId"
Cohesion: 0.08
Nodes (30): id(), id(), id(), id(), id(), id(), id(), id() (+22 more)

### Community 155 - "HandMap"
Cohesion: 0.10
Nodes (18): HandMap, key(), NoteKey, TrackRole, Auto, Both, Left, Right (+10 more)

### Community 156 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (22): add_entry(), ADMIN, apply_adjustment(), balance(), CHARGEBACK, checkout_of(), credit_purchase(), FREE (+14 more)

### Community 157 - "take.rs"
Cohesion: 0.16
Nodes (17): TECHNIQUE_TAGS, Unit, early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes(), MAX_TAKE, mic_offset_shifts_earlier() (+9 more)

### Community 158 - "SynthConfig"
Cohesion: 0.13
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 159 - "computer_keyboard.rs"
Cohesion: 0.15
Nodes (24): a_key_released_and_pressed_again_inside_one_frame_restarts_its_note(), a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz() (+16 more)

### Community 160 - "Game"
Cohesion: 0.11
Nodes (13): Marks, CHARACTERS, Game, Key, lit_character(), lesson(), marks(), NOW (+5 more)

### Community 161 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 162 - ".build"
Cohesion: 0.13
Nodes (13): a_config_with_a_path_saves_there(), folders_roundtrip_through_file(), Model, old_file_without_new_fields_keeps_folders(), parallel_saves_never_leave_a_corrupt_file(), reset_keeps_saving_to_the_same_file(), temp_dir(), test_configs_never_write() (+5 more)

### Community 163 - "Request"
Cohesion: 0.07
Nodes (28): nickname_rules(), validate_nickname(), Request, Board, CancelJob, Checkout, CreateAccount, Credits (+20 more)

### Community 164 - "community-server/src/main.rs"
Cohesion: 0.08
Nodes (25): Admin, Ban, Credits, CreditsGrant, Hide, Reports, Scores, ScoresRemove (+17 more)

### Community 165 - "Key"
Cohesion: 0.09
Nodes (11): Box2D, Point, Rect, Size, Key, KeyKind, Neutral, Sharp (+3 more)

### Community 166 - "midi-io/src/lib.rs"
Cohesion: 0.10
Nodes (9): InitError, MidiInputManager, MidiInputPort, MidiOutputConnection, MidiOutputManager, MidiOutputPort, SendError, InvalidData (+1 more)

### Community 167 - "factory.rs"
Cohesion: 0.11
Nodes (28): frame(), BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode, Night (+20 more)

### Community 168 - "track.rs"
Cohesion: 0.14
Nodes (9): pulse_to_duration(), TempoEvent, TempoTrack, build(), EventsBuilder, MidiEvent, NoteInfo, ProgramEvent (+1 more)

### Community 169 - "text_input.rs"
Cohesion: 0.12
Nodes (24): LIGHT, Palette, BLINK_S, CARET_W, clear_rect(), CLEAR_SIZE, DISABLED_ALPHA, long_text_scrolls_to_caret() (+16 more)

### Community 170 - "KeyboardTheme"
Cohesion: 0.11
Nodes (9): KeyboardTheme, NoteColor, OctaveTheme, ThemeSettings, ThemeVariant, Classic, Depth2D5, Flat (+1 more)

### Community 171 - "playing/snapshots.rs"
Cohesion: 0.10
Nodes (24): lesson_play(), over_the_song(), PHRASE_BEATS, phrase_song(), PHRASES, pose(), render_shot(), scene_for() (+16 more)

### Community 172 - "github.rs"
Cohesion: 0.15
Nodes (26): branch_names_become_one_path_segment(), branch_sha(), build_state(), build_state_looks_at_this_commit_from_this_repo(), encode_segment(), fields(), gh(), is_sha() (+18 more)

### Community 173 - "Scope"
Cohesion: 0.15
Nodes (16): Board, BoardEntry, Scope, All, Following, board(), EMPTY_TEXT, entry() (+8 more)

### Community 174 - "mic_calibration/data.rs"
Cohesion: 0.11
Nodes (25): SILENCE_SECS, a_click_note_ends_after_its_length(), Action, Accept, Cancel, OpenMidiSettings, Retry, Start (+17 more)

### Community 175 - "KeyboardLayout"
Cohesion: 0.12
Nodes (7): NoteVisual, Waterfall, WaterfallConfig, WaterfallNote, WaterfallRenderer, Waterfall2D, KeyboardLayout

### Community 176 - "download.rs"
Cohesion: 0.12
Nodes (21): course_id_rules(), course_ids(), course_server_id(), local_course_prefix(), song_id(), song_id_is_hex_sha256(), validate_course_id(), bad_course_is_refused() (+13 more)

### Community 177 - "feedback.rs"
Cohesion: 0.11
Nodes (16): each_quality_has_its_own_word_and_colour(), Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, MAX_LABELS, streak_pulse_restarts_only_when_the_streak_grows(), style_for() (+8 more)

### Community 178 - "about.rs"
Cohesion: 0.13
Nodes (20): draw(), HERO_GAP, hero_h(), HERO_PAD, Layout, layout(), licence_rows(), link() (+12 more)

### Community 179 - "src/bars.rs"
Cohesion: 0.15
Nodes (13): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+5 more)

### Community 180 - "NoteNaming"
Cohesion: 0.08
Nodes (20): note_settings_round_trip(), Accidentals, Flats, Sharps, NoteColours, ByHand, PerNote, PianoTheme (+12 more)

### Community 181 - "SortPreference"
Cohesion: 0.09
Nodes (15): FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc, LastPlayedAsc (+7 more)

### Community 182 - "SaveForm"
Cohesion: 0.15
Nodes (21): MAX_TEXT, FormAction, Cancel, None, Replace, Save, SaveAsNew, SaveForm (+13 more)

### Community 183 - "drawn_at_scale"
Cohesion: 0.23
Nodes (24): the_landing_text_stays_inside_its_boxes_at_every_text_size(), first_run_text_stays_clear_at_every_text_size(), texts_stay_inside_their_panels_at_every_text_scale(), beat_labels_keep_apart_and_no_text_is_cut_at_any_text_size(), pause_card_text_stays_inside_its_card_at_every_text_scale(), the_wait_chip_names_the_notes_inside_its_pill(), hud_text_stays_inside_its_panels_at_every_text_scale(), popover_text_stays_inside_its_panel_and_rows_at_every_text_scale() (+16 more)

### Community 184 - "path"
Cohesion: 0.13
Nodes (20): split_title_composer(), split_title_composer_cases(), MidiFileParser, MidiParser, ParseError, InvalidMidi, IoError, MidiError (+12 more)

### Community 185 - "router.rs"
Cohesion: 0.18
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 186 - "content_rect"
Cohesion: 0.12
Nodes (7): virtual_size(), CLICK_NOTE, now_secs(), page_sounds_are_registered_with_the_mic_guard(), MicCalibrationScene, content_rect(), content_rect_defaults_to_the_canvas_and_follows_the_setter()

### Community 187 - "section_strip"
Cohesion: 0.14
Nodes (21): a_selection_covers_whole_columns_and_the_loop_agrees(), bucket_density(), bucketing(), clock(), drag_select(), drag_select_orders_and_clamps(), long_songs_bucket_bars_into_at_most_120_columns(), section_label() (+13 more)

### Community 188 - "courses/mod.rs"
Cohesion: 0.18
Nodes (16): hit_window_song_secs(), chord_warning_only_mic_only(), focus(), HandFocus, hit_window_constant_in_real_time(), HIT_WINDOW_SECS, keys_outside_the_keyboard_are_not_expected(), lesson() (+8 more)

### Community 189 - "ProfileState"
Cohesion: 0.12
Nodes (16): PlayerSummary, a_failed_load_keeps_the_page_open_with_the_message(), a_profile_answer_is_used_only_while_it_is_the_one_loading(), player(), players_follow_toggle_updates_row(), PlayersAction, CloseProfile, Follow (+8 more)

### Community 190 - "tests/scores.rs"
Cohesion: 0.23
Nodes (21): ScoreAck, ScoreSubmit, check_plausible(), max_score(), max_score_is_400_per_note(), ok(), plausibility_rules(), ack() (+13 more)

### Community 191 - "hashmap"
Cohesion: 0.12
Nodes (4): MIC_ID, mic_settings_from(), MidiInputManager, PRESSURE_HISTORY_LEN

### Community 192 - "key_test.rs"
Cohesion: 0.13
Nodes (20): black_keys_are_darker_than_white_keys_in_every_theme(), black_keys_are_detected_and_sit_between_whites(), black_x_fraction(), c3_is_key_zero_and_c4_is_white_key_seven(), FIRST_NOTE, is_black(), key_fills(), KEY_GAP (+12 more)

### Community 193 - "LibrarySort"
Cohesion: 0.09
Nodes (19): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+11 more)

### Community 194 - "achievements.rs"
Cohesion: 0.16
Nodes (18): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+10 more)

### Community 195 - "KeyboardRange"
Cohesion: 0.12
Nodes (7): KEY_AIS, KEY_CIS, KEY_DIS, KEY_FIS, KEY_GIS, KeyboardRange, KeyId

### Community 196 - "SimDevice"
Cohesion: 0.14
Nodes (13): parse_host(), Rx, Begin, Challenge, ConfigRequest, ConfigSet, Data, End (+5 more)

### Community 197 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 198 - "ShareForm"
Cohesion: 0.17
Nodes (14): ShareTarget, Course, Song, prepare_share(), course_form_mentions_its_songs(), form(), meta_cleans_tags_and_carries_rights(), needs_a_title() (+6 more)

### Community 199 - "xp.rs"
Cohesion: 0.22
Nodes (22): level_of(), counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key() (+14 more)

### Community 200 - "build.yml"
Cohesion: 0.11
Nodes (21): runs-on, steps, runs-on, steps, concurrency, cancel-in-progress, group, jobs (+13 more)

### Community 201 - "sound/engine.rs"
Cohesion: 0.14
Nodes (21): PreviewRun, ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL (+13 more)

### Community 202 - "HomeAction"
Cohesion: 0.13
Nodes (22): RowState, Current, Done, Todo, TodayCard, TodayRow, a_two_line_hero_title_keeps_the_current_step_and_every_step_that_fits(), card_head_layout() (+14 more)

### Community 203 - "routes/scores.rs"
Cohesion: 0.20
Nodes (13): board(), BOARD_TOP, BoardQuery, following_scope(), rank_of(), read_rows(), Row, scope_clause() (+5 more)

### Community 204 - "progress/streak.rs"
Cohesion: 0.18
Nodes (19): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), days(), freeze_day_does_not_advance_counter(), longest_kept_after_reset(), MAX_FREEZES (+11 more)

### Community 205 - "heap_diff_packets"
Cohesion: 0.19
Nodes (13): compute_diff(), DataChange, FewWithLast, FewWithValue, ManyWithValue, Sequence, SkipFew, SkipMany (+5 more)

### Community 206 - "TouchV1"
Cohesion: 0.13
Nodes (12): tone_clamps(), tone_keyed_by_path(), default_a4_hz(), SoundConfigV1, tone_key(), ToneV1, TouchV1, Fixed (+4 more)

### Community 207 - "mic_calibration.rs"
Cohesion: 0.15
Nodes (20): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, clicks(), IGNORED_CLICKS, latency_from_onsets(), latency_median_ignores_first_two() (+12 more)

### Community 208 - "nickname_dialog"
Cohesion: 0.14
Nodes (21): action_rects(), dialog_props(), DialogAction, Cancel, None, Submit, dlg_id(), error_lines() (+13 more)

### Community 209 - "StarRating"
Cohesion: 0.10
Nodes (8): ScoreResult, StarRating, .FIVE, .FOUR, .ONE, .THREE, .TWO, .ZERO

### Community 210 - "ProfileStore"
Cohesion: 0.15
Nodes (8): router(), parse_registry(), Profile, ProfileStore, rebuild_registry(), renamed_profile_round_trips_without_changing_its_name(), valid_id(), write_registry()

### Community 211 - "first_run/mod.rs"
Cohesion: 0.18
Nodes (9): escape_closes_the_output_menu_before_going_back(), fixture_folders(), fixture_outputs(), OUTPUT_REFRESH, rows(), run(), run_with(), text_scale_shots() (+1 more)

### Community 212 - "songs_with_both_hands.rs"
Cohesion: 0.21
Nodes (17): course(), course_trains_every_technique(), Features, features(), hands_never_cross_or_collide(), is_on_eighth_grid(), lesson_ids_do_not_clash_with_the_first_course(), load() (+9 more)

### Community 213 - "OutputDescriptor"
Cohesion: 0.11
Nodes (5): OutputDescriptor, DummyOutput, MidiOut, Synth, SynthBackend

### Community 214 - "HostMessage"
Cohesion: 0.12
Nodes (16): dc(), DeviceCommand, BeginApiMode, EndApiMode, Ping, RequestTopology, HostMessage, ConfigRequest (+8 more)

### Community 215 - "tags.rs"
Cohesion: 0.24
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 216 - "frame_stats.rs"
Cohesion: 0.17
Nodes (13): Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval(), Summary (+5 more)

### Community 217 - "run_summary.rs"
Cohesion: 0.16
Nodes (16): Badge, FirstRun, NewBest, None, OneHand, group_thousands(), mmss(), no_hits_means_no_offset() (+8 more)

### Community 218 - "form.rs"
Cohesion: 0.25
Nodes (18): a_non_dismissable_modal_still_claims_escape(), escape_dismisses_only_when_dismissable(), form_modal(), form_modal_body(), form_modal_rect(), FORM_PAD, FormModal, FormModalResponse (+10 more)

### Community 219 - "midi_backend.rs"
Cohesion: 0.14
Nodes (4): ActiveNote, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo

### Community 220 - ".new"
Cohesion: 0.14
Nodes (8): disabled_library_path(), disabled_library_path_in(), FpsTicker, InputHandler, read_players(), the_disabled_library_path_is_the_fixed_one_outside_tests(), WindowState, env_overrides()

### Community 221 - "course/loader.rs"
Cohesion: 0.18
Nodes (14): bundled_candidates_cover_all_platforms(), bundled_course_is_valid(), bundled_courses_candidates(), bundled_courses_dir(), defaults_apply(), dir_with(), duplicate_ids_invalid(), lesson_id_duplicated_across_courses_is_rejected() (+6 more)

### Community 222 - "hud_layout"
Cohesion: 0.23
Nodes (10): controls(), hud_layout(), hud_layout_grows_with_text_scale(), hud_layout_holds_at_every_text_scale_and_width(), hud_layout_holds_at_every_width(), layout_controls_are_big_enough_and_inside(), layout_controls_do_not_overlap(), Rect (+2 more)

### Community 223 - "octave.rs"
Cohesion: 0.22
Nodes (11): ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s(), planner_picks_majority_octave() (+3 more)

### Community 224 - "transition.rs"
Cohesion: 0.18
Nodes (14): ease_out_cubic(), back_slides_in_from_the_left(), Direction, Back, Forward, ends_settled(), only_non_letterbox_pairs_transition(), reduce_motion_is_instant() (+6 more)

### Community 225 - "SortPreference"
Cohesion: 0.11
Nodes (17): to_db_maps_fields_and_trims_search(), SortPreference, BestScoreDesc, CreatedDesc, DifficultyAsc, DifficultyDesc, DurationAsc, GenreAsc (+9 more)

### Community 226 - "fallback.rs"
Cohesion: 0.25
Nodes (17): a_missing_selection_falls_back_to_the_bundled_bank(), failed_banks_are_skipped(), no_bank_anywhere_is_nothing(), no_selection_plays_the_bundled_bank(), only(), p(), Plan, plan() (+9 more)

### Community 227 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 228 - "toasts.rs"
Cohesion: 0.20
Nodes (11): celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS, toast_text() (+3 more)

### Community 229 - "Version"
Cohesion: 0.25
Nodes (4): download(), reset_removes_only_the_data_and_settings(), stamp_needs_the_executable_and_the_same_version(), Version

### Community 230 - "drill.rs"
Cohesion: 0.24
Nodes (10): drill_lesson(), drill_lesson_bar_range_and_hand(), drill_lesson_takes_the_time_signature_of_its_first_bar(), lesson_song(), n(), render_bpm_120_halves_times(), render_roundtrip(), sample() (+2 more)

### Community 232 - "Op"
Cohesion: 0.12
Nodes (16): Op, Account, Download, Feed, Following, Info, List, Players (+8 more)

### Community 233 - "free_play/data.rs"
Cohesion: 0.15
Nodes (13): Action, Close, CloseVolume, NextSound, PreviousSound, SetGain, ToggleVolume, DEFAULT_BANK (+5 more)

### Community 234 - "Screen"
Cohesion: 0.13
Nodes (14): Screen, Asleep, Free, Home, Lesson, Path, Shelf, Wake (+6 more)

### Community 235 - "pointer.rs"
Cohesion: 0.22
Nodes (13): PanelAction, Back, Dismiss, Gain, Leave, PlayTime, interact(), interact_click_needs_press_inside_and_enabled() (+5 more)

### Community 236 - "MidiNote"
Cohesion: 0.21
Nodes (7): split_hands(), split_points(), State, step(), MidiNote, NoteList, TrackChannelConfig

### Community 237 - "common.rs"
Cohesion: 0.21
Nodes (8): learn_mode_enables_wait(), play_mode_forces_full_speed(), PlaybackSettings, PlayMode, Learn, Play, Practice, practice_mode_keeps_speed()

### Community 238 - "HandSelection"
Cohesion: 0.19
Nodes (10): HandSelection, Both, Left, Right, only_tracks_that_play_for_you_stay_hidden(), plays_track(), hands_index(), hands_of() (+2 more)

### Community 239 - "server_url"
Cohesion: 0.21
Nodes (10): built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve(), server_url() (+2 more)

### Community 240 - "CalStep"
Cohesion: 0.19
Nodes (14): a_finished_calibration_is_its_result(), a_result_offers_accept_only_when_calibrated(), a_running_calibration_follows_its_phase(), an_opening_microphone_shows_starting_until_it_runs(), an_unavailable_microphone_shows_its_reason(), cal_step(), CalStep, GetReady (+6 more)

### Community 241 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 242 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 243 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 244 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 245 - "SessionConfig"
Cohesion: 0.18
Nodes (5): DifficultyLevel, Easy, Hard, Medium, SessionConfig

### Community 246 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 247 - "tone.rs"
Cohesion: 0.26
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 248 - "try-pr/src/args.rs"
Cohesion: 0.29
Nodes (11): Args, bad_flag_and_two_targets_are_refused(), flags_and_target_in_any_order(), number_is_a_pr_and_anything_else_a_branch(), parse(), parse_strs(), parse_target(), Target (+3 more)

### Community 249 - "Rgba"
Cohesion: 0.18
Nodes (9): old_names_alias_studio_dark(), rgb(), h(), HAND_LEFT_SHADES, HAND_RIGHT_SHADES, linear(), luminance(), NOTE_PALETTE (+1 more)

### Community 250 - "src/local.rs"
Cohesion: 0.20
Nodes (4): dir_name(), EXE, folder_names_are_safe(), git()

### Community 253 - "render_side_png"
Cohesion: 0.29
Nodes (9): BoardMode, Local, Ranked, SignedOut, render_png(), render_side_png(), render_view_png(), text_scale_shots() (+1 more)

### Community 255 - "neothesia"
Cohesion: 0.35
Nodes (11): community-proto, community-server, course-model, devices, lumi, midi-file, midi-io, neothesia (+3 more)

### Community 256 - "try-pr/src/main.rs"
Cohesion: 0.27
Nodes (5): workspace_root(), main(), prompt(), run(), short()

### Community 257 - "draw_bank_card"
Cohesion: 0.56
Nodes (8): draw(), draw_bank_card(), draw_folders_card(), draw_instrument_card(), empty_row(), hairline(), header_rect(), paint_hover()

### Community 258 - "play.rs"
Cohesion: 0.43
Nodes (4): build_schedule(), connect_midi_out(), main(), pulse_to_duration()

### Community 260 - "CalibrationResult"
Cohesion: 0.29
Nodes (6): CalibrationResult, NoNotes, Ok, TooInconsistent, ok(), write_mic_pngs()

### Community 261 - "CardBody"
Cohesion: 0.29
Nodes (7): card_body(), CardBody, Empty, Loading, Rows, Unknown, the_cards_say_loading_empty_or_nothing_when_the_request_failed()

### Community 262 - "FilterLook"
Cohesion: 0.33
Nodes (6): sort_width(), filter_select_width(), FilterLook, Compact, Full, Icon

### Community 263 - "Greeting"
Cohesion: 0.29
Nodes (5): Greeting, Afternoon, Evening, Morning, Welcome

### Community 264 - "AchFilter"
Cohesion: 0.33
Nodes (5): AchFilter, All, .LABELS, Locked, Unlocked

### Community 265 - "ThemePreset"
Cohesion: 0.33
Nodes (6): ALL_THEMES, CLASSIC_LIGHT, DARK_PRO, HIGH_CONTRAST, SONIC_OBSIDIAN, ThemePreset

### Community 266 - "is_calibration_onset"
Cohesion: 0.33
Nodes (3): is_calibration_onset(), only_middle_c_counts_as_onset(), only_a_microphone_c4_counts_as_an_onset()

### Community 268 - "BuildState"
Cohesion: 0.33
Nodes (5): BuildState, Failed, None, Ready, Running

### Community 269 - "Family"
Cohesion: 0.40
Nodes (4): Family, Inter, Sora, ts()

### Community 270 - "UnitState"
Cohesion: 0.40
Nodes (5): UnitState, Current, Done, Locked, Open

### Community 271 - "TxTick"
Cohesion: 0.40
Nodes (5): TxTick, Balance, Follow, Idle, Page

## Knowledge Gaps
- **1116 isolated node(s):** `About`, `Accessibility`, `Appearance`, `Audio`, `Community` (+1111 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3488 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **20 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `settings/view.rs`, `scene/community/mod.rs`, `scene/create/mod.rs`, `score/data.rs`, `lesson_data.rs`, `app.rs`, `OutputManager`, `kids/mod.rs`, `reset`, `gfx/mod.rs`, `driver.rs`, `play_hud/logic.rs`, `Song`, `library/mod.rs`, `progress/engine.rs`, `Response`, `TranscribePanel`, `Config`, `NeothesiaEvent`, `DeviceSettings`, `text.rs`, `playing/mod.rs`, `duration`, `images.rs`, `SettingsScene`, `pathbuf`, `profiles.rs`, `super`, `home/data.rs`, `bank.rs`, `lesson_scene.rs`, `community.rs`, `free_play/view.rs`, `gfx/input.rs`, `.process_note_hit`, `events.rs`, `theme.rs`, `CoursePage`, `PlyPlayingScene`, `advice.rs`, `WidgetId`, `content_rect`, `hashmap`, `first_run/mod.rs`, `.new`, `toasts.rs`, `server_url`, `SessionConfig`, `ToastManager`?**
  _High betweenness centrality (0.052) - this node is a cross-community bridge._
- **Are the 361 inferred relationships involving `theme()` (e.g. with `best_card()` and `best_row()`) actually correct?**
  _`theme()` has 361 INFERRED edges - model-reasoned connections that need verification._
- **What connects `About`, `Accessibility`, `Appearance` to the rest of the system?**
  _1116 weakly-connected nodes found - possible missing edges._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.04392857142857143 - nodes in this community are weakly interconnected._
- **Why does `c()` connect `theme` to `settings/view.rs`, `Color`, `devices.rs`, `create/view.rs`, `community/view.rs`, `overlay.rs`, `learn/view.rs`, `settings.rs`, `piano_sound.rs`, `text_width`, `library/view.rs`, `ButtonProps`, `lesson_view.rs`, `profile/view.rs`, `course/view.rs`, `display.rs`, `song_details/view.rs`, `gallery.rs`, `popovers.rs`, `panels.rs`, `.new`, `sidebar.rs`, `reset`, `gfx/mod.rs`, `transcribe_view.rs`, `score/view.rs`, `editor.rs`, `appearance.rs`, `Song`, `ChipTone`, `kit/toast.rs`, `switcher.rs`, `home/view.rs`, `learn/data.rs`, `images.rs`, `first_run/view.rs`, `community.rs`, `segmented.rs`, `free_play/view.rs`, `mic_calibration/view.rs`, `.process_note_hit`, `profile_picker/view.rs`, `theme.rs`, `timeline.rs`, `folders.rs`, `media.rs`, `containers.rs`, `Rect`, `piano_roll.rs`, `LumiSession`, `text_input.rs`, `feedback.rs`, `about.rs`, `section_strip`, `key_test.rs`, `HomeAction`, `nickname_dialog`, `form.rs`, `HandSelection`, `Rgba`, `draw_bank_card`?**
  _High betweenness centrality (0.038) - this node is a cross-community bridge._
- **Are the 361 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 361 INFERRED edges - model-reasoned connections that need verification._
- **Should `settings/view.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.03947206875383671 - nodes in this community are weakly interconnected._