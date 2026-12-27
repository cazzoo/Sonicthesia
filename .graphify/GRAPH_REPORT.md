# Graph Report - Sonicthesia  (2026-12-27)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 12714 nodes · 41029 edges · 303 communities (280 shown, 23 thin omitted)
- Extraction: 85% EXTRACTED · 15% INFERRED · 0% AMBIGUOUS · INFERRED: 6018 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0e15408a`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- theme
- settings/view.rs
- create/view.rs
- course/view.rs
- devices.rs
- overlay.rs
- button_width
- community/view.rs
- piano_sound.rs
- panels.rs
- interact.rs
- transcribe_view.rs
- text_width
- scene/create/mod.rs
- .new
- song_details/view.rs
- display.rs
- profile/view.rs
- score/data.rs
- learn/view.rs
- song_details/data.rs
- kids/logic.rs
- design/mod.rs
- app.rs
- reset
- AppState
- gfx/input.rs
- piano_roll.rs
- profile_picker/view.rs
- score/view.rs
- share.rs
- lesson_view.rs
- kids/mod.rs
- Config
- generate.rs
- driver.rs
- gfx/mod.rs
- progress/engine.rs
- kids/view.rs
- play_hud/logic.rs
- settings/data.rs
- WidgetId
- codec.rs
- editor.rs
- theme.rs
- appearance.rs
- sidebar.rs
- create/store.rs
- library/data.rs
- Color
- config/model.rs
- lumi_probe.rs
- LiveScoreTracker
- playing/mod.rs
- profiles.rs
- switcher.rs
- library/view.rs
- song_details/mod.rs
- manager.rs
- config/mod.rs
- scene/community/mod.rs
- SettingsInteraction
- text.rs
- TranscribePanel
- PianoKeyboardRenderer
- routes/scores.rs
- test_app
- bank.rs
- art.rs
- Context
- profile/data.rs
- HudAction
- Icon
- hands.rs
- images.rs
- Response
- piano_keyboard.rs
- first_run/view.rs
- lesson_scene.rs
- home/view.rs
- session.rs
- about.rs
- backend.rs
- community/scores.rs
- Metre
- ChipTone
- challenges.rs
- studio.rs
- src/transcribe.rs
- recorder.rs
- props
- DeviceSettings
- PlyWaterfallRenderer
- kit/toast.rs
- lesson_data.rs
- mic_calibration/view.rs
- infer.rs
- DeviceId
- OutputManager
- detector.rs
- Sonicthesia
- analysis.rs
- learn/data.rs
- client.rs
- ItemSummary
- synth_backend.rs
- NeothesiaEvent
- PlyFreeplayScene
- doc.rs
- course/data.rs
- Rect
- PlyPlayingScene
- MidiTrack
- form.rs
- Identity
- api.rs
- Config
- Hand
- LessonProgress
- home/data.rs
- ButtonProps
- LibraryQuery
- path
- progress/store.rs
- shell_layout
- capture.rs
- timeline.rs
- community/data.rs
- EffectsManager
- Lesson
- flatpak-cargo-generator.py
- create/data.rs
- CommunityScene
- .default
- text_input.rs
- src/community/mod.rs
- ladder.rs
- draw_circle
- mic_filter.rs
- popovers.rs
- Request
- with
- waterfall/mod.rs
- database.rs
- Result
- events.rs
- ApiErrorCode
- NoteStyle
- output_manager/mod.rs
- advice.rs
- steps
- SynthConfig
- ComputerKeyboardLayout
- library/mod.rs
- song_details/progress.rs
- resources.rs
- content_rect
- sound/loader.rs
- containers.rs
- tests/transcriptions.rs
- ItemKind
- community-server/src/credits.rs
- SimDevice
- LumiSession
- query.rs
- .new
- achievements.rs
- PlayersState
- pathbuf
- OutputDescriptor
- factory.rs
- SortPreference
- draw_line
- LibrarySort
- mic_calibration/data.rs
- lights.rs
- scene/course/mod.rs
- folders.rs
- Route
- SceneLayout
- playing/snapshots.rs
- scanner.rs
- Key
- track.rs
- drawn_at_scale
- key_test.rs
- gen.py
- tests/credits.rs
- src/bars.rs
- song_library/mod.rs
- router.rs
- courses/mod.rs
- PlyScene
- take.rs
- KeyboardRange
- SessionConfig
- super
- mic_calibration.rs
- Key
- draw
- grid
- DeviceManager<B>
- src/create/transcribe.rs
- .new
- github.rs
- profile/mod.rs
- midi-io/src/lib.rs
- steps
- background_scan.rs
- progress/streak.rs
- build.yml
- TrackRole
- OxiEngine
- TimingQuality
- try-pr/src/main.rs
- tests/follows.rs
- first_run/mod.rs
- run_summary.rs
- TranscribeState
- xp.rs
- learn/mod.rs
- SqliteSongRepository
- sound/engine.rs
- frame_stats.rs
- Step
- kids/snapshots.rs
- CourseCardView
- routes/players.rs
- tests/scores.rs
- TouchV1
- hud_layout
- octave.rs
- course/loader.rs
- SortPreference
- wav.rs
- models.rs
- PlaybackState
- CalStep
- toasts.rs
- Version
- mic_calibration/mod.rs
- hand_roles.rs
- drill.rs
- .push
- specimen.rs
- Op
- CardModel
- Screen
- SongDetailsData
- fallback.rs
- server_url
- today_card
- scripts
- steps
- steps
- steps
- text_scale
- Calibration
- song.rs
- tone.rs
- GalleryPage
- SynthBackend
- Rgba
- scene/settings/mod.rs
- BuildState
- src/local.rs
- Fps
- Offer
- neothesia
- task.rs
- Leave
- play.rs
- NoteNaming
- Hero
- NoteColours
- JobFile
- CalibrationResult
- InstructionCard
- Greeting
- WeekCell
- AchFilter
- Accidentals
- LumiSongColours
- ThemePreset
- panic_hook.rs
- SynthSource
- PianoTheme
- TakedownReason
- UnitState
- PillKind
- BinTone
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
- `CODE_STYLE` --references--> `TextStyle`  [EXTRACTED]
  neothesia/src/scene/community/view.rs → neothesia-core/src/design/studio.rs

## Import Cycles
- 1-file cycle: `neothesia/src/app.rs -> neothesia/src/app.rs`
- 1-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/mod.rs`
- 1-file cycle: `neothesia/src/scene/course/view.rs -> neothesia/src/scene/course/view.rs`
- 1-file cycle: `neothesia/src/scene/song_details/view.rs -> neothesia/src/scene/song_details/view.rs`
- 1-file cycle: `neothesia/src/ui/kit/input.rs -> neothesia/src/ui/kit/input.rs`
- 1-file cycle: `neothesia/src/output_manager/synth_backend.rs -> neothesia/src/output_manager/synth_backend.rs`
- 1-file cycle: `neothesia/src/scene/playing/mod.rs -> neothesia/src/scene/playing/mod.rs`
- 1-file cycle: `neothesia/src/lumi_driver/lights.rs -> neothesia/src/lumi_driver/lights.rs`
- 1-file cycle: `neothesia-core/src/design/mod.rs -> neothesia-core/src/design/mod.rs`
- 2-file cycle: `neothesia/src/scene/settings/piano_sound.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/piano_sound.rs`
- 2-file cycle: `neothesia/src/scene/settings/community.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/community.rs`
- 2-file cycle: `neothesia/src/scene/settings/folders.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/folders.rs`
- 2-file cycle: `neothesia/src/scene/settings/general.rs -> neothesia/src/scene/settings/view.rs -> neothesia/src/scene/settings/general.rs`
- 2-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/text_style.rs -> neothesia/src/gfx/mod.rs`
- 2-file cycle: `neothesia/src/gfx/mod.rs -> neothesia/src/gfx/text.rs -> neothesia/src/gfx/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/view.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/community/mod.rs -> neothesia/src/scene/community/nickname_form.rs -> neothesia/src/scene/community/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/timeline.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/panels.rs -> neothesia/src/scene/play_hud/mod.rs`
- 2-file cycle: `neothesia/src/scene/play_hud/mod.rs -> neothesia/src/scene/play_hud/popovers.rs -> neothesia/src/scene/play_hud/mod.rs`

## Communities (303 total, 23 thin omitted)

### Community 0 - "theme"
Cohesion: 0.04
Nodes (210): draw_rounded_rectangle(), draw_rounded_rectangle_corners(), draw_rounded_rectangle_lines(), draw_shadow(), draw_styled(), draw_note_bar(), card_note(), feed_list() (+202 more)

### Community 1 - "settings/view.rs"
Cohesion: 0.04
Nodes (160): with_text_scale(), section_description(), SettingsSection, About, Accessibility, .ALL, Appearance, Audio (+152 more)

### Community 2 - "create/view.rs"
Cohesion: 0.03
Nodes (163): RecordingRowView, TakeView, CountIn, Recording, only_the_chosen_input_is_recorded(), RecordSettings, take_clicks_are_not_recorded_and_stop_after_50ms(), the_count_in_accent_is_never_lost() (+155 more)

### Community 3 - "course/view.rs"
Cohesion: 0.03
Nodes (157): Best, NotPlayed, Skipped, Stars, CoursePage, NodeView, PanelModel, UiState (+149 more)

### Community 4 - "devices.rs"
Cohesion: 0.03
Nodes (130): MicSettingsV1, OctaveModeV1, Auto, Manual, as_strs(), select_row(), slider_parts(), slider_row() (+122 more)

### Community 5 - "overlay.rs"
Cohesion: 0.04
Nodes (110): discard_is_the_danger_action_and_keep_editing_has_the_focus(), discard_spec(), focus(), draw_deferred_tooltips(), a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas(), BODY_MAX_LINES, canvas(), CHECK_W (+102 more)

### Community 6 - "button_width"
Cohesion: 0.03
Nodes (119): app_tile_h(), piano_tile_h(), device_row(), draw(), Field, Main, Song, FIELDS (+111 more)

### Community 7 - "community/view.rs"
Cohesion: 0.02
Nodes (125): a_long_feed_line_wraps_to_at_most_three_lines(), ACTIONS_GAP, BANNER_H, BEST_COL_GAP, best_columns(), BEST_HINT, BEST_ROW_GAP, BEST_ROW_H (+117 more)

### Community 8 - "piano_sound.rs"
Cohesion: 0.04
Nodes (116): a_bank_is_missing_loading_unreadable_or_normal(), ask_remove(), bank(), bank_message(), bank_message_lines(), BANK_PAD_Y, bank_removable(), bank_row_h() (+108 more)

### Community 9 - "panels.rs"
Cohesion: 0.03
Nodes (97): with_opacity(), controls(), DIVIDER_GAP, draw(), draw_popover(), draw_sound_label(), free_play_layout_holds_at_every_width(), FreePlayLayout (+89 more)

### Community 10 - "interact.rs"
Cohesion: 0.04
Nodes (100): Restore, KeyCode, Backspace, Delete, Down, End, Enter, Escape (+92 more)

### Community 11 - "transcribe_view.rs"
Cohesion: 0.06
Nodes (106): Pack, draw_styled_ellipsized(), a_failed_upload_that_can_be_retried_can_still_pick_other_audio(), an_unavailable_server_shows_one_message_and_a_way_back(), at_1440_the_link_drops_under_the_button_when_the_row_is_full(), audio_card(), BACK_TO_RECORDING, balance_label() (+98 more)

### Community 12 - "text_width"
Cohesion: 0.04
Nodes (105): TextStyle, Body, BodyStrong, Caption, Display, H1, H2, H3 (+97 more)

### Community 13 - "scene/create/mod.rs"
Cohesion: 0.05
Nodes (55): SaveTarget, New, write_draft(), a_running_take_locks_the_landing_links_and_modes(), a_take_starts_with_the_chosen_settings_and_locks_the_sidebar_until_stop(), a_title_change_does_not_overwrite_the_old_file(), a_waiting_draft_after_back_still_blocks_recording(), a_waiting_draft_blocks_the_take_until_it_is_resumed_or_discarded() (+47 more)

### Community 14 - ".new"
Cohesion: 0.08
Nodes (101): f(), a_link_of_two_lines_is_one_hit_area(), click_once(), disabled_icon_button_ignores_click_and_focus(), focused_button_keeps_focus_when_it_starts_loading(), loading_button_ignores_enter(), small_icon_button_has_44px_hit_area(), small_play_button_has_44px_hit_area() (+93 more)

### Community 15 - "song_details/view.rs"
Cohesion: 0.04
Nodes (98): best_line(), LocalRun, a_drum_row_has_no_menu(), a_hand_is_chosen_through_the_menu_and_reset_brings_the_detected_ones_back(), BACK_GAP, BACK_H, best_line_h(), board_card() (+90 more)

### Community 16 - "display.rs"
Cohesion: 0.03
Nodes (94): draw_triangle(), portrait(), nav_layout(), NavLayout, rail_badge_does_not_cover_icon(), badge_caps_at_99_plus(), badge_text(), badge_width() (+86 more)

### Community 17 - "profile/view.rs"
Cohesion: 0.05
Nodes (95): CAL_COLS, CAL_ROWS, NO_RUNS, PageState, run_cap(), a_run_row_reports_its_index(), a_short_filtered_list_has_no_show_all_and_a_shorter_card(), ACH_GAP (+87 more)

### Community 18 - "score/data.rs"
Cohesion: 0.04
Nodes (77): a_full_run_maps_every_field(), a_one_hand_run_shows_the_one_hand_badge(), a_run_with_a_hand_switch_claims_no_best(), a_weak_row_reads_percent_and_main_tag(), a_zero_note_run_reads_zero_percent_grade_f(), avg_offset_text(), Badge, FirstRun (+69 more)

### Community 19 - "learn/view.rs"
Cohesion: 0.04
Nodes (91): a_card_click_and_its_button_open_the_course_and_share_is_only_on_shareable_ones(), BANNER_BODY, BANNER_H, BANNER_TITLE, BAR_ROW_H, bottom_row(), BottomRow, CARD_BAND_H (+83 more)

### Community 20 - "song_details/data.rs"
Cohesion: 0.04
Nodes (75): PanelRow, Entry, Separator, a_cut_ranking_keeps_the_players_own_row(), a_new_song_has_no_score_and_no_played_chip(), a_row_says_when_its_track_starts_and_where_it_plays(), a_selection_covers_whole_columns_and_the_loop_agrees(), an_empty_song_has_one_empty_bar() (+67 more)

### Community 21 - "kids/logic.rs"
Cohesion: 0.08
Nodes (59): Marks, a_c_tells_low_from_high_on_the_ear_stone_and_the_first_c_asked_for_is_any_octave(), a_held_lesson_sings_nothing_and_counts_no_wait(), a_lesson_sings_in_time_and_ignores_keys_meanwhile(), a_song_takes_the_low_c_in_any_octave_and_the_one_above_is_the_small_one(), a_tune_that_ends_after_the_play_time_is_followed_by_sleep(), a_wrong_key_sways_and_neither_advances_nor_resets(), a_wrong_note_does_not_move_the_octave() (+51 more)

### Community 22 - "design/mod.rs"
Cohesion: 0.02
Nodes (84): BACKGROUND, BLACK, BODY_LG, BODY_MD, BODY_SM, BUTTON_HEIGHT, CARD_PADDING, CHIP_HEIGHT (+76 more)

### Community 23 - "app.rs"
Cohesion: 0.04
Nodes (64): set_active_profile_dir(), a_child_is_read_from_their_folder_and_default_never_is_one(), a_failed_switch_keeps_only_the_name_error_in_full(), a_settings_deep_link_sets_the_section_and_opens_the_settings_page(), a_sliding_page_never_paints_over_the_sidebar(), activate_selected_profile(), back_from_empty_history_goes_home(), back_is_noop() (+56 more)

### Community 24 - "reset"
Cohesion: 0.10
Nodes (77): ThemeKind, Dark, HighContrast, Light, clips_of_a_page_slide(), escape_ignored_when_consumed_or_claimed(), begin_frame(), draw_rectangle() (+69 more)

### Community 25 - "AppState"
Cohesion: 0.06
Nodes (40): ListPage, ListQuery, client_ip_hash(), ApiResult, app(), AppState, lock(), serve() (+32 more)

### Community 26 - "gfx/input.rs"
Cohesion: 0.05
Nodes (60): a_key_released_and_pressed_again_inside_one_frame_restarts_its_note(), a_tap_inside_one_frame_sounds_and_stops(), blocked_or_disabled_releases_everything_and_plays_nothing(), COMPUTER_KEYBOARD_ID, ComputerKeyboard, detected(), each_azerty_sign_decides_azerty(), each_qwertz_sign_decides_qwertz() (+52 more)

### Community 27 - "piano_roll.rs"
Cohesion: 0.05
Nodes (44): Hand, Left, Right, EditDoc, hit(), note(), the_roll_stage_is_dark_unless_the_app_is_high_contrast(), a_click_does_not_drag_but_a_real_drag_does() (+36 more)

### Community 28 - "profile_picker/view.rs"
Cohesion: 0.05
Nodes (62): PlayerCard, a_row_is_scrolled_into_view(), Card, cards_are_tall_up_to_three_players_and_shrink_to_fit(), CardSize, Choice, NewPlayer, Play (+54 more)

### Community 29 - "score/view.rs"
Cohesion: 0.06
Nodes (76): bin_tone(), a_link_of_one_line_keeps_its_old_gap(), acc(), ACTION_GAP, actions(), actions_h(), all_three_hardest_bars_show_where_they_did_before_the_cleanup(), button_centres() (+68 more)

### Community 30 - "share.rs"
Cohesion: 0.06
Nodes (55): ShareMeta, duplicate(), forget_at(), key_path(), key_path_in(), keystore_round_trip(), load(), load_at() (+47 more)

### Community 31 - "lesson_view.rs"
Cohesion: 0.05
Nodes (73): OffersCard, TopBar, a_click_on_a_tile_picks_that_offer(), a_long_title_is_ellipsized_in_the_top_bar_and_the_cards(), BODY_MAX_LINES, cards(), click(), COL_W (+65 more)

### Community 32 - "kids/mod.rs"
Cohesion: 0.07
Nodes (45): is_key_down(), window_focus_lost(), get_time(), start_instant(), Hold, SEMITONES, a_c_in_free_play_lights_the_character_of_its_octave(), a_mouse_note_is_released_on_release_panel_leave_and_screen_change() (+37 more)

### Community 33 - "Config"
Cohesion: 0.03
Nodes (6): Config, reset_settings_keeps_folders_devices_and_flags(), setup_flag_decides_first_run(), text_scale_accepts_only_known_steps(), the_letters_shown_are_the_manual_choice_else_the_detected_layout_else_qwerty(), ui_fields_round_trip_through_file()

### Community 34 - "generate.rs"
Cohesion: 0.07
Nodes (63): a_drill_leaves_the_accompaniment_out(), a_drill_uses_the_hands_the_player_chose(), base_lesson(), check_count(), chords(), chords_i_iv_v_in_c(), chords_left_hand_octave_below(), community_song_resolves_through_resolver() (+55 more)

### Community 35 - "driver.rs"
Cohesion: 0.07
Nodes (40): auto_octave_shifts_to_notes(), brightness_is_pushed_again_after_the_song(), celebration_is_short_rainbow(), celebration_notes(), CELEBRATION_SECS, CONFIRM_REQUEST_AFTER, CONFIRM_TIMEOUT, driver_uses_its_target_octave_immediately_then_confirms() (+32 more)

### Community 36 - "gfx/mod.rs"
Cohesion: 0.06
Nodes (50): update_and_render_use_the_same_virtual_mapping(), virtual_width_for_layout(), with_content_clip(), color_from_rgba(), opacity(), YELLOW, arc_points(), clear_background() (+42 more)

### Community 37 - "progress/engine.rs"
Cohesion: 0.07
Nodes (47): local_day(), CALENDAR_DAYS, CHALLENGE_SEED, CLEARED_AFTER_NOTES, DAY, db(), Engine, engine_day_rollover_regenerates_and_advances_streak() (+39 more)

### Community 38 - "kids/view.rs"
Cohesion: 0.06
Nodes (61): Character, Face, height(), note_color(), BLACKS, a_black_key_wins_over_the_white_ones_under_it(), a_jumping_character_stays_under_the_dots_of_a_lesson(), apart() (+53 more)

### Community 39 - "play_hud/logic.rs"
Cohesion: 0.05
Nodes (65): a_press_nobody_waited_for_does_not_pre_satisfy_a_note(), bar_len(), bar_position(), bar_position_is_one_based_and_needs_bar_data(), bars(), clamp_speed(), countdown_counts_3_2_1(), countdown_digit() (+57 more)

### Community 40 - "settings/data.rs"
Cohesion: 0.05
Nodes (62): MIC_ID, notice_body(), a_folder_row_has_the_last_component_as_its_name_and_a_home_relative_path(), a_missing_microphone_row_reads_as_off(), a_row_carries_its_chips_and_toggles(), apply(), applying_range_gains_and_the_computer_keyboard_changes_the_config(), back_setup_and_calibration_leave_the_page() (+54 more)

### Community 41 - "WidgetId"
Cohesion: 0.06
Nodes (63): id(), id(), id(), id(), id(), id(), id(), id() (+55 more)

### Community 42 - "codec.rs"
Cohesion: 0.05
Nodes (62): bit_writer_reader_roundtrip(), BitReader, BitReader<'a>, BitWriter, CAPACITY_BITS, challenge(), COALESCE_BELOW, compute_diff() (+54 more)

### Community 43 - "editor.rs"
Cohesion: 0.07
Nodes (64): MAX_BPM, MIN_BPM, mouse_wheel(), sort_width(), status_line(), status_line_with_and_without_an_end_marker(), BAR_GAP, base() (+56 more)

### Community 44 - "theme.rs"
Cohesion: 0.06
Nodes (39): disabled_library_path(), disabled_library_path_in(), FpsTicker, InputHandler, read_players(), the_disabled_library_path_is_the_fixed_one_outside_tests(), WindowState, Players (+31 more)

### Community 45 - "appearance.rs"
Cohesion: 0.05
Nodes (68): height(), access_layout(), accessibility_height(), AccessLayout, APP_PREVIEW_H, APP_TILE_GAP, BARS, BLACK_LEFTS (+60 more)

### Community 46 - "sidebar.rs"
Cohesion: 0.07
Nodes (60): a_long_device_name_takes_two_lines_and_ends_in_an_ellipsis(), click_at(), content_width_at_2560(), device_card_shows_a_short_name_and_detail_in_full_at_every_size(), device_status(), device_status_picks_first_enabled_connected(), DeviceStatus, drawn_sidebar() (+52 more)

### Community 47 - "create/store.rs"
Cohesion: 0.06
Nodes (52): beats_to_ticks(), DRUM_CHANNEL, fixture(), hand_track(), read_single_track_splits_at_middle_c(), read_smf(), render_smf_unchanged_bytes(), render_smf_with() (+44 more)

### Community 48 - "library/data.rs"
Cohesion: 0.05
Nodes (61): an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers(), BEST_STAR, BEST_STAR_GAP, BOTTOM_PAD, CARD_MIN_W, cards_in_rows_stop_at_the_last_card(), catalog(), catalog_counts_songs_and_folders_per_source() (+53 more)

### Community 49 - "Color"
Cohesion: 0.06
Nodes (44): contrast_ratio(), Color, WHITE, draw_arc(), draw_circle_lines(), rgb(), dashed_line(), dashed_rect() (+36 more)

### Community 50 - "config/model.rs"
Cohesion: 0.05
Nodes (49): A4_MAX_HZ, A4_MIN_HZ, AppearanceConfig, V1, AppearanceConfigV1, ColorSchemaV1, default_animation_offset(), default_animation_speed() (+41 more)

### Community 51 - "lumi_probe.rs"
Cohesion: 0.06
Nodes (30): CONNECT_TIMEOUT, ends(), hex(), lerp_colour(), LOWEST_KEY_PROMPT, octave_runs_assuming_zero_when_unreported(), old_firmware_fails_but_ends_api_mode(), panic_in_a_stage_still_ends_api_mode() (+22 more)

### Community 52 - "LiveScoreTracker"
Cohesion: 0.04
Nodes (22): LiveScoreTracker, test_accuracy_calculation(), test_multiplier_effect(), test_reset(), test_score_accumulation(), ScoreResult, StarRating, .FIVE (+14 more)

### Community 53 - "playing/mod.rs"
Cohesion: 0.08
Nodes (50): a_hit_on_time_scores_and_builds_the_streak(), a_jump_back_does_not_sound_the_place_just_left(), a_lesson_rung_keeps_its_own_rule_for_sound(), a_run_with_a_switch_is_not_ranked_kept_or_a_best(), a_switch_before_the_first_note_leaves_the_run_clean(), a_track_hidden_on_the_song_page_shows_once_it_is_played(), a_wrong_key_scores_nothing_and_leaves_the_streak(), both_hands_leave_the_violins_to_the_game() (+42 more)

### Community 54 - "profiles.rs"
Cohesion: 0.07
Nodes (48): a_failed_new_child_leaves_nothing(), a_failed_new_player_leaves_no_phantom(), a_target_whose_database_cannot_open_is_not_selected(), active_and_default_profiles_cannot_be_deleted(), ACTIVE_FILE, corrupt_registry_is_backed_up_and_the_players_on_disk_return(), DATABASE_FILE, KIDS_FILE (+40 more)

### Community 55 - "switcher.rs"
Cohesion: 0.06
Nodes (53): scroll_start_at(), scroll_to(), NewPlayerDialog, switch_id(), a_row_click_switches_and_a_locked_nav_closes(), AVATAR, BUTTON_GAP, BUTTON_H (+45 more)

### Community 56 - "library/view.rs"
Cohesion: 0.07
Nodes (61): a_column_header_sets_the_sort(), a_covered_card_asks_for_its_cover_once_only_when_visible(), arrow_keys_move_between_cards_including_the_next_row(), bach(), BAR_GAP, btn(), catalog_of(), clear_filters_resets_everything_but_sort_and_view() (+53 more)

### Community 57 - "song_details/mod.rs"
Cohesion: 0.05
Nodes (40): HandSelection, Both, Left, Right, an_accompaniment_plays_for_you_and_may_be_hidden(), board_mode(), board_mode_selection(), Overflow (+32 more)

### Community 58 - "manager.rs"
Cohesion: 0.09
Nodes (49): alsa_suffix_is_stripped_from_ids(), connects_all_enabled_ports(), DeviceManager, disable_closes_device(), duplicate_group_restarts_when_size_changes(), duplicate_names_bind_distinct_physical_ports(), duplicate_names_get_suffix(), feed_sysex() (+41 more)

### Community 59 - "config/mod.rs"
Cohesion: 0.07
Nodes (44): a_config_with_a_path_saves_there(), a_config_without_the_note_fields_loads(), config_round_trips_library_prefs(), config_round_trips_ui_theme(), folders_roundtrip_through_file(), known_devices_roundtrip(), legacy_fixed_touch_survives_first_bank_pick(), lumi_settings_are_clamped() (+36 more)

### Community 60 - "scene/community/mod.rs"
Cohesion: 0.09
Nodes (44): a_key_without_a_looked_up_account_is_asked_for_first(), a_refused_share_stays_in_the_dialog_with_the_reason(), a_share_in_flight_is_not_dismissed_by_escape(), a_star_change_lands_in_the_difficulty_sent(), api(), body_of(), cancelling_the_nickname_leaves_no_dialog_open(), CommunityDialog (+36 more)

### Community 61 - "SettingsInteraction"
Cohesion: 0.03
Nodes (54): SettingsInteraction, AccidentalsSelected, AddSongDirectory, AddSoundFontFolder, AudioGainChanged, Back, CalibrateMicrophone, ComputerKeyboardChoice (+46 more)

### Community 62 - "text.rs"
Cohesion: 0.06
Nodes (50): drawing_outside_a_frame_is_a_no_op(), baseline(), BODY, context(), dimensions(), draw(), draw_spaced(), draw_text() (+42 more)

### Community 63 - "TranscribePanel"
Cohesion: 0.07
Nodes (19): Failed, buy_minutes_toggles_the_packs_and_a_pack_click_sends_checkout(), cancel_sends_cancel_job_for_a_job_the_server_knows(), cancelling_the_nickname_dialog_says_an_account_is_needed_to_transcribe(), choose_other_audio_after_a_lost_upload_drops_the_retry_and_keeps_the_saved_file(), credits(), CREDITS_EVERY, job() (+11 more)

### Community 64 - "PianoKeyboardRenderer"
Cohesion: 0.07
Nodes (17): KeyNames, All, Off, OnlyC, a_key_keeps_the_hand_it_was_last_given(), InputSource, Gamepad, Keyboard (+9 more)

### Community 65 - "routes/scores.rs"
Cohesion: 0.08
Nodes (28): ScoreAck, Credits, header(), OptionalSigned, Signed, SKEW_SECS, ApiFail, checkout() (+20 more)

### Community 66 - "test_app"
Cohesion: 0.09
Nodes (48): account_creation_rate_limited_per_ip(), bad_signature_rejected(), create_account_then_lookup(), deleted_nickname_reserved_30_days(), nickname_taken_case_insensitive(), replayed_signature_rejected(), stale_time_is_clock_skew(), hide_and_unhide() (+40 more)

### Community 67 - "bank.rs"
Cohesion: 0.07
Nodes (39): source_tone(), BankEntry, BankFormat, Sf2, Sf3, BankSource, Bundled, Folder (+31 more)

### Community 68 - "art.rs"
Cohesion: 0.10
Nodes (49): draw_convex(), draw_triangles(), Vec2, a_fade_is_opaque_and_between_the_two_colours(), arc_around(), area2(), award_star(), BODY_W (+41 more)

### Community 69 - "Context"
Cohesion: 0.07
Nodes (11): base_dir(), community_songs_dir(), scan_directories(), Context, recordings_dir(), FirstRunScene, chosen_theme(), Enumerations (+3 more)

### Community 70 - "profile/data.rs"
Cohesion: 0.08
Nodes (55): AchievementView, ProfileSnapshot, Totals, a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe(), a_full_calendar_fills_twelve_columns_ending_today(), a_new_player_builds_without_panicking(), a_sunday_calendar_keeps_every_day(), ach() (+47 more)

### Community 71 - "HudAction"
Cohesion: 0.05
Nodes (52): escape_closes_popover_before_pausing(), locked_lessons_keep_only_pause_escape_and_mute(), Shortcut, Escape, shortcut_for(), SeekBars, SpeedSteps, ToggleLoop (+44 more)

### Community 72 - "Icon"
Cohesion: 0.03
Nodes (58): every_section_has_its_own_icon_and_a_description(), Icon, Accessibility, Back, Check, ChevronDown, ChevronRight, Clock (+50 more)

### Community 73 - "hands.rs"
Cohesion: 0.08
Nodes (53): a_busy_track_entering_late_is_left_out_of_an_orchestra(), a_busy_violin_entering_late_is_not_a_hand(), a_left_chord_reaching_past_middle_c_stays_left(), a_piano_covering_the_song_wins_over_a_few_more_instruments(), a_piano_in_just_over_half_the_windows_keeps_the_hands(), a_single_early_track_leaves_all_tracks_eligible(), a_single_line_melody_is_all_right(), a_small_late_piano_is_not_both_hands_over_a_full_orchestra() (+45 more)

### Community 74 - "images.rs"
Cohesion: 0.07
Nodes (38): a_failed_decode_is_never_retried_even_after_eviction(), a_request_ends_as_missing_when_the_decoder_thread_did_not_start(), cache_broken_png_becomes_missing(), cache_missing_file_becomes_missing(), cache_text_file_becomes_missing(), CANCELLED, cover_seed(), CoverState (+30 more)

### Community 75 - "Response"
Cohesion: 0.06
Nodes (32): fingerprint_cached_and_recomputed_on_change(), mtime_of(), path_for(), SCHEMA, song_fingerprint(), JobState, Response, Account (+24 more)

### Community 76 - "piano_keyboard.rs"
Cohesion: 0.05
Nodes (26): ACCIDENTAL_W, BLACK_NAME_BOTTOM, BLACK_NAME_LINE, KeyboardTheme, NAME_BOTTOM, NamePlan, NoteColor, OctaveTheme (+18 more)

### Community 77 - "first_run/view.rs"
Cohesion: 0.08
Nodes (50): draw_wrapped(), DeviceRow, Action, AddFolder, Back, Finish, Next, SelectDevice (+42 more)

### Community 78 - "lesson_scene.rs"
Cohesion: 0.08
Nodes (27): load(), Cell, Current, Done, Rest, Identity, leave_run(), leaving_a_run_clears_what_it_left_behind() (+19 more)

### Community 79 - "home/view.rs"
Cohesion: 0.08
Nodes (51): HomeData, WeekCard, a_click_on_a_sidebar_item_does_not_reach_home(), a_press_just_outside_the_content_area_never_reaches_a_widget(), ArtLane, btn(), BUTTON_H, continue_end() (+43 more)

### Community 80 - "session.rs"
Cohesion: 0.08
Nodes (39): misc(), rgb565(), ACK_FORWARD_WINDOW, ACK_STALE_WINDOW, API_LOST_AFTER, base_heap(), begin_end_ack_burst_before_upload(), BEGIN_RESEND (+31 more)

### Community 81 - "about.rs"
Cohesion: 0.07
Nodes (37): draw(), HERO_GAP, hero_h(), HERO_PAD, Layout, layout(), licence_rows(), link() (+29 more)

### Community 82 - "backend.rs"
Cohesion: 0.07
Nodes (21): MidirBackend, MidirHandle, MidirOutput, OutputHandle, pick_output(), PortBackend, PortHandle, raw_and_alsa_names_still_pair() (+13 more)

### Community 83 - "community/scores.rs"
Cohesion: 0.06
Nodes (41): every_branch(), is_learn(), leaves_out_notes(), NotRanked, Disturbed, FreePlay, HandsChanged, LearnMode (+33 more)

### Community 84 - "Metre"
Cohesion: 0.06
Nodes (25): clicks_accent_and_six_eight(), clicks_between(), count_in_duration(), interval_secs(), Metre, .ALL, FourFour, SixEight (+17 more)

### Community 85 - "ChipTone"
Cohesion: 0.07
Nodes (51): part_tone(), icon_tile(), message(), the_ring_keeps_its_look_on_the_wide_page_and_its_number_clears_the_stroke(), ChipTone, Accent, Danger, Info (+43 more)

### Community 86 - "challenges.rs"
Cohesion: 0.09
Nodes (51): accuracy_at_full_needs_a_real_song(), apply(), band(), Challenge, ChallengeContext, ChallengeKind, AccuracyAtFull, EarnStars (+43 more)

### Community 87 - "studio.rs"
Cohesion: 0.04
Nodes (44): ALL, ALL_STYLES, CARD, CARD_GAP, CARD_LIGHT, CARD_PAD, CHIP, CONTROL (+36 more)

### Community 88 - "src/transcribe.rs"
Cohesion: 0.09
Nodes (36): JobCreated, JobState, Done, Failed, Queued, Running, SignedUpload, cancel() (+28 more)

### Community 89 - "recorder.rs"
Cohesion: 0.10
Nodes (35): build_run(), build_run_matches_presses(), DOUBLED_NOTE_SECS, drill_key(), DRILL_PREFIX, drill_runs_have_their_own_history(), expected_notes(), expected_notes_only_what_the_player_plays() (+27 more)

### Community 90 - "props"
Cohesion: 0.12
Nodes (49): list_body(), a_download_click_sends_the_download_and_downloaded_rows_have_no_button(), a_failed_profile_offers_retry_for_the_same_player(), a_follow_click_asks_to_follow_and_a_following_click_to_unfollow(), a_row_click_opens_that_profile_and_the_button_does_not(), a_tab_click_reports_the_tab_and_switching_sends_one_list_request(), account(), choosing_the_other_sort_asks_for_it() (+41 more)

### Community 91 - "DeviceSettings"
Cohesion: 0.07
Nodes (37): classify_lumi_case_insensitive(), default_settings_rules(), legacy_input_matches_normalised(), Capabilities, classify(), default_settings(), DeviceInfo, DeviceKind (+29 more)

### Community 92 - "PlyWaterfallRenderer"
Cohesion: 0.07
Nodes (14): MidiNote, NoteList, TrackChannelConfig, test_waterfall_renderer_creation(), test_waterfall_renderer_notes_empty(), a_focus_dims_by_note_else_the_channel_does(), DimNote, HandLookup (+6 more)

### Community 93 - "kit/toast.rs"
Cohesion: 0.07
Nodes (35): the_player_list_messages_fit_their_toast(), VIRTUAL_H, VIRTUAL_W, hit_rect(), at_most_four_visible(), CLOSE_INSET, CLOSE_SIZE, GAP (+27 more)

### Community 94 - "lesson_data.rs"
Cohesion: 0.11
Nodes (42): a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway(), a_drill_cannot_be_skipped(), a_drill_is_named_by_its_song_and_bars(), a_miss_repeats_the_step_and_counts_the_tries(), a_miss_within_ten_points_is_close(), a_passed_step_says_what_comes_next(), a_result_reports_stars_percent_and_a_new_best(), between_miss() (+34 more)

### Community 95 - "mic_calibration/view.rs"
Cohesion: 0.08
Nodes (42): centred(), a_result_buttons_retry_and_accept(), BEAT, BEAT_GAP, beat_gap(), beats(), BODY_W, button_row() (+34 more)

### Community 96 - "infer.rs"
Cohesion: 0.08
Nodes (24): TranscribedNote, Args, print_help(), decode_to_16k_mono(), decode_wav_bytes_to_16k(), load(), deframe(), enframe() (+16 more)

### Community 97 - "DeviceId"
Cohesion: 0.09
Nodes (23): id(), DeviceEvent, Connected, Disconnected, Midi, SysEx, DeviceId, computer_keyboard_has_no_settings_and_still_reaches_scene_and_synth() (+15 more)

### Community 98 - "OutputManager"
Cohesion: 0.08
Nodes (7): MidiBackend, Loading, OutputConnection, DummyOutput, Midi, Synth, OutputManager

### Community 99 - "detector.rs"
Cohesion: 0.10
Nodes (36): Active, CLARITY, CLARITY_LONG, db_to_amp(), DetectedNote, DetectorConfig, edges_a0_c8(), freq_to_midi() (+28 more)

### Community 100 - "Sonicthesia"
Cohesion: 0.08
Nodes (22): apply_deep_link(), canvas_frame(), clear_resume(), gain_on_leave(), record_resume(), Sonicthesia, mouse_position(), screen_height() (+14 more)

### Community 101 - "analysis.rs"
Cohesion: 0.11
Nodes (42): bars(), Count, counts_for_progress(), course(), drill_and_lesson_runs_do_not_feed_song_analysis(), lesson(), MAIN_TAG_SHARE, MAX_SECTION_BARS (+34 more)

### Community 102 - "learn/data.rs"
Cohesion: 0.10
Nodes (43): PracticePart, New, Review, WarmUp, CalendarDay, a_brand_new_player_gets_the_first_lesson(), a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state(), a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan() (+35 more)

### Community 103 - "client.rs"
Cohesion: 0.12
Nodes (12): Client, BadResponse, ClientResult, enc(), kind_path(), MAX_DOWNLOAD, multipart(), now() (+4 more)

### Community 104 - "ItemSummary"
Cohesion: 0.07
Nodes (34): ItemSummary, Sort, New, Popular, answer_for_the_other_tab_is_dropped(), item(), ListAction, Download (+26 more)

### Community 105 - "synth_backend.rs"
Cohesion: 0.10
Nodes (24): bank_without_drum_kit_makes_no_failed_selects(), default_font_without_drums_does_not_fail_either(), energy(), FluidSource, fluidsynth_adapter(), libmidi_to_oxisynth_event(), missing_default_and_chosen_does_not_panic(), SAMPLES_SIZE (+16 more)

### Community 106 - "NeothesiaEvent"
Cohesion: 0.06
Nodes (36): NeothesiaEvent, Back, FinishFirstRun, FreePlay, LeaveKids, LessonRungDone, MidiInput, ResumeFromSettings (+28 more)

### Community 107 - "PlyFreeplayScene"
Cohesion: 0.07
Nodes (27): Action, Close, CloseVolume, NextSound, PreviousSound, SetGain, ToggleVolume, DEFAULT_BANK (+19 more)

### Community 108 - "doc.rs"
Cohesion: 0.09
Nodes (34): Command, Add, Delete, Move, Quantize, SetHand, SetMarkers, SetMetre (+26 more)

### Community 109 - "course/data.rs"
Cohesion: 0.11
Nodes (38): a_chord_lesson_on_the_microphone_plays_anyway(), a_done_lesson_says_play_again_and_has_no_skip(), a_finished_course_has_no_current_lesson(), a_finished_unit_hands_over_to_the_next_unit(), a_fresh_course_starts_at_the_first_lesson(), a_pass_moves_the_current_lesson_and_counts_stars(), a_review_takes_three_minutes_and_a_two_step_strip(), a_skipped_lesson_opens_the_next_but_does_not_count_as_done() (+30 more)

### Community 110 - "Rect"
Cohesion: 0.13
Nodes (44): LearnView, banner(), browse_props(), browse_rect(), button_row(), card_chrome(), card_h(), card_metrics() (+36 more)

### Community 112 - "MidiTrack"
Cohesion: 0.09
Nodes (34): a_format_0_file_gets_one_track_per_channel(), a_one_channel_format_0_file_is_unchanged(), format_0(), MidiFile, only_channel_10_is_drums(), parse_time_signatures(), splitting_leaves_the_measures_as_they_were(), time_signatures_parsed() (+26 more)

### Community 113 - "form.rs"
Cohesion: 0.09
Nodes (39): a_non_dismissable_modal_still_claims_escape(), escape_dismisses_only_when_dismissable(), form_modal(), form_modal_body(), form_modal_rect(), FORM_PAD, FormModal, FormModalResponse (+31 more)

### Community 114 - "Identity"
Cohesion: 0.09
Nodes (14): canonical(), empty_body_signs_sha_of_empty(), Identity, recovery_code_round_trips(), signature_verifies_and_rejects_tampered_body(), SignedHeaders, verify_request(), per_key_request_rate_limited() (+6 more)

### Community 115 - "api.rs"
Cohesion: 0.08
Nodes (24): Board, BoardEntry, CreateAccount, PlayerStats, Report, ReportReason, Broken, Copyright (+16 more)

### Community 116 - "Config"
Cohesion: 0.08
Nodes (20): Config, env_secret(), Limits, PackConfig, PaddleEnv, Live, Sandbox, parses_packs_and_never_prints_secrets() (+12 more)

### Community 117 - "Hand"
Cohesion: 0.08
Nodes (33): Hand, Left, Right, HandMap, key(), NoteKey, a_note_fills_three_columns_and_the_rows_it_spans(), build() (+25 more)

### Community 118 - "LessonProgress"
Cohesion: 0.12
Nodes (31): course(), is_unlocked(), lesson(), LessonProgress, migration_from_v3_adds_table_and_drops_unused_ones(), progress_db_roundtrip(), record_run_schedules_reviews(), skipping_marks_the_lesson_and_keeps_its_record() (+23 more)

### Community 119 - "home/data.rs"
Cohesion: 0.12
Nodes (36): ResumeRecord, a_resume_record_for_a_deleted_song_is_ignored(), at(), build_recent(), build_today(), build_week(), first_visit(), full_history_continues_the_resume_song() (+28 more)

### Community 120 - "ButtonProps"
Cohesion: 0.09
Nodes (40): action_props(), action_w(), follow_props(), hero_button_rect(), row_follow_props(), props(), props_of(), props() (+32 more)

### Community 121 - "LibraryQuery"
Cohesion: 0.11
Nodes (41): Catalog, Level, .ALL, L0, L1, L2, L3, source_labels() (+33 more)

### Community 122 - "path"
Cohesion: 0.07
Nodes (25): course_id_rules(), course_ids(), course_server_id(), local_course_prefix(), song_id(), song_id_is_hex_sha256(), validate_course_id(), DAY (+17 more)

### Community 123 - "progress/store.rs"
Cohesion: 0.11
Nodes (36): database_with_xp(), add_xp_event(), clear_resume(), clear_resume_for(), clearing_for_a_song_keeps_the_record_of_another_song(), count_xp_events(), DayRow, decode_kind() (+28 more)

### Community 124 - "shell_layout"
Cohesion: 0.16
Nodes (40): a_drag_ends_when_the_window_loses_focus(), a_long_title_and_no_composer_still_draw(), a_track_that_does_not_fit_is_reached_by_scrolling(), an_empty_board_and_many_tracks_draw(), bar_x(), click(), clicking_a_hand_segment_sets_the_hands(), clicking_a_mode_card_changes_the_plan() (+32 more)

### Community 125 - "capture.rs"
Cohesion: 0.08
Nodes (15): AudioTap, cpal_capture_fails_gracefully_without_device(), CpalCapture, mic_tap_never_blocks(), MicStatus, Off, Running, Starting (+7 more)

### Community 126 - "timeline.rs"
Cohesion: 0.10
Nodes (29): LoopHandle, End, Start, a_press_on_the_loop_handle_beside_the_track_counts(), Drag, Handle, Seek, enabled() (+21 more)

### Community 127 - "community/data.rs"
Cohesion: 0.10
Nodes (38): BestSong, best(), days(), difficulty_is_clamped_to_one_to_five(), download_labels_use_thousands_separators_and_singular(), downloads_label(), feed_lines_and_meta(), feed_rows() (+30 more)

### Community 128 - "EffectsManager"
Cohesion: 0.08
Nodes (4): EffectsManager, ScreenFlash, ScreenShake, TimingFeedback

### Community 129 - "Lesson"
Cohesion: 0.08
Nodes (25): AGAIN_SECS, EAR, HELP_SECS, LEAD_SECS, Lesson, Mark, Alone, Helped (+17 more)

### Community 130 - "flatpak-cargo-generator.py"
Cohesion: 0.12
Nodes (16): canonical_url(), fetch_git_repo(), generate_sources(), get_cargo_toml_packages(), get_dep_packages(), get_git_package_sources(), get_git_repo_packages(), get_git_repo_sources() (+8 more)

### Community 131 - "create/data.rs"
Cohesion: 0.09
Nodes (33): REFUNDED, a_declined_nickname_needs_an_account(), a_ready_card_knows_the_cost_and_the_balance(), credits(), day(), edited_label(), edited_label_boundaries(), editor_overline() (+25 more)

### Community 132 - "CommunityScene"
Cohesion: 0.10
Nodes (16): ClientError, Api, Unreachable, error_line(), a_failed_feed_or_following_load_is_a_toast_and_leaves_the_page_alone(), a_failed_list_shows_its_own_card_as_unknown_and_nothing_else(), a_failed_request_goes_to_the_profile_that_was_loading_else_the_tab(), a_list_that_holds_data_keeps_it_when_a_refresh_fails() (+8 more)

### Community 133 - ".default"
Cohesion: 0.11
Nodes (37): action_rects(), CardParts, danger_banner(), dialog_props(), DialogAction, Cancel, None, Submit (+29 more)

### Community 134 - "text_input.rs"
Cohesion: 0.10
Nodes (28): CommunityUi, blur(), claim_keys(), is_focused(), note_text_active(), a_screen_can_tell_that_a_text_field_has_the_keyboard(), BLINK_S, caret_on() (+20 more)

### Community 135 - "src/community/mod.rs"
Cohesion: 0.10
Nodes (25): Account, ServerInfo, account_by_key(), account_by_nickname(), ACCOUNT_COLS, account_row(), AccountRow, init() (+17 more)

### Community 136 - "ladder.rs"
Cohesion: 0.12
Nodes (24): FAILS_BEFORE_OFFER, hand_sets(), Ladder, ladder_both_hands_sequence(), ladder_fail_repeats_and_offers_after_three(), ladder_learn_mode_offer_and_restart_skips_passed_hands(), ladder_one_hand_offer_inserts_hand_rungs(), ladder_slow_down_floor_40() (+16 more)

### Community 137 - "draw_circle"
Cohesion: 0.12
Nodes (35): draw_circle(), legend(), legend_layout(), take_card(), device_row(), plan_row(), list_row(), info() (+27 more)

### Community 138 - "mic_filter.rs"
Cohesion: 0.12
Nodes (29): all_notes_off_and_clear_release_guard(), cc(), clear_output(), DETECTOR_DELAY_SECS, guard_drops_game_sounded_note(), guard_expires_after_tail(), guard_ignores_other_notes(), guard_tail_includes_latency_and_detector_delay() (+21 more)

### Community 139 - "popovers.rs"
Cohesion: 0.08
Nodes (35): GAIN_MAX, Modal, None, Pause, Settings, Volume, CHOICE_GAP, CHOICES (+27 more)

### Community 140 - "Request"
Cohesion: 0.06
Nodes (31): nickname_rules(), validate_nickname(), Request, Board, CancelJob, Checkout, CreateAccount, Credits (+23 more)

### Community 141 - "with"
Cohesion: 0.06
Nodes (37): name, runs-on, steps, concurrency, cancel-in-progress, group, GRAPHIFY_BACKEND, GRAPHIFY_QUERY_LOG_DISABLE (+29 more)

### Community 142 - "waterfall/mod.rs"
Cohesion: 0.09
Nodes (17): a_name_takes_a_tag_when_the_bar_cannot_hold_it(), DIMMED_OPACITY, HOLLOW_BORDER, LABEL_BOTTOM, label_needs_tag(), NAME_CLEAR, NOTE_GAP, NOTE_RADIUS (+9 more)

### Community 143 - "database.rs"
Cohesion: 0.15
Nodes (32): add_full(), add_song(), composer_and_cover_round_trip(), create_test_repo(), CURRENT_SCHEMA_VERSION, each_new_sort_orders_a_four_song_fixture(), find_song_id_by_path_matches_upserted_song(), fresh_database_is_v11_with_new_columns() (+24 more)

### Community 144 - "Result"
Cohesion: 0.11
Nodes (6): DatabaseConnection, open_connection(), Result, song_from_row(), SongRepository, Row

### Community 145 - "events.rs"
Cohesion: 0.09
Nodes (24): disturbed_runs_are_not_timed(), run_timed(), ACTIVE_WINDOW_SECS, ActivityTracker, Feature, Freeplay, ImportedBank, Lumi (+16 more)

### Community 146 - "ApiErrorCode"
Cohesion: 0.07
Nodes (30): ApiError, ApiErrorCode, AlreadyShared, BadSignature, Banned, Busy, ClockSkew, InsufficientCredits (+22 more)

### Community 147 - "NoteStyle"
Cohesion: 0.10
Nodes (25): DARK, colours_by_hand(), colours_of_the_piano_theme(), colours_per_note(), DARK_INK_ABOVE, hand_or_split(), ink_on(), ink_reads_on_both_ramps() (+17 more)

### Community 148 - "output_manager/mod.rs"
Cohesion: 0.10
Nodes (24): a_sync_keeps_the_bundled_bank_failure(), BankStatus, Active, Fallback, Idle, NoBank, Notice, NoticeKind (+16 more)

### Community 149 - "advice.rs"
Cohesion: 0.12
Nodes (19): Advice, learn_runs_do_not_hide_older_timed_ones(), PANEL_SECTIONS, PANEL_TECHNIQUES, player_weak_tags(), SECTION_RUNS_LOADED, sections_of(), song_advice() (+11 more)

### Community 150 - "steps"
Cohesion: 0.06
Nodes (34): runs-on, steps, concurrency, cancel-in-progress, group, environment, needs, runs-on (+26 more)

### Community 151 - "SynthConfig"
Cohesion: 0.12
Nodes (11): default_audio_gain(), default_keyboard_gain(), default_playback_gain(), default_pressure_sensitivity(), default_velocity_max(), default_velocity_min(), SynthConfig, V1 (+3 more)

### Community 152 - "ComputerKeyboardLayout"
Cohesion: 0.08
Nodes (23): ComputerKeyboardChoice, .ALL, Manual, Match, ComputerKeyboardLayout, .ALL, Azerty, Qwerty (+15 more)

### Community 153 - "library/mod.rs"
Cohesion: 0.08
Nodes (20): Debounce, debounce_fires_once_after_150ms_of_quiet(), a_click_keeps_its_song_when_the_list_reorders(), a_running_scan_with_no_report_shows_the_scanning_state(), entry(), open_event(), opening_a_missing_file_gives_no_event(), PlySongLibraryScene (+12 more)

### Community 154 - "song_details/progress.rs"
Cohesion: 0.13
Nodes (32): coach_text(), coach_text_examples(), main_trouble(), RunPoint, tag_phrase(), WeakSection, why_text(), weak() (+24 more)

### Community 155 - "resources.rs"
Cohesion: 0.12
Nodes (26): settings_present(), settings_present_counts_new_or_legacy_file(), ACTIVE_PROFILE_DIR, bundled_resource_path(), choose_settings_path(), choose_user_dir(), default_profile_can_keep_a_legacy_settings_path_while_new_profiles_are_isolated(), default_sf2() (+18 more)

### Community 156 - "content_rect"
Cohesion: 0.12
Nodes (24): MAX_TEXT, virtual_size(), FormAction, Cancel, None, Replace, Save, SaveAsNew (+16 more)

### Community 157 - "sound/loader.rs"
Cohesion: 0.14
Nodes (21): bank_zero_only_sf3_loads(), BankLoader, CORRUPT_BANK, corrupt_sample_data_is_an_error_not_a_panic(), dead_worker_reports_an_error_and_restarts(), Done, load_bank_checked(), LoadedBank (+13 more)

### Community 158 - "containers.rs"
Cohesion: 0.08
Nodes (31): AVATAR_D, AVATAR_GAP, AVATAR_PAD, BAR_H, BAR_INSET, BAR_W, clipped_out_rail_item_shows_no_tooltip(), Drag (+23 more)

### Community 159 - "tests/transcriptions.rs"
Cohesion: 0.26
Nodes (24): app(), audio_files(), bal(), cancel_queued_refunds(), cost_computed_server_side(), expired_results_are_deleted(), failed_job_refunds_and_deletes_audio(), FakeTranscriber (+16 more)

### Community 160 - "ItemKind"
Cohesion: 0.13
Nodes (27): ItemKind, Course, Song, account_key(), credits(), credits_grant(), kind_str(), open_db() (+19 more)

### Community 161 - "community-server/src/credits.rs"
Cohesion: 0.11
Nodes (22): add_entry(), ADMIN, apply_adjustment(), balance(), CHARGEBACK, checkout_of(), credit_purchase(), FREE (+14 more)

### Community 162 - "SimDevice"
Cohesion: 0.11
Nodes (19): checksum(), PROGRAM, apply_data_change(), parse_host(), payload_of(), Rx, Begin, Challenge (+11 more)

### Community 163 - "LumiSession"
Cohesion: 0.12
Nodes (12): LumiSession, Packet, SessionState, Challenging, Ended, Failed, Handshaking, Idle (+4 more)

### Community 164 - "query.rs"
Cohesion: 0.11
Nodes (22): catalog_without_dirs_puts_everything_in_my_folders(), filter_source(), slot(), a_pending_source_is_read_once(), a_symlinked_config_dir_still_matches_canonical_song_paths(), apply_source(), counts_and_apply_source(), dirs() (+14 more)

### Community 165 - ".new"
Cohesion: 0.15
Nodes (15): Align, Center, End, align_end(), Start, close(), columns_follow_weights(), contains_includes_edges_excludes_outside() (+7 more)

### Community 166 - "achievements.rs"
Cohesion: 0.11
Nodes (23): AchGroup, .ALL, Explorer, Growth, Habit, Learning, Skill, AchievementDef (+15 more)

### Community 167 - "PlayersState"
Cohesion: 0.11
Nodes (19): FeedItem, PlayerProfile, PlayerSummary, a_failed_load_keeps_the_page_open_with_the_message(), a_profile_answer_is_used_only_while_it_is_the_one_loading(), player(), players_follow_toggle_updates_row(), PlayersAction (+11 more)

### Community 168 - "pathbuf"
Cohesion: 0.08
Nodes (25): Admin, Ban, Credits, CreditsGrant, Hide, Reports, Scores, ScoresRemove (+17 more)

### Community 169 - "OutputDescriptor"
Cohesion: 0.08
Nodes (8): ActiveNote, MidiOutputConnection, MidiOutputConnectionInner, MidiPortInfo, OutputDescriptor, DummyOutput, MidiOut, Synth

### Community 170 - "factory.rs"
Cohesion: 0.10
Nodes (28): frame(), BRIGHTNESS, brightness(), cmd(), colour_mode(), COLOUR_MODE, ColourMode, Night (+20 more)

### Community 171 - "SortPreference"
Cohesion: 0.08
Nodes (16): test_configs_never_write(), FilterState, SongLibraryConfig, V1, SongLibraryConfigV1, SortPreference, DifficultyAsc, DifficultyDesc (+8 more)

### Community 172 - "draw_line"
Cohesion: 0.15
Nodes (29): draw_line(), BetweenPlan, centre(), draw(), draw_between(), draw_drill(), draw_foot(), draw_instruction() (+21 more)

### Community 173 - "LibrarySort"
Cohesion: 0.08
Nodes (25): Column, .ALL, Best, Difficulty, LastPlayed, Length, Plays, Title (+17 more)

### Community 174 - "mic_calibration/data.rs"
Cohesion: 0.10
Nodes (25): a_click_note_ends_after_its_length(), Action, Accept, Cancel, OpenMidiSettings, Retry, Start, actions() (+17 more)

### Community 175 - "lights.rs"
Cohesion: 0.16
Nodes (27): clamp_speed(), notes_to_real_time(), song_time_scales_to_real_time(), a_key_at_rest_shows_its_colour_softly_under_every_other_state(), BASE_NOTE, brightness_scales(), dim_then_full_then_off(), every_midi_note_has_its_own_light_or_none() (+19 more)

### Community 176 - "scene/course/mod.rs"
Cohesion: 0.13
Nodes (21): ShareTarget, Course, Song, a_locked_lesson_cannot_be_selected_or_started(), act(), Action, Event, None (+13 more)

### Community 177 - "folders.rs"
Cohesion: 0.14
Nodes (26): FolderRowView, scan_caption(), scan_fraction(), songs_title(), the_scan_texts_count_songs_and_files(), add_button(), BAR_H, built_in_row() (+18 more)

### Community 178 - "Route"
Cohesion: 0.07
Nodes (22): sidebar_click_is_reselect(), Route, Community, Courses, Create, FreePlay, Home, Library (+14 more)

### Community 179 - "SceneLayout"
Cohesion: 0.09
Nodes (19): SceneLayout, FullFlex, Letterbox, Shell, Stage, ease_out_cubic(), back_slides_in_from_the_left(), Direction (+11 more)

### Community 180 - "playing/snapshots.rs"
Cohesion: 0.10
Nodes (24): lesson_play(), over_the_song(), PHRASE_BEATS, phrase_song(), PHRASES, pose(), render_shot(), scene_for() (+16 more)

### Community 181 - "scanner.rs"
Cohesion: 0.18
Nodes (17): a_cancelled_scan_keeps_indexed_songs_and_removes_none_it_did_not_reach(), all_songs(), CancelAtFirst, corrupt_midi_is_skipped(), index_adds_midi_files(), missing_dir_is_ignored(), ProgressCallback, recordings_are_titled_from_the_folder_captured_for_the_scan() (+9 more)

### Community 182 - "Key"
Cohesion: 0.09
Nodes (11): Box2D, Point, Rect, Size, Key, KeyKind, Neutral, Sharp (+3 more)

### Community 183 - "track.rs"
Cohesion: 0.15
Nodes (9): pulse_to_duration(), TempoEvent, TempoTrack, build(), EventsBuilder, MidiEvent, NoteInfo, ProgramEvent (+1 more)

### Community 184 - "drawn_at_scale"
Cohesion: 0.23
Nodes (25): course_text_stays_inside_its_boxes_at_every_text_size(), the_page_text_stays_inside_its_cards_at_every_text_size(), first_run_text_stays_clear_at_every_text_size(), texts_stay_inside_their_panels_at_every_text_scale(), beat_labels_keep_apart_and_no_text_is_cut_at_any_text_size(), pause_card_text_stays_inside_its_card_at_every_text_scale(), the_wait_chip_names_the_notes_inside_its_pill(), hud_text_stays_inside_its_panels_at_every_text_scale() (+17 more)

### Community 185 - "key_test.rs"
Cohesion: 0.13
Nodes (22): black_keys_are_darker_than_white_keys_in_every_theme(), black_keys_are_detected_and_sit_between_whites(), black_x_fraction(), c3_is_key_zero_and_c4_is_white_key_seven(), FIRST_NOTE, is_black(), key_fills(), KEY_GAP (+14 more)

### Community 186 - "gen.py"
Cohesion: 0.09
Nodes (5): chunk(), list_chunk(), download(), main(), sha256_of()

### Community 187 - "tests/credits.rs"
Cohesion: 0.27
Nodes (23): adjustment(), adjustment_total(), admin_grant(), bal(), chargeback_can_go_negative(), checkout_returns_url_with_custom_data(), free_minutes_granted_once(), hook() (+15 more)

### Community 188 - "src/bars.rs"
Cohesion: 0.15
Nodes (13): BarMap, bars_3_4(), bars_default_4_4_120(), bars_tempo_change(), bars_tempo_change_mid_bar(), bpm_follows_tempo_changes(), DEFAULT_TEMPO, eighth_grid() (+5 more)

### Community 189 - "song_library/mod.rs"
Cohesion: 0.08
Nodes (18): Point, Rect, Size, user_courses_dir(), DatabaseError, InitializationFailed, PathNotSet, SongNotFound (+10 more)

### Community 190 - "router.rs"
Cohesion: 0.18
Nodes (18): ChannelRouter, DRUM_CHANNEL, FontPick, Chosen, Default, HasPreset, ProgramTarget, resolve_preset() (+10 more)

### Community 191 - "courses/mod.rs"
Cohesion: 0.18
Nodes (18): hit_window_song_secs(), chord_warning(), chord_warning_only_mic_only(), focus(), HandFocus, hit_window_constant_in_real_time(), HIT_WINDOW_SECS, keys_outside_the_keyboard_are_not_expected() (+10 more)

### Community 192 - "PlyScene"
Cohesion: 0.10
Nodes (5): KitGalleryScene, next_theme(), theme_cycles_dark_light_high_contrast(), LearnScene, PlyScene

### Community 193 - "take.rs"
Cohesion: 0.22
Nodes (15): early_notes_clamp_to_zero_and_zero_velocity_is_off(), empty_and_short_takes_rejected(), held_notes_end_at_stop(), limit_is_twenty_minutes(), MAX_TAKE, mic_offset_shifts_earlier(), off(), on() (+7 more)

### Community 194 - "KeyboardRange"
Cohesion: 0.11
Nodes (7): KEY_AIS, KEY_CIS, KEY_DIS, KEY_FIS, KEY_GIS, KeyboardRange, KeyId

### Community 195 - "SessionConfig"
Cohesion: 0.12
Nodes (13): DifficultyLevel, Easy, Hard, Medium, learn_mode_enables_wait(), play_mode_forces_full_speed(), PlaybackSettings, PlayMode (+5 more)

### Community 196 - "super"
Cohesion: 0.17
Nodes (18): bars(), BLACK_KEYS, empty_input(), FAST_GAP_S, Flags, GRID_TOL_S, hands_together_matches_pairwise_definition(), has() (+10 more)

### Community 197 - "mic_calibration.rs"
Cohesion: 0.12
Nodes (23): BPM, calibration_without_notes_reports_no_notes(), CLICK_COUNT, CLICK_INTERVAL, clicks(), IGNORED_CLICKS, is_calibration_onset(), latency_from_onsets() (+15 more)

### Community 198 - "Key"
Cohesion: 0.18
Nodes (12): back(), back_returns_previous_pages_then_nothing(), back_skips_entries_for_the_current_page(), History, history_is_bounded(), History<P>, P, Page (+4 more)

### Community 199 - "draw"
Cohesion: 0.14
Nodes (24): ListBody, Empty, Loading, Offline, Rows, Unavailable, Tab, Courses (+16 more)

### Community 200 - "grid"
Cohesion: 0.12
Nodes (19): a_never_played_song_is_new_and_has_no_score(), card_data(), card_difficulty_length_and_score(), card_shows_composer_else_folder(), CardData, difficulty_tone(), entry(), format_length() (+11 more)

### Community 201 - "DeviceManager<B>"
Cohesion: 0.13
Nodes (4): DeviceManager<B>, FakeCapture, AudioCapture, AudioSink

### Community 202 - "src/create/transcribe.rs"
Cohesion: 0.14
Nodes (23): audio_to_upload(), audio_to_upload_resamples_and_limits(), cost_minutes(), cost_minutes_rounds_up_min_1(), disabled_reason(), IMPORT_BPM, max_samples(), MAX_SECS (+15 more)

### Community 203 - ".new"
Cohesion: 0.16
Nodes (18): MidiFileParser, MidiParser, ParseError, InvalidMidi, IoError, MidiError, a_one_hand_run_updates_stats_but_saves_no_high_score(), a_run_with_a_hand_switch_is_a_play_and_never_a_best() (+10 more)

### Community 204 - "github.rs"
Cohesion: 0.18
Nodes (20): branch_names_become_one_path_segment(), branch_sha(), encode_segment(), fields(), gh(), is_sha(), latest_build(), open_prs() (+12 more)

### Community 205 - "profile/mod.rs"
Cohesion: 0.13
Nodes (9): clock_now(), a_deleted_song_or_file_opens_nothing(), a_run_opens_song_details_for_its_song(), community_enabled(), open_run_event(), ProfileScene, repo_with_song(), RUNS_LOADED (+1 more)

### Community 206 - "midi-io/src/lib.rs"
Cohesion: 0.13
Nodes (7): InitError, MidiOutputConnection, MidiOutputManager, MidiOutputPort, SendError, InvalidData, Other

### Community 207 - "steps"
Cohesion: 0.13
Nodes (22): env, runs-on, steps, runs-on, steps, runs-on, steps, GITHUB_TOKEN (+14 more)

### Community 208 - "background_scan.rs"
Cohesion: 0.13
Nodes (10): background_scan_reports_count(), BackgroundScan, dropping_a_scan_cancels_it(), EMIT_EVERY, EMIT_EVERY_FILES, progress_throttle(), Shared, should_emit() (+2 more)

### Community 209 - "progress/streak.rs"
Cohesion: 0.16
Nodes (20): advance(), away_10_days_resets_once_no_panic(), clock_backwards_no_change(), consecutive_days_grow(), day_counts_rules(), days(), freeze_day_does_not_advance_counter(), longest_kept_after_reset() (+12 more)

### Community 210 - "build.yml"
Cohesion: 0.11
Nodes (21): runs-on, steps, runs-on, steps, concurrency, cancel-in-progress, group, jobs (+13 more)

### Community 211 - "TrackRole"
Cohesion: 0.16
Nodes (22): TrackRole, Auto, Both, Left, Right, TrackRow, every_instrument_name_fits_its_track_row(), HandChange (+14 more)

### Community 213 - "TimingQuality"
Cohesion: 0.10
Nodes (10): Feedback, feedback_drops_expired_labels(), feedback_keeps_at_most_eight_labels(), Label, streak_pulse_restarts_only_when_the_streak_grows(), TimingQuality, Good, Miss (+2 more)

### Community 214 - "try-pr/src/main.rs"
Cohesion: 0.18
Nodes (16): Args, bad_flag_and_two_targets_are_refused(), flags_and_target_in_any_order(), number_is_a_pr_and_anything_else_a_branch(), parse(), parse_strs(), parse_target(), Target (+8 more)

### Community 215 - "tests/follows.rs"
Cohesion: 0.18
Nodes (13): admin_scores_remove(), cannot_follow_self(), deleted_account_drops_follows(), feed_only_followed_recent_newest_first(), follow(), follow_limit_500(), follow_unfollow_and_list(), get() (+5 more)

### Community 216 - "first_run/mod.rs"
Cohesion: 0.17
Nodes (9): escape_closes_the_output_menu_before_going_back(), fixture_folders(), fixture_outputs(), OUTPUT_REFRESH, rows(), run(), run_with(), text_scale_shots() (+1 more)

### Community 217 - "run_summary.rs"
Cohesion: 0.18
Nodes (16): NoteOutcome, Hit, Miss, NoteRecord, OKAY_WINDOW_MS, mmss(), no_hits_means_no_offset(), note() (+8 more)

### Community 218 - "TranscribeState"
Cohesion: 0.15
Nodes (12): failure_text(), job_answer_is_taken_whatever_the_page_shows(), transcribe_state_transitions(), TranscribeState, Done, Idle, Preparing, Queued (+4 more)

### Community 219 - "xp.rs"
Cohesion: 0.24
Nodes (20): counts_as_play(), exempt_keys_full_xp(), first_run_bonus_25(), grind_factor(), grind_floor_never_zero(), input(), is_exempt_key(), lesson_xp() (+12 more)

### Community 220 - "learn/mod.rs"
Cohesion: 0.17
Nodes (17): TodayState, Done, FirstLesson, Plan, a_session_starts_its_first_step_and_queues_the_rest(), is_start(), key(), load() (+9 more)

### Community 222 - "sound/engine.rs"
Cohesion: 0.15
Nodes (20): ARPEGGIO, CHORD_SECS, preview_schedule(), preview_schedule_notes(), preview_target(), preview_target_decision(), PREVIEW_VEL, PreviewEvent (+12 more)

### Community 223 - "frame_stats.rs"
Cohesion: 0.17
Nodes (13): Frame, frame(), FrameStats, interval_parsing(), log_interval_from_env(), ms(), parse_interval(), Summary (+5 more)

### Community 224 - "Step"
Cohesion: 0.12
Nodes (12): FirstRun, next_and_back_stop_at_the_ends(), Outcome, Finished, skip_all_finishes_from_any_step(), Step, .ALL, Done (+4 more)

### Community 225 - "kids/snapshots.rs"
Cohesion: 0.17
Nodes (16): CHARACTERS, lesson(), marks(), NOW, render_shot(), Shot, shot(), shots() (+8 more)

### Community 226 - "CourseCardView"
Cohesion: 0.14
Nodes (20): CourseCardView, CourseTag, BuiltIn, Community, Yours, card(), cards(), copy_follows_the_mockups() (+12 more)

### Community 227 - "routes/players.rs"
Cohesion: 0.20
Nodes (13): VISIBLE, BEST_SONGS, count(), escape_like(), feed(), FEED_DAYS, FEED_ITEMS, is_followed() (+5 more)

### Community 228 - "tests/scores.rs"
Cohesion: 0.33
Nodes (15): ScoreSubmit, ack(), banned_player_hidden_and_refused(), board(), board_top_ten_and_me_outside_top(), deleted_account_scores_hidden(), follow(), following_scope_needs_signature_and_limits_to_followed() (+7 more)

### Community 229 - "TouchV1"
Cohesion: 0.12
Nodes (15): default_a4_hz(), RoomV1, Dry, Hall, SmallRoom, SoundConfigV1, tone_key(), ToneV1 (+7 more)

### Community 230 - "hud_layout"
Cohesion: 0.23
Nodes (10): controls(), hud_layout(), hud_layout_grows_with_text_scale(), hud_layout_holds_at_every_text_scale_and_width(), hud_layout_holds_at_every_width(), layout_controls_are_big_enough_and_inside(), layout_controls_do_not_overlap(), Rect (+2 more)

### Community 231 - "octave.rs"
Cohesion: 0.22
Nodes (11): ANNOUNCE_DELAY, MIN_GAP, n(), OctavePlanner, planner_clamps_to_limits(), planner_keeps_current_on_tie(), planner_no_oscillation_2s(), planner_picks_majority_octave() (+3 more)

### Community 232 - "course/loader.rs"
Cohesion: 0.20
Nodes (13): bundled_candidates_cover_all_platforms(), bundled_course_is_valid(), bundled_courses_candidates(), bundled_courses_dir(), defaults_apply(), dir_with(), duplicate_ids_invalid(), lesson_id_duplicated_across_courses_is_rejected() (+5 more)

### Community 233 - "SortPreference"
Cohesion: 0.11
Nodes (17): to_db_maps_fields_and_trims_search(), SortPreference, BestScoreDesc, CreatedDesc, DifficultyAsc, DifficultyDesc, DurationAsc, GenreAsc (+9 more)

### Community 234 - "wav.rs"
Cohesion: 0.21
Nodes (14): decode_16k_mono(), duration_secs(), encode_16k_mono(), peak_dbfs(), peak_dbfs_silence(), SAMPLE_RATE, tone(), wav_duration_from_data_not_header_claims() (+6 more)

### Community 235 - "models.rs"
Cohesion: 0.16
Nodes (14): Played, Any, NotYet, Played, RecentRun, relative_time(), relative_times(), run() (+6 more)

### Community 237 - "CalStep"
Cohesion: 0.15
Nodes (16): now_secs(), page_sounds_are_registered_with_the_mic_guard(), a_finished_calibration_is_its_result(), a_result_offers_accept_only_when_calibrated(), a_running_calibration_follows_its_phase(), an_opening_microphone_shows_starting_until_it_runs(), an_unavailable_microphone_shows_its_reason(), cal_step() (+8 more)

### Community 238 - "toasts.rs"
Cohesion: 0.20
Nodes (11): celebration_deferred_during_song(), CelebrationGate, challenge(), challenge_title(), Toast, toast_queue_fifo_3s(), TOAST_SECS, toast_text() (+3 more)

### Community 239 - "Version"
Cohesion: 0.25
Nodes (4): download(), reset_removes_only_the_data_and_settings(), stamp_needs_the_executable_and_the_same_version(), Version

### Community 241 - "hand_roles.rs"
Cohesion: 0.21
Nodes (8): hand_map(), letter(), parse(), roles_for_another_number_of_tracks_fall_back_to_detection(), saved_roles_come_back_when_the_song_is_loaded_again(), SCHEMA, song(), SqliteSongRepository

### Community 242 - "drill.rs"
Cohesion: 0.24
Nodes (10): drill_lesson(), drill_lesson_bar_range_and_hand(), drill_lesson_takes_the_time_signature_of_its_first_bar(), lesson_song(), n(), render_bpm_120_halves_times(), render_roundtrip(), sample() (+2 more)

### Community 243 - ".push"
Cohesion: 0.26
Nodes (9): DataChange, FewWithLast, FewWithValue, ManyWithValue, Sequence, SkipFew, SkipMany, encode_limited() (+1 more)

### Community 244 - "specimen.rs"
Cohesion: 0.28
Nodes (14): HIGH_CONTRAST, Palette, BOX_W, card(), draw_fit_card(), draw_notes_card(), draw_palette_card(), draw_specimen() (+6 more)

### Community 245 - "Op"
Cohesion: 0.12
Nodes (16): Op, Account, Download, Feed, Following, Info, List, Players (+8 more)

### Community 246 - "CardModel"
Cohesion: 0.15
Nodes (15): CardModel, Between, Drill, Instruction, Offers, Result, every_card_has_a_headline(), Action (+7 more)

### Community 247 - "Screen"
Cohesion: 0.13
Nodes (14): Screen, Asleep, Free, Home, Lesson, Path, Shelf, Wake (+6 more)

### Community 248 - "SongDetailsData"
Cohesion: 0.20
Nodes (12): BoardMode, Local, Ranked, SignedOut, ResumeInfo, ScoreLine, SongDetailsData, orchestra() (+4 more)

### Community 249 - "fallback.rs"
Cohesion: 0.34
Nodes (14): a_missing_selection_falls_back_to_the_bundled_bank(), failed_banks_are_skipped(), no_bank_anywhere_is_nothing(), no_selection_plays_the_bundled_bank(), only(), p(), Plan, plan() (+6 more)

### Community 250 - "server_url"
Cohesion: 0.21
Nodes (10): built_in_used_without_flag(), is_local(), LOCAL_FLAG, local_flag_wins_over_built_in(), LOCAL_URL, no_server_without_flag_or_built_in(), resolve(), server_url() (+2 more)

### Community 251 - "today_card"
Cohesion: 0.20
Nodes (14): RowState, Current, Done, Todo, TodayCard, TodayRow, a_two_line_hero_title_keeps_the_current_step_and_every_step_that_fits(), card_head_used() (+6 more)

### Community 252 - "scripts"
Cohesion: 0.17
Nodes (7): devDependencies, vitepress@^1.6.3, scripts, build, dev, preview, vitepress

### Community 253 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 254 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 255 - "steps"
Cohesion: 0.15
Nodes (12): description, name, runs, steps, using, name, run, shell (+4 more)

### Community 256 - "text_scale"
Cohesion: 0.17
Nodes (11): default_text_scale_leaves_specs_unchanged(), Family, Inter, Sora, text_scale(), text_scale_130_scales_size_and_line_height(), text_scale_is_restored_after_a_panic(), text_scale_override_does_not_leak() (+3 more)

### Community 257 - "Calibration"
Cohesion: 0.29
Nodes (7): Calibration, calibration_phases_progress(), Phase, Clicks, Done, Silence, run()

### Community 258 - "song.rs"
Cohesion: 0.21
Nodes (11): ChannelConfig, ChannelMode, Alone, Assist, Listen, PlayMode, Learn, Play (+3 more)

### Community 259 - "tone.rs"
Cohesion: 0.26
Nodes (12): apply_touch(), reverb_dry_silent(), reverb_for(), reverb_small_matches_previous(), touch_fixed_90_and_zero_stays_zero(), touch_identity_normal(), touch_order_soft_normal_hard(), trim_gain() (+4 more)

### Community 260 - "GalleryPage"
Cohesion: 0.17
Nodes (10): GalleryPage, .ALL, Controls, Display, Media, Overlays, Settings, Stage (+2 more)

### Community 262 - "Rgba"
Cohesion: 0.18
Nodes (9): old_names_alias_studio_dark(), rgb(), h(), HAND_LEFT_SHADES, HAND_RIGHT_SHADES, linear(), luminance(), NOTE_PALETTE (+1 more)

### Community 263 - "scene/settings/mod.rs"
Cohesion: 0.26
Nodes (10): BankLabel, other_choices_are_not_profile_actions(), profile_action(), ProfileAction, Changed, Failed, Request, profiles_are_created_renamed_and_removed_without_switching() (+2 more)

### Community 264 - "BuildState"
Cohesion: 0.21
Nodes (11): build_state(), build_state_looks_at_this_commit_from_this_repo(), BuildState, Failed, None, Ready, Running, parse_runs() (+3 more)

### Community 265 - "src/local.rs"
Cohesion: 0.20
Nodes (4): dir_name(), EXE, folder_names_are_safe(), git()

### Community 267 - "Offer"
Cohesion: 0.18
Nodes (11): Offer, KeepTrying, LearnMode, OneHand, SlowDown, Glyph, Again, LearnMode (+3 more)

### Community 268 - "neothesia"
Cohesion: 0.35
Nodes (11): community-proto, community-server, course-model, devices, lumi, midi-file, midi-io, neothesia (+3 more)

### Community 270 - "Leave"
Cohesion: 0.22
Nodes (7): back_names_the_page_the_lesson_was_started_from(), Leave, Back, Course, Home, Learn, Song

### Community 271 - "play.rs"
Cohesion: 0.43
Nodes (4): build_schedule(), connect_midi_out(), main(), pulse_to_duration()

### Community 272 - "NoteNaming"
Cohesion: 0.25
Nodes (6): NoteNaming, English, German, Solfege, NAMINGS, NAMINGS

### Community 273 - "Hero"
Cohesion: 0.29
Nodes (8): build_hero(), clock(), clock_formats_minutes_and_seconds(), file_title(), Hero, Continue, Empty, PickFirst

### Community 274 - "NoteColours"
Cohesion: 0.29
Nodes (6): NoteColours, ByHand, PerNote, PianoTheme, COLOURS, COLOUR_CHOICES

### Community 276 - "CalibrationResult"
Cohesion: 0.29
Nodes (6): CalibrationResult, NoNotes, Ok, TooInconsistent, ok(), write_mic_pngs()

### Community 277 - "InstructionCard"
Cohesion: 0.29
Nodes (7): Fact, FactKind, Goal, Speed, InstructionCard, Warning, fact_icon()

### Community 278 - "Greeting"
Cohesion: 0.29
Nodes (5): Greeting, Afternoon, Evening, Morning, Welcome

### Community 279 - "WeekCell"
Cohesion: 0.29
Nodes (7): WeekCell, Future, Missed, Played, TodayDone, TodayOpen, week_note()

### Community 280 - "AchFilter"
Cohesion: 0.33
Nodes (5): AchFilter, All, .LABELS, Locked, Unlocked

### Community 281 - "Accidentals"
Cohesion: 0.33
Nodes (4): Accidentals, Flats, Sharps, ACCIDENTAL_CHOICES

### Community 282 - "LumiSongColours"
Cohesion: 0.33
Nodes (5): LumiSongColours, ByHand, PerNote, SameAsScreen, SONG_COLOURS

### Community 283 - "ThemePreset"
Cohesion: 0.33
Nodes (6): ALL_THEMES, CLASSIC_LIGHT, DARK_PRO, HIGH_CONTRAST, SONIC_OBSIDIAN, ThemePreset

### Community 284 - "panic_hook.rs"
Cohesion: 0.47
Nodes (3): install(), send_end_api(), TARGET

### Community 287 - "TakedownReason"
Cohesion: 0.40
Nodes (4): TakedownReason, Copyright, Offensive, Other

### Community 288 - "UnitState"
Cohesion: 0.40
Nodes (5): UnitState, Current, Done, Locked, Open

### Community 289 - "PillKind"
Cohesion: 0.50
Nodes (4): PillKind, Flame, Muted, Plain

### Community 290 - "BinTone"
Cohesion: 0.50
Nodes (4): BinTone, Muted, Soft, Strong

## Knowledge Gaps
- **1116 isolated node(s):** `FreePlay`, `Resume`, `ShowCourses`, `ShowSettings`, `About` (+1111 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 3490 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Context` connect `Context` to `settings/view.rs`, `button_width`, `scene/create/mod.rs`, `score/data.rs`, `app.rs`, `reset`, `gfx/input.rs`, `kids/mod.rs`, `Config`, `driver.rs`, `progress/engine.rs`, `play_hud/logic.rs`, `theme.rs`, `playing/mod.rs`, `profiles.rs`, `song_details/mod.rs`, `scene/community/mod.rs`, `text.rs`, `TranscribePanel`, `PianoKeyboardRenderer`, `bank.rs`, `images.rs`, `lesson_scene.rs`, `community/scores.rs`, `DeviceSettings`, `DeviceId`, `OutputManager`, `Sonicthesia`, `NeothesiaEvent`, `PlyFreeplayScene`, `PlyPlayingScene`, `home/data.rs`, `CommunityScene`, `src/community/mod.rs`, `events.rs`, `advice.rs`, `library/mod.rs`, `content_rect`, `query.rs`, `scene/course/mod.rs`, `PlyScene`, `SessionConfig`, `profile/mod.rs`, `background_scan.rs`, `first_run/mod.rs`, `learn/mod.rs`, `CalStep`, `toasts.rs`, `mic_calibration/mod.rs`, `server_url`, `song.rs`, `scene/settings/mod.rs`, `Leave`?**
  _High betweenness centrality (0.052) - this node is a cross-community bridge._
