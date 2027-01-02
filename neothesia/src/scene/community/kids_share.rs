//! Sharing a kids game or course: a form any scene can draw over itself. It makes the account
//! first when there is none, then asks for the title, the age and the rights tick.
//!
//! The owner keeps a `KidsShareForm`, calls [`KidsShareForm::render`] from its `render` and
//! [`KidsShareForm::update`] from its `update`, before anything else that takes account
//! answers, and drops it when `update` says how it ended. The form reads the draft from disk
//! and writes the title and age back to it: save the draft before making the form and read it
//! again when it ends.

use std::path::{Path, PathBuf};

use community_proto::api::ItemKind;
use kids_pack::{Pack, PackKind};
use neothesia_core::design::studio::{TextStyle, radius, space};

use super::nickname_form::NicknameForm;
use super::user_message;
use super::view::{self, DialogAction, nickname_dialog, recovery_dialog};
use crate::community::client::ClientError;
use crate::community::server_url::server_url;
use crate::community::share::{ShareItem, prepare_kids_share};
use crate::community::{Op, Request, Response};
use crate::context::Context;
use crate::gfx::{draw_circle, draw_styled, draw_styled_ellipsized, text_width, wrap_lines};
use crate::kids_packs;
use crate::scene::kids::pack_tile;
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width};
use crate::ui::kit::display::{ChipTone, tone_color};
use crate::ui::kit::focus;
use crate::ui::kit::form::{FormModal, form_modal, form_modal_bare, form_modal_bare_rect};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::interact;
use crate::ui::kit::text_input::{TextInput, text_field};
use crate::ui::kit::toggle::{Check, paint_checkbox};
use crate::ui::layout::Rect;
use crate::ui::shell::content_rect;
use crate::ui::theme::{c, theme};

pub const KIDS_RIGHTS_TEXT: &str = "I have the right to share this tune: I wrote it, or it is \
     an old tune that belongs to everyone.";
pub const NAME_NOTE: &str = "Please do not put a child\u{2019}s name in the title.";
const SHARED_TEXT: &str = "Other families can now add it. Share it again after a change, and \
     they will be offered the update.";
const HEADING: &str = "Share with the community";
const AGES: [(u8, &str); 4] = [
    (3, "3 and up"),
    (4, "4 and up"),
    (5, "5 and up"),
    (6, "6 and up"),
];

const FORM_W: f32 = 880.0;
const SHARED_W: f32 = 760.0;
const MESSAGE_W: f32 = 640.0;
const TILE: f32 = 88.0;
const CHECK: f32 = 24.0;
const FIELD_H: f32 = 56.0;
const BADGE: f32 = 120.0;

/// How the form ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KidsShareEnd {
    /// Back to what was there.
    Closed,
    /// Open Community on the "For kids" tab.
    SeeInCommunity,
}

enum Step {
    /// The form cannot go on: no server in this build, or the draft cannot be read.
    Stopped(&'static str),
    /// Looking up the account of this computer's key.
    Checking(Option<String>),
    Nickname(NicknameForm),
    Recovery(String),
    Form,
    Shared,
}

/// What was clicked, carried from `render` to `update`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    Close,
    Retry,
    Share,
    CreateAccount,
    RecoverySaved,
    See,
}

pub struct KidsShareForm {
    data_dir: PathBuf,
    draft: Option<Pack>,
    step: Step,
    title: TextInput,
    age: u8,
    rights: bool,
    sending: bool,
    error: Option<String>,
    /// The signed-in nickname, as far as known.
    nick: Option<String>,
    /// The nickname this draft was shared under before.
    shared_as: Option<String>,
    act: Option<Act>,
    focus_pending: bool,
}

/// "Course, 5 stones", as the community lists it.
fn what(pack: &Pack) -> String {
    match (pack.kind, pack.stones.len()) {
        (PackKind::Game, _) => "Game".into(),
        (PackKind::Course, 1) => "Course, 1 stone".into(),
        (PackKind::Course, n) => format!("Course, {n} stones"),
    }
}

/// The line under the form for a refused upload.
fn share_error(error: &ClientError) -> String {
    use community_proto::api::ApiErrorCode;
    match error {
        ClientError::Api(e) if e.code == ApiErrorCode::Struck => {
            "This was removed after a report and can't be shared again".into()
        }
        ClientError::Api(e) if e.code == ApiErrorCode::InvalidFile => {
            "The server refused this. Check the title and the stones.".into()
        }
        e => user_message(e),
    }
}

