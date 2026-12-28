//! The dev-only Kit gallery: every component in every state, on the active theme. Each
//! component task adds its sections to the page it belongs to.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::code_editor::{CodeEditorState, code_editor, paint_code_editor};
use super::containers::{paint_nav_item, paint_page_header, paint_scroll_chrome, paint_tabs};

use super::button::{
    ButtonKind, ButtonProps, ButtonSize, button_width, paint_button, paint_icon_button,
    paint_play_button, with_alpha,
};
use super::display::{
    ChipTone, Leading, ListRowProps, NoticeLead, NoticeProps, avatar, badge_count, badge_label,
    chip, chip_width, empty_state, keys_highlight, level_meter, logo_mark, nickname_avatar, notice,
    notice_height, paint_list_row, skeleton_row, star_picker, star_rating,
};
use super::form::{FormModal, form_modal_body, form_modal_rect, paint_form_modal};
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::images::{CoverState, paint_generated_cover};
use super::interact::Visual;
use super::media::{MediaCardProps, media_card_height, paint_media_card};
use super::overlay::{
    DialogSpec, MENU_MIN_W, MenuItem, dialog_rect, menu_height, paint_dialog, paint_menu,
    paint_select, paint_tooltip, paint_tooltip_at, tooltip_rect,
};
use super::progress::{bar_chart_week, progress_bar, progress_ring};
use super::segmented::{paint_segmented, paint_slider, paint_slider_row, paint_stepper_body};
use super::settings::{
    LeadStyle, SettingRow, choice_tile_height, paint_choice_tile, setting_row, setting_row_extra,
    setting_row_height, setting_row_lead, settings_card, step_strip, step_strip_idle,
};
use super::stage::{
    paint_floating_panel, paint_popover_panel, paint_toggle_chip, toggle_chip_width,
};
use super::text_input::{TextFieldProps, paint_search_field, paint_text_field};
use super::toast::{TOAST_W, ToastKind, paint_toast, toast_height};
use super::toggle::{Check, paint_checkbox, paint_radio, paint_toggle};
use crate::gfx::{
    draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, draw_wrapped, text_width,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GalleryPage {
    Controls,
    Display,
    Media,
    Overlays,
    Settings,
    Stage,
    Code,
}

impl GalleryPage {
    pub const ALL: [GalleryPage; 7] = [
        GalleryPage::Controls,
        GalleryPage::Display,
        GalleryPage::Media,
        GalleryPage::Overlays,
        GalleryPage::Settings,
        GalleryPage::Stage,
        GalleryPage::Code,
    ];

    pub fn id(self) -> &'static str {
        match self {
            GalleryPage::Controls => "controls",
            GalleryPage::Display => "display",
            GalleryPage::Media => "media",
            GalleryPage::Overlays => "overlays",
            GalleryPage::Settings => "settings",
            GalleryPage::Stage => "stage",
            GalleryPage::Code => "code",
        }
    }

    fn title(self) -> &'static str {
        match self {
            GalleryPage::Controls => "Kit: controls",
            GalleryPage::Display => "Kit: display",
            GalleryPage::Media => "Kit: media",
            GalleryPage::Overlays => "Kit: overlays and navigation",
            GalleryPage::Settings => "Kit: settings",
            GalleryPage::Stage => "Kit: play stage",
            GalleryPage::Code => "Kit: code editor",
        }
    }

    /// Section titles, laid out two per row. Component tasks fill them in.
    fn sections(self) -> &'static [&'static str] {
        match self {
            GalleryPage::Controls => &["Buttons", "Toggles", "Text fields", "Selection"],
            // Three columns, as in the mockup: rows and chips; progress and chart (Task 7);
            // empty state and skeleton.
            GalleryPage::Display => &[
                "List rows",
                "Chips, badges, avatars",
                "Progress",
                "Bar chart",
                "Empty state",
                "Loading \u{b7} skeleton",
            ],
            GalleryPage::Media => &["Cover cards", "Generated covers"],
            // Three columns, as in the mockup: dialog; menu/tooltip/select and toasts (Task 10);
            // page header and tabs, sidebar items and scroll (Task 11).
            GalleryPage::Overlays => &[
                "Dialogs",
                "Form modal",
                "Menus and tooltips",
                "Toasts",
                "Page header and tabs",
                "Sidebar items and scroll",
            ],
            GalleryPage::Settings => &[
                "Setting rows",
                "Choice tiles and step strip",
                "Settings icons",
            ],
            GalleryPage::Stage => &["Toggle chips and transport", "Panels and tooltip"],
            GalleryPage::Code => &["Code editor (try it)", "Error line, selection, long line"],
        }
    }
}

const HINT: &str = "PgUp / PgDn page    T theme    Esc back";
const TITLE_H: f32 = 72.0;
const SECTION_H: f32 = 450.0;
const MEDIA_CARDS_H: f32 = 560.0;

/// A surface card with an overline title; returns the area inside the padding below it.
pub fn section(title: &str, rect: Rect) -> Rect {
    let p = theme();
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CARD, c(p.surface));
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CARD,
        1.0,
        c(p.border),
    );
    let inner = rect.inset(space::CARD_PAD);
    draw_styled(
        title,
        inner.x,
        inner.y,
        TextStyle::Overline,
        c(p.text_muted),
    );
    inner.split_top(20.0 + space::S16).1
}

/// The inner rect of section `index` of `page`, for the component tasks to draw into.
fn section_rects(page: GalleryPage, area: Rect) -> Vec<Rect> {
    let body = Rect::new(
        area.x + space::PAGE_X,
        area.y + space::PAGE_TOP + TITLE_H,
        area.w - 2.0 * space::PAGE_X,
        area.h - space::PAGE_TOP - TITLE_H - space::S40,
    );
    if page == GalleryPage::Media {
        // Full-width sections: four cards across, then a row of generated covers.
        let (top, rest) = body.split_top(MEDIA_CARDS_H);
        return vec![top, rest.split_top(space::CARD_GAP).1];
    }
    if page == GalleryPage::Controls {
        // Buttons (five kinds and the sizes row) and toggles in the left column, text fields
        // and selection in the right one.
        const BUTTONS_H: f32 = 520.0;
        let cols = body.columns(&[1.0, 1.0], space::CARD_GAP);
        let (buttons, toggles) = cols[0].split_top(BUTTONS_H);
        let (text, selection) = cols[1].split_top(SECTION_H);
        return vec![
            buttons,
            toggles.split_top(space::CARD_GAP).1,
            text,
            selection.split_top(space::CARD_GAP).1,
        ];
    }
    if page == GalleryPage::Settings {
        // The rows (with the extra-content row) fill the left column; tiles and icons share the right one.
        let cols = body.columns(&[1.0, 1.0], space::CARD_GAP);
        let (tiles, icons) = cols[1].split_top(SECTION_H);
        return vec![cols[0], tiles, icons.split_top(space::CARD_GAP).1];
    }
    if page == GalleryPage::Stage || page == GalleryPage::Code {
        return body.columns(&[1.0, 1.0], space::CARD_GAP);
    }
    if page == GalleryPage::Display {
        // Column-major: two cards per column, the top one fixed.
        const TOPS: [f32; 3] = [440.0, 440.0, 440.0];
        let cols = body.columns(&[1.0, 1.0, 1.0], space::CARD_GAP);
        return cols
            .iter()
            .zip(TOPS)
            .flat_map(|(col, top)| {
                let (a, rest) = col.split_top(top);
                let b = rest.split_top(space::CARD_GAP).1;
                [a, b]
            })
            .collect();
    }
    if page == GalleryPage::Overlays {
        const MENUS_H: f32 = 500.0;
        const HEADER_H: f32 = 260.0;
        const DIALOGS_H: f32 = 480.0;
        let cols = body.columns(&[1.25, 1.0, 1.0], space::CARD_GAP);
        let gap = space::CARD_GAP;
        let (dialogs, form) = cols[0].split_top(DIALOGS_H);
        let (menus, toasts) = cols[1].split_top(MENUS_H);
        let (header, sidebar) = cols[2].split_top(HEADER_H);
        return vec![
            dialogs,
            form.split_top(gap).1,
            menus,
            toasts.split_top(gap).1,
            header,
            sidebar.split_top(gap).1,
        ];
    }
    body.grid(
        2,
        SECTION_H,
        space::CARD_GAP,
        space::CARD_GAP,
        page.sections().len(),
    )
}

