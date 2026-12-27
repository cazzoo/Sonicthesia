//! The Add and Share dialogs of a light plug-in.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::plugins::{AddForm, Fetched, PluginShareForm, kind_chip};
use super::view::{dialog_props, error_lines, error_row_h, modal_body_w, paint_error_row};
use crate::gfx::{draw_rounded_rectangle, draw_styled, draw_styled_ellipsized, wrap_lines};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{ButtonKind, ButtonProps, button, button_width};
use crate::ui::kit::code_editor::code_editor;
use crate::ui::kit::display::{CHIP_H, chip, chip_width};
use crate::ui::kit::form::{FormModal, form_modal};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::text_input::text_field;
use crate::ui::kit::toggle::{Check, checkbox};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const ADD_W: f32 = 760.0;
const CODE_W: f32 = 1000.0;
const SHARE_W: f32 = 720.0;
const CODE_H: f32 = 560.0;
const GAP: f32 = 20.0;
const LINE_GAP: f32 = 14.0;
const ACTIONS_GAP: f32 = space::S8 + GAP;
const BUTTON_H: f32 = size::CONTROL;
const BUTTON_GAP: f32 = space::S12;
const ICON: f32 = 24.0;
const ROW_PAD: f32 = space::S20;
const ROW_MIN_H: f32 = 88.0;

/// The label beside the box that lets a plug-in be shared.
pub const PLUGIN_RIGHTS: &str = "I made this plug-in, or I may share it";
/// What the player is told before adding: what it can and cannot do.
pub const CAN: [(bool, &str); 3] = [
    (true, "Sends messages to the keyboard you choose"),
    (false, "Cannot open your files or go online"),
    (false, "Cannot see your profile, songs or scores"),
];
pub const WARNING: &str = "Some messages can change a keyboard\u{2019}s own settings. Add plug-ins from people you trust.";
const WAITING: &str = "Reading the plug-in...";

fn dlg_id(name: &str) -> WidgetId {
    WidgetId::new("community-plugin").with(name)
}

fn small_h() -> f32 {
    TextStyle::Small.spec().line_height
}

fn body_h() -> f32 {
    TextStyle::Body.spec().line_height
}

fn strong_h() -> f32 {
    TextStyle::BodyStrong.spec().line_height
}

fn lines_of(text: &str, style: TextStyle, w: f32) -> Vec<String> {
    wrap_lines(text, style, w, None)
}