impl KidsShareForm {
    pub fn new(ctx: &mut Context, draft_id: &str) -> Self {
        let data_dir = crate::utils::config_root().unwrap_or_default();
        let nick = ctx.community.account.as_ref().map(|a| a.nickname.clone());
        let (form, request) = Self::open(
            &data_dir,
            draft_id,
            server_url().is_some(),
            nick,
            ctx.community.has_key,
        );
        if let Some(request) = request {
            ctx.community.submit(request);
        }
        form
    }

    fn open(
        data_dir: &Path,
        draft_id: &str,
        server: bool,
        nick: Option<String>,
        has_key: bool,
    ) -> (Self, Option<Request>) {
        let draft = kids_packs::load_draft(data_dir, draft_id)
            .map_err(|e| log::warn!("Could not read the draft to share: {e}"))
            .ok();
        let step = match &draft {
            _ if !server => Step::Stopped(crate::wording::here(
                "Community isn't available in this build.",
                "This page has no community server.",
            )),
            None => Step::Stopped("This could not be opened. Close and try again."),
            Some(_) if nick.is_some() => Step::Form,
            Some(_) if has_key => Step::Checking(None),
            Some(_) => Step::Nickname(NicknameForm::new()),
        };
        let request = matches!(step, Step::Checking(_)).then_some(Request::LoadAccount);
        let form = Self {
            title: TextInput::new(80, "Title")
                .with_text(draft.as_ref().map_or("", |d| d.title.as_str())),
            age: draft.as_ref().map_or(3, |d| d.age),
            rights: false,
            sending: false,
            error: None,
            nick,
            shared_as: kids_packs::shared_as(data_dir, draft_id),
            act: None,
            focus_pending: true,
            data_dir: data_dir.to_path_buf(),
            draft,
            step,
        };
        (form, request)
    }

    /// Answers this form is waiting for.
    fn wants(&self, response: &Response) -> bool {
        match response {
            Response::Shared(item) => {
                self.sending
                    && item.kind == ItemKind::KidsPack
                    && item.id.split_once('/').map(|(_, id)| id)
                        == self.draft.as_ref().map(|d| d.id.as_str())
            }
            Response::Failed { op: Op::Share, .. } => self.sending,
            Response::Account { .. }
            | Response::NoAccount
            | Response::Failed {
                op: Op::Account, ..
            } => matches!(self.step, Step::Checking(_) | Step::Nickname(_)),
            _ => false,
        }
    }

    fn apply(&mut self, response: Response) {
        match response {
            Response::Shared(item) => {
                self.sending = false;
                if let Some(draft) = &self.draft
                    && let Err(e) =
                        kids_packs::mark_shared(&self.data_dir, &draft.id, &item.uploader)
                {
                    log::warn!("{e}");
                }
                self.shared_as = Some(item.uploader);
                self.step = Step::Shared;
            }
            Response::Failed {
                op: Op::Share,
                error,
            } => {
                self.sending = false;
                self.error = Some(share_error(&error));
            }
            Response::Account {
                account,
                recovery_code,
                ..
            } => {
                self.nick = Some(account.nickname);
                self.step = match recovery_code {
                    Some(code) => Step::Recovery(code),
                    None => Step::Form,
                };
            }
            Response::NoAccount => self.step = Step::Nickname(NicknameForm::new()),
            Response::Failed {
                op: Op::Account,
                error,
            } => match &mut self.step {
                Step::Nickname(form) => form.apply_error(&error),
                step => *step = Step::Checking(Some(user_message(&error))),
            },
            _ => {}
        }
    }

    /// Keep the title and age in the draft.
    fn save(&mut self) -> Result<(), String> {
        let Some(draft) = &mut self.draft else {
            return Ok(());
        };
        let title = self.title.text.trim();
        if draft.title == title && draft.age == self.age {
            return Ok(());
        }
        // Read again: only these two are the form's to change.
        let mut fresh = kids_packs::load_draft(&self.data_dir, &draft.id)?;
        fresh.title = title.to_string();
        fresh.age = self.age;
        kids_packs::save_draft(&self.data_dir, &fresh)?;
        *draft = fresh;
        Ok(())
    }

    fn can_share(&self) -> bool {
        self.rights && !self.title.text.trim().is_empty() && !self.sending
    }

    fn submit(&mut self) -> Option<Request> {
        if !self.can_share() {
            return None;
        }
        let id = self.draft.as_ref()?.id.clone();
        if let Err(e) = self.save() {
            log::warn!("Could not save the title and age: {e}");
            self.error = Some("The title has characters that can't be used. Type it again.".into());
            return None;
        }
        match prepare_kids_share(&self.data_dir, &id) {
            Ok((pack, mut meta)) => {
                meta.rights_confirmed = true;
                self.sending = true;
                self.error = None;
                Some(Request::Share {
                    item: ShareItem::KidsPack(pack),
                    meta,
                })
            }
            Err(e) => {
                log::warn!("The draft cannot be shared: {e}");
                self.error = Some("Some stones are not finished. Go back and check them.".into());
                None
            }
        }
    }