const SAMPLE_SCRIPT: &str = r##"// A key lights up
fn light(key, colour) {
  let known = ["#FF3B30", "#FFA020", "#30D158", "#4080FF"];
  let number = nearest(colour, known) + 1;
  send([144, key, number]);
}

// A key goes dark
fn dark(key) {
  send([144, key, 0]);
}"##;

thread_local! {
    static EDITOR: std::cell::RefCell<CodeEditorState> =
        std::cell::RefCell::new(CodeEditorState::new(SAMPLE_SCRIPT));
}

/// The Code page: a live editor, and one painted with an error, a selection and a long line.
fn code_section(title: &str, body: Rect) {
    let rect = Rect::new(body.x, body.y, body.w, 366.0);
    if title == "Code editor (try it)" {
        EDITOR.with_borrow_mut(|state| {
            code_editor(WidgetId::new("gallery-code"), rect, state, None, false);
        });
        return;
    }
    let text = SAMPLE_SCRIPT.replace(
        "nearest(colour, known) + 1;",
        "nearest(colour, known) + 1 /* the closest of the colours this keyboard shows */",
    );
    let mut state = CodeEditorState::new(&text);
    let from = text.find("known = ").unwrap_or(0);
    state.select(from, from + "known".len());
    paint_code_editor(rect, &mut state, Some(4), true, true);
}

/// Draw `page` into `area` (virtual px).
pub fn draw_gallery(page: GalleryPage, area: Rect) {
    let p = theme();
    draw_rounded_rectangle(area.x, area.y, area.w, area.h, 0.0, c(p.bg));
    let x = area.x + space::PAGE_X;
    let y = area.y + space::PAGE_TOP;
    draw_styled(page.title(), x, y, TextStyle::H1, c(p.text));
    let hint_w = crate::gfx::text_width(HINT, TextStyle::Caption);
    draw_styled(
        HINT,
        area.right() - space::PAGE_X - hint_w,
        y + 8.0,
        TextStyle::Caption,
        c(p.text_muted),
    );
    for (rect, title) in section_rects(page, area).into_iter().zip(page.sections()) {
        let body = section(title, rect);
        if page == GalleryPage::Display {
            match *title {
                "List rows" => list_rows_section(body),
                "Chips, badges, avatars" => chips_section(body),
                "Empty state" => empty_section(body),
                "Loading \u{b7} skeleton" => skeleton_section(body),
                "Progress" => progress_section(body),
                "Bar chart" => chart_section(body),
                _ => {}
            }
        }
        if page == GalleryPage::Overlays {
            match *title {
                "Dialogs" => dialogs_section(rect, body),
                "Form modal" => form_modal_section(rect, body),
                "Menus and tooltips" => menus_section(body),
                "Toasts" => toasts_section(body),
                "Page header and tabs" => header_section(body),
                "Sidebar items and scroll" => sidebar_section(body),
                _ => {}
            }
        }
        if page == GalleryPage::Code {
            code_section(title, body);
        }
        if page == GalleryPage::Stage {
            match *title {
                "Toggle chips and transport" => stage_chips_section(body),
                "Panels and tooltip" => stage_panels_section(body),
                _ => {}
            }
        }
        if page == GalleryPage::Settings {
            match *title {
                "Setting rows" => setting_rows_section(rect),
                "Choice tiles and step strip" => tiles_section(body),
                "Settings icons" => settings_icons_section(body),
                _ => {}
            }
        }
        if page == GalleryPage::Media {
            match *title {
                "Cover cards" => cover_cards_section(body),
                "Generated covers" => generated_covers_section(body),
                _ => {}
            }
        }
        if page == GalleryPage::Controls {
            match *title {
                "Buttons" => buttons_section(body),
                "Toggles" => toggles_section(body),
                "Text fields" => text_fields_section(body),
                "Selection" => selection_section(body),
                _ => {}
            }
        }
    }
}

/// The play stage's toggle chip in each state, and the transport painters it sits beside.
fn stage_chips_section(body: Rect) {
    let hover = Visual {
        hover: 1.0,
        ..Visual::default()
    };
    let focus = Visual {
        focused: true,
        ..Visual::default()
    };
    let chips: [(&str, bool, bool, Visual, &str); 5] = [
        ("Wait", false, false, Visual::default(), "Off"),
        ("Wait", false, false, hover, "Hover"),
        ("Wait", false, false, focus, "Focus"),
        ("Wait", true, false, Visual::default(), "On"),
        ("Looped", false, true, Visual::default(), "Locked"),
    ];
    let mut y = body.y;
    for (label, on, locked, visual, state) in chips {
        let icon = if label == "Wait" {
            Icon::Clock
        } else {
            Icon::Loop
        };
        let w = toggle_chip_width(label);
        paint_toggle_chip(
            Rect::new(body.x, y, w, 48.0),
            icon,
            label,
            on,
            locked,
            visual,
        );
        draw_styled(
            state,
            body.x + w + space::S24,
            y + 12.0,
            TextStyle::Caption,
            c(theme().text_muted),
        );
        y += 48.0 + space::S16;
    }
    heading("Transport", body.x, y);
    y += 36.0;
    let idle = Visual::default();
    paint_play_button(body.x + 28.0, y + 28.0, 56.0, false, idle);
    paint_play_button(body.x + 28.0 + 72.0, y + 28.0, 56.0, true, idle);
    paint_icon_button(
        Rect::new(body.x + 160.0, y + 4.0, 48.0, 48.0),
        Icon::Loop,
        ButtonKind::Secondary,
        idle,
    );
    paint_slider(
        Rect::new(body.x + 224.0, y - 8.0, body.w - 224.0, 64.0),
        0.62,
        idle,
    );
}