- **Are the 361 inferred relationships involving `theme()` (e.g. with `best_card()` and `best_row()`) actually correct?**
  _`theme()` has 361 INFERRED edges - model-reasoned connections that need verification._
- **What connects `FreePlay`, `Resume`, `ShowCourses` to the rest of the system?**
  _1116 weakly-connected nodes found - possible missing edges._
- **Should `theme` be split into smaller, more focused modules?**
  _Cohesion score 0.04051889814221653 - nodes in this community are weakly interconnected._
- **Why does `c()` connect `theme` to `settings/view.rs`, `create/view.rs`, `course/view.rs`, `devices.rs`, `overlay.rs`, `button_width`, `community/view.rs`, `piano_sound.rs`, `panels.rs`, `transcribe_view.rs`, `text_width`, `.new`, `song_details/view.rs`, `display.rs`, `profile/view.rs`, `learn/view.rs`, `song_details/data.rs`, `reset`, `piano_roll.rs`, `profile_picker/view.rs`, `score/view.rs`, `lesson_view.rs`, `gfx/mod.rs`, `kids/view.rs`, `WidgetId`, `editor.rs`, `theme.rs`, `appearance.rs`, `sidebar.rs`, `Color`, `switcher.rs`, `library/view.rs`, `art.rs`, `images.rs`, `first_run/view.rs`, `home/view.rs`, `about.rs`, `ChipTone`, `kit/toast.rs`, `mic_calibration/view.rs`, `Sonicthesia`, `learn/data.rs`, `PlyFreeplayScene`, `Rect`, `form.rs`, `ButtonProps`, `LibraryQuery`, `timeline.rs`, `.default`, `text_input.rs`, `draw_circle`, `popovers.rs`, `containers.rs`, `LumiSession`, `draw_line`, `folders.rs`, `key_test.rs`, `TrackRole`, `kids/snapshots.rs`, `specimen.rs`, `Rgba`?**
  _High betweenness centrality (0.030) - this node is a cross-community bridge._
- **Are the 361 inferred relationships involving `c()` (e.g. with `.handle_incoming()` and `.to_egui()`) actually correct?**
  _`c()` has 361 INFERRED edges - model-reasoned connections that need verification._
- **Should `settings/view.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.04059113300492611 - nodes in this community are weakly interconnected._