    fn close(&mut self) -> Option<KidsShareEnd> {
        if self.sending {
            return None;
        }
        if let Err(e) = self.save() {
            log::warn!("Could not save the title and age: {e}");
        }
        Some(KidsShareEnd::Closed)
    }

    fn perform(&mut self, act: Act) -> (Option<Request>, Option<KidsShareEnd>) {
        match act {
            Act::Close => (None, self.close()),
            Act::See => (None, Some(KidsShareEnd::SeeInCommunity)),
            Act::Share => (self.submit(), None),
            Act::Retry => {
                self.step = Step::Checking(None);
                (Some(Request::LoadAccount), None)
            }
            Act::CreateAccount => match &mut self.step {
                Step::Nickname(form) => (form.submit(), None),
                _ => (None, None),
            },
            Act::RecoverySaved => {
                self.step = Step::Form;
                (None, None)
            }
        }
    }

    pub fn update(&mut self, ctx: &mut Context) -> Option<KidsShareEnd> {
        for response in ctx.community.poll_where(|r| self.wants(r)) {
            self.apply(response);
        }
        // Another page may have taken the lookup's answer.
        if let Some(account) = &ctx.community.account {
            self.nick = Some(account.nickname.clone());
            if matches!(self.step, Step::Checking(_)) {
                self.step = Step::Form;
            }
        }
        let (request, end) = self.act.take().map_or((None, None), |a| self.perform(a));
        if let Some(request) = request {
            ctx.community.submit(request);
        }
        end
    }

    pub fn render(&mut self, _ctx: &mut Context) {
        self.draw();
    }

    /// Draw the step's dialog and remember what was clicked.
    pub(crate) fn draw(&mut self) {
        let act = match &mut self.step {
            Step::Stopped(message) => message_dialog(message, None),
            Step::Checking(None) => message_dialog("Looking up your account\u{2026}", None),
            Step::Checking(Some(error)) => message_dialog(error, Some("Try again")),
            Step::Nickname(form) => match nickname_dialog(form) {
                DialogAction::Submit => Some(Act::CreateAccount),
                DialogAction::Cancel => Some(Act::Close),
                DialogAction::None => None,
            },
            Step::Recovery(code) => recovery_dialog(code).then_some(Act::RecoverySaved),
            Step::Form => self.form(),
            Step::Shared => shared_dialog(),
        };
        if act.is_some() {
            self.act = act;
        }
    }

    fn again(&self) -> bool {
        self.shared_as.is_some() && self.shared_as == self.nick
    }