/// The two stage panels, a keyed tooltip and the dialog panel with its scrim.
fn stage_panels_section(body: Rect) {
    let p = theme();
    heading("Floating panel", body.x, body.y);
    let notes = Rect::new(body.x, body.y + 30.0, body.w, 120.0);
    draw_rounded_rectangle(notes.x, notes.y, notes.w, notes.h, radius::CONTROL, c(p.bg));
    paint_floating_panel(notes.inset(space::S16), radius::CARD);
    draw_styled(
        "Score card",
        notes.x + 36.0,
        notes.y + 48.0,
        TextStyle::BodyStrong,
        c(p.text),
    );

    let y = notes.bottom() + space::S24;
    heading("Popover panel", body.x, y);
    let pop = Rect::new(body.x, y + 30.0, body.w / 2.0 - space::S12, 96.0);
    paint_popover_panel(pop);
    draw_styled(
        "Fall speed",
        pop.x + 20.0,
        pop.y + 36.0,
        TextStyle::Body,
        c(p.text),
    );

    let x2 = pop.right() + space::S24;
    heading("Tooltip with key", x2, y);
    let anchor = Rect::new(x2 + 100.0, y + 100.0, 48.0, 48.0);
    paint_icon_button(anchor, Icon::Loop, ButtonKind::Secondary, Visual::default());
    paint_tooltip(anchor, "Loop this section", Some("L"));
}

/// A settings card (it repaints the whole section card, as the scrim of the dialogs does)
/// with rows with and without icon, help and control, a disabled row and a long help that wraps.
fn setting_rows_section(card: Rect) {
    let p = theme();
    let body = settings_card(card, "Settings card \u{b7} rows and notices");
    let rows = [
        SettingRow {
            title: "Output",
            help: Some("Where the piano sound comes out."),
            leading: Some(Icon::Speaker),
            lead: LeadStyle::Accent,
            control_w: 240.0,
            first: true,
            enabled: true,
            extra_h: 0.0,
        },
        SettingRow {
            title: "Microphone",
            help: Some(
                "Calibrate it to hear an acoustic piano. The long hint wraps onto a second line when the row is narrow.",
            ),
            leading: Some(Icon::Mic),
            lead: LeadStyle::Accent,
            control_w: 240.0,
            first: false,
            enabled: true,
            extra_h: 0.0,
        },
        SettingRow {
            title: "Headphones",
            help: Some("Turned off while no device is connected."),
            leading: Some(Icon::Headphones),
            lead: LeadStyle::Accent,
            control_w: 240.0,
            first: false,
            enabled: false,
            extra_h: 0.0,
        },
        SettingRow {
            title: "Text size",
            help: Some("Content under the help is painted by the caller."),
            leading: Some(Icon::TextSize),
            lead: LeadStyle::Accent,
            control_w: 240.0,
            first: false,
            enabled: true,
            extra_h: 48.0,
        },
        SettingRow {
            title: "Community downloads",
            help: Some("A neutral lead, for what is not the player's own."),
            leading: Some(Icon::Download),
            lead: LeadStyle::Neutral,
            control_w: 120.0,
            first: false,
            enabled: true,
            extra_h: 0.0,
        },
        SettingRow {
            title: "moonlit_keys",
            help: Some("A reserved lead: the caller paints an avatar in its box."),
            leading: Some(Icon::Profile),
            lead: LeadStyle::Reserved,
            control_w: 120.0,
            first: false,
            enabled: true,
            extra_h: 0.0,
        },
    ];
    let mut y = body.y;
    for (i, props) in rows.iter().enumerate() {
        let h = setting_row_height(props, body.w);
        let r = Rect::new(body.x, y, body.w, h);
        let ctl = setting_row(WidgetId::new("gallery-setting-row").with(i), r, props);
        let ctl = ctl.centered(ctl.w, 44.0);
        draw_rounded_rectangle(
            ctl.x,
            ctl.y,
            ctl.w,
            ctl.h,
            radius::CONTROL,
            with_alpha(c(p.surface_raised), if props.enabled { 1.0 } else { 0.4 }),
        );
        if props.lead == LeadStyle::Reserved {
            let lead = setting_row_lead(r);
            nickname_avatar(
                lead.x + lead.w / 2.0,
                lead.y + lead.h / 2.0,
                lead.w,
                props.title,
                None,
            );
        }
        if props.extra_h > 0.0 {
            let e = setting_row_extra(r, props);
            draw_rounded_rectangle(e.x, e.y, e.w, e.h, radius::CONTROL, c(p.surface_raised));
        }
        y += h;
    }
    // Notices under the rows: info, danger with a title, and a neutral one that is busy.
    y += space::S24;
    let notices = [
        NoticeProps {
            tone: ChipTone::Info,
            lead: NoticeLead::Icon(Icon::Info),
            title: None,
            body: "These volumes are for the built-in synth. Your sound output is IAC Bus 1, a MIDI output.",
        },
        NoticeProps {
            tone: ChipTone::Danger,
            lead: NoticeLead::Icon(Icon::Warning),
            title: Some("Microphone unavailable"),
            body: "No input device was found. Connect a microphone, then turn it off and on again.",
        },
        NoticeProps {
            tone: ChipTone::Neutral,
            lead: NoticeLead::Spinner,
            title: None,
            body: "Starting the microphone\u{2026}",
        },
    ];
    for props in &notices {
        let h = notice_height(body.w, props);
        notice(Rect::new(body.x, y, body.w, h), props);
        y += h + space::S12;
    }
}

/// App theme tiles (one selected, one hovered, one focused, with a tag) and a step strip.
fn tiles_section(body: Rect) {
    let p = theme();
    let h = choice_tile_height(110.0);
    let tiles = [
        ("Dark", None, true, Visual::default()),
        (
            "Light",
            Some("Default"),
            false,
            Visual {
                hover: 1.0,
                ..Visual::default()
            },
        ),
        (
            "High contrast",
            None,
            false,
            Visual {
                focused: true,
                ..Visual::default()
            },
        ),
    ];
    let cols = Rect::new(body.x, body.y, body.w, h).columns(&[1.0, 1.0, 1.0], space::S16);
    for ((label, tag, selected, visual), r) in tiles.into_iter().zip(cols) {
        paint_choice_tile(r, visual, label, tag, selected, |pv| {
            draw_rounded_rectangle(pv.x, pv.y, pv.w, pv.h, radius::CONTROL, c(p.bg));
            draw_rounded_rectangle(pv.x + 10.0, pv.y + 10.0, pv.w * 0.5, 10.0, 3.0, c(p.text));
            draw_rounded_rectangle(pv.x + 10.0, pv.y + 30.0, 36.0, 14.0, 4.0, c(p.accent));
        });
    }
    let mut y = body.y + h + 48.0;
    for current in 0..4 {
        heading(&format!("Step {} of 4", current + 1), body.x, y);
        step_strip(Rect::new(body.x + 200.0, y + 4.0, 380.0, 8.0), current, 4);
        y += 36.0;
    }
    heading("Not started", body.x, y);
    step_strip_idle(Rect::new(body.x + 200.0, y + 4.0, 380.0, 8.0), 4);
}