fn paint_lines(lines: &[String], r: Rect, style: TextStyle, muted: bool) {
    let p = theme();
    let color = if muted { p.text_muted } else { p.text };
    for (i, l) in lines.iter().enumerate() {
        let y = r.y + i as f32 * style.spec().line_height;
        draw_styled(l, r.x, y, style, c(color));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddAction {
    None,
    Add,
    Report,
    Cancel,
}

/// Where the Add dialog's parts go.
#[derive(Debug, Clone, PartialEq)]
pub struct AddRects {
    pub facts: Rect,
    pub can: [Rect; 3],
    pub warning: Rect,
    pub status: Option<Rect>,
    pub add: Rect,
    pub see: Rect,
    pub report: Rect,
    pub cancel: Rect,
    pub height: f32,
}

fn add_button_label(form: &AddForm) -> &'static str {
    match (form.installing, form.update) {
        (true, _) => "Adding...",
        (false, true) => "Update",
        (false, false) => "Add",
    }
}

fn add_status(form: &AddForm) -> Option<(String, bool)> {
    match (&form.fetched, &form.error) {
        (Fetched::Failed(m), _) => Some((m.clone(), true)),
        (_, Some(m)) => Some((m.clone(), true)),
        (Fetched::Waiting, _) => Some((WAITING.to_string(), false)),
        _ => None,
    }
}

pub fn add_rects(body: Rect, form: &AddForm) -> AddRects {
    let mut y = body.y;
    let facts = Rect::new(body.x, y, body.w, CHIP_H.max(small_h()));
    y = facts.bottom() + GAP;
    let text_w = body.w - ICON - LINE_GAP;
    let can = CAN.map(|(_, text)| {
        let h = lines_of(text, TextStyle::Body, text_w).len() as f32 * body_h();
        let r = Rect::new(body.x, y, body.w, h);
        y = r.bottom() + LINE_GAP;
        r
    });
    y += GAP - LINE_GAP;
    let h = lines_of(WARNING, TextStyle::Small, body.w).len() as f32 * small_h();
    let warning = Rect::new(body.x, y, body.w, h);
    y = warning.bottom() + GAP;
    let status = add_status(form).map(|(m, failed)| {
        let h = if failed {
            error_row_h(error_lines(&m, body.w).len())
        } else {
            small_h()
        };
        let r = Rect::new(body.x, y, body.w, h);
        y = r.bottom() + GAP;
        r
    });
    y += ACTIONS_GAP - GAP;
    let mut x = body.x;
    let mut place = |w: f32| {
        let r = Rect::new(x, y, w, BUTTON_H);
        x = r.right() + BUTTON_GAP;
        r
    };
    let width = |label: &str, loading: bool| {
        button_width(&ButtonProps {
            loading,
            ..dialog_props(label, ButtonKind::Secondary)
        })
    };
    // Wide enough for "Adding..." too, so the buttons beside it do not move.
    let add = place(width("Adding...", true).max(width("Update", false)));
    let see = place(width(form.see_label(), false));
    let report = place(width("Report", false));
    let cancel = place(width("Cancel", false));
    AddRects {
        facts,
        can,
        warning,
        status,
        add,
        see,
        report,
        cancel,
        height: cancel.bottom() - body.y,
    }
}

/// The dialog before a plug-in is added, or its code. Add never installs without it.
pub fn add_dialog(form: &mut AddForm) -> AddAction {
    if form.show_code {
        code_view(form);
        return AddAction::None;
    }
    let verb = if form.update { "Update" } else { "Add" };
    let spec = FormModal {
        title: format!("{verb} \u{201c}{}\u{201d}?", form.item.title),
        width: ADD_W,
        dismissable: !form.installing,
    };
    let w = modal_body_w(&spec);
    let height = add_rects(Rect::new(0.0, 0.0, w, 0.0), form).height;
    let id = dlg_id("add");
    let mut action = AddAction::None;
    let mut see = false;
    let res = form_modal(id, &spec, height, |body| {
        let p = theme();
        let r = add_rects(body, form);
        let chip_label = kind_chip(&form.item.tags);
        let mut facts_w = r.facts.w;
        if let Some((label, tone)) = chip_label {
            let cw = chip_width(label, false);
            chip((r.facts.right() - cw, r.facts.y), label, tone, false);
            facts_w -= cw + space::S16;
        }
        draw_styled_ellipsized(
            &form.facts(),
            r.facts.x,
            r.facts.y + (r.facts.h - small_h()) / 2.0,
            facts_w,
            TextStyle::Small,
            c(p.text_muted),
        );
        for ((yes, text), rect) in CAN.iter().zip(r.can) {
            let (icon, color) = if *yes {
                (Icon::Check, p.success)
            } else {
                (Icon::Close, p.text_muted)
            };
            draw_icon(
                icon,
                rect.x + ICON / 2.0,
                rect.y + body_h() / 2.0,
                ICON,
                c(color),
            );
            let tx = rect.x + ICON + LINE_GAP;
            let lines = lines_of(text, TextStyle::Body, rect.right() - tx);
            paint_lines(
                &lines,
                Rect::new(tx, rect.y, rect.right() - tx, rect.h),
                TextStyle::Body,
                false,
            );
        }
        paint_lines(
            &lines_of(WARNING, TextStyle::Small, r.warning.w),
            r.warning,
            TextStyle::Small,
            true,
        );
        if let (Some(rect), Some((message, failed))) = (r.status, add_status(form)) {
            if failed {
                paint_error_row(rect, &error_lines(&message, rect.w));
            } else {
                draw_styled(&message, rect.x, rect.y, TextStyle::Small, c(p.text_muted));
            }
        }
        let add = button(
            id.with("add"),
            r.add,
            &ButtonProps {
                loading: form.installing,
                enabled: form.can_add() || form.installing,
                ..dialog_props(add_button_label(form), ButtonKind::Primary)
            },
        );
        let ready = matches!(form.fetched, Fetched::Ready { .. });
        see = button(
            id.with("see"),
            r.see,
            &ButtonProps {
                enabled: ready,
                ..dialog_props(form.see_label(), ButtonKind::Secondary)
            },
        )
        .clicked;
        let report = button(
            id.with("report"),
            r.report,
            &dialog_props("Report", ButtonKind::Secondary),
        );
        let cancel = button(
            id.with("cancel"),
            r.cancel,
            &ButtonProps {
                enabled: !form.installing,
                ..dialog_props("Cancel", ButtonKind::Secondary)
            },
        );
        if add.clicked {
            action = AddAction::Add;
        } else if report.clicked {
            action = AddAction::Report;
        } else if cancel.clicked {
            action = AddAction::Cancel;
        }
    });
    form.show_code |= see;
    if action == AddAction::None && res.dismissed {
        action = AddAction::Cancel;
    }
    action
}

fn code_view(form: &mut AddForm) {
    let what = if form.see_label() == "See the blocks" {
        "blocks, as code,"
    } else {
        "code"
    };
    let spec = FormModal {
        title: format!("The {what} of \u{201c}{}\u{201d}", form.item.title),
        width: CODE_W,
        dismissable: true,
    };
    let id = dlg_id("code");
    let mut back = false;
    let res = form_modal(id, &spec, CODE_H + ACTIONS_GAP + BUTTON_H, |body| {
        let editor = Rect::new(body.x, body.y, body.w, CODE_H);
        code_editor(id.with("editor"), editor, &mut form.code, None, true);
        let props = dialog_props("Back", ButtonKind::Secondary);
        let w = button_width(&props);
        let r = Rect::new(body.right() - w, editor.bottom() + ACTIONS_GAP, w, BUTTON_H);
        back = button(id.with("back"), r, &props).clicked;
    });
    if back || res.dismissed {
        form.show_code = false;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareAction {
    Publish,
    SaveFile,
    Close,
}

/// A way to share: what it is, a sentence under it and its button.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WayRects {
    pub row: Rect,
    pub text: Rect,
    pub button: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PluginShareRects {
    /// Absent without a server.
    pub community: Option<WayRects>,
    /// Absent without a server and for a plug-in from the community.
    pub rights: Option<Rect>,
    pub file: WayRects,
    pub keyboard_title: Rect,
    pub hint: Rect,
    pub field: Rect,
    pub error: Option<Rect>,
    pub close: Rect,
    pub height: f32,
}

const COMMUNITY_TITLE: &str = "To the community";
const COMMUNITY_HINT: &str = "Every player can find it and add it";
const COPY_HINT: &str = "It came from the community, so it can't be shared there again";
const FILE_TITLE: &str = "As a file";
const FILE_HINT: &str = "Send it yourself. Works without the community";
const KEYBOARD_TITLE: &str = "For which keyboards?";
const KEYBOARD_HINT: &str = "Players whose keyboard name contains these words will see it first.";

fn community_hint(form: &PluginShareForm) -> &'static str {
    if form.community_copy() {
        COPY_HINT
    } else {
        COMMUNITY_HINT
    }
}

fn way_rects(x: f32, y: f32, w: f32, hint: &str, button_w: f32) -> WayRects {
    let button_x = x + w - ROW_PAD - button_w;
    let text_x = x + ROW_PAD;
    let text_w = (button_x - space::S16 - text_x).max(0.0);
    let text_h = strong_h() + lines_of(hint, TextStyle::Small, text_w).len() as f32 * small_h();
    let h = ROW_MIN_H.max(text_h + 2.0 * space::S16);
    let row = Rect::new(x, y, w, h);
    WayRects {
        row,
        text: Rect::new(text_x, y + (h - text_h) / 2.0, text_w, text_h),
        button: Rect::new(button_x, y + (h - BUTTON_H) / 2.0, button_w, BUTTON_H),
    }
}

pub fn plugin_share_rects(body: Rect, form: &PluginShareForm) -> PluginShareRects {
    let width = |label: &str, loading: bool| {
        button_width(&ButtonProps {
            loading,
            ..dialog_props(label, ButtonKind::Secondary)
        })
    };
    let button_w = width("Sharing...", true).max(width("Save the file", false));
    let mut y = body.y;
    let community = form.server.then(|| {
        let r = way_rects(body.x, y, body.w, community_hint(form), button_w);
        y = r.row.bottom() + space::S12;
        r
    });
    let rights = (form.server && !form.community_copy()).then(|| {
        let r = Rect::new(body.x, y, body.w, size::HIT_MIN);
        y = r.bottom() + space::S12;
        r
    });
    let file = way_rects(body.x, y, body.w, FILE_HINT, button_w);
    y = file.row.bottom() + GAP + space::S8;
    let keyboard_title = Rect::new(body.x, y, body.w, strong_h());
    y = keyboard_title.bottom();
    let h = lines_of(KEYBOARD_HINT, TextStyle::Small, body.w).len() as f32 * small_h();
    let hint = Rect::new(body.x, y, body.w, h);
    y = hint.bottom() + space::S12;
    let field = Rect::new(body.x, y, body.w, BUTTON_H);
    y = field.bottom() + GAP;
    let error = form.error.as_ref().map(|m| {
        let r = Rect::new(body.x, y, body.w, error_row_h(error_lines(m, body.w).len()));
        y = r.bottom() + GAP;
        r
    });
    y += ACTIONS_GAP - GAP;
    let close_w = width("Close", false);
    let close = Rect::new(body.right() - close_w, y, close_w, BUTTON_H);
    PluginShareRects {
        community,
        rights,
        file,
        keyboard_title,
        hint,
        field,
        error,
        close,
        height: close.bottom() - body.y,
    }
}

fn paint_way(r: WayRects, title: &str, hint: &str) {
    let p = theme();
    draw_rounded_rectangle(
        r.row.x,
        r.row.y,
        r.row.w,
        r.row.h,
        radius::CONTROL,
        c(p.surface),
    );
    draw_styled_ellipsized(
        title,
        r.text.x,
        r.text.y,
        r.text.w,
        TextStyle::BodyStrong,
        c(p.text),
    );
    let below = Rect::new(r.text.x, r.text.y + strong_h(), r.text.w, r.text.h);
    paint_lines(
        &lines_of(hint, TextStyle::Small, r.text.w),
        below,
        TextStyle::Small,
        true,
    );
}

/// The Share dialog of one plug-in: to the community or as a file.
pub fn plugin_share_dialog(form: &mut PluginShareForm) -> Option<ShareAction> {
    let spec = FormModal {
        title: format!("Share \u{201c}{}\u{201d}", form.name()),
        width: SHARE_W,
        dismissable: !form.submitting,
    };
    let w = modal_body_w(&spec);
    let height = plugin_share_rects(Rect::new(0.0, 0.0, w, 0.0), form).height;
    let id = dlg_id("share");
    let mut action = None;
    let res = form_modal(id, &spec, height, |body| {
        let p = theme();
        let r = plugin_share_rects(body, form);
        if let Some(way) = r.community {
            paint_way(way, COMMUNITY_TITLE, community_hint(form));
            if !form.community_copy() {
                let label = if form.submitting {
                    "Sharing..."
                } else {
                    "Share"
                };
                let share = button(
                    id.with("publish"),
                    way.button,
                    &ButtonProps {
                        loading: form.submitting,
                        enabled: form.can_share() || form.submitting,
                        ..dialog_props(label, ButtonKind::Primary)
                    },
                );
                if share.clicked {
                    action = Some(ShareAction::Publish);
                }
            }
        }
        if let Some(rect) = r.rights {
            let mut tick = if form.rights { Check::On } else { Check::Off };
            checkbox(
                id.with("rights"),
                rect,
                &mut tick,
                PLUGIN_RIGHTS,
                !form.submitting,
            );
            form.rights = tick == Check::On;
        }
        paint_way(r.file, FILE_TITLE, FILE_HINT);
        let save = button(
            id.with("save"),
            r.file.button,
            &dialog_props("Save the file", ButtonKind::Secondary),
        );
        if save.clicked {
            action = Some(ShareAction::SaveFile);
        }
        draw_styled_ellipsized(
            KEYBOARD_TITLE,
            r.keyboard_title.x,
            r.keyboard_title.y,
            r.keyboard_title.w,
            TextStyle::BodyStrong,
            c(p.text),
        );
        paint_lines(
            &lines_of(KEYBOARD_HINT, TextStyle::Small, r.hint.w),
            r.hint,
            TextStyle::Small,
            true,
        );
        text_field(
            id.with("keyboard"),
            r.field,
            &mut form.keyboard,
            None,
            !form.submitting,
        );
        if let (Some(rect), Some(message)) = (r.error, form.error.as_deref()) {
            paint_error_row(rect, &error_lines(message, rect.w));
        }
        let close = button(
            id.with("close"),
            r.close,
            &ButtonProps {
                enabled: !form.submitting,
                ..dialog_props("Close", ButtonKind::Secondary)
            },
        );
        if close.clicked {
            action = Some(ShareAction::Close);
        }
    });
    if action.is_none() && res.dismissed {
        action = Some(ShareAction::Close);
    }
    action
}