    fn form(&mut self) -> Option<Act> {
        let Some(draft) = &self.draft else {
            return None;
        };
        let (picture, kind_line) = (draft.picture, what(draft));
        let body_w = form_modal_bare_rect(content_rect(), FORM_W, 0.0).w - 2.0 * space::S32;
        let rights = wrap_lines(
            KIDS_RIGHTS_TEXT,
            TextStyle::Body,
            body_w - CHECK - space::S16,
            None,
        );
        let error = self.error.as_deref().map(|m| view::error_lines(m, body_w));
        let note = wrap_lines(NAME_NOTE, TextStyle::Body, body_w, None);
        let error_h = error.as_ref().map(|l| view::error_row_h(l.len()));
        let lay = |body: Rect| form_rects(body, rights.len(), note.len(), error_h);
        let height = lay(Rect::new(0.0, 0.0, body_w, 0.0)).height;
        let id = dlg_id("form");
        let editable = !self.sending;
        let again = self.again();
        let mut act = None;
        let res = form_modal_bare(id, FORM_W, editable, height, |body| {
            let p = theme();
            let r = lay(body);
            pack_tile(r.tile, picture, radius::CARD);
            let tx = r.tile.right() + space::S20;
            let w = body.right() - tx;
            let h2 = TextStyle::H2.spec().line_height;
            let top = r.tile.y + (TILE - h2 - TextStyle::Body.spec().line_height) / 2.0;
            draw_styled_ellipsized(HEADING, tx, top, w, TextStyle::H2, c(p.text));
            draw_styled_ellipsized(
                &kind_line,
                tx,
                top + h2,
                w,
                TextStyle::Body,
                c(p.text_muted),
            );

            if std::mem::take(&mut self.focus_pending) {
                focus::focus(id.with("title"));
            }
            label(r.title, "Title, for grown-ups");
            let entered =
                text_field(id.with("title"), r.title, &mut self.title, None, editable).clicked;
            label(r.ages, "From what age?");
            let each = (r.ages.w - 3.0 * space::S12) / 4.0;
            for (i, (age, text)) in AGES.iter().enumerate() {
                let rect = Rect::new(
                    r.ages.x + i as f32 * (each + space::S12),
                    r.ages.y,
                    each,
                    r.ages.h,
                );
                let kind = if *age == self.age {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                };
                let props = ButtonProps {
                    enabled: editable,
                    ..dialog_button(text, kind)
                };
                if button(id.with("age").with(u32::from(*age)), rect, &props).clicked {
                    self.age = *age;
                }
            }

            // The whole text ticks the box.
            let mut res = interact(id.with("rights"), r.rights, editable, true);
            res.visual.disabled = !editable;
            if res.clicked {
                self.rights = !self.rights;
            }
            let state = if self.rights { Check::On } else { Check::Off };
            let line = TextStyle::Body.spec().line_height;
            let boxed = Rect::new(r.rights.x, r.rights.y + (line - CHECK) / 2.0, CHECK, CHECK);
            paint_checkbox(boxed, res.visual, state, "");
            for (i, text) in rights.iter().enumerate() {
                draw_styled(
                    text,
                    r.rights.x + CHECK + space::S16,
                    r.rights.y + i as f32 * line,
                    TextStyle::Body,
                    c(p.text),
                );
            }
            for (i, text) in note.iter().enumerate() {
                draw_styled(
                    text,
                    r.note.x,
                    r.note.y + i as f32 * line,
                    TextStyle::Body,
                    c(p.text_muted),
                );
            }
            if let (Some(rect), Some(lines)) = (r.error, &error) {
                view::paint_error_row(rect, lines);
            }

            let name = match (self.sending, again) {
                (true, _) => "Sharing...",
                (false, true) => "Share the update",
                (false, false) => "Share",
            };
            let share = ButtonProps {
                loading: self.sending,
                enabled: self.can_share() || self.sending,
                ..dialog_button(name, ButtonKind::Primary)
            };
            // Wide enough for both words, so it does not change size while sending.
            let idle = if again { "Share the update" } else { "Share" };
            let share_w = ["Sharing...", idle]
                .map(|label| {
                    button_width(&ButtonProps {
                        loading: true,
                        ..dialog_button(label, ButtonKind::Primary)
                    })
                })
                .into_iter()
                .fold(0.0, f32::max);
            let share_rect = Rect::new(r.actions.x, r.actions.y, share_w, r.actions.h);
            let cancel = ButtonProps {
                enabled: editable,
                ..dialog_button("Cancel", ButtonKind::Secondary)
            };
            let cancel_rect = Rect::new(
                share_rect.right() + space::S16,
                r.actions.y,
                button_width(&cancel),
                r.actions.h,
            );
            if button(id.with("share"), share_rect, &share).clicked || (entered && self.can_share())
            {
                act = Some(Act::Share);
            }
            if button(id.with("cancel"), cancel_rect, &cancel).clicked {
                act = Some(Act::Close);
            }
        });
        if act.is_none() && res.dismissed {
            act = Some(Act::Close);
        }
        act
    }
}

fn dlg_id(name: &str) -> WidgetId {
    WidgetId::new("kids-share").with(name)
}

fn dialog_button(label: &str, kind: ButtonKind) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    }
}

fn label(field: Rect, text: &str) {
    let h = TextStyle::BodyStrong.spec().line_height;
    draw_styled_ellipsized(
        text,
        field.x,
        field.y - space::S8 - h,
        field.w,
        TextStyle::BodyStrong,
        c(theme().text),
    );
}

struct FormRects {
    tile: Rect,
    title: Rect,
    ages: Rect,
    rights: Rect,
    note: Rect,
    error: Option<Rect>,
    actions: Rect,
    height: f32,
}

fn form_rects(
    body: Rect,
    rights_lines: usize,
    note_lines: usize,
    error_h: Option<f32>,
) -> FormRects {
    let line = TextStyle::Body.spec().line_height;
    let label_h = TextStyle::BodyStrong.spec().line_height + space::S8;
    let tile = Rect::new(body.x, body.y, TILE, TILE);
    let title = Rect::new(
        body.x,
        tile.bottom() + space::S24 + label_h,
        body.w,
        FIELD_H,
    );
    let ages = Rect::new(
        body.x,
        title.bottom() + space::S24 + label_h,
        body.w,
        FIELD_H,
    );
    let rights = Rect::new(
        body.x,
        ages.bottom() + space::S24,
        body.w,
        (rights_lines as f32 * line).max(44.0),
    );
    let note = Rect::new(
        body.x,
        rights.bottom() + space::S20,
        body.w,
        note_lines as f32 * line,
    );
    let mut y = note.bottom() + space::S24;
    let error = error_h.map(|h| Rect::new(body.x, y, body.w, h));
    if let Some(r) = error {
        y = r.bottom() + space::S20;
    }
    let actions = Rect::new(body.x, y, body.w, FIELD_H);
    FormRects {
        tile,
        title,
        ages,
        rights,
        note,
        error,
        actions,
        height: actions.bottom() - body.y,
    }
}