/// The settings icons at 24 px in their accent tile and at 48 px.
fn settings_icons_section(body: Rect) {
    let p = theme();
    const ICONS: [(Icon, &str); 14] = [
        (Icon::Mic, "Mic"),
        (Icon::Palette, "Palette"),
        (Icon::Plug, "Plug"),
        (Icon::Speaker, "Speaker"),
        (Icon::SpeakerOff, "SpeakerOff"),
        (Icon::Accessibility, "Accessibility"),
        (Icon::TextSize, "TextSize"),
        (Icon::Motion, "Motion"),
        (Icon::Headphones, "Headphones"),
        (Icon::Monitor, "Monitor"),
        (Icon::Logout, "Logout"),
        (Icon::External, "External"),
        (Icon::Upload, "Upload"),
        (Icon::Contrast, "Contrast"),
    ];
    let cell_w = body.w / 5.0;
    for (i, (icon, name)) in ICONS.into_iter().enumerate() {
        let x = body.x + (i % 5) as f32 * cell_w;
        let y = body.y + (i / 5) as f32 * 104.0;
        draw_rounded_rectangle(x, y, 48.0, 48.0, radius::CONTROL, c(p.accent_soft));
        draw_icon(icon, x + 24.0, y + 24.0, 24.0, c(p.accent_text));
        draw_icon(icon, x + 48.0 + 24.0, y + 24.0, 22.0, c(p.text));
        draw_styled(name, x, y + 56.0, TextStyle::Caption, c(p.text_muted));
    }
    // The logo mark at the two sizes the app uses.
    let y = body.y + 3.0 * 104.0;
    logo_mark(body.x, y, 32.0);
    logo_mark(body.x + 56.0, y - 10.0, 52.0);
    draw_styled(
        "Logo mark",
        body.x + 132.0,
        y + 4.0,
        TextStyle::Caption,
        c(p.text_muted),
    );
}

/// A destructive-action dialog over a faux page and the scrim, as in the mockup. `card` is
/// the whole section card, which the scrim covers.
fn dialogs_section(card: Rect, body: Rect) {
    let p = theme();
    for i in 0..4 {
        let y = body.y + i as f32 * (64.0 + 14.0);
        draw_rounded_rectangle(
            body.x,
            y,
            body.w,
            64.0,
            radius::CONTROL,
            with_alpha(c(p.surface_raised), 0.5),
        );
    }
    draw_rounded_rectangle(card.x, card.y, card.w, card.h, radius::CARD, c(p.scrim));
    let spec = DialogSpec {
        title: "Remove \u{201c}F\u{fc}r Elise\u{201d}?".into(),
        body: "Your scores and practice history for this song are kept. You can add it back \
               from its folder at any time."
            .into(),
        primary: "Remove".into(),
        secondary: Some("Cancel".into()),
        danger: true,
        icon: Some(Icon::Trash),
    };
    let panel = dialog_rect(card, &spec);
    let focused = Visual {
        focused: true,
        ..Visual::default()
    };
    paint_dialog(panel, &spec, Visual::default(), focused);
}

/// A form modal over a faux page and the scrim: a text field and the two buttons.
fn form_modal_section(card: Rect, body: Rect) {
    let p = theme();
    for i in 0..3 {
        let y = body.y + i as f32 * (64.0 + 14.0);
        draw_rounded_rectangle(
            body.x,
            y,
            body.w,
            64.0,
            radius::CONTROL,
            with_alpha(c(p.surface_raised), 0.5),
        );
    }
    draw_rounded_rectangle(card.x, card.y, card.w, card.h, radius::CARD, c(p.scrim));
    let spec = FormModal {
        title: "Share to Community".into(),
        width: 440.0,
        dismissable: true,
    };
    let form_h = 150.0;
    let panel = form_modal_rect(card, &spec, form_h);
    paint_form_modal(panel, &spec.title);
    let form = form_modal_body(panel, form_h);
    let (fields, buttons) = form.split_top(form_h - size::CONTROL);
    paint_text_field(
        fields.split_top(size::CONTROL).0,
        Visual::default(),
        &TextFieldProps {
            text: "Gymnop\u{e9}die No. 1",
            placeholder: "Title",
            caret: false,
            error: None,
        },
    );
    let props = |label, kind| ButtonProps {
        label,
        kind,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    };
    let (cancel_p, share_p) = (
        props("Cancel", ButtonKind::Secondary),
        props("Share", ButtonKind::Primary),
    );
    let (cw, sw) = (button_width(&cancel_p), button_width(&share_p));
    let share = Rect::new(buttons.right() - sw, buttons.y, sw, size::CONTROL);
    let cancel = Rect::new(share.x - space::S12 - cw, buttons.y, cw, size::CONTROL);
    paint_button(cancel, &cancel_p, Visual::default());
    paint_button(share, &share_p, Visual::default());
}

/// A page header with a back button and an action, and tabs below it.
fn header_section(body: Rect) {
    let head = Rect::new(body.x, body.y, body.w, 56.0);
    paint_page_header(
        head,
        "Learn",
        None,
        true,
        &[("Filter", ButtonKind::Secondary)],
    );
    let strip = Rect::new(body.x, head.bottom() + space::S16, body.w, 44.0);
    paint_tabs(strip, &["Today", "Courses", "Achievements"], 0, false);
}

/// Sidebar items in each state, one in the rail, and a part-way scrolled list.
fn sidebar_section(body: Rect) {
    const STATES: [(&str, Icon, bool, Visual, &str); 4] = [
        (
            "Home",
            Icon::Play,
            true,
            Visual {
                hover: 0.0,
                pressed: false,
                focused: false,
                disabled: false,
                selected: true,
            },
            "Active",
        ),
        (
            "Library",
            Icon::Folder,
            false,
            Visual {
                hover: 1.0,
                pressed: false,
                focused: false,
                disabled: false,
                selected: false,
            },
            "Hover",
        ),
        (
            "Learn",
            Icon::Music,
            false,
            Visual {
                hover: 0.0,
                pressed: false,
                focused: true,
                disabled: false,
                selected: false,
            },
            "Focus",
        ),
        (
            "Create",
            Icon::Plus,
            false,
            Visual {
                hover: 0.0,
                pressed: false,
                focused: false,
                disabled: false,
                selected: false,
            },
            "",
        ),
    ];
    let p = theme();
    let left = Rect::new(body.x, body.y, body.w - 160.0 - space::S24, body.h);
    let right = Rect::new(body.right() - 160.0, body.y, 160.0, body.h);
    heading("Sidebar items", left.x, left.y);
    let mut y = left.y + 40.0;
    for (label, icon, active, visual, state) in STATES {
        let r = Rect::new(left.x, y, left.w, 52.0);
        paint_nav_item(r, visual, icon, label, active, None);
        let w = crate::gfx::text_width(state, TextStyle::Caption);
        draw_styled(
            state,
            r.right() - 14.0 - w,
            r.y + 16.0,
            TextStyle::Caption,
            c(p.text_muted),
        );
        y += 52.0 + 6.0;
    }
    y += space::S16;
    heading("Rail", left.x, y);
    let rail = Rect::new(left.x, y + 40.0, size::SIDEBAR_RAIL, 52.0);
    paint_nav_item(
        rail,
        Visual::default(),
        Icon::Folder,
        "Library",
        false,
        Some(3),
    );

    heading("Scroll", right.x, right.y);
    let view = Rect::new(right.x, right.y + 40.0, right.w, right.h - 40.0 - 36.0);
    draw_rounded_rectangle(
        view.x,
        view.y,
        view.w,
        view.h,
        radius::CONTROL,
        c(p.surface_raised),
    );
    const ROWS: usize = 12;
    let content_h = 8.0 + ROWS as f32 * 44.0;
    let max = content_h - view.h;
    let offset = max * 0.35;
    crate::gfx::push_clip(view.x, view.y, view.w, view.h);
    for i in 0..ROWS {
        let y = view.y + 8.0 + i as f32 * 44.0 - offset;
        draw_rounded_rectangle(
            view.x + 8.0,
            y,
            view.w - 26.0,
            36.0,
            radius::CHIP,
            c(p.surface_hover),
        );
    }
    paint_scroll_chrome(view, offset, max, content_h, 1.0, p.surface_raised);
    crate::gfx::pop_clip();
    draw_styled(
        "Fade hints more",
        right.x,
        view.bottom() + 8.0,
        TextStyle::Caption,
        c(p.text_muted),
    );
}