/// A line and Close, with `retry` beside it when there is something to try again.
fn message_dialog(message: &str, retry: Option<&str>) -> Option<Act> {
    let spec = FormModal {
        title: HEADING.into(),
        width: MESSAGE_W,
        dismissable: true,
    };
    let w = MESSAGE_W.min(content_rect().w - 2.0 * space::S32) - 2.0 * space::S32;
    let lines = wrap_lines(message, TextStyle::Body, w, None);
    let line = TextStyle::Body.spec().line_height;
    let text_h = lines.len() as f32 * line;
    let id = dlg_id("message");
    let mut act = None;
    let res = form_modal(id, &spec, text_h + space::S24 + FIELD_H, |body| {
        for (i, text) in lines.iter().enumerate() {
            draw_styled(
                text,
                body.x,
                body.y + i as f32 * line,
                TextStyle::Body,
                c(theme().text),
            );
        }
        let y = body.y + text_h + space::S24;
        let close = dialog_button("Close", ButtonKind::Secondary);
        let mut x = body.right() - button_width(&close);
        if button(
            id.with("close"),
            Rect::new(x, y, button_width(&close), FIELD_H),
            &close,
        )
        .clicked
        {
            act = Some(Act::Close);
        }
        if let Some(name) = retry {
            let props = dialog_button(name, ButtonKind::Primary);
            x -= space::S16 + button_width(&props);
            if button(
                id.with("retry"),
                Rect::new(x, y, button_width(&props), FIELD_H),
                &props,
            )
            .clicked
            {
                act = Some(Act::Retry);
            }
        }
    });
    if res.dismissed {
        act = Some(Act::Close);
    }
    act
}

fn shared_dialog() -> Option<Act> {
    let w = SHARED_W.min(content_rect().w - 2.0 * space::S32) - 2.0 * space::S32;
    let lines = wrap_lines(SHARED_TEXT, TextStyle::Body, w - 2.0 * space::S16, None);
    let line = TextStyle::Body.spec().line_height;
    let h2 = TextStyle::H2.spec().line_height;
    let text_h = lines.len() as f32 * line;
    let height = space::S16
        + BADGE
        + space::S24
        + h2
        + space::S16
        + text_h
        + space::S24
        + FIELD_H
        + space::S16;
    let id = dlg_id("shared");
    let mut act = None;
    let res = form_modal_bare(id, SHARED_W, true, height, |body| {
        let p = theme();
        let mid = body.x + body.w / 2.0;
        let cy = body.y + space::S16 + BADGE / 2.0;
        draw_circle(mid, cy, BADGE / 2.0, tone_color(ChipTone::Success));
        draw_icon(Icon::Check, mid, cy, 72.0, c(p.on_accent));
        let mut y = body.y + space::S16 + BADGE + space::S24;
        let title = "Shared";
        draw_styled(
            title,
            mid - text_width(title, TextStyle::H2) / 2.0,
            y,
            TextStyle::H2,
            c(p.text),
        );
        y += h2 + space::S16;
        for text in &lines {
            draw_styled(
                text,
                mid - text_width(text, TextStyle::Body) / 2.0,
                y,
                TextStyle::Body,
                c(p.text_muted),
            );
            y += line;
        }
        y += space::S24;
        let see = dialog_button("See it in Community", ButtonKind::Primary);
        let back = dialog_button("Back to editing", ButtonKind::Secondary);
        let (sw, bw) = (button_width(&see), button_width(&back));
        let x = mid - (sw + space::S16 + bw) / 2.0;
        if button(id.with("see"), Rect::new(x, y, sw, FIELD_H), &see).clicked {
            act = Some(Act::See);
        }
        let back_rect = Rect::new(x + sw + space::S16, y, bw, FIELD_H);
        if button(id.with("back"), back_rect, &back).clicked {
            act = Some(Act::Close);
        }
    });
    if res.dismissed {
        act = Some(Act::Close);
    }
    act
}

#[cfg(test)]
pub(crate) mod tests;