/// The four toast kinds, statically, as in the mockup.
fn toasts_section(body: Rect) {
    const TOASTS: [(ToastKind, &str, &str); 4] = [
        (ToastKind::Success, "Saved to your library", "Undo"),
        (ToastKind::Info, "New lesson unlocked", "Open"),
        (ToastKind::Warning, "Piano disconnected", "Reconnect"),
        (
            ToastKind::Error,
            "Couldn\u{2019}t read this file",
            "Details",
        ),
    ];
    let mut y = body.y;
    for (kind, text, action) in TOASTS {
        let h = toast_height(text, Some(action));
        let rect = Rect::new(body.x, y, TOAST_W.min(body.w), h);
        paint_toast(rect, kind, text, Some(action), Visual::default());
        y += h + space::S16;
    }
}

/// An open menu, a tooltip over an icon button, and a closed select.
fn menus_section(body: Rect) {
    heading("Menu", body.x, body.y);
    let items = vec![
        MenuItem::new("Play").shortcut("Enter"),
        MenuItem::new("Practice hands").shortcut("P"),
        MenuItem::new("Add to playlist"),
        MenuItem::new("Show in folder"),
        MenuItem::new("Remove\u{2026}")
            .shortcut("Del")
            .danger()
            .separator(),
    ];
    let menu = Rect::new(body.x, body.y + 30.0, MENU_MIN_W, menu_height(&items));
    paint_menu(menu, &items, Some(0));

    let x2 = menu.right() + space::S24;
    heading("Tooltip", x2, body.y);
    let btn = Rect::new(x2 + 70.0, body.y + 110.0, 48.0, 48.0);
    paint_icon_button(btn, Icon::Loop, ButtonKind::Secondary, Visual::default());
    let text = "Loop this section \u{b7} L";
    paint_tooltip_at(tooltip_rect(btn, text), text, None);
    draw_wrapped(
        "After 500 ms hover, or at once on keyboard focus.",
        x2,
        btn.bottom() + space::S24,
        body.right() - x2,
        TextStyle::Caption,
        c(theme().text_muted),
        Some(3),
    );

    let y = menu.bottom() + space::S24;
    heading("Select", body.x, y);
    let field = Rect::new(body.x, y + 30.0, body.w, 48.0);
    paint_select(field, Visual::default(), "Digital Piano (USB MIDI)", false);
}

/// A gradient from two palette colours, generated in code so the gallery needs no image file.
fn gradient_rgba(w: u32, h: u32) -> Vec<u8> {
    use neothesia_core::design::studio::NOTE_PALETTE;
    let (a, b) = (NOTE_PALETTE[4], NOTE_PALETTE[1]);
    let mix = |x: u8, y: u8, t: f32| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for py in 0..h {
        for px in 0..w {
            let t = (px as f32 / w as f32 + py as f32 / h as f32) / 2.0;
            out.extend_from_slice(&[mix(a.r, b.r, t), mix(a.g, b.g, t), mix(a.b, b.b, t), 255]);
        }
    }
    out
}

thread_local! {
    /// The gallery's gradient texture. A texture belongs to one egui context, so
    /// [`forget_images`] (called from `kit::reset`) drops it when the context may change.
    static GRADIENT: std::cell::RefCell<Option<crate::gfx::ImageHandle>> = const { std::cell::RefCell::new(None) };
}

/// Forget the gallery's cached texture.
pub fn forget_images() {
    GRADIENT.with_borrow_mut(|g| *g = None);
}

/// The Cover cards section: a ready image, loading, missing, and a long title.
///
/// The image is generated in code and uploaded once with `upload_image`, which only works
/// inside a gfx frame (`draw_gallery` is called inside one).
fn cover_cards_section(body: Rect) {
    let image = GRADIENT
        .with_borrow_mut(|g| {
            if g.is_none() {
                *g = crate::gfx::upload_image(
                    "kit gallery gradient",
                    &gradient_rgba(256, 160),
                    256,
                    160,
                );
            }
            g.clone()
        })
        .map(CoverState::Ready);
    let loading = CoverState::Loading;
    let missing = CoverState::Missing;
    let ready = image.as_ref().unwrap_or(&missing);
    let meta: [(&str, ChipTone); 2] = [("Easy", ChipTone::Success), ("Piano", ChipTone::Neutral)];
    let cards = [
        MediaCardProps {
            cover: Some(ready),
            seed: "Clair de Lune",
            title: "Clair de Lune",
            subtitle: Some("Debussy"),
            meta: &meta,
            trailing: Some("4:52"),
            progress: Some(0.6),
            ..MediaCardProps::default()
        },
        MediaCardProps {
            cover: Some(&loading),
            seed: "The Entertainer",
            title: "The Entertainer",
            subtitle: Some("Joplin"),
            meta: &meta,
            trailing: Some("3:05"),
            ..MediaCardProps::default()
        },
        MediaCardProps {
            cover: Some(&missing),
            seed: "Gymnop\u{e9}die No. 1",
            title: "Gymnop\u{e9}die No. 1",
            subtitle: Some("Satie"),
            meta: &meta,
            trailing: Some("3:10"),
            ..MediaCardProps::default()
        },
        MediaCardProps {
            cover: None,
            seed: "Nocturne",
            title: "Nocturne in E-flat major, Op. 9 No. 2 \u{2014} Chopin",
            subtitle: Some("Frederic Chopin, arranged for solo piano"),
            meta: &[
                ("Intermediate", ChipTone::Warning),
                ("Piano", ChipTone::Neutral),
                ("Romantic", ChipTone::Info),
            ],
            trailing: Some("4:31"),
            ..MediaCardProps::default()
        },
    ];
    let cols = body.columns(&[1.0; 4], space::CARD_GAP);
    for (col, (props, state)) in
        cols.iter().zip(
            cards
                .iter()
                .zip(["Ready", "Loading", "Missing", "Long title"]),
        )
    {
        draw_styled(state, col.x, col.y, TextStyle::Small, c(theme().text_muted));
        let top = col.y + TextStyle::Small.spec().line_height + space::S8;
        let rect = Rect::new(col.x, top, col.w, media_card_height(col.w, props));
        paint_media_card(rect, Visual::default(), props);
    }
}

/// The Generated covers section: three seeds.
fn generated_covers_section(body: Rect) {
    let seeds = ["Clair de Lune", "The Entertainer", "Gymnop\u{e9}die No. 1"];
    let cols = body.columns(&[1.0; 3], space::CARD_GAP);
    for (col, seed) in cols.iter().zip(seeds) {
        let rect = Rect::new(col.x, col.y, col.w, (col.w / 3.0).min(body.h));
        paint_generated_cover(rect, radius::CARD, seed);
    }
}

/// The Buttons section: kinds by states, then sizes, an icon-only row and a play button.
fn buttons_section(body: Rect) {
    const STATES: [&str; 6] = [
        "Default", "Hover", "Pressed", "Focused", "Disabled", "Loading",
    ];
    const KINDS: [(&str, &str, ButtonKind); 5] = [
        ("Primary", "Play", ButtonKind::Primary),
        ("Secondary", "Save", ButtonKind::Secondary),
        ("Ghost", "Open", ButtonKind::Ghost),
        ("Danger", "Delete", ButtonKind::Danger),
        ("Danger outline", "Reset", ButtonKind::DangerOutline),
    ];
    let p = theme();
    let label_w = 120.0;
    let gap = 12.0;
    let col_w = (body.w - label_w - 6.0 * gap) / 6.0;
    let col_x = |i: usize| body.x + label_w + gap + i as f32 * (col_w + gap);
    for (i, name) in STATES.iter().enumerate() {
        let w = text_width(name, TextStyle::Caption);
        draw_styled(
            name,
            col_x(i) + (col_w - w) / 2.0,
            body.y,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
    let mut y = body.y + 28.0;
    for (name, text, kind) in KINDS {
        draw_styled(name, body.x, y + 12.0, TextStyle::Small, c(p.text_muted));
        for i in 0..STATES.len() {
            let visual = Visual {
                hover: if i == 1 || i == 2 { 1.0 } else { 0.0 },
                pressed: i == 2,
                focused: i == 3,
                disabled: i == 4,
                selected: false,
            };
            let props = ButtonProps {
                label: if i == 5 { "Go" } else { text },
                kind,
                loading: i == 5,
                ..ButtonProps::default()
            };
            paint_button(Rect::new(col_x(i), y, col_w, 48.0), &props, visual);
        }
        y += 48.0 + 8.0;
    }
    y += 4.0;
    draw_rounded_rectangle(body.x, y, body.w, 1.0, 0.0, c(p.border));
    y += 12.0;
    draw_styled(
        "Sizes, icons, loading",
        body.x,
        y,
        TextStyle::Overline,
        c(p.text_muted),
    );
    y += 28.0;
    let mut x = body.x;
    let idle = Visual::default();
    let sized = [
        (
            "Start \u{b7} 56",
            ButtonSize::Large,
            Some(Icon::Play),
            false,
        ),
        ("Resume \u{b7} 48", ButtonSize::Medium, None, false),
        ("Retry \u{b7} 44", ButtonSize::Small, None, false),
        ("Saving\u{2026}", ButtonSize::Medium, None, true),
    ];
    for (label, size, icon, loading) in sized {
        let props = ButtonProps {
            label,
            size,
            icon,
            loading,
            ..ButtonProps::default()
        };
        let w = button_width(&props);
        let h = size.height();
        paint_button(Rect::new(x, y + (56.0 - h) / 2.0, w, h), &props, idle);
        x += w + 16.0;
    }
    paint_icon_button(
        Rect::new(x, y + 4.0, 48.0, 48.0),
        Icon::Settings,
        ButtonKind::Secondary,
        idle,
    );
    x += 48.0 + 16.0;
    paint_icon_button(
        Rect::new(x, y + 4.0, 48.0, 48.0),
        Icon::Close,
        ButtonKind::Ghost,
        idle,
    );
    x += 48.0 + 16.0;
    paint_play_button(x + 28.0, y + 28.0, 56.0, false, idle);
}

/// A muted column heading, like the mockup's "Toggle" / "Checkbox" captions.
fn heading(text: &str, x: f32, y: f32) {
    draw_styled(text, x, y, TextStyle::Small, c(theme().text_muted));
}

/// The Toggles section: off, on, disabled, and on with the focus ring.
fn toggles_section(body: Rect) {
    heading("Toggle", body.x, body.y);
    let focus = Visual {
        focused: true,
        ..Visual::default()
    };
    let disabled = Visual {
        disabled: true,
        ..Visual::default()
    };
    let rows = [
        ("Off", Visual::default(), 0.0),
        ("On", Visual::default(), 1.0),
        ("Disabled", disabled, 0.0),
        ("On \u{b7} focused", focus, 1.0),
    ];
    let mut y = body.y + 36.0;
    for (label, visual, knob) in rows {
        paint_toggle(Rect::new(body.x, y, 320.0, 44.0), visual, knob, label);
        y += 56.0;
    }
}

/// The Text fields section: default, focused, error and the search field.
fn text_fields_section(body: Rect) {
    let col_w = (body.w - space::S24) / 2.0;
    let x2 = body.x + col_w + space::S24;
    let focus = Visual {
        focused: true,
        ..Visual::default()
    };
    let field = |text: &'static str| TextFieldProps {
        text,
        placeholder: "Search songs, lessons\u{2026}",
        caret: false,
        error: None,
    };
    let cell = |label: &str, x: f32, y: f32| {
        heading(label, x, y);
        Rect::new(x, y + 32.0, col_w, 48.0)
    };
    let r = cell("Nickname", body.x, body.y);
    paint_text_field(r, Visual::default(), &field("Midnight Keys"));
    let r = cell("Nickname \u{b7} focused", x2, body.y);
    paint_text_field(
        r,
        focus,
        &TextFieldProps {
            caret: true,
            ..field("Midnight Ke")
        },
    );
    let y2 = body.y + 128.0;
    let r = cell("Song folder \u{b7} error", body.x, y2);
    paint_text_field(
        r,
        Visual::default(),
        &TextFieldProps {
            error: Some("This folder can\u{2019}t be read."),
            ..field("/media/usb/songs")
        },
    );
    let r = cell("Search", x2, y2);
    let r = Rect::new(r.x, r.y + 2.0, r.w, 44.0);
    paint_search_field(r, Visual::default(), &field(""));
    let r = cell("Search \u{b7} with text", body.x, y2 + 128.0);
    let r = Rect::new(r.x, r.y + 2.0, r.w, 44.0);
    paint_search_field(
        r,
        focus,
        &TextFieldProps {
            caret: true,
            ..field("piano")
        },
    );
    let r = cell("Search \u{b7} disabled", x2, y2 + 128.0);
    let r = Rect::new(r.x, r.y + 2.0, r.w, 44.0);
    paint_search_field(
        r,
        Visual {
            disabled: true,
            ..Visual::default()
        },
        &field("piano"),
    );
}

/// The Selection section: checkbox and radio columns, then the segmented control, speed
/// slider and tempo stepper in one row.
fn selection_section(body: Rect) {
    let col_w = (body.w - space::S24) / 2.0;
    let x2 = body.x + col_w + space::S24;
    heading("Checkbox", body.x, body.y);
    let checks = [
        ("Left hand", Check::Off, Visual::default()),
        ("Right hand", Check::On, Visual::default()),
        ("Some tracks", Check::Mixed, Visual::default()),
        (
            "Disabled",
            Check::On,
            Visual {
                disabled: true,
                ..Visual::default()
            },
        ),
    ];
    let mut y = body.y + 32.0;
    for (label, state, visual) in checks {
        paint_checkbox(Rect::new(body.x, y, col_w, 44.0), visual, state, label);
        y += 44.0;
    }
    heading("Radio", x2, body.y);
    let radios = [
        ("Both hands", true, Visual::default()),
        ("Left only", false, Visual::default()),
        ("Right only", false, Visual::default()),
        (
            "Disabled",
            false,
            Visual {
                disabled: true,
                ..Visual::default()
            },
        ),
    ];
    let mut y = body.y + 32.0;
    for (label, selected, visual) in radios {
        paint_radio(Rect::new(x2, y, col_w, 44.0), visual, selected, label);
        y += 44.0;
    }
    controls_row(Rect::new(
        body.x,
        body.y + 32.0 + 4.0 * 44.0 + space::S16,
        body.w,
        0.0,
    ));
}

/// Segmented control, slider and stepper, side by side, as in the mockup.
fn controls_row(at: Rect) {
    let cols = Rect::new(at.x, at.y, at.w, 82.0).columns(&[1.7, 1.2, 1.0], space::S24);
    let idle = Visual::default();
    heading("Segmented", cols[0].x, cols[0].y);
    let seg = Rect::new(cols[0].x, cols[0].y + 30.0, cols[0].w, 52.0);
    paint_segmented(seg, idle, &["Watch", "Practice", "Perform"], 1.0);
    paint_slider_row(cols[1], idle, 0.62, "Speed", "85 %");
    heading("Tempo", cols[2].x, cols[2].y);
    let step = Rect::new(cols[2].x, cols[2].y + 32.0, cols[2].w, 48.0);
    paint_stepper_body(step, true, "120 BPM");
    paint_icon_button(
        Rect::new(step.x, step.y, 48.0, 48.0),
        Icon::Minus,
        ButtonKind::Ghost,
        idle,
    );
    paint_icon_button(
        Rect::new(step.right() - 48.0, step.y, 48.0, 48.0),
        Icon::Plus,
        ButtonKind::Ghost,
        idle,
    );
}

/// Four list rows (default, hover, selected, disabled) and a caption.
fn list_rows_section(body: Rect) {
    let rows = [
        (
            "Gymnop\u{e9}die No. 1",
            "Erik Satie \u{b7} Easy \u{b7} 3:05",
            "92 %",
            0,
            false,
            0.0,
            true,
        ),
        (
            "Prelude in C major, BWV 846 \u{2014} The Well-Tempered Clavier",
            "J. S. Bach \u{b7} Medium \u{b7} 2:20",
            "87 %",
            1,
            false,
            1.0,
            true,
        ),
        (
            "F\u{fc}r Elise",
            "Beethoven \u{b7} Medium \u{b7} 2:55",
            "74 %",
            2,
            true,
            0.0,
            true,
        ),
        (
            "Canon in D",
            "Pachelbel \u{b7} Hard \u{b7} 5:10",
            "New",
            3,
            false,
            0.0,
            false,
        ),
    ];
    let mut y = body.y;
    for (title, sub, trail, idx, selected, hover, enabled) in rows {
        let props = ListRowProps {
            leading: Leading::Initial(title.chars().next().unwrap_or('?'), idx),
            title,
            subtitle: Some(sub),
            trailing: Some(trail),
            selected,
            enabled,
        };
        let visual = Visual {
            hover,
            selected,
            disabled: !enabled,
            ..Visual::default()
        };
        paint_list_row(Rect::new(body.x, y, body.w, 64.0), visual, &props);
        y += 64.0 + space::S12;
    }
    draw_wrapped(
        "Default \u{b7} hover \u{b7} selected (amber hairline) \u{b7} disabled. Long titles end in \u{201c}\u{2026}\u{201d}.",
        body.x,
        y + space::S4,
        body.w,
        TextStyle::Caption,
        c(theme().text_muted),
        Some(2),
    );
}

/// Chips in every tone, then a badge, avatars with and without ring, and stars.
fn chips_section(body: Rect) {
    let chips = [
        ("Connected", ChipTone::Success, true),
        ("12-day streak", ChipTone::Accent, true),
        ("Offline", ChipTone::Warning, true),
        ("Sync failed", ChipTone::Danger, true),
        ("Intermediate", ChipTone::Neutral, true),
        ("Wait mode", ChipTone::Info, true),
    ];
    let (mut x, mut y) = (body.x, body.y);
    for (label, tone, dot) in chips {
        let w = chip_width(label, dot);
        if x + w > body.right() {
            x = body.x;
            y += 36.0 + 10.0;
        }
        chip((x, y), label, tone, dot);
        x += w + 10.0;
    }
    y += 36.0 + space::S24;
    badge_count(body.x + 14.0, y + 24.0, 3);
    badge_count(body.x + 14.0 + 56.0, y + 24.0, 128);
    let r = badge_label(body.x + 130.0, y + 10.0, "NEW");
    avatar(r.right() + 40.0, y + 24.0, 48.0, "MK", 0, None);
    avatar(
        r.right() + 40.0 + 80.0,
        y + 24.0,
        48.0,
        "AL",
        1,
        Some(ChipTone::Success),
    );
    nickname_avatar(r.right() + 40.0 + 160.0, y + 24.0, 48.0, "PianoFox", None);
    nickname_avatar(
        r.right() + 40.0 + 240.0,
        y + 24.0,
        48.0,
        "moonlit_keys",
        Some(ChipTone::Accent),
    );
    y += 48.0 + space::S16;
    star_rating(body.x, y, 24.0, 2, 3);
    star_rating(body.x + 140.0, y, 24.0, 5, 5);
    star_rating(body.x + 340.0, y, 24.0, 0, 3);
    y += 24.0 + space::S12;
    let mut rating = 3;
    star_picker(
        WidgetId::new("gallery.stars"),
        Rect::new(body.x, y, 5.0 * 44.0, 44.0),
        &mut rating,
        5,
        true,
    );
    let mut off = 0;
    star_picker(
        WidgetId::new("gallery.stars.off"),
        Rect::new(body.x + 280.0, y, 5.0 * 44.0, 44.0),
        &mut off,
        5,
        false,
    );
    y += 44.0 + space::S12;
    let half = (body.w - space::S24) / 2.0;
    level_meter(Rect::new(body.x, y, half, 22.0), 0.5);
    level_meter(Rect::new(body.x + half + space::S24, y, half, 22.0), 0.8);
    y += 22.0 + space::S16;
    keys_highlight(Rect::new(body.x, y, 520.0, 120.0), 14, 7, "C4");
}

fn empty_section(body: Rect) {
    empty_state(
        WidgetId::new("gallery.empty"),
        body,
        Icon::Folder,
        "No songs yet",
        "Add a folder with MIDI files, or start with the songs that come with Sonicthesia.",
        Some("Add folder"),
        Some("Use included songs"),
    );
}

fn progress_section(body: Rect) {
    let bar_h = TextStyle::Body.spec().line_height + 10.0 + 6.0;
    progress_bar(
        Rect::new(body.x, body.y, body.w, bar_h),
        34.0 / 82.0,
        ChipTone::Accent,
        Some("Bar 34 of 82"),
        Some("41 %"),
    );
    let y2 = body.y + bar_h + space::S24;
    progress_bar(
        Rect::new(body.x, y2, body.w, bar_h),
        212.0 / 540.0,
        ChipTone::Info,
        Some("Scanning song folders\u{2026}"),
        Some("212 / 540"),
    );
    let d = 96.0;
    let cell = body.w / 3.0;
    let cy = y2 + bar_h + space::S32 + d / 2.0;
    let rings = [
        ("92%", 0.92, ChipTone::Accent, "Accuracy"),
        ("78%", 0.78, ChipTone::Info, "Timing"),
        ("9/15", 9.0 / 15.0, ChipTone::Success, "Goal"),
    ];
    for (i, (text, value, tone, caption)) in rings.into_iter().enumerate() {
        progress_ring(
            body.x + cell * (i as f32 + 0.5),
            cy,
            d,
            value,
            tone,
            text,
            Some(caption),
        );
    }
}

fn chart_section(body: Rect) {
    let p = theme();
    draw_styled(
        "This week",
        body.x,
        body.y,
        TextStyle::Body,
        c(p.text_muted),
    );
    let total = "62 min";
    let w = text_width(total, TextStyle::Body);
    draw_styled(
        total,
        body.right() - w,
        body.y,
        TextStyle::Body,
        c(p.text_muted),
    );
    let top = TextStyle::Body.spec().line_height + space::S12;
    bar_chart_week(
        Rect::new(body.x, body.y + top, body.w, body.h - top),
        [7, 12, 9, 15, 5, 11, 0],
        ["M", "T", "W", "T", "F", "S", "S"],
        3,
    );
}

fn skeleton_section(body: Rect) {
    let mut y = body.y;
    for widths in [(0.7, 0.4), (0.55, 0.3), (0.8, 0.45)] {
        skeleton_row(Rect::new(body.x, y, body.w, 64.0), widths);
        y += 64.0 + space::S12;
    }
    draw_wrapped(
        "Shown after 300 ms; pulse stops with Reduce motion.",
        body.x,
        body.bottom() - 24.0,
        body.w,
        TextStyle::Caption,
        c(theme().text_muted),
        Some(1),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_ids_and_sections_fit_the_canvas() {
        let ids: Vec<_> = GalleryPage::ALL.iter().map(|p| p.id()).collect();
        assert_eq!(
            ids,
            [
                "controls", "display", "media", "overlays", "settings", "stage", "code"
            ]
        );
        let area = Rect::new(0.0, 0.0, crate::gfx::VIRTUAL_W, crate::gfx::VIRTUAL_H);
        for page in GalleryPage::ALL {
            for r in section_rects(page, area) {
                assert!(
                    r.bottom() <= area.bottom() && r.right() <= area.right(),
                    "{page:?}"
                );
            }
        }
    }
}

#[cfg(test)]
mod headless {
    use super::*;
    use crate::gfx;
    use crate::ui::kit::{self, FrameInput};
    use neothesia_core::design::studio::ThemeKind;

    /// Runs every page in every theme through a headless egui context (no GPU) and returns
    /// the number of shapes produced.
    fn draw_all_pages() -> usize {
        let mut total = 0;
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for page in GalleryPage::ALL {
                kit::reset();
                let ctx = egui::Context::default();
                ctx.set_fonts(gfx::font_definitions());
                let mut shapes = 0;
                // Two passes: fonts apply from the second pass, and tweens/overlays settle.
                for _ in 0..2 {
                    let raw = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(gfx::VIRTUAL_W, gfx::VIRTUAL_H),
                        )),
                        ..Default::default()
                    };
                    let mut out = crate::ui::theme::with_theme(kind, || {
                        ctx.run_ui(raw, |ui| {
                            gfx::begin_frame(ui.ctx());
                            gfx::set_virtual_camera(crate::gfx::VIRTUAL_W);
                            kit::begin_frame_with(FrameInput::default());
                            draw_gallery(page, Rect::new(0.0, 0.0, gfx::VIRTUAL_W, gfx::VIRTUAL_H));
                            kit::end_frame();
                            gfx::end_frame();
                        })
                    });
                    out.textures_delta.clear();
                    shapes = out.shapes.len();
                }
                assert!(shapes > 0, "{page:?} in {kind:?} drew nothing");
                total += shapes;
            }
        }
        kit::reset();
        total
    }

    #[test]
    fn gallery_draws_every_page_in_every_theme_without_panic() {
        assert!(draw_all_pages() > 0);
    }

    #[test]
    fn gallery_draws_every_page_in_every_theme_with_reduce_motion() {
        let total = crate::ui::theme::with_reduce_motion(true, draw_all_pages);
        assert!(total > 0);
    }
}

#[cfg(test)]
mod snapshot {
    use super::*;
    use crate::gfx;
    use crate::ui::kit::{self, FrameInput};
    use neothesia_core::design::studio::ThemeKind;

    /// Writes `design/studio-stage/0b/gallery-<page>-<theme>.png` through an offscreen wgpu
    /// render. Ignored by default (needs a GPU or software Vulkan adapter); see
    /// docs/superpowers/notes/2026-12-20-screenshot-harness.md.
    #[test]
    #[ignore = "needs a GPU or software GL adapter; writes PNGs, see docs/superpowers/notes/2026-12-20-screenshot-harness.md"]
    fn write_kit_gallery_pngs() {
        let out =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../design/studio-stage/0b");
        std::fs::create_dir_all(&out).unwrap();
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for page in GalleryPage::ALL {
                kit::reset();
                let image = crate::ui::theme::with_theme(kind, || {
                    let mut harness = egui_kittest::Harness::builder()
                        .with_size(egui::vec2(gfx::VIRTUAL_W, gfx::VIRTUAL_H))
                        .with_pixels_per_point(1.0)
                        .wgpu()
                        .build_ui(|ui| {
                            let ctx = ui.ctx().clone();
                            ctx.set_fonts(gfx::font_definitions());
                            gfx::begin_frame(&ctx);
                            gfx::set_virtual_camera(crate::gfx::VIRTUAL_W);
                            kit::begin_frame_with(FrameInput::default());
                            draw_gallery(page, Rect::new(0.0, 0.0, gfx::VIRTUAL_W, gfx::VIRTUAL_H));
                            kit::end_frame();
                            gfx::end_frame();
                        });
                    harness.run();
                    harness.render().expect("offscreen render")
                });
                image
                    .save(out.join(format!("gallery-{}-{}.png", page.id(), kind.id())))
                    .unwrap();
            }
        }
    }
}
