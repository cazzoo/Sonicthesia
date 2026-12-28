//! The Settings page's layout and painting: the header, the inner list of sections, and the
//! chosen section in a scroll area. Pure of `Context`: it says what the player chose, so tests
//! can drive it headless.

use std::path::PathBuf;

use neothesia_core::design::studio::{TextStyle, size, space};

use super::data::{SettingsSection, Values, section_description};
use super::{about, appearance, audio, community, devices, folders, general, midi, piano_sound};
use crate::gfx::{KeyCode, draw_styled, draw_wrapped, ellipsize, wrap_lines};
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width};
use crate::ui::kit::containers::{nav_item, nav_item_min_width, page_header, scroll_area_on};
use crate::ui::kit::display::paint_card;
use crate::ui::kit::form::{FormModal, form_modal};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::interact::{pop_pointer_clip, push_pointer_clip};
use crate::ui::kit::overlay::{ConfirmSpec, OverlayResult, Overlays};
use crate::ui::kit::text_input::{TextInput, text_field};
use crate::ui::kit::toggle::toggle;
use crate::ui::kit::{WidgetId, focus};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const LIST_W: f32 = 280.0;
const LIST_W_RAIL: f32 = 232.0;
const LIST_PAD: f32 = 12.0;
const ITEM_H: f32 = 52.0;
const ITEM_GAP: f32 = 4.0;
const BODY_MAX_W: f32 = 1080.0;
/// Piano sound's two columns of cards are wider than the other sections' single column.
const PIANO_BODY_MAX_W: f32 = 1160.0;
/// Room for the scroll bar to the right of the cards.
const SCROLL_GUTTER: f32 = 20.0;
const TITLE_GAP: f32 = 6.0;
const BODY_GAP: f32 = space::S24;
const END_PAD: f32 = space::S24;
const SUBTITLE: &str = "Changes apply right away.";

/// The spacing of the wide layout and of the rail layout (below 1600 px).
struct Metrics {
    pad_x: f32,
    pad_top: f32,
    header_gap: f32,
    col_gap: f32,
    list_w: f32,
}

/// The list is `base` wide, or wider when a section name would not fit whole at the active
/// text size.
fn list_width(base: f32) -> f32 {
    let widest = SettingsSection::ALL
        .iter()
        .map(|s| nav_item_min_width(s.label()))
        .fold(0.0, f32::max);
    base.max(widest + 2.0 * LIST_PAD)
}

fn metrics(rail: bool) -> Metrics {
    if rail {
        Metrics {
            pad_x: 48.0,
            pad_top: 40.0,
            header_gap: 22.0,
            col_gap: 28.0,
            list_w: list_width(LIST_W_RAIL),
        }
    } else {
        Metrics {
            pad_x: space::PAGE_X,
            pad_top: space::PAGE_TOP,
            header_gap: 28.0,
            col_gap: 40.0,
            list_w: list_width(LIST_W),
        }
    }
}

pub fn id(name: &str) -> WidgetId {
    WidgetId::new("settings").with(name)
}

/// One scroll area per section, so a section change starts at the top.
pub fn scroll_id(section: SettingsSection) -> WidgetId {
    id("scroll").with(section)
}

/// What the page needs from the scene to draw.
pub struct Props {
    pub section: SettingsSection,
    /// Below the rail width: a narrower list and tighter spacing.
    pub rail: bool,
    /// A song is paused into Settings: the header offers Back, which resumes it.
    pub back: bool,
    /// What the sections show, read outside `render`.
    pub values: Values,
}

/// What the player chose this frame.
#[derive(Default)]
pub struct Outcome {
    pub section: Option<SettingsSection>,
    pub interactions: Vec<SettingsInteraction>,
}

/// The question an open confirm dialog asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Confirm {
    Reset,
    /// Removing an imported sound bank, by its file.
    RemoveBank(PathBuf),
    /// Removing the song folder at this index of the player's folders.
    RemoveFolder(usize),
    /// Forgetting the account on this computer.
    Forget,
    DeleteAccount,
    /// Removing another computer from the space, by its key.
    RemoveDevice(String),
    DeleteSpace,
    DeleteProfile(String),
    /// Deleting a light plug-in, by its key.
    DeleteLightPlugin(String),
}

/// State the page keeps between frames.
#[derive(Default)]
pub struct SettingsUi {
    pub overlays: Overlays,
    /// What the open dialog, if any, is for.
    pub confirm: Option<Confirm>,
    /// The microphone sensitivity slider moved and has not been released: its release saves.
    pub sensitivity_dragging: bool,
    /// The Piano sound section's banks, instruments and preview state.
    pub piano: piano_sound::PianoSound,
    /// The Community section's restore field.
    pub community: community::CommunityUi,
    /// The field of the "Rename this computer" form while it is open.
    pub rename: Option<TextInput>,
    /// The form's field takes the focus at its first frame.
    pub rename_focus: bool,
    /// Local profile creation and rename fields.
    pub profile_create: Option<TextInput>,
    pub profile_rename: Option<(String, TextInput)>,
    /// The plug-ins offered by the open Change menu.
    pub offered: Vec<String>,
}

impl SettingsUi {
    /// Asks before a destructive change; answering Reset sends [`SettingsInteraction::ResetSettings`].
    pub fn ask_reset(&mut self) {
        self.confirm = Some(Confirm::Reset);
        self.overlays.open_confirm(ConfirmSpec {
            title: "Reset all settings?".into(),
            body: "Theme, sound, device options and volumes go back to their defaults. Your songs, progress and account stay."
                .into(),
            primary: "Reset".into(),
            secondary: Some("Cancel".into()),
            danger: true,
            icon: Some(Icon::Retry),
        });
    }

    fn ask(&mut self, confirm: Confirm, title: String, body: &str, primary: &str, icon: Icon) {
        self.confirm = Some(confirm);
        self.overlays.open_confirm(ConfirmSpec {
            title,
            body: body.into(),
            primary: primary.into(),
            secondary: Some("Cancel".into()),
            danger: true,
            icon: Some(icon),
        });
    }

    /// Asks before a song folder leaves the library; the files stay.
    pub fn ask_remove_folder(&mut self, index: usize, name: &str) {
        self.ask(
            Confirm::RemoveFolder(index),
            format!("Remove \u{201c}{name}\u{201d}?"),
            "Its songs leave your library. The files stay on your computer.",
            "Remove",
            Icon::Folder,
        );
    }

    /// Asks before a light plug-in is deleted.
    pub fn ask_delete_plugin(&mut self, key: &str, name: &str) {
        self.ask(
            Confirm::DeleteLightPlugin(key.to_string()),
            format!("Delete \u{201c}{name}\u{201d}?"),
            "Keyboards that use it will have no lights.",
            "Delete",
            Icon::Trash,
        );
    }

    /// Asks before this computer forgets the account.
    pub fn ask_forget(&mut self) {
        self.ask(
            Confirm::Forget,
            "Forget this account?".into(),
            "This computer signs out. Your account stays on the server; restore it with your recovery code.",
            "Forget",
            Icon::Logout,
        );
    }

    /// Opens the form that renames this computer.
    pub fn open_rename(&mut self, name: &str) {
        self.rename = Some(TextInput::new(DEVICE_NAME_CHARS, "Computer name").with_text(name));
        self.rename_focus = true;
    }

    /// Asks before another computer is removed.
    pub fn ask_remove_device(&mut self, key: &str, name: &str) {
        self.ask(
            Confirm::RemoveDevice(key.to_string()),
            format!("Remove \u{201c}{name}\u{201d}?"),
            "It stops syncing and can't reach your space any more. What is on it stays there.",
            "Remove",
            Icon::Trash,
        );
    }

    /// Asks before the online space is deleted.
    pub fn ask_delete_space(&mut self) {
        self.ask(
            Confirm::DeleteSpace,
            "Delete your online space?".into(),
            "Scores and songs online are deleted. This computer keeps everything. Places you bought stay yours.",
            "Delete",
            Icon::Trash,
        );
    }

    /// Asks before a non-active local profile is removed from the registry (its data stays).
    pub fn ask_delete_profile(&mut self, id: &str, name: &str) {
        self.ask(
            Confirm::DeleteProfile(id.to_string()),
            format!("Remove {name}?"),
            "The profile will be removed from this list. Its local data is kept on disk.",
            "Remove",
            Icon::Trash,
        );
    }

    /// Asks before the account is deleted from the server.
    pub fn ask_delete_account(&mut self, nickname: &str) {
        self.ask(
            Confirm::DeleteAccount,
            "Delete your account?".into(),
            &format!(
                "{nickname} and its scores are deleted from the server. This cannot be undone."
            ),
            "Delete account",
            Icon::Trash,
        );
    }

    /// Whether a confirm dialog is open.
    #[cfg(test)]
    pub fn confirming(&self) -> Option<Confirm> {
        self.confirm.clone().filter(|_| self.overlays.is_open())
    }
}

/// Where the next card of a section goes: one below the other, the card gap between them.
pub(super) struct Cards {
    x: f32,
    y: f32,
    w: f32,
}

impl Cards {
    pub fn new(rect: Rect) -> Self {
        Self {
            x: rect.x,
            y: rect.y,
            w: rect.w,
        }
    }

    /// The next card, `h` high.
    pub fn next(&mut self, h: f32) -> Rect {
        let r = Rect::new(self.x, self.y, self.w, h);
        self.y = r.bottom() + space::CARD_GAP;
        r
    }

    /// Where something outside the cards goes, below the last one.
    pub fn free(&self) -> Rect {
        Rect::new(self.x, self.y, self.w, 0.0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub header: Rect,
    pub list: Rect,
    /// The scroll area: the section's title and its cards.
    pub body: Rect,
}

pub fn layout(content: Rect, rail: bool) -> Layout {
    let m = metrics(rail);
    let header_h =
        TextStyle::H1.spec().line_height + TITLE_GAP + TextStyle::Body.spec().line_height;
    let header = Rect::new(
        content.x + m.pad_x,
        content.y + m.pad_top,
        (content.w - 2.0 * m.pad_x).max(0.0),
        header_h,
    );
    let top = header.bottom() + m.header_gap;
    let n = SettingsSection::ALL.len() as f32;
    let list_h = 2.0 * LIST_PAD + n * ITEM_H + (n - 1.0) * ITEM_GAP;
    let list = Rect::new(header.x, top, m.list_w, list_h);
    let x = list.right() + m.col_gap;
    let body = Rect::new(
        x,
        top,
        (header.right() - x).max(0.0),
        (content.bottom() - m.pad_top - top).max(0.0),
    );
    Layout { header, list, body }
}

/// The rect of a section's row in the list.
pub fn item_rect(list: Rect, section: SettingsSection) -> Rect {
    let i = SettingsSection::ALL
        .iter()
        .position(|s| *s == section)
        .unwrap_or(0) as f32;
    Rect::new(
        list.x + LIST_PAD,
        list.y + LIST_PAD + i * (ITEM_H + ITEM_GAP),
        (list.w - 2.0 * LIST_PAD).max(0.0),
        ITEM_H,
    )
}

/// The width the cards of the section get in a scroll area `view_w` wide.
fn body_width(section: SettingsSection, view_w: f32) -> f32 {
    let max = if section == SettingsSection::PianoSound {
        PIANO_BODY_MAX_W
    } else {
        BODY_MAX_W
    };
    (view_w - SCROLL_GUTTER).clamp(0.0, max)
}

fn description_lines(section: SettingsSection, w: f32) -> Vec<String> {
    wrap_lines(section_description(section), TextStyle::Body, w, None)
}

/// The title and its description, above the cards.
fn title_height(section: SettingsSection, w: f32) -> f32 {
    let lines = description_lines(section, w).len() as f32;
    TextStyle::H2.spec().line_height + TITLE_GAP + lines * TextStyle::Body.spec().line_height
}

/// The height of the section's cards at width `w`.
fn body_height(section: SettingsSection, ui: &SettingsUi, values: &Values, w: f32) -> f32 {
    match section {
        SettingsSection::General => general::height(values, w),
        SettingsSection::Appearance => appearance::height(values, w),
        SettingsSection::Accessibility => appearance::accessibility_height(values, w),
        SettingsSection::About => about::height(values, w),
        SettingsSection::Devices => devices::height(values, w),
        SettingsSection::Midi => midi::height(w),
        SettingsSection::Audio => audio::height(values, w),
        SettingsSection::PianoSound => piano_sound::height(&ui.piano, values, w),
        SettingsSection::SongFolders => folders::height(values, w),
        SettingsSection::Community => community::height(values, w),
        SettingsSection::Profiles => values.profiles.len() as f32 * PROFILE_ROW_STEP + 136.0,
    }
}

const PROFILE_ROW_STEP: f32 = 84.0;
const PROFILE_ROW_H: f32 = 72.0;
const KIDS_LABEL: &str = "Kids mode";
/// The kit toggle's track and the gap before its label.
const TOGGLE_LEAD: f32 = 52.0 + space::S12;

fn profile_button(label: &str, kind: ButtonKind) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Small,
        ..ButtonProps::default()
    }
}

/// Where the parts of one player's row sit.
struct ProfileRow {
    card: Rect,
    switch: Rect,
    rename: Rect,
    delete: Option<Rect>,
    /// The "Kids mode" toggle; only where Delete is (not Default, not the player playing).
    kids: Option<Rect>,
    /// The width left of the buttons for the name.
    name_w: f32,
}

fn profile_row(rect: Rect, index: usize, deletable: bool) -> ProfileRow {
    let card = Rect::new(
        rect.x,
        rect.y + index as f32 * PROFILE_ROW_STEP,
        rect.w,
        PROFILE_ROW_H,
    );
    let mut right = card.right() - space::S16;
    let mut place = |label, kind| {
        let w = button_width(&profile_button(label, kind));
        right -= w;
        let r = Rect::new(
            right,
            card.y + (card.h - size::HIT_MIN) / 2.0,
            w,
            size::HIT_MIN,
        );
        right -= space::S8;
        r
    };
    let switch = place("Switch", ButtonKind::Primary);
    let rename = place("Rename", ButtonKind::Secondary);
    let delete = deletable.then(|| place("Delete", ButtonKind::DangerOutline));
    let kids = delete.map(|delete| {
        let w = TOGGLE_LEAD + crate::gfx::text_width(KIDS_LABEL, TextStyle::Small);
        Rect::new(delete.x - space::S16 - w, delete.y, w, delete.h)
    });
    let leftmost = kids.or(delete).unwrap_or(rename).x;
    ProfileRow {
        card,
        switch,
        rename,
        delete,
        kids,
        name_w: (leftmost - space::S12 - card.x - 20.0).max(0.0),
    }
}

/// The name field and its button under the `players` rows.
fn profile_create_rects(rect: Rect, players: usize) -> (Rect, Rect) {
    let y = rect.y + players as f32 * PROFILE_ROW_STEP + space::S8;
    let w = button_width(&profile_button("Create profile", ButtonKind::Primary));
    let field_w = (rect.w - w - space::S12).clamp(0.0, 420.0);
    let field = Rect::new(rect.x, y, field_w, 48.0);
    let button = Rect::new(
        field.right() + space::S12,
        y + (field.h - size::HIT_MIN) / 2.0,
        w,
        size::HIT_MIN,
    );
    (field, button)
}

/// Draw the local profile manager. Profile directories are retained when an entry is removed.
fn draw_profiles(ui: &mut SettingsUi, values: &Values, rect: Rect, out: &mut Outcome) {
    use crate::gfx::{draw_styled, draw_wrapped};
    use crate::ui::theme::{c, theme};
    use neothesia_core::design::studio::TextStyle;

    for (index, profile) in values.profiles.iter().enumerate() {
        let playing = profile.id == values.active_profile_id;
        let places = profile_row(rect, index, profile.id != "default" && !playing);
        let row = places.card;
        paint_card(row, true);
        // The two lines are centred, whatever the text size.
        let name_h = TextStyle::BodyStrong.spec().line_height;
        let name_y = row.y + (row.h - name_h - TextStyle::Caption.spec().line_height) / 2.0;
        draw_styled(
            &ellipsize(&profile.name, TextStyle::BodyStrong, places.name_w),
            row.x + 20.0,
            name_y,
            TextStyle::BodyStrong,
            c(theme().text),
        );
        let detail = if playing {
            "Playing now"
        } else if profile.id == "default" {
            "Legacy profile"
        } else {
            "Local profile"
        };
        draw_styled(
            detail,
            row.x + 20.0,
            name_y + name_h,
            TextStyle::Caption,
            c(theme().text_muted),
        );

        // The player already playing has nothing to switch to; the space keeps rows aligned.
        if !playing
            && button(
                id("profile-switch").with(&profile.id),
                places.switch,
                &profile_button("Switch", ButtonKind::Primary),
            )
            .clicked
        {
            out.interactions
                .push(SettingsInteraction::SwitchLocalProfile(profile.id.clone()));
        }
        if button(
            id("profile-rename").with(&profile.id),
            places.rename,
            &profile_button("Rename", ButtonKind::Secondary),
        )
        .clicked
        {
            ui.profile_rename = Some((
                profile.id.clone(),
                TextInput::new(40, "New profile name").with_text(&profile.name),
            ));
        }
        if let Some(delete) = places.delete
            && button(
                id("profile-delete").with(&profile.id),
                delete,
                &profile_button("Delete", ButtonKind::DangerOutline),
            )
            .clicked
        {
            ui.ask_delete_profile(&profile.id, &profile.name);
        }
        if let Some(rect) = places.kids {
            let mut on = profile.kids;
            if toggle(
                id("profile-kids").with(&profile.id),
                rect,
                &mut on,
                KIDS_LABEL,
                true,
            )
            .clicked
            {
                out.interactions
                    .push(SettingsInteraction::SetLocalProfileKids(
                        profile.id.clone(),
                        on,
                    ));
            }
        }
    }

    let (field_rect, create_rect) = profile_create_rects(rect, values.profiles.len());
    let create = ui
        .profile_create
        .get_or_insert_with(|| TextInput::new(40, "Player name"));
    text_field(id("profile-create-name"), field_rect, create, None, true);
    if button(
        id("profile-create"),
        create_rect,
        &ButtonProps {
            enabled: !create.text.trim().is_empty(),
            ..profile_button("Create profile", ButtonKind::Primary)
        },
    )
    .clicked
    {
        out.interactions
            .push(SettingsInteraction::CreateLocalProfile(
                create.text.trim().to_string(),
            ));
        create.text.clear();
    }
    draw_wrapped(
        "Each profile has its own settings, library, progress and recordings. MIDI instrument banks and SF2/SF3 sound banks remain shared.",
        rect.x,
        field_rect.y + 62.0,
        rect.w,
        TextStyle::Caption,
        c(theme().text_muted),
        None,
    );
    let mut rename_result = None;
    let mut dismiss_rename = false;
    if let Some((profile_id, field)) = ui.profile_rename.as_mut() {
        let profile_name = values
            .profiles
            .iter()
            .find(|p| p.id == *profile_id)
            .map(|p| p.name.as_str())
            .unwrap_or("profile");
        let modal = crate::ui::kit::form::FormModal {
            title: format!("Rename {profile_name}"),
            width: 520.0,
            dismissable: true,
        };
        let response =
            crate::ui::kit::form::form_modal(id("profile-rename-modal"), &modal, 112.0, |body| {
                text_field(
                    id("profile-rename-field"),
                    Rect::new(body.x, body.y, body.w, 48.0),
                    field,
                    None,
                    true,
                );
                let save = ButtonProps {
                    enabled: !field.text.trim().is_empty(),
                    ..profile_button("Save name", ButtonKind::Primary)
                };
                let w = button_width(&save);
                if button(
                    id("profile-rename-save"),
                    Rect::new(body.right() - w, body.y + 60.0, w, size::HIT_MIN),
                    &save,
                )
                .clicked
                {
                    rename_result = Some((profile_id.clone(), field.text.trim().to_string()));
                    dismiss_rename = true;
                }
            });
        dismiss_rename |= response.dismissed;
    }
    if let Some((profile_id, name)) = rename_result {
        out.interactions
            .push(SettingsInteraction::RenameLocalProfile(profile_id, name));
    }
    if dismiss_rename {
        ui.profile_rename = None;
    }
}

/// Draw the section's cards into `rect`.
fn draw_body(
    section: SettingsSection,
    ui: &mut SettingsUi,
    values: &Values,
    rect: Rect,
    out: &mut Outcome,
) {
    match section {
        SettingsSection::General => general::draw(ui, values, rect, out),
        SettingsSection::Appearance => appearance::draw(values, rect, out),
        SettingsSection::Accessibility => appearance::draw_accessibility(values, rect, out),
        SettingsSection::About => about::draw(values, rect, out),
        SettingsSection::Devices => devices::draw(ui, values, rect, out),
        SettingsSection::Midi => midi::draw(ui, values, rect, out),
        SettingsSection::Audio => audio::draw(values, rect, out),
        SettingsSection::PianoSound => piano_sound::draw(ui, values, rect, out),
        SettingsSection::SongFolders => folders::draw(ui, values, rect, out),
        SettingsSection::Community => community::draw(ui, values, rect, out),
        SettingsSection::Profiles => draw_profiles(ui, values, rect, out),
    }
}

/// The longest computer name the server takes.
const DEVICE_NAME_CHARS: usize = 40;
const RENAME_W: f32 = 520.0;

/// The "Rename this computer" form, over the page.
fn rename_form(ui: &mut SettingsUi, out: &mut Outcome) {
    let Some(mut field) = ui.rename.take() else {
        return;
    };
    let spec = FormModal {
        title: "Rename this computer".into(),
        width: RENAME_W,
        dismissable: true,
    };
    let button_h = ButtonSize::Medium.height();
    let body_h = button_h + space::S24 + button_h;
    let form = id("rename_form");
    let mut done = false;
    let focus_field = std::mem::take(&mut ui.rename_focus);
    let res = form_modal(form, &spec, body_h, |body| {
        if focus_field {
            focus::focus(form.with("name"));
        }
        let entered = text_field(
            form.with("name"),
            Rect::new(body.x, body.y, body.w, button_h),
            &mut field,
            None,
            true,
        )
        .clicked;
        let name = field.text.trim().to_string();
        let y = body.y + button_h + space::S24;
        let props = |label, kind, enabled| ButtonProps {
            label,
            kind,
            size: ButtonSize::Medium,
            enabled,
            ..Default::default()
        };
        let save = props("Save", ButtonKind::Primary, !name.is_empty());
        let cancel = props("Cancel", ButtonKind::Secondary, true);
        let save_w = button_width(&save);
        let cancel_w = button_width(&cancel);
        let save_rect = Rect::new(body.right() - save_w, y, save_w, button_h);
        let cancel_rect = Rect::new(save_rect.x - space::S12 - cancel_w, y, cancel_w, button_h);
        let saved = button(form.with("save"), save_rect, &save).clicked;
        if button(form.with("cancel"), cancel_rect, &cancel).clicked {
            done = true;
        }
        if (saved || entered) && !name.is_empty() {
            out.interactions
                .push(SettingsInteraction::RenameDevice(name));
            done = true;
        }
    });
    if !done && !res.dismissed {
        ui.rename = Some(field);
    }
}

/// Draw the page inside `content`; returns what the player chose.
pub fn draw(ui: &mut SettingsUi, p: &Props, content: Rect) -> Outcome {
    // An open dialog or select takes Escape before the page does.
    ui.overlays.handle_escape();
    push_pointer_clip(content);
    let pal = theme();
    let lay = layout(content, p.rail);
    let mut out = Outcome::default();

    let head = page_header(
        id("header"),
        lay.header,
        "Settings",
        Some(SUBTITLE),
        p.back,
        &[],
    );
    if head.back {
        out.interactions.push(SettingsInteraction::Back);
    }

    paint_card(lay.list, true);
    for s in SettingsSection::ALL {
        let active = s == p.section;
        if nav_item(
            id("section").with(s),
            item_rect(lay.list, s),
            s.icon(),
            s.label(),
            active,
            None,
        )
        .clicked
            && !active
        {
            out.section = Some(s);
        }
    }

    let w = body_width(p.section, lay.body.w);
    let title_h = title_height(p.section, w);
    let body_h = body_height(p.section, ui, &p.values, w);
    let content_h = title_h + BODY_GAP + body_h + END_PAD;
    scroll_area_on(
        scroll_id(p.section),
        lay.body,
        content_h,
        pal.bg,
        |origin| {
            let h2 = TextStyle::H2.spec().line_height;
            draw_styled(
                p.section.label(),
                origin.x,
                origin.y,
                TextStyle::H2,
                c(pal.text),
            );
            draw_wrapped(
                section_description(p.section),
                origin.x,
                origin.y + h2 + TITLE_GAP,
                w,
                TextStyle::Body,
                c(pal.text_muted),
                None,
            );
            let body = Rect::new(origin.x, origin.y + title_h + BODY_GAP, w, body_h);
            draw_body(p.section, ui, &p.values, body, &mut out);
        },
    );

    rename_form(ui, &mut out);
    match ui.overlays.draw() {
        Some(OverlayResult::DialogPrimary) => match ui.confirm.take() {
            Some(Confirm::Reset) => out.interactions.push(SettingsInteraction::ResetSettings),
            Some(Confirm::RemoveBank(path)) => out
                .interactions
                .push(SettingsInteraction::PianoSoundRemove(path)),
            Some(Confirm::RemoveFolder(i)) => out
                .interactions
                .push(SettingsInteraction::RemoveSongDirectory(i)),
            Some(Confirm::DeleteLightPlugin(key)) => out
                .interactions
                .push(SettingsInteraction::LightPluginDelete(key)),
            Some(Confirm::Forget) => out.interactions.push(SettingsInteraction::ForgetAccount),
            Some(Confirm::DeleteAccount) => {
                out.interactions.push(SettingsInteraction::DeleteAccount)
            }
            Some(Confirm::RemoveDevice(key)) => out
                .interactions
                .push(SettingsInteraction::RemoveDevice(key)),
            Some(Confirm::DeleteSpace) => out.interactions.push(SettingsInteraction::DeleteSpace),
            Some(Confirm::DeleteProfile(id)) => out
                .interactions
                .push(SettingsInteraction::DeleteLocalProfile(id)),
            None => {}
        },
        Some(OverlayResult::DialogSecondary | OverlayResult::DialogDismissed) => ui.confirm = None,
        _ => {}
    }
    pop_pointer_clip();
    // Last, so an open overlay or a focused widget that claimed Escape keeps it. The LUMI
    // options take it before the page goes Back.
    if focus::consume_unclaimed(KeyCode::Escape) {
        out.interactions.push(if p.values.lumi.is_some() {
            SettingsInteraction::ShowLumiOptions(None)
        } else if p.section == SettingsSection::Devices && p.values.plugins.is_some() {
            SettingsInteraction::ShowLightPlugins(false)
        } else {
            SettingsInteraction::Back
        });
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::controls;
    use ::devices::mic::MicStatus;
    use ::devices::{Capabilities, DeviceId, DeviceInfo, DeviceKind, DeviceSettings};
    use neothesia_core::config::{
        ColourModeV1, ComputerKeyboardChoice, ComputerKeyboardLayout, LumiSettingsV1, MicSettingsV1,
    };
    use neothesia_core::design::studio::ThemeKind;

    use super::super::data::{AccountView, BuiltIn, CommunityView, FolderRowView, ScanView};
    use super::*;
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{at, frame, keys, press, release};

    pub(crate) fn content(window: f32) -> Rect {
        let side = if window >= 1600.0 {
            size::SIDEBAR
        } else {
            size::SIDEBAR_RAIL
        };
        Rect::new(0.0, 0.0, window - side, crate::gfx::VIRTUAL_H)
    }

    fn fixture(
        name: &str,
        kind: DeviceKind,
        caps: bool,
        enabled: bool,
        connected: bool,
    ) -> (DeviceInfo, DeviceSettings, bool) {
        (
            DeviceInfo {
                id: DeviceId(name.into()),
                name: name.into(),
                kind,
                capabilities: Capabilities {
                    lights: caps,
                    pressure: caps,
                },
            },
            DeviceSettings {
                enabled,
                game_sound: true,
            },
            connected,
        )
    }

    /// A setup with every row filled: public-domain pieces, invented keyboards.
    pub(crate) fn sample_values() -> Values {
        use super::super::data::{MicView, device_rows, glance_rows};
        let device = crate::ui::shell::DeviceStatus {
            name: "Digital Piano".into(),
            detail: String::new(),
            connected: true,
        };
        let mic = MicSettingsV1 {
            latency_ms: 38.0,
            noise_floor_db: -52.0,
            sensitivity_db: 2.0,
            calibrated: true,
            ..Default::default()
        };
        Values {
            note_style: Default::default(),
            glance: glance_rows(
                &device,
                None,
                Some("Concert Grand"),
                ThemeKind::Dark,
                "Modern",
                2,
                Some(148),
            ),
            piano_theme: "Modern".into(),
            text_scale: 100,
            settings_file: "~/Library/Application Support/neothesia/settings.ron".into(),
            devices: device_rows(&[
                fixture("Digital Piano", DeviceKind::Midi, false, true, true),
                fixture("LUMI Keys", DeviceKind::Lumi, true, true, true),
                fixture("Stage Piano 88", DeviceKind::Midi, false, true, false),
            ]),
            mic: MicView {
                device: DeviceSettings {
                    enabled: true,
                    game_sound: true,
                },
                settings: mic,
                status: MicStatus::Running,
                level_db: -18.0,
                inputs: vec!["Built-in microphone".into(), "USB audio interface".into()],
            },
            outputs: vec![
                "Buildin Synth".into(),
                "IAC Bus 1".into(),
                "No Output".into(),
            ],
            audio_gain: 0.2,
            playback_gain: 1.0,
            velocity_enabled: true,
            velocity_min: 0.8,
            pressure_sensitivity: 1.0,
            piano_range: (21, 108),
            piano: super::super::data::PianoValues {
                selection: Some((std::path::PathBuf::from("/banks/Concert Grand.sf2"), 0, 0)),
                tone: neothesia_core::config::ToneV1 {
                    room: neothesia_core::config::RoomV1::Hall,
                    ..Default::default()
                },
                show_all: false,
            },
            folders: vec![
                FolderRowView {
                    name: "Piano".into(),
                    path: "~/Music/Piano".into(),
                },
                FolderRowView {
                    name: "Practice pieces".into(),
                    path: "~/Documents/Practice pieces".into(),
                },
            ],
            built_in: vec![BuiltIn::Downloads, BuiltIn::Recordings],
            scan: ScanView::Idle { songs: Some(148) },
            community: CommunityView::Available(account()),
            ..Values::default()
        }
    }

    /// Three devices and the places of a synced space.
    fn space_view() -> super::super::my_space::SpaceView {
        use super::super::my_space::{DeviceView, SpaceView};
        let device = |key: &str, name: &str, line: &str, this| DeviceView {
            key: key.into(),
            name: name.into(),
            line: line.into(),
            this,
        };
        SpaceView {
            sync_on: true,
            places: Some((18, 20, 42)),
            devices: vec![
                device("aa", "Living room Mac", "This computer", true),
                device("bb", "Windows laptop", "Last sync yesterday", false),
            ],
            status: "In sync".into(),
            in_sync: true,
            ..Default::default()
        }
    }

    /// The space with a link code showing.
    fn link_values() -> Values {
        let mut space = space_view();
        space.link = Some(("K7MQ-3XPD".into(), 572));
        Values {
            community: CommunityView::Available(AccountView {
                space: Some(Box::new(space)),
                ..account()
            }),
            ..sample_values()
        }
    }

    /// An account with a nickname, a key and 42 minutes of transcription.
    fn account() -> AccountView {
        AccountView {
            space: Some(Box::new(space_view())),
            nickname: Some("moonlit_keys".into()),
            minutes: Some(42),
            share_scores: true,
            has_key: true,
            ..AccountView::default()
        }
    }

    /// The LUMI Keys options open, with a few device-side settings touched.
    fn lumi_values() -> Values {
        use super::super::data::LumiView;
        let settings = LumiSettingsV1 {
            light_brightness: Some(100),
            hint_lead_ms: 1500,
            menu_colour_mode: Some(ColourModeV1::Piano),
            strike_sensitivity: Some(64),
            ..Default::default()
        };
        Values {
            lumi: Some(LumiView {
                id: DeviceId("LUMI Keys".into()),
                name: "LUMI Keys".into(),
                settings,
            }),
            ..sample_values()
        }
    }

    fn no_keyboards() -> Values {
        Values {
            devices: Vec::new(),
            ..sample_values()
        }
    }

    fn midi_output_values() -> Values {
        Values {
            output: Some("IAC Bus 1".into()),
            ..sample_values()
        }
    }

    fn props(section: SettingsSection, window: f32) -> Props {
        Props {
            section,
            rail: window < 1600.0,
            back: false,
            values: sample_values(),
        }
    }

    fn run(ui: &mut SettingsUi, p: &Props, input: FrameInput, window: f32) -> Outcome {
        let mut out = Outcome::default();
        frame(input, || out = draw(ui, p, content(window)));
        out
    }

    /// How far the page must scroll to bring the bottom of `r` (laid out unscrolled) into view.
    fn scroll_for(ui: &SettingsUi, p: &Props, window: f32, r: Rect) -> f32 {
        let lay = layout(content(window), p.rail);
        let w = body_width(p.section, lay.body.w);
        let content_h = title_height(p.section, w)
            + BODY_GAP
            + body_height(p.section, ui, &p.values, w)
            + END_PAD;
        (r.bottom() + 20.0 - lay.body.bottom()).clamp(0.0, (content_h - lay.body.h).max(0.0))
    }

    /// The outcomes of the hover, press and release frames of a click at the centre of `r`,
    /// scrolling the page first when `r` is below the fold.
    fn click_frames(p: &Props, r: Rect, window: f32) -> [Outcome; 3] {
        click_frames_with(&mut SettingsUi::default(), p, r, window)
    }

    /// [`click_frames`] on a page that already holds state (the Piano sound banks).
    pub(crate) fn click_frames_with(
        ui: &mut SettingsUi,
        p: &Props,
        r: Rect,
        window: f32,
    ) -> [Outcome; 3] {
        let off = scroll_for(ui, p, window, r);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0 - off);
        crate::ui::kit::reset();
        crate::ui::kit::containers::scroll_start_at(scroll_id(p.section), off);
        let outs = [at(x, y), press(x, y), release(x, y)].map(|input| run(ui, p, input, window));
        crate::ui::kit::reset();
        outs
    }

    /// What a click chose (buttons and switches act on the release).
    fn click(p: &Props, r: Rect, window: f32) -> Outcome {
        let [_, _, release] = click_frames(p, r, window);
        release
    }

    /// What a press on a slider chose (a slider moves on the press).
    fn press_on(p: &Props, r: Rect, window: f32) -> Outcome {
        let [_, press, _] = click_frames(p, r, window);
        press
    }

    fn draw_headless(p: &Props, kind: ThemeKind, window: f32) -> usize {
        draw_headless_with(&mut SettingsUi::default(), p, kind, window)
    }

    fn draw_headless_with(ui: &mut SettingsUi, p: &Props, kind: ThemeKind, window: f32) -> usize {
        use crate::gfx;
        crate::ui::kit::reset();
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(window, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw(ui, p, content(window));
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                })
            });
            out.textures_delta.clear();
            shapes = out.shapes.len();
        }
        crate::ui::kit::reset();
        shapes
    }

    /// At every text size the section names show whole, each inside its row of the list.
    #[test]
    fn section_names_stay_whole_in_the_list_at_every_text_size() {
        use crate::ui::kit::testing::{assert_no_problems, drawn_at_scale, texts_crossing};
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for window in [1920.0, 1440.0] {
                let p = props(SettingsSection::General, window);
                let mut ui = SettingsUi::default();
                let mut boxes = Vec::new();
                let texts = drawn_at_scale(pct, || {
                    let lay = layout(content(window), p.rail);
                    boxes = SettingsSection::ALL
                        .iter()
                        .map(|s| ("list row", item_rect(lay.list, *s)))
                        .collect();
                    boxes.push(("list", lay.list));
                    draw(&mut ui, &p, content(window));
                });
                for s in SettingsSection::ALL {
                    if !texts.iter().any(|t| t.text == s.label()) {
                        problems.push(format!(
                            "{} at {pct}% and {window}: the name is cut",
                            s.label()
                        ));
                    }
                }
                for p in texts_crossing(&texts, &boxes) {
                    problems.push(format!("at {pct}% and {window}: {p}"));
                }
            }
        }
        assert_no_problems("Settings list", problems);
    }

    #[test]
    fn the_list_is_280_wide_and_232_in_the_rail_and_holds_ten_rows() {
        for (window, list_w) in [(1920.0, 280.0), (1440.0, 232.0)] {
            let c = content(window);
            let l = layout(c, window < 1600.0);
            assert_eq!(l.list.w, list_w, "{window}");
            let rows: Vec<_> = SettingsSection::ALL
                .iter()
                .map(|s| item_rect(l.list, *s))
                .collect();
            for (i, r) in rows.iter().enumerate() {
                assert!(r.h >= size::HIT_MIN, "{window}");
                assert!(
                    r.x >= l.list.x && r.right() <= l.list.right() && r.bottom() <= l.list.bottom(),
                    "{window} {i}"
                );
                if i > 0 {
                    assert!(
                        r.y >= rows[i - 1].bottom(),
                        "{window} {i}: rows do not overlap"
                    );
                }
            }
            assert!(l.list.bottom() <= c.bottom(), "{window}");
            assert!(
                l.header.bottom() <= l.list.y && l.list.right() <= l.body.x,
                "{window}"
            );
            assert!(
                l.body.right() <= c.right() && l.body.bottom() <= c.bottom(),
                "{window}"
            );
        }
    }

    #[test]
    fn the_cards_are_one_column_up_to_1080_wide() {
        let general = SettingsSection::General;
        assert_eq!(body_width(general, 1500.0), 1080.0);
        assert_eq!(body_width(general, 900.0), 880.0);
        assert_eq!(body_width(SettingsSection::PianoSound, 1500.0), 1160.0);
        assert!(layout(content(1920.0), false).body.w > 1080.0);
        // The wide layout fills the 1080 column; the rail one is narrower.
        assert!(body_width(general, layout(content(1440.0), true).body.w) < 1080.0);
    }

    #[test]
    fn the_page_draws_in_every_theme_at_both_widths() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for s in SettingsSection::ALL {
                    assert!(
                        draw_headless(&props(s, w), kind, w) > 30,
                        "{s:?} {kind:?} {w}"
                    );
                }
            }
        }
    }

    #[test]
    fn clicking_a_row_selects_that_section_and_the_active_row_stays() {
        let l = layout(content(1920.0), false);
        let out = click(
            &props(SettingsSection::General, 1920.0),
            item_rect(l.list, SettingsSection::Audio),
            1920.0,
        );
        assert_eq!(out.section, Some(SettingsSection::Audio));
        assert!(out.interactions.is_empty());
        let same = click(
            &props(SettingsSection::Audio, 1920.0),
            item_rect(l.list, SettingsSection::Audio),
            1920.0,
        );
        assert_eq!(same.section, None);
    }

    #[test]
    fn rows_are_reachable_at_the_rail_width() {
        let l = layout(content(1440.0), true);
        let out = click(
            &props(SettingsSection::General, 1440.0),
            item_rect(l.list, SettingsSection::About),
            1440.0,
        );
        assert_eq!(out.section, Some(SettingsSection::About));
    }

    #[test]
    fn escape_goes_back_once_and_an_open_dialog_keeps_it() {
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        let p = props(SettingsSection::General, 1920.0);
        let out = run(&mut ui, &p, keys(&[KeyCode::Escape]), 1920.0);
        assert!(matches!(
            out.interactions.as_slice(),
            [SettingsInteraction::Back]
        ));

        // An open dialog closes first; the next Escape goes back.
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        frame(FrameInput::default(), || {
            ui.overlays
                .open_dialog(crate::ui::kit::overlay::DialogSpec {
                    title: "Reset settings?".into(),
                    body: "Your folders stay.".into(),
                    primary: "Reset".into(),
                    secondary: Some("Cancel".into()),
                    danger: true,
                    icon: None,
                });
        });
        let first = run(&mut ui, &p, keys(&[KeyCode::Escape]), 1920.0);
        assert!(first.interactions.is_empty(), "the dialog took Escape");
        assert!(!ui.overlays.is_open());
        let second = run(&mut ui, &p, keys(&[KeyCode::Escape]), 1920.0);
        assert!(matches!(
            second.interactions.as_slice(),
            [SettingsInteraction::Back]
        ));
        crate::ui::kit::reset();
    }

    #[test]
    fn the_header_offers_back_only_for_a_paused_song() {
        let l = layout(content(1920.0), false);
        let back = Rect::new(
            l.header.x,
            l.header.y + l.header.h / 2.0 - size::HIT_MIN / 2.0,
            size::HIT_MIN,
            size::HIT_MIN,
        );
        let with = Props {
            back: true,
            ..props(SettingsSection::General, 1920.0)
        };
        let out = click(&with, back, 1920.0);
        assert!(matches!(
            out.interactions.as_slice(),
            [SettingsInteraction::Back]
        ));
        let without = click(&props(SettingsSection::General, 1920.0), back, 1920.0);
        assert!(without.interactions.is_empty());
    }

    /// The top-left of a section's cards when the page is not scrolled.
    fn section_body(section: SettingsSection, window: f32) -> Rect {
        let lay = layout(content(window), window < 1600.0);
        let w = body_width(section, lay.body.w);
        Rect::new(
            lay.body.x,
            lay.body.y + title_height(section, w) + BODY_GAP,
            w,
            0.0,
        )
    }

    /// A click at the centre of `r` on an existing page.
    fn click_on(ui: &mut SettingsUi, p: &Props, r: Rect, window: f32) -> Outcome {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        run(ui, p, at(x, y), window);
        run(ui, p, press(x, y), window);
        run(ui, p, release(x, y), window)
    }

    fn only(out: Outcome) -> SettingsInteraction {
        let mut all = out.interactions;
        assert_eq!(all.len(), 1, "one choice per click");
        all.remove(0)
    }

    #[test]
    fn a_profile_row_switches_to_that_player_and_the_playing_one_has_no_switch() {
        let mut values = sample_values();
        values.profiles = ["Default", "Nova"]
            .map(|name| crate::profiles::PlayerCard {
                id: name.to_lowercase(),
                name: name.into(),
                level: None,
                kids: false,
            })
            .to_vec();
        values.active_profile_id = "default".into();
        let window = 1920.0;
        let p = with_values(SettingsSection::Profiles, window, values);
        let body = section_body(SettingsSection::Profiles, window);
        let switch = |row| profile_row(body, row, false).switch;
        assert!(matches!(
            only(click(&p, switch(1), window)),
            SettingsInteraction::SwitchLocalProfile(id) if id == "nova"
        ));
        assert!(click(&p, switch(0), window).interactions.is_empty());
        // The toggle: not for Default, which is also the player playing here.
        assert!(profile_row(body, 0, false).kids.is_none());
        let kids = profile_row(body, 1, true).kids.unwrap();
        assert!(matches!(
            only(click(&p, kids, window)),
            SettingsInteraction::SetLocalProfileKids(id, true) if id == "nova"
        ));
    }

    #[test]
    fn profile_buttons_keep_their_labels_inside_their_rows() {
        use crate::ui::kit::button::drawn_label;
        use neothesia_core::design::studio::with_text_scale;
        for window in [1920.0, 1440.0] {
            for pct in [100, 130] {
                with_text_scale(pct, || {
                    let body = section_body(SettingsSection::Profiles, window);
                    let row = profile_row(body, 1, true);
                    let (field, create) = profile_create_rects(body, 2);
                    let delete = row.delete.expect("a deletable row");
                    for (label, kind, r, inside) in [
                        ("Switch", ButtonKind::Primary, row.switch, row.card),
                        ("Rename", ButtonKind::Secondary, row.rename, row.card),
                        ("Delete", ButtonKind::DangerOutline, delete, row.card),
                        ("Create profile", ButtonKind::Primary, create, body),
                    ] {
                        let ctx = format!("{window} px, {pct}%, {label}");
                        let props = profile_button(label, kind);
                        assert_eq!(drawn_label(&props, r.w), label, "{ctx}");
                        assert!(r.h >= size::HIT_MIN, "{ctx}");
                        assert!(r.x >= inside.x && r.right() <= inside.right(), "{ctx}");
                    }
                    let kids = row.kids.expect("a kids toggle");
                    assert!(kids.x > row.card.x && kids.right() < delete.x);
                    let label = crate::gfx::text_width(
                        KIDS_LABEL,
                        neothesia_core::design::studio::TextStyle::Small,
                    );
                    assert!(kids.w >= TOGGLE_LEAD + label, "{window} px, {pct}%");
                    assert!(delete.right() < row.rename.x);
                    assert!(row.rename.right() < row.switch.x);
                    assert!(row.name_w > 100.0, "room for the name: {}", row.name_w);
                    assert!(field.w > 200.0 && field.right() < create.x);
                });
            }
        }
    }

    #[test]
    fn a_glance_row_opens_its_section_and_setup_runs_again() {
        let p = props(SettingsSection::General, 1920.0);
        let l = general::layout(&p.values, section_body(SettingsSection::General, 1920.0));
        assert_eq!(l.glance.len(), 4);
        for (row, section) in l.glance.iter().zip([
            SettingsSection::Devices,
            SettingsSection::PianoSound,
            SettingsSection::Appearance,
            SettingsSection::SongFolders,
        ]) {
            assert!(row.h >= size::HIT_MIN);
            let out = click(&p, *row, 1920.0);
            assert!(
                matches!(only(out), SettingsInteraction::ShowSection(s) if s == section),
                "{section:?}"
            );
        }
        let out = click(&p, l.setup, 1920.0);
        assert!(matches!(only(out), SettingsInteraction::RunSetup));
    }

    #[test]
    fn reset_asks_first_and_cancel_changes_nothing() {
        crate::ui::kit::reset();
        let p = props(SettingsSection::General, 1920.0);
        let l = general::layout(&p.values, section_body(SettingsSection::General, 1920.0));
        let mut ui = SettingsUi::default();
        let out = click_on(&mut ui, &p, l.reset, 1920.0);
        assert!(out.interactions.is_empty(), "the click only asks");
        assert_eq!(ui.confirming(), Some(Confirm::Reset));

        // Cancel has the focus: Enter closes the dialog and nothing is sent.
        let out = run(&mut ui, &p, keys(&[KeyCode::Enter]), 1920.0);
        assert!(out.interactions.is_empty());
        assert_eq!(ui.confirming(), None);
        assert!(!ui.overlays.is_open());

        // Asking again and choosing Reset (Tab moves to it) sends the reset.
        let out = click_on(&mut ui, &p, l.reset, 1920.0);
        assert!(out.interactions.is_empty());
        run(&mut ui, &p, keys(&[KeyCode::Tab]), 1920.0);
        let out = run(&mut ui, &p, keys(&[KeyCode::Enter]), 1920.0);
        assert!(matches!(only(out), SettingsInteraction::ResetSettings));
        assert_eq!(ui.confirming(), None);
        crate::ui::kit::reset();
    }

    #[test]
    fn the_tiles_and_switches_of_appearance_send_their_choice() {
        let p = props(SettingsSection::Appearance, 1920.0);
        let l = appearance::layout(&p.values, section_body(SettingsSection::Appearance, 1920.0));
        let out = click(&p, l.app_tiles[1], 1920.0);
        assert!(matches!(
            only(out),
            SettingsInteraction::UiThemeSelected(ThemeKind::Light)
        ));
        let out = click(&p, l.app_tiles[2], 1920.0);
        assert!(matches!(
            only(out),
            SettingsInteraction::UiThemeSelected(ThemeKind::HighContrast)
        ));
        let out = click(&p, l.piano_tiles[3], 1920.0);
        assert!(matches!(only(out), SettingsInteraction::PianoThemeSelected(n) if n == "Neon"));
        let out = click(&p, l.follow_toggle, 1920.0);
        assert!(matches!(
            only(out),
            SettingsInteraction::FollowSystemTheme(true)
        ));
        for tile in l.app_tiles.iter().chain(&l.piano_tiles) {
            assert!(tile.h >= size::HIT_MIN && tile.w >= size::HIT_MIN);
        }
    }

    #[test]
    fn accessibility_switches_and_text_sizes_send_their_choice() {
        let mut p = props(SettingsSection::Accessibility, 1920.0);
        let l = appearance::access_layout(
            &p.values,
            section_body(SettingsSection::Accessibility, 1920.0),
        );
        assert!(matches!(
            only(click(&p, l.contrast_toggle, 1920.0)),
            SettingsInteraction::HighContrast(true)
        ));
        assert!(matches!(
            only(click(&p, l.motion_toggle, 1920.0)),
            SettingsInteraction::ReduceMotion(true)
        ));
        let third = Rect::new(
            l.segments.right() - l.segments.w / 6.0 - 20.0,
            l.segments.y,
            40.0,
            l.segments.h,
        );
        assert!(matches!(
            only(click(&p, third, 1920.0)),
            SettingsInteraction::TextScale(130)
        ));
        // The same switches show the other state: High contrast on, motion reduced.
        p.values.theme = ThemeKind::HighContrast;
        p.values.reduce_motion = true;
        assert!(matches!(
            only(click(&p, l.contrast_toggle, 1920.0)),
            SettingsInteraction::HighContrast(false)
        ));
        assert!(matches!(
            only(click(&p, l.motion_toggle, 1920.0)),
            SettingsInteraction::ReduceMotion(false)
        ));
    }

    #[test]
    fn the_text_preview_grows_with_the_chosen_size() {
        let body = section_body(SettingsSection::Accessibility, 1920.0);
        let at_size = |pct| {
            let v = Values {
                text_scale: pct,
                ..sample_values()
            };
            let l = appearance::access_layout(&v, body);
            (l.preview.h, appearance::accessibility_height(&v, body.w))
        };
        let (small, small_total) = at_size(100);
        let (big, big_total) = at_size(130);
        assert!(big > small && big_total > small_total, "{small} {big}");
        // 115 %: 20 px padding, an overline, a 37 px title and a 32 px line.
        assert_eq!(at_size(115).0, 2.0 * 20.0 + 23.0 + 6.0 + 37.0 + 6.0 + 32.0);
    }

    #[test]
    fn the_keyboard_note_wraps_inside_its_width() {
        let (wide, h) = appearance::note_flow(1080.0);
        assert_eq!(h, appearance::NOTE_LINE_H - 4.0);
        assert!(wide.iter().all(|(_, _, y)| *y == 0.0));
        let (narrow, h) = appearance::note_flow(300.0);
        assert!(h > appearance::NOTE_LINE_H);
        assert_eq!(narrow.len(), wide.len());
        assert!(narrow.iter().any(|(_, _, y)| *y > 0.0));
    }

    #[test]
    fn about_links_open_the_licence_and_project_pages() {
        let p = props(SettingsSection::About, 1920.0);
        let l = about::layout(&p.values, section_body(SettingsSection::About, 1920.0));
        let links: Vec<_> = l.rows.iter().map(|(_, link)| link.is_some()).collect();
        assert_eq!(
            links,
            [true, true, false, true, false],
            "the bundled sound and the settings file have no link"
        );
        let url = |i: usize| match only(click(&p, l.rows[i].1.unwrap(), 1920.0)) {
            SettingsInteraction::OpenUrl(u) => u,
            _ => panic!("not a link"),
        };
        assert_eq!(url(0), super::super::data::LICENCE_URL);
        assert_eq!(url(1), super::super::data::FONT_LICENCE_URL);
        assert_eq!(url(3), super::super::data::PROJECT_URL);
    }

    #[test]
    fn the_four_sections_draw_at_every_text_size() {
        use neothesia_core::design::studio::with_text_scale;
        for pct in [100, 115, 130] {
            for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
                for s in [
                    SettingsSection::General,
                    SettingsSection::Appearance,
                    SettingsSection::Accessibility,
                    SettingsSection::About,
                ] {
                    let mut p = props(s, 1920.0);
                    p.values.text_scale = pct;
                    let shapes = with_text_scale(pct, || draw_headless(&p, kind, 1920.0));
                    assert!(shapes > 30, "{s:?} {kind:?} {pct}");
                }
            }
        }
    }

    #[test]
    fn the_section_heights_match_where_the_cards_end() {
        let body = section_body(SettingsSection::General, 1920.0);
        let v = sample_values();
        assert_eq!(
            general::height(&v, body.w),
            general::layout(&v, body).cards[2].bottom() - body.y
        );
        assert_eq!(
            appearance::height(&v, body.w),
            appearance::layout(&v, body).cards[3].bottom() - body.y
        );
        assert_eq!(
            about::height(&v, body.w),
            about::layout(&v, body).cards[1].bottom() - body.y
        );
    }

    fn devices_layout(values: &Values, window: f32) -> Box<devices::ListLayout> {
        match devices::layout(values, section_body(SettingsSection::Devices, window)) {
            devices::Layout::List(l) => l,
            devices::Layout::Lumi(_) => panic!("the list, not the LUMI options"),
        }
    }

    fn with_values(section: SettingsSection, window: f32, values: Values) -> Props {
        Props {
            values,
            ..props(section, window)
        }
    }

    /// The control slot of a row: right-aligned, `w` wide, 44 high and centred.
    fn slot(row: Rect, w: f32) -> Rect {
        Rect::new(
            row.right() - w,
            row.y + (row.h - size::HIT_MIN) / 2.0,
            w,
            size::HIT_MIN,
        )
    }

    /// Where a slider row's track is, and the point at `fraction` of it.
    fn track_point(row: Rect, fraction: f32) -> Rect {
        let (track, _) = controls::slider_parts(slot(row, controls::SLIDER_W));
        Rect::new(
            track.x + 12.0 + (track.w - 24.0) * fraction - 1.0,
            track.y,
            2.0,
            track.h,
        )
    }

    #[test]
    fn devices_midi_and_audio_draw_in_every_theme_at_both_widths_and_text_sizes() {
        use neothesia_core::design::studio::with_text_scale;
        let unavailable = Values {
            mic: super::super::data::MicView {
                status: MicStatus::Unavailable("No input device was found".into()),
                ..sample_values().mic
            },
            ..sample_values()
        };
        let starting = Values {
            mic: super::super::data::MicView {
                status: MicStatus::Starting,
                ..sample_values().mic
            },
            ..sample_values()
        };
        let cases: [(&str, SettingsSection, Values); 8] = [
            ("keyboards", SettingsSection::Devices, sample_values()),
            ("no keyboards", SettingsSection::Devices, no_keyboards()),
            ("lumi options", SettingsSection::Devices, lumi_values()),
            ("mic unavailable", SettingsSection::Devices, unavailable),
            ("mic starting", SettingsSection::Devices, starting),
            ("midi", SettingsSection::Midi, sample_values()),
            ("audio", SettingsSection::Audio, sample_values()),
            (
                "audio with a midi output",
                SettingsSection::Audio,
                midi_output_values(),
            ),
        ];
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for (name, section, values) in &cases {
                    let p = with_values(*section, w, values.clone());
                    assert!(draw_headless(&p, kind, w) > 30, "{name} {kind:?} {w}");
                }
            }
        }
        for pct in [115, 130] {
            for (name, section, values) in &cases {
                let mut p = with_values(*section, 1440.0, values.clone());
                p.values.text_scale = pct;
                assert!(
                    with_text_scale(pct, || draw_headless(&p, ThemeKind::Dark, 1440.0)) > 30,
                    "{name} {pct}"
                );
            }
        }
    }

    #[test]
    fn the_rows_of_devices_fit_their_cards_and_keep_44px_controls_at_both_widths() {
        for w in [1920.0, 1440.0] {
            let body = section_body(SettingsSection::Devices, w);
            let l = devices_layout(&sample_values(), w);
            assert_eq!(
                devices::height(&sample_values(), body.w),
                l.cards[2].bottom() - body.y,
                "{w}"
            );
            for pair in l.cards.windows(2) {
                assert!(pair[1].y >= pair[0].bottom(), "{w}: cards do not overlap");
            }
            assert_eq!(l.keys.len(), 3);
            for (i, k) in l.keys.iter().enumerate() {
                assert!(
                    k.use_toggle.h >= size::HIT_MIN && k.use_toggle.w >= size::HIT_MIN,
                    "{w} {i}"
                );
                assert!(
                    k.rect.x >= l.cards[0].x && k.rect.right() <= l.cards[0].right(),
                    "{w} {i}"
                );
                assert!(k.rect.bottom() <= l.cards[0].bottom(), "{w} {i}");
                let first_control = [
                    k.options.map(|r| r.x),
                    k.game.map(|(x, _)| x),
                    Some(k.use_label_x),
                ]
                .into_iter()
                .flatten()
                .fold(f32::MAX, f32::min);
                assert!(
                    k.text_w > 200.0 && k.text_x + k.text_w <= first_control,
                    "{w} {i}: the name keeps room"
                );
                if let Some((label_x, t)) = k.game {
                    assert!(t.h >= size::HIT_MIN && label_x + 10.0 < t.x, "{w} {i}");
                }
            }
            assert!(
                l.keys[1].options.is_some_and(|r| r.h >= size::HIT_MIN),
                "the enabled LUMI has Options"
            );
            assert!(l.keys[0].options.is_none() && l.keys[2].options.is_none());
            let m = &l.mic;
            for r in [
                Some(m.use_row),
                m.input,
                m.level,
                m.sensitivity,
                Some(m.calibration),
            ]
            .into_iter()
            .flatten()
            {
                assert!(
                    r.x >= l.cards[2].x
                        && r.right() <= l.cards[2].right()
                        && r.bottom() <= l.cards[2].bottom(),
                    "{w}"
                );
            }
            let (_, calibrate) = devices::calibration_parts(&sample_values().mic, m.calibration);
            assert!(
                calibrate.h >= size::HIT_MIN && calibrate.right() <= l.cards[2].right(),
                "{w}"
            );
        }
    }

    #[test]
    fn a_disabled_lumi_has_no_options_and_the_microphone_rows_follow_its_state() {
        let mut v = sample_values();
        v.devices[1].enabled = false;
        v.devices[1].game_sound = None;
        assert!(devices_layout(&v, 1920.0).keys[1].options.is_none());

        let rows = |status: MicStatus| {
            let mut v = sample_values();
            v.mic.status = status;
            let l = devices_layout(&v, 1920.0).mic;
            (
                l.notice.is_some(),
                l.input.is_some(),
                l.level.is_some(),
                l.sensitivity.is_some(),
            )
        };
        assert_eq!(rows(MicStatus::Running), (false, true, true, true));
        assert_eq!(rows(MicStatus::Off), (false, true, true, true));
        assert_eq!(rows(MicStatus::Starting), (true, false, false, false));
        assert_eq!(
            rows(MicStatus::Unavailable("No input device".into())),
            (true, false, false, false)
        );
    }

    fn legend_keys(
        layout: ComputerKeyboardLayout,
        w: f32,
    ) -> (Vec<&'static str>, Vec<(devices::Piece, f32, f32)>, f32) {
        let (placed, h) = devices::legend_flow(layout, w);
        let keys = placed
            .iter()
            .filter_map(|(p, _, _)| {
                if let devices::Piece::Key(k) = p {
                    Some(*k)
                } else {
                    None
                }
            })
            .collect();
        (keys, placed, h)
    }

    #[test]
    fn the_key_legend_shows_the_thirteen_keys_and_octave_keys_and_wraps_when_narrow() {
        use super::super::devices::Piece;
        let (keys, wide, h) = legend_keys(ComputerKeyboardLayout::Qwerty, 1000.0);
        assert_eq!(
            keys,
            [
                "A", "W", "S", "E", "D", "F", "T", "G", "Y", "H", "U", "J", "K", "Z", "X"
            ]
        );
        let rows: std::collections::BTreeSet<_> = wide.iter().map(|(_, _, y)| *y as i32).collect();
        assert_eq!(rows.len(), 2, "the piano keys, then the octave keys");
        assert_eq!(h, 2.0 * crate::ui::kit::display::KBD_H + 8.0);
        let (narrow, narrow_h) = devices::legend_flow(ComputerKeyboardLayout::Qwerty, 200.0);
        assert!(narrow_h > h && narrow.len() == wide.len());
        for (p, x, _) in &narrow {
            let w = match p {
                Piece::Key(k) => crate::ui::kit::display::kbd_width(k),
                Piece::Caption(t) => crate::gfx::text_width(t, TextStyle::Caption),
                Piece::Break => 0.0,
            };
            assert!(*x + w <= 200.0 + 14.0, "{p:?} stays inside the line");
        }
    }

    #[test]
    fn the_key_legend_shows_the_letters_of_the_chosen_layout() {
        let (azerty, _, _) = legend_keys(ComputerKeyboardLayout::Azerty, 1000.0);
        assert_eq!(
            azerty,
            [
                "Q", "Z", "S", "E", "D", "F", "T", "G", "Y", "H", "U", "J", "K", "W", "X"
            ]
        );
        let (qwertz, _, _) = legend_keys(ComputerKeyboardLayout::Qwertz, 1000.0);
        assert_eq!(
            qwertz,
            [
                "A", "W", "S", "E", "D", "F", "T", "G", "Z", "H", "U", "J", "K", "Y", "X"
            ]
        );
    }

    #[test]
    fn the_devices_page_draws_the_caps_of_the_saved_layout() {
        use crate::ui::kit::testing::drawn_at_scale;
        for (layout, expected) in [
            (ComputerKeyboardLayout::Qwerty, "AWSEDFTGYHUJKZX"),
            (ComputerKeyboardLayout::Azerty, "QZSEDFTGYHUJKWX"),
            (ComputerKeyboardLayout::Qwertz, "AWSEDFTGZHUJKYX"),
        ] {
            let p = Props {
                values: Values {
                    computer_choice: ComputerKeyboardChoice::Manual(layout),
                    ..sample_values()
                },
                ..props(SettingsSection::Devices, 1920.0)
            };
            let mut ui = SettingsUi::default();
            let texts = drawn_at_scale(100, || {
                draw(&mut ui, &p, content(1920.0));
            });
            let caps: String = texts
                .iter()
                .filter(|t| t.text.len() == 1 && t.text.chars().all(|c| c.is_ascii_uppercase()))
                .map(|t| t.text.as_str())
                .collect();
            assert_eq!(caps, expected, "{layout:?}");
        }
    }

    const CHOICES: [&str; 4] = ["Match my layout", "QWERTY", "AZERTY", "QWERTZ"];

    #[test]
    fn the_layout_picker_has_four_segments_on_its_own_line_under_the_row_and_sends_the_choice() {
        use crate::ui::kit::segmented::segmented_fit_rects;
        use ComputerKeyboardChoice::{Manual, Match};
        for on in [false, true] {
            let p = Props {
                values: Values {
                    use_computer_keyboard: on,
                    ..sample_values()
                },
                ..props(SettingsSection::Devices, 1920.0)
            };
            let l = devices_layout(&p.values, 1920.0);
            assert!(
                l.layout_segments.y >= l.layout_row.bottom()
                    && l.layout_segments.h >= size::HIT_MIN
            );
            assert_eq!(
                l.layout_segments.right(),
                l.computer_row.right(),
                "right-aligned"
            );
            let segs = segmented_fit_rects(l.layout_segments, &CHOICES, false);
            assert_eq!(segs.len(), 4);
            // Match my layout is chosen and sends nothing; the others send their choice.
            assert!(click(&p, segs[0], 1920.0).interactions.is_empty());
            for (i, want) in [
                (1, Manual(ComputerKeyboardLayout::Qwerty)),
                (2, Manual(ComputerKeyboardLayout::Azerty)),
                (3, Manual(ComputerKeyboardLayout::Qwertz)),
            ] {
                let got = only(click(&p, segs[i], 1920.0));
                assert!(
                    matches!(got, SettingsInteraction::ComputerKeyboardChoice(c) if c == want),
                    "keyboard on: {on}, segment {i}"
                );
            }
            let manual = Props {
                values: Values {
                    computer_choice: Manual(ComputerKeyboardLayout::Azerty),
                    ..p.values.clone()
                },
                ..p
            };
            let got = only(click(&manual, segs[0], 1920.0));
            assert!(matches!(
                got,
                SettingsInteraction::ComputerKeyboardChoice(Match)
            ));
        }
    }

    #[test]
    fn the_four_segments_fit_the_card_on_the_rail_and_the_help_never_overlaps_them() {
        for window in [1440.0, 1920.0] {
            let l = devices_layout(&sample_values(), window);
            assert!(l.layout_segments.w <= l.computer_row.w, "{window}");
            assert!(l.layout_segments.x >= l.computer_row.x, "{window}");
            assert!(
                l.layout_segments.bottom() <= l.cards[1].bottom(),
                "{window}"
            );
        }
    }

    #[test]
    fn the_layout_help_says_what_was_detected_or_asks_for_a_key_press_or_names_the_manual_layout() {
        use ComputerKeyboardChoice::{Manual, Match};
        use ComputerKeyboardLayout::{Azerty, Qwertz};
        let tail = "Only the letters change; the keys that play stay in place.";
        assert_eq!(
            devices::layout_help(Match, Some(Qwertz)),
            format!("Detected: QWERTZ. {tail}")
        );
        assert_eq!(
            devices::layout_help(Match, None),
            "Press any key to detect your layout. Until then, QWERTY letters are shown."
        );
        assert_eq!(
            devices::layout_help(Manual(Azerty), Some(Qwertz)),
            format!("Letters for AZERTY. {tail}")
        );
    }

    #[test]
    fn the_devices_page_draws_the_help_and_the_segment_labels_of_the_layout_choice() {
        use crate::ui::kit::testing::drawn_at_scale;
        use ComputerKeyboardChoice::{Manual, Match};
        for (choice, detected, help) in [
            (
                Match,
                Some(ComputerKeyboardLayout::Qwertz),
                "Detected: QWERTZ. Only the letters change; the keys that play stay in place.",
            ),
            (
                Match,
                None,
                "Press any key to detect your layout. Until then, QWERTY letters are shown.",
            ),
            (
                Manual(ComputerKeyboardLayout::Azerty),
                None,
                "Letters for AZERTY. Only the letters change; the keys that play stay in place.",
            ),
        ] {
            let p = Props {
                values: Values {
                    computer_choice: choice,
                    detected_layout: detected,
                    ..sample_values()
                },
                ..props(SettingsSection::Devices, 1920.0)
            };
            let mut ui = SettingsUi::default();
            let texts = drawn_at_scale(100, || {
                draw(&mut ui, &p, content(1920.0));
            });
            let drawn: Vec<&str> = texts.iter().map(|t| t.text.as_str()).collect();
            assert!(drawn.contains(&help), "{help}");
            for label in CHOICES {
                assert!(drawn.contains(&label), "{label}");
            }
        }
    }

    #[test]
    fn the_caps_follow_the_detected_layout_while_matching() {
        use crate::ui::kit::testing::drawn_at_scale;
        let values = Values {
            detected_layout: Some(ComputerKeyboardLayout::Qwertz),
            ..sample_values()
        };
        assert_eq!(values.computer_layout(), ComputerKeyboardLayout::Qwertz);
        let p = Props {
            values,
            ..props(SettingsSection::Devices, 1920.0)
        };
        let mut ui = SettingsUi::default();
        let texts = drawn_at_scale(100, || {
            draw(&mut ui, &p, content(1920.0));
        });
        let caps: String = texts
            .iter()
            .filter(|t| t.text.len() == 1 && t.text.chars().all(|c| c.is_ascii_uppercase()))
            .map(|t| t.text.as_str())
            .collect();
        assert_eq!(caps, "AWSEDFTGZHUJKYX");
    }

    #[test]
    fn the_use_and_game_sound_switches_change_one_flag_each() {
        let p = props(SettingsSection::Devices, 1920.0);
        let l = devices_layout(&p.values, 1920.0);
        let id = DeviceId("Digital Piano".into());
        let out = click(&p, l.keys[0].use_toggle, 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::DeviceSettingsChanged(i, s) if i == id && s == DeviceSettings { enabled: false, game_sound: true })
        );
        let out = click(&p, l.keys[0].game.unwrap().1, 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::DeviceSettingsChanged(i, s) if i == id && s == DeviceSettings { enabled: true, game_sound: false })
        );
        // Turning a keyboard back on keeps the game sound it had.
        let mut off = p.values.clone();
        off.devices[0].enabled = false;
        off.devices[0].game_sound = None;
        off.devices[0].settings = DeviceSettings {
            enabled: false,
            game_sound: false,
        };
        let p = Props { values: off, ..p };
        let l = devices_layout(&p.values, 1920.0);
        assert!(l.keys[0].game.is_none());
        let out = click(&p, l.keys[0].use_toggle, 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::DeviceSettingsChanged(_, s) if s == DeviceSettings { enabled: true, game_sound: false })
        );
    }

    #[test]
    fn the_computer_keyboard_switch_and_the_microphone_switch_send_their_choice() {
        let p = props(SettingsSection::Devices, 1920.0);
        let l = devices_layout(&p.values, 1920.0);
        assert!(l.legend.h > 0.0 && l.computer_toggle.h >= size::HIT_MIN);
        assert!(matches!(
            only(click(&p, l.computer_toggle, 1920.0)),
            SettingsInteraction::UseComputerKeyboard(true)
        ));
        let mic_switch = controls::toggle_rect(slot(l.mic.use_row, controls::TOGGLE_W));
        let out = click(&p, mic_switch, 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::DeviceSettingsChanged(i, s) if i.0 == "Microphone" && !s.enabled)
        );
    }

    #[test]
    fn calibrate_is_enabled_only_while_the_microphone_runs() {
        for (status, sends) in [
            (MicStatus::Running, true),
            (MicStatus::Off, false),
            (MicStatus::Starting, false),
            (MicStatus::Unavailable("No input".into()), false),
        ] {
            let mut v = sample_values();
            v.mic.status = status.clone();
            let p = Props {
                values: v,
                ..props(SettingsSection::Devices, 1920.0)
            };
            let l = devices_layout(&p.values, 1920.0);
            let (_, button) = devices::calibration_parts(&p.values.mic, l.mic.calibration);
            let out = click(&p, button, 1920.0);
            assert_eq!(!out.interactions.is_empty(), sends, "{status:?}");
            if sends {
                assert!(matches!(
                    only(out),
                    SettingsInteraction::CalibrateMicrophone
                ));
            }
        }
    }

    #[test]
    fn the_sensitivity_slider_applies_while_dragging_and_saves_once_on_release() {
        let p = props(SettingsSection::Devices, 1920.0);
        let l = devices_layout(&p.values, 1920.0);
        let track = devices::sensitivity_track(l.mic.sensitivity.unwrap());
        let off = scroll_for(&SettingsUi::default(), &p, 1920.0, track);
        let (x, y) = (
            track.x + 12.0 + (track.w - 24.0) * 0.8,
            track.y + track.h / 2.0 - off,
        );
        crate::ui::kit::reset();
        crate::ui::kit::containers::scroll_start_at(scroll_id(SettingsSection::Devices), off);
        let mut ui = SettingsUi::default();
        run(&mut ui, &p, at(x, y), 1920.0);
        let pressed = run(&mut ui, &p, press(x, y), 1920.0);
        let mic = pressed.interactions.iter().find_map(|i| match i {
            SettingsInteraction::MicrophoneSensitivityChanged(m) => Some(m.clone()),
            _ => None,
        });
        let mic = mic.expect("a press on the track moves it");
        assert_eq!(mic.sensitivity_db, 7.0);
        assert!(
            mic.calibrated && mic.latency_ms == 38.0,
            "the other fields are kept"
        );
        assert!(
            !pressed
                .interactions
                .iter()
                .any(|i| matches!(i, SettingsInteraction::MicrophoneSensitivityCommitted))
        );
        let mut commits = 0;
        for input in [release(x, y), at(x, y), at(x, y)] {
            let out = run(&mut ui, &p, input, 1920.0);
            commits += out
                .interactions
                .iter()
                .filter(|i| matches!(i, SettingsInteraction::MicrophoneSensitivityCommitted))
                .count();
        }
        assert_eq!(commits, 1, "the release saves once");
        crate::ui::kit::reset();
    }

    #[test]
    fn options_opens_the_lumi_and_back_and_escape_return_to_the_list_without_leaving() {
        let p = props(SettingsSection::Devices, 1920.0);
        let l = devices_layout(&p.values, 1920.0);
        let out = click(&p, l.keys[1].options.unwrap(), 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::ShowLumiOptions(Some(i)) if i.0 == "LUMI Keys")
        );

        let open = with_values(SettingsSection::Devices, 1920.0, lumi_values());
        let devices::Layout::Lumi(lumi) =
            devices::layout(&open.values, section_body(SettingsSection::Devices, 1920.0))
        else {
            panic!("the options are open");
        };
        assert!(lumi.back.w >= size::HIT_MIN && lumi.back.h >= size::HIT_MIN);
        assert!(matches!(
            only(click(&open, lumi.back, 1920.0)),
            SettingsInteraction::ShowLumiOptions(None)
        ));

        // Escape closes the options first, and only the next one goes Back.
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        let out = run(&mut ui, &open, keys(&[KeyCode::Escape]), 1920.0);
        assert!(
            matches!(
                out.interactions.as_slice(),
                [SettingsInteraction::ShowLumiOptions(None)]
            ),
            "not Back"
        );
        let out = run(&mut ui, &p, keys(&[KeyCode::Escape]), 1920.0);
        assert!(matches!(
            out.interactions.as_slice(),
            [SettingsInteraction::Back]
        ));
        crate::ui::kit::reset();
    }

    #[test]
    fn an_open_select_takes_escape_before_the_lumi_options() {
        let open = with_values(SettingsSection::Devices, 1920.0, lumi_values());
        let devices::Layout::Lumi(lumi) =
            devices::layout(&open.values, section_body(SettingsSection::Devices, 1920.0))
        else {
            panic!("the options are open");
        };
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        let octave = slot(lumi.rows[0], 320.0);
        let (x, y) = (octave.x + octave.w / 2.0, octave.y + octave.h / 2.0);
        for input in [at(x, y), press(x, y), release(x, y)] {
            run(&mut ui, &open, input, 1920.0);
        }
        assert!(ui.overlays.is_open(), "the octave menu is open");
        let out = run(&mut ui, &open, keys(&[KeyCode::Escape]), 1920.0);
        assert!(
            out.interactions.is_empty() && !ui.overlays.is_open(),
            "the menu took Escape"
        );
        let out = run(&mut ui, &open, keys(&[KeyCode::Escape]), 1920.0);
        assert!(matches!(
            out.interactions.as_slice(),
            [SettingsInteraction::ShowLumiOptions(None)]
        ));
        crate::ui::kit::reset();
    }

    #[test]
    fn the_lumi_song_colours_and_soft_keys_are_chosen_on_their_rows() {
        use neothesia_core::config::LumiSongColours;
        let open = with_values(SettingsSection::Devices, 1920.0, lumi_values());
        let body = section_body(SettingsSection::Devices, 1920.0);
        let devices::Layout::Lumi(lumi) = devices::layout(&open.values, body) else {
            panic!("open")
        };
        let last_segment =
            |row: Rect| Rect::new(row.right() - 40.0, row.y + row.h / 2.0 - 1.0, 2.0, 2.0);
        match only(click(&open, last_segment(lumi.rows[2]), 1920.0)) {
            SettingsInteraction::LumiSettingsChanged(_, s) => {
                assert_eq!(s.song_colours, LumiSongColours::PerNote)
            }
            _ => panic!("a LUMI setting"),
        }
        match only(click(&open, last_segment(lumi.rows[3]), 1920.0)) {
            SettingsInteraction::LumiSettingsChanged(_, s) => assert!(s.soft_keys),
            _ => panic!("a LUMI setting"),
        }
    }

    #[test]
    fn the_notes_card_sends_each_choice() {
        use neothesia_core::config::{Accidentals, KeyNames, NoteColours, NoteNaming};
        let p = props(SettingsSection::Appearance, 1920.0);
        let l = appearance::layout(&p.values, section_body(SettingsSection::Appearance, 1920.0));
        let first = |r: Rect| Rect::new(r.x + 20.0, r.y + r.h / 2.0 - 1.0, 2.0, 2.0);
        let last = |r: Rect| Rect::new(r.right() - 20.0, r.y + r.h / 2.0 - 1.0, 2.0, 2.0);
        let send = |at: Rect| only(click(&p, at, 1920.0));
        assert!(matches!(
            send(first(l.note_choices[0])),
            SettingsInteraction::NoteNamingSelected(NoteNaming::Solfege)
        ));
        assert!(matches!(
            send(last(l.note_choices[1])),
            SettingsInteraction::AccidentalsSelected(Accidentals::Flats)
        ));
        assert!(matches!(
            send(last(l.note_choices[2])),
            SettingsInteraction::KeyNamesSelected(KeyNames::All)
        ));
        assert!(matches!(
            send(last(l.note_choices[3])),
            SettingsInteraction::NoteColoursSelected(NoteColours::PianoTheme)
        ));
        assert!(matches!(
            send(l.labels_toggle),
            SettingsInteraction::FallingNoteNames(true)
        ));
        let highway = l.view_buttons[1];
        assert!(highway.h >= 44.0 && highway.bottom() <= l.cards[2].bottom());
        assert!(matches!(
            send(first(highway)),
            SettingsInteraction::NoteViewSelected(neothesia_core::config::NoteView::Highway)
        ));
    }

    #[test]
    fn the_lumi_options_change_one_setting_and_a_fixed_velocity_adds_its_slider() {
        let open = with_values(SettingsSection::Devices, 1920.0, lumi_values());
        let body = section_body(SettingsSection::Devices, 1920.0);
        let devices::Layout::Lumi(lumi) = devices::layout(&open.values, body) else {
            panic!("open")
        };
        assert_eq!(
            lumi.rows.len(),
            9,
            "no velocity slider while fixed velocity is off"
        );
        let out = click(
            &open,
            controls::toggle_rect(slot(lumi.rows[8], controls::TOGGLE_W)),
            1920.0,
        );
        match only(out) {
            SettingsInteraction::LumiSettingsChanged(id, s) => {
                assert_eq!(id.0, "LUMI Keys");
                assert_eq!(s.fixed_velocity, Some(100));
                assert_eq!(
                    (s.light_brightness, s.hint_lead_ms),
                    (Some(100), 1500),
                    "the rest is kept"
                );
            }
            _ => panic!("a LUMI setting"),
        }
        let mut on = lumi_values();
        on.lumi.as_mut().unwrap().settings.fixed_velocity = Some(100);
        let on = with_values(SettingsSection::Devices, 1920.0, on);
        let devices::Layout::Lumi(lumi) = devices::layout(&on.values, body) else {
            panic!("open")
        };
        assert_eq!(lumi.rows.len(), 10);
        // Hint lead time snaps to 100 ms steps.
        let out = press_on(&open, track_point(lumi.rows[5], 1.0), 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::LumiSettingsChanged(_, s) if s.hint_lead_ms == 3000)
        );
        assert!(lumi.card.bottom() <= body.y + devices::height(&on.values, body.w) + 0.5);
        for r in &lumi.rows {
            assert!(r.h >= size::HIT_MIN && r.right() <= lumi.card.right());
        }
    }

    #[test]
    fn no_keyboards_shows_the_empty_state_with_the_other_ways_to_play() {
        let l = devices_layout(&no_keyboards(), 1920.0);
        assert!(l.keys.is_empty());
        let empty = l.empty.expect("the empty state");
        assert!(empty.y >= l.cards[0].y && empty.bottom() <= l.cards[0].bottom());
        assert!(devices_layout(&sample_values(), 1920.0).empty.is_none());
    }

    #[test]
    fn the_pressure_switch_and_its_sliders_send_their_choice_and_dim_together() {
        let p = props(SettingsSection::Midi, 1920.0);
        let l = midi::layout(section_body(SettingsSection::Midi, 1920.0));
        let out = click(
            &p,
            controls::toggle_rect(slot(l.pressure, controls::TOGGLE_W)),
            1920.0,
        );
        assert!(matches!(
            only(out),
            SettingsInteraction::VelocityEnabledToggled(false)
        ));
        let out = press_on(&p, track_point(l.base, 0.5), 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::VelocityMinChanged(v) if (v - 0.5).abs() < 0.03)
        );
        let out = press_on(&p, track_point(l.sensitivity, 0.25), 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::PressureSensitivityChanged(v) if (v - 0.5).abs() < 0.06)
        );
        let mut off = p.values.clone();
        off.velocity_enabled = false;
        let off = Props {
            values: off,
            ..props(SettingsSection::Midi, 1920.0)
        };
        assert!(
            press_on(&off, track_point(l.base, 0.5), 1920.0)
                .interactions
                .is_empty(),
            "off: the sliders do nothing"
        );
        assert!(
            press_on(&off, track_point(l.sensitivity, 0.5), 1920.0)
                .interactions
                .is_empty()
        );
    }

    #[test]
    fn the_range_segments_pick_a_preset_and_the_current_one_sends_nothing() {
        use crate::ui::kit::segmented::segmented_fit_rects;
        let body = section_body(SettingsSection::Midi, 1920.0);
        let l = midi::layout(body);
        let labels = super::super::data::RANGE_PRESETS.map(|p| p.2);
        let segs = segmented_fit_rects(l.segments, &labels, false);
        assert!(l.segments.h >= size::HIT_MIN, "the group's hit area");
        let p = props(SettingsSection::Midi, 1920.0);
        assert!(matches!(
            only(click(&p, segs[2], 1920.0)),
            SettingsInteraction::PianoRangeChanged(36, 96)
        ));
        assert!(matches!(
            only(click(&p, segs[3], 1920.0)),
            SettingsInteraction::PianoRangeChanged(36, 84)
        ));
        assert!(
            click(&p, segs[0], 1920.0).interactions.is_empty(),
            "88 is already chosen"
        );
        // A custom range has no segment chosen: every segment sends.
        let custom = Props {
            values: Values {
                piano_range: (40, 90),
                ..sample_values()
            },
            ..props(SettingsSection::Midi, 1920.0)
        };
        assert!(matches!(
            only(click(&custom, segs[0], 1920.0)),
            SettingsInteraction::PianoRangeChanged(21, 108)
        ));
        assert!(
            devices::height(&sample_values(), body.w) > 0.0
                && midi::height(body.w) == l.cards[2].bottom() - body.y
        );
    }

    #[test]
    fn the_sound_output_select_sends_the_stored_name() {
        let p = props(SettingsSection::Midi, 1920.0);
        let l = midi::layout(section_body(SettingsSection::Midi, 1920.0));
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        let s = slot(l.output, 340.0);
        let (x, y) = (s.x + s.w / 2.0, s.y + s.h / 2.0);
        for input in [at(x, y), press(x, y), release(x, y)] {
            run(&mut ui, &p, input, 1920.0);
        }
        assert!(ui.overlays.is_open());
        // The menu starts on the chosen one; Down then Enter picks the next: IAC Bus 1.
        run(&mut ui, &p, keys(&[KeyCode::Down]), 1920.0);
        run(&mut ui, &p, keys(&[KeyCode::Enter]), 1920.0);
        let out = run(&mut ui, &p, FrameInput::default(), 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::OutputDeviceSelected(n) if n == "IAC Bus 1")
        );
        crate::ui::kit::reset();
    }

    #[test]
    fn the_two_volumes_send_their_own_choice() {
        let p = props(SettingsSection::Audio, 1920.0);
        let l = audio::layout(&p.values, section_body(SettingsSection::Audio, 1920.0));
        assert!(l.notice.is_none() && l.link.is_none());
        let out = press_on(&p, track_point(l.rows[0], 0.5), 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::AudioGainChanged(v) if (v - 0.5).abs() < 0.03)
        );
        let out = press_on(&p, track_point(l.rows[1], 0.5), 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::PlaybackGainChanged(v) if (v - 0.5).abs() < 0.03)
        );
    }

    #[test]
    fn a_midi_output_shows_the_note_dims_the_volumes_and_links_to_midi() {
        let p = with_values(SettingsSection::Audio, 1920.0, midi_output_values());
        let body = section_body(SettingsSection::Audio, 1920.0);
        let l = audio::layout(&p.values, body);
        let notice = l.notice.expect("the info note");
        assert!(
            notice.bottom() <= l.rows[0].y,
            "the note is above the volumes"
        );
        for row in l.rows {
            assert!(
                press_on(&p, track_point(row, 0.5), 1920.0)
                    .interactions
                    .is_empty(),
                "the volumes are disabled"
            );
        }
        let link = l.link.expect("the link to MIDI");
        assert!(link.h >= size::HIT_MIN && link.y >= l.rows[1].bottom());
        assert!(matches!(
            only(click(&p, link, 1920.0)),
            SettingsInteraction::ShowSection(SettingsSection::Midi)
        ));
        assert_eq!(
            audio::height(&p.values, body.w),
            l.cards[1].bottom() - body.y
        );
        assert!(audio::height(&p.values, body.w) > audio::height(&sample_values(), body.w));
    }

    /// The Piano sound page with the board's banks, drawn at `window`.
    fn piano_page(window: f32) -> (SettingsUi, Props) {
        let ui = SettingsUi {
            piano: piano_sound::tests::sample(),
            ..SettingsUi::default()
        };
        (ui, props(SettingsSection::PianoSound, window))
    }

    fn piano_layout(ui: &SettingsUi, p: &Props, window: f32) -> piano_sound::Layout {
        piano_sound::layout(
            &ui.piano,
            &p.values,
            section_body(SettingsSection::PianoSound, window),
        )
    }

    /// What a click on `r` chose on the Piano sound page (the page scrolls to it first).
    fn piano_click(ui: &mut SettingsUi, p: &Props, r: Rect, window: f32) -> Outcome {
        let [_, _, release] = click_frames_with(ui, p, r, window);
        release
    }

    #[test]
    fn piano_sound_has_two_columns_at_1920_and_one_at_1440() {
        let (ui, p) = piano_page(1920.0);
        let wide = piano_layout(&ui, &p, 1920.0);
        assert!(piano_sound::two_columns(
            section_body(SettingsSection::PianoSound, 1920.0).w
        ));
        assert!(
            wide.bank.right() < wide.instrument.x
                && wide.folders.x == wide.bank.x
                && wide.tone.x == wide.instrument.x
        );
        assert!(wide.folders.y >= wide.bank.bottom() && wide.tone.y >= wide.instrument.bottom());
        assert_eq!(wide.bank.w, wide.instrument.w);
        // The board's two 568 px columns.
        assert_eq!(wide.bank.w, 568.0);
        assert_eq!(wide.instrument.x - wide.bank.right(), 24.0);

        let (ui, p) = piano_page(1440.0);
        let narrow = piano_layout(&ui, &p, 1440.0);
        assert!(!piano_sound::two_columns(
            section_body(SettingsSection::PianoSound, 1440.0).w
        ));
        let order = [narrow.bank, narrow.instrument, narrow.tone, narrow.folders];
        for pair in order.windows(2) {
            assert_eq!(pair[0].x, pair[1].x);
            assert_eq!(pair[0].w, pair[1].w);
            assert_eq!(
                pair[1].y - pair[0].bottom(),
                24.0,
                "one column, the card gap between"
            );
        }
        assert_eq!(content(1440.0).w, 1440.0 - size::SIDEBAR_RAIL);
        assert_eq!(layout(content(1440.0), true).list.w, 232.0);
    }

    #[test]
    fn the_preview_button_keeps_its_whole_label() {
        use crate::ui::kit::button::{button_width, drawn_label};
        use neothesia_core::design::studio::with_text_scale;
        for window in [1920.0, 1440.0] {
            for pct in [100, 130] {
                for previewing in [false, true] {
                    with_text_scale(pct, || {
                        let (mut ui, p) = piano_page(window);
                        ui.piano.previewing = previewing;
                        let l = piano_layout(&ui, &p, window);
                        let row = piano_sound::tone_rows(&ui.piano, l.tone)[0];
                        let (r, props) = piano_sound::preview_button_rect_in(&ui.piano, row);
                        let want = button_width(&props);
                        let ctx = format!("{window} px, {pct}%, previewing {previewing}");
                        assert!(r.w >= want, "{ctx}: button {} px, label needs {want}", r.w);
                        assert!(r.h >= size::HIT_MIN, "{ctx}");
                        assert!(
                            r.right() <= row.right() + 0.01 && r.x >= row.x,
                            "{ctx}: inside the row"
                        );
                        assert_eq!(drawn_label(&props, r.w), props.label, "{ctx}");
                    });
                }
            }
        }
    }

    #[test]
    fn the_height_is_the_bottom_of_the_lower_column() {
        for window in [1920.0, 1440.0] {
            let (ui, p) = piano_page(window);
            let body = section_body(SettingsSection::PianoSound, window);
            let l = piano_layout(&ui, &p, window);
            let bottom = [l.bank, l.folders, l.instrument, l.tone]
                .iter()
                .map(|r| r.bottom())
                .fold(0.0, f32::max);
            assert_eq!(
                piano_sound::height(&ui.piano, &p.values, body.w),
                bottom - body.y,
                "{window}"
            );
        }
    }

    #[test]
    fn drawing_never_lists_the_banks() {
        crate::ui::kit::reset();
        let (mut ui, p) = piano_page(1920.0);
        ui.piano.needs_refresh = true;
        let before: Vec<_> = ui
            .piano
            .banks
            .iter()
            .map(|b| b.entry.path.clone())
            .collect();
        for _ in 0..30 {
            run(&mut ui, &p, FrameInput::default(), 1920.0);
        }
        // Only `update` reads the list; a page that was never refreshed stays empty.
        assert!(ui.piano.needs_refresh);
        assert_eq!(
            ui.piano
                .banks
                .iter()
                .map(|b| b.entry.path.clone())
                .collect::<Vec<_>>(),
            before
        );
        let mut empty = SettingsUi::default();
        run(&mut empty, &p, FrameInput::default(), 1920.0);
        assert!(empty.piano.banks.is_empty() && empty.piano.needs_refresh);
        crate::ui::kit::reset();
    }

    #[test]
    fn removing_an_imported_bank_asks_first_and_cancel_keeps_it() {
        crate::ui::kit::reset();
        let (mut ui, p) = piano_page(1920.0);
        let l = piano_layout(&ui, &p, 1920.0);
        let rows = piano_sound::bank_rows(&ui.piano, l.bank);
        let concert = ui.piano.banks[0].entry.path.clone();
        // Only the imported bank offers Remove.
        let remove = piano_sound::remove_rect(rows[0].0);
        assert!(remove.w >= size::HIT_MIN && remove.h >= size::HIT_MIN);
        let out = click_on(&mut ui, &p, remove, 1920.0);
        assert!(out.interactions.is_empty(), "the click only asks");
        assert_eq!(ui.confirming(), Some(Confirm::RemoveBank(concert.clone())));

        // Cancel has the focus: Enter closes the dialog and nothing is sent.
        let out = run(&mut ui, &p, keys(&[KeyCode::Enter]), 1920.0);
        assert!(out.interactions.is_empty());
        assert_eq!(ui.confirming(), None);

        // Choosing Remove (Tab moves to it) sends the removal of that file.
        click_on(&mut ui, &p, remove, 1920.0);
        run(&mut ui, &p, keys(&[KeyCode::Tab]), 1920.0);
        let out = run(&mut ui, &p, keys(&[KeyCode::Enter]), 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::PianoSoundRemove(path) if path == concert)
        );
        assert_eq!(ui.confirming(), None);
        crate::ui::kit::reset();
    }

    #[test]
    fn room_and_touch_send_the_tone_with_the_other_values_kept() {
        use crate::ui::kit::segmented::segmented_fit_rects;
        use neothesia_core::config::{RoomV1, TouchV1};
        let (mut ui, p) = piano_page(1920.0);
        let l = piano_layout(&ui, &p, 1920.0);
        let rows = piano_sound::tone_rows(&ui.piano, l.tone);
        let tone = p.values.piano.tone;

        let slot = piano_sound::segment_slot(rows[1], true, false);
        let segments = segmented_fit_rects(slot, &["Dry", "Small room", "Hall"], false);
        for (i, room) in [(0, RoomV1::Dry), (1, RoomV1::SmallRoom)] {
            let out = piano_click(&mut ui, &p, segments[i], 1920.0);
            assert!(
                matches!(only(out), SettingsInteraction::PianoSoundTone(t) if t == neothesia_core::config::ToneV1 { room, ..tone }),
                "{room:?}"
            );
        }
        // The room already chosen sends nothing.
        let out = piano_click(&mut ui, &p, segments[2], 1920.0);
        assert!(out.interactions.is_empty());

        let slot = piano_sound::segment_slot(rows[2], false, false);
        let segments = segmented_fit_rects(slot, &["Soft", "Normal", "Hard", "Fixed"], false);
        for (i, touch) in [(0, TouchV1::Soft), (2, TouchV1::Hard), (3, TouchV1::Fixed)] {
            let out = piano_click(&mut ui, &p, segments[i], 1920.0);
            assert!(
                matches!(only(out), SettingsInteraction::PianoSoundTone(t) if t == neothesia_core::config::ToneV1 { touch, ..tone }),
                "{touch:?}"
            );
        }
    }

    #[test]
    fn tuning_and_volume_slide_within_their_ranges() {
        let (mut ui, p) = piano_page(1920.0);
        let l = piano_layout(&ui, &p, 1920.0);
        let rows = piano_sound::tone_rows(&ui.piano, l.tone);
        let point = |row: Rect, f: f32| {
            let (track, _) = controls::slider_parts(slot(row, piano_sound::SLIDER_SLOT_W));
            Rect::new(
                track.x + 12.0 + (track.w - 24.0) * f - 1.0,
                track.y,
                2.0,
                track.h,
            )
        };
        let [_, press, _] = click_frames_with(&mut ui, &p, point(rows[3], 1.0), 1920.0);
        assert!(
            matches!(only(press), SettingsInteraction::PianoSoundTone(t) if (t.a4_hz - 450.0).abs() < 0.6)
        );
        let [_, press, _] = click_frames_with(&mut ui, &p, point(rows[3], 0.0), 1920.0);
        assert!(
            matches!(only(press), SettingsInteraction::PianoSoundTone(t) if (t.a4_hz - 430.0).abs() < 0.6)
        );
        let [_, press, _] = click_frames_with(&mut ui, &p, point(rows[4], 1.0), 1920.0);
        assert!(
            matches!(only(press), SettingsInteraction::PianoSoundTone(t) if (t.trim_db - 6.0).abs() < 0.3)
        );
    }

    #[test]
    fn the_buttons_switch_and_rows_of_piano_sound_send_their_choice() {
        let (mut ui, p) = piano_page(1920.0);
        let l = piano_layout(&ui, &p, 1920.0);
        let concert = ui.piano.banks[0].entry.path.clone();

        let header = |card: Rect, from_right: f32| {
            Rect::new(
                card.right() - 28.0 - from_right,
                card.y + 20.0,
                from_right,
                44.0,
            )
        };
        let out = piano_click(&mut ui, &p, header(l.bank, 100.0), 1920.0);
        assert!(matches!(only(out), SettingsInteraction::PianoSoundImport));
        let out = piano_click(&mut ui, &p, header(l.folders, 100.0), 1920.0);
        assert!(matches!(only(out), SettingsInteraction::AddSoundFontFolder));
        let out = piano_click(&mut ui, &p, header(l.instrument, 40.0), 1920.0);
        assert!(matches!(
            only(out),
            SettingsInteraction::PianoSoundShowAll(true)
        ));

        let folder = piano_sound::folder_rows(&ui.piano, l.folders)[0];
        let out = piano_click(&mut ui, &p, piano_sound::remove_rect(folder), 1920.0);
        assert!(matches!(
            only(out),
            SettingsInteraction::RemoveSoundFontFolder(0)
        ));

        let geo = piano_sound::list_geometry(&ui.piano, &p.values, l.instrument).expect("a list");
        let second = Rect::new(
            geo.view.x,
            geo.view.y + piano_sound::preset_row_h(),
            geo.view.w,
            piano_sound::preset_row_h(),
        );
        let out = piano_click(&mut ui, &p, second, 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::PianoSoundSelect { path, bank: 0, program: 1 } if path == concert)
        );

        // Preview plays the chosen instrument of the highlighted bank.
        let preview = piano_sound::tone_rows(&ui.piano, l.tone)[0];
        let out = piano_click(
            &mut ui,
            &p,
            Rect::new(preview.right() - 60.0, preview.y, 40.0, preview.h),
            1920.0,
        );
        assert!(
            matches!(only(out), SettingsInteraction::PianoSoundPreview { path, preset: (0, 0) } if path == concert)
        );
        ui.piano.can_preview = false;
        let out = piano_click(
            &mut ui,
            &p,
            Rect::new(preview.right() - 60.0, preview.y, 40.0, preview.h),
            1920.0,
        );
        assert!(
            out.interactions.is_empty(),
            "preview is off while a song is playing"
        );
    }

    #[test]
    fn importing_dims_import_and_a_bank_row_takes_the_highlight() {
        let (mut ui, p) = piano_page(1920.0);
        let l = piano_layout(&ui, &p, 1920.0);
        ui.piano.importing = true;
        let out = piano_click(
            &mut ui,
            &p,
            Rect::new(l.bank.right() - 28.0 - 100.0, l.bank.y + 20.0, 100.0, 44.0),
            1920.0,
        );
        assert!(out.interactions.is_empty(), "Importing… ignores clicks");

        let rows = piano_sound::bank_rows(&ui.piano, l.bank);
        let felt = ui.piano.banks[2].entry.path.clone();
        let out = piano_click(
            &mut ui,
            &p,
            Rect::new(rows[2].0.x, rows[2].0.y, 300.0, rows[2].0.h),
            1920.0,
        );
        assert!(out.interactions.is_empty());
        assert_eq!(ui.piano.highlighted, Some(felt));
        // A bank whose file is gone cannot be picked.
        piano_click(
            &mut ui,
            &p,
            Rect::new(rows[3].0.x, rows[3].0.y, 300.0, rows[3].0.h),
            1920.0,
        );
        assert_ne!(
            ui.piano.highlighted,
            Some(ui.piano.banks[3].entry.path.clone())
        );
    }

    #[test]
    fn piano_sound_rows_stay_inside_their_cards_with_44_px_hit_areas() {
        for window in [1920.0, 1440.0] {
            let (ui, p) = piano_page(window);
            let l = piano_layout(&ui, &p, window);
            for (row, _) in piano_sound::bank_rows(&ui.piano, l.bank) {
                assert!(
                    row.h >= size::HIT_MIN && row.bottom() <= l.bank.bottom(),
                    "{window}"
                );
            }
            for row in piano_sound::folder_rows(&ui.piano, l.folders) {
                assert!(
                    row.h >= size::HIT_MIN && row.bottom() <= l.folders.bottom(),
                    "{window}"
                );
            }
            for row in piano_sound::tone_rows(&ui.piano, l.tone) {
                assert!(
                    row.h >= size::HIT_MIN && row.bottom() <= l.tone.bottom(),
                    "{window}"
                );
            }
            let geo =
                piano_sound::list_geometry(&ui.piano, &p.values, l.instrument).expect("a list");
            assert!(
                geo.footer.bottom() <= l.instrument.bottom()
                    && piano_sound::preset_row_h() >= size::HIT_MIN,
                "{window}"
            );
        }
    }

    #[test]
    fn piano_sound_draws_with_banks_in_every_theme_at_both_widths() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                let (mut ui, p) = piano_page(w);
                assert!(
                    draw_headless_with(&mut ui, &p, kind, w) > 60,
                    "{kind:?} {w}"
                );
                let mut scrolling = SettingsUi {
                    piano: piano_sound::tests::with_presets(40),
                    ..SettingsUi::default()
                };
                let p = Props {
                    values: Values {
                        piano: super::super::data::PianoValues {
                            show_all: true,
                            ..p.values.piano.clone()
                        },
                        ..p.values.clone()
                    },
                    ..p
                };
                assert!(
                    draw_headless_with(&mut scrolling, &p, kind, w) > 60,
                    "{kind:?} {w} scrolling"
                );
            }
        }
    }

    /// A click at the centre of `r`, scrolling the page to it first, keeping the kit's state
    /// afterwards so a dialog the click opened stays focused for the keys that follow.
    fn click_kept(ui: &mut SettingsUi, p: &Props, r: Rect, window: f32) -> Outcome {
        let off = scroll_for(ui, p, window, r);
        crate::ui::kit::reset();
        crate::ui::kit::containers::scroll_start_at(scroll_id(p.section), off);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0 - off);
        let mut last = Outcome::default();
        for input in [at(x, y), press(x, y), release(x, y)] {
            last = run(ui, p, input, window);
        }
        last
    }

    /// A dialog's Cancel has the focus: Enter closes it and sends nothing; asking again and
    /// choosing the other button (Tab moves to it) sends `what`.
    fn assert_confirms(
        ui: &mut SettingsUi,
        p: &Props,
        r: Rect,
        asked: Confirm,
        what: impl Fn(&SettingsInteraction) -> bool,
    ) {
        let out = click_kept(ui, p, r, 1920.0);
        assert!(out.interactions.is_empty(), "the click only asks");
        assert_eq!(ui.confirming(), Some(asked.clone()));
        let out = run(ui, p, keys(&[KeyCode::Enter]), 1920.0);
        assert!(out.interactions.is_empty(), "Cancel sends nothing");
        assert_eq!(ui.confirming(), None);

        click_kept(ui, p, r, 1920.0);
        assert_eq!(ui.confirming(), Some(asked));
        let none = run(ui, p, keys(&[KeyCode::Tab]), 1920.0);
        assert!(none.interactions.is_empty());
        let out = run(ui, p, keys(&[KeyCode::Enter]), 1920.0);
        assert!(what(&only(out)));
        assert_eq!(ui.confirming(), None);
    }

    #[test]
    fn removing_a_song_folder_asks_first_and_cancel_keeps_it() {
        crate::ui::kit::reset();
        let p = props(SettingsSection::SongFolders, 1920.0);
        let l = folders::layout(
            &p.values,
            section_body(SettingsSection::SongFolders, 1920.0),
        );
        assert_eq!(l.rows.len(), 2);
        let remove = piano_sound::remove_rect(l.rows[1]);
        assert!(remove.w >= size::HIT_MIN && remove.h >= size::HIT_MIN);
        assert_confirms(
            &mut SettingsUi::default(),
            &p,
            remove,
            Confirm::RemoveFolder(1),
            |i| matches!(i, SettingsInteraction::RemoveSongDirectory(1)),
        );
        crate::ui::kit::reset();
    }

    #[test]
    fn add_folder_and_scan_now_send_their_choice_and_scan_now_waits_for_a_running_scan() {
        let p = props(SettingsSection::SongFolders, 1920.0);
        let body = section_body(SettingsSection::SongFolders, 1920.0);
        let l = folders::layout(&p.values, body);
        assert!(matches!(
            only(click(&p, l.add, 1920.0)),
            SettingsInteraction::AddSongDirectory
        ));
        let folders::ScanLayout::Idle { button, .. } = l.scan_body else {
            panic!("idle")
        };
        assert!(button.h >= size::HIT_MIN);
        assert!(matches!(
            only(click(&p, button, 1920.0)),
            SettingsInteraction::RescanLibrary
        ));

        let running = Values {
            scan: ScanView::Running {
                done: 312,
                total: 1040,
                folder: "Practice pieces".into(),
            },
            ..sample_values()
        };
        let l = folders::layout(&running, body);
        let folders::ScanLayout::Running { button, .. } = l.scan_body else {
            panic!("running")
        };
        let p = Props {
            values: running,
            ..p
        };
        assert!(
            click(&p, button, 1920.0).interactions.is_empty(),
            "Scan now is off while a scan runs"
        );
    }

    fn community_layout(values: &Values, window: f32) -> Box<community::Account> {
        match community::layout(values, section_body(SettingsSection::Community, window)) {
            community::Layout::Account(a) => a,
            community::Layout::Unavailable { .. } => panic!("the account is shown"),
        }
    }

    #[test]
    fn removing_a_device_and_deleting_the_space_ask_first() {
        crate::ui::kit::reset();
        let p = props(SettingsSection::Community, 1920.0);
        let l = community_layout(&p.values, 1920.0);
        let space = l.space.as_ref().expect("an account");
        let mut ui = SettingsUi::default();
        ui.ask_remove_device("bb", "Windows laptop");
        assert_eq!(ui.confirming(), Some(Confirm::RemoveDevice("bb".into())));
        let delete = space.delete.1;
        assert!(delete.bottom() > 0.0 && delete.h >= size::HIT_MIN);
        let mut ui = SettingsUi::default();
        ui.ask_delete_space();
        assert_eq!(ui.confirming(), Some(Confirm::DeleteSpace));
    }

    #[test]
    fn the_rename_form_takes_typing_at_once_and_saves_on_enter() {
        crate::ui::kit::reset();
        let p = props(SettingsSection::Community, 1920.0);
        let mut ui = SettingsUi::default();
        ui.open_rename("Mac");
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::gfx::font_definitions());
        let run = |ui: &mut SettingsUi, input: FrameInput| {
            let mut out = Outcome::default();
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1920.0, crate::gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut frame = ctx.run_ui(raw, |egui_ui| {
                crate::gfx::begin_frame(egui_ui.ctx());
                crate::gfx::set_virtual_camera(1920.0);
                crate::ui::kit::begin_frame_with(input.clone());
                out = draw(ui, &p, content(1920.0));
                crate::ui::kit::end_frame();
                crate::gfx::end_frame();
            });
            frame.textures_delta.clear();
            out
        };
        run(&mut ui, FrameInput::default());
        run(&mut ui, FrameInput::default());
        run(
            &mut ui,
            FrameInput {
                typed: " two".into(),
                ..Default::default()
            },
        );
        let out = run(
            &mut ui,
            crate::ui::kit::testing::keys(&[crate::gfx::KeyCode::Enter]),
        );
        assert!(matches!(
            only(out),
            SettingsInteraction::RenameDevice(name) if name == "Mac two"
        ));
        assert!(ui.rename.is_none());
        crate::ui::kit::reset();
    }

    #[test]
    fn forget_and_delete_ask_first_and_send_nothing_until_confirmed() {
        crate::ui::kit::reset();
        let p = props(SettingsSection::Community, 1920.0);
        let l = community_layout(&p.values, 1920.0);
        assert!(l.forget.control.h >= size::HIT_MIN && l.delete.control.h >= size::HIT_MIN);
        assert_confirms(
            &mut SettingsUi::default(),
            &p,
            l.forget.control,
            Confirm::Forget,
            |i| matches!(i, SettingsInteraction::ForgetAccount),
        );
        assert_confirms(
            &mut SettingsUi::default(),
            &p,
            l.delete.control,
            Confirm::DeleteAccount,
            |i| matches!(i, SettingsInteraction::DeleteAccount),
        );
        crate::ui::kit::reset();

        // Without an account only the key can be forgotten, and nothing can be deleted.
        let key_only = Values {
            community: CommunityView::Available(AccountView {
                nickname: None,
                ..account()
            }),
            ..sample_values()
        };
        let p = Props {
            values: key_only,
            ..p
        };
        let l = community_layout(&p.values, 1920.0);
        let mut ui = SettingsUi::default();
        assert!(
            click_kept(&mut ui, &p, l.delete.control, 1920.0)
                .interactions
                .is_empty()
        );
        assert_eq!(ui.confirming(), None);
        crate::ui::kit::reset();
        let none = Values {
            community: CommunityView::Available(AccountView::default()),
            ..sample_values()
        };
        let p = Props { values: none, ..p };
        let l = community_layout(&p.values, 1920.0);
        assert!(
            click_kept(&mut ui, &p, l.forget.control, 1920.0)
                .interactions
                .is_empty()
        );
        assert_eq!(ui.confirming(), None);
        crate::ui::kit::reset();
    }

    #[test]
    fn typing_a_recovery_code_has_the_keyboard_and_plays_no_notes() {
        use crate::computer_keyboard::ComputerKeyboard;
        use crate::ui::kit::focus;
        use midly::MidiMessage;
        crate::ui::kit::reset();
        let p = props(SettingsSection::Community, 1920.0);
        let l = community_layout(&p.values, 1920.0);
        let (field, button) = community::restore_parts(l.restore.control);
        assert!(field.h >= size::HIT_MIN && button.h >= size::HIT_MIN);
        let mut ui = SettingsUi::default();

        // With nothing typed Restore does nothing.
        assert!(
            click_kept(&mut ui, &p, button, 1920.0)
                .interactions
                .is_empty()
        );
        assert!(!focus::text_focused());

        // A click focuses the field: the app now blocks the computer keyboard.
        click_kept(&mut ui, &p, field, 1920.0);
        assert!(focus::text_focused());
        run(
            &mut ui,
            &p,
            FrameInput {
                typed: " AWSED-kjh ".into(),
                ..FrameInput::default()
            },
            1920.0,
        );
        assert_eq!(ui.community.restore.text, " AWSED-kjh ");
        let blocked = focus::text_focused();
        assert!(blocked);
        let mut keyboard = ComputerKeyboard::default();
        let played = keyboard.frame(&[egui::Key::A], &[], false, true);
        assert!(
            matches!(played.as_slice(), [MidiMessage::NoteOn { .. }]),
            "unblocked, a letter plays"
        );
        let out = keyboard.frame(&[egui::Key::W, egui::Key::S], &[], blocked, true);
        assert!(
            out.iter().all(|m| matches!(m, MidiMessage::NoteOff { .. })),
            "a focused field releases and plays nothing"
        );
        assert!(
            keyboard
                .frame(&[egui::Key::D], &[], blocked, true)
                .is_empty()
        );

        // Enter sends the trimmed code once and empties the field.
        let out = run(&mut ui, &p, keys(&[KeyCode::Enter]), 1920.0);
        assert!(
            matches!(only(out), SettingsInteraction::RestoreAccount(code) if code == "AWSED-kjh")
        );
        assert_eq!(ui.community.restore.text, "");
        // Restore sends it too.
        run(
            &mut ui,
            &p,
            FrameInput {
                typed: "KJH".into(),
                ..FrameInput::default()
            },
            1920.0,
        );
        let out = click_kept(&mut ui, &p, button, 1920.0);
        assert!(matches!(only(out), SettingsInteraction::RestoreAccount(code) if code == "KJH"));
        crate::ui::kit::reset();
    }

    #[test]
    fn restore_is_disabled_until_a_code_is_typed() {
        use crate::ui::kit::focus;
        let p = props(SettingsSection::Community, 1920.0);
        let l = community_layout(&p.values, 1920.0);
        let (_, button) = community::restore_parts(l.restore.control);
        let reachable_by_tab = |ui: &mut SettingsUi| {
            let mut found = false;
            for _ in 0..60 {
                run(ui, &p, keys(&[KeyCode::Tab]), 1920.0);
                found |= focus::focused_rect().is_some_and(|r| r.x == button.x && r.y == button.y);
            }
            found
        };
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        assert!(
            !reachable_by_tab(&mut ui),
            "an empty field: Restore is not in the Tab order"
        );
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        ui.community.restore.text = "KJH".into();
        assert!(
            reachable_by_tab(&mut ui),
            "a typed code: Restore can be focused"
        );
        crate::ui::kit::reset();
    }

    #[test]
    fn share_and_show_code_send_their_choice() {
        let p = props(SettingsSection::Community, 1920.0);
        let l = community_layout(&p.values, 1920.0);
        let switch = controls::toggle_rect(l.sharing.control);
        assert!(matches!(
            only(click(&p, switch, 1920.0)),
            SettingsInteraction::ShareScores(false)
        ));
        assert!(matches!(
            only(click(&p, l.code.control, 1920.0)),
            SettingsInteraction::ToggleRecoveryCode
        ));
        // Without a key the code cannot be shown.
        let no_key = Values {
            community: CommunityView::Available(AccountView {
                has_key: false,
                ..account()
            }),
            ..sample_values()
        };
        let p = Props {
            values: no_key,
            ..p
        };
        let l = community_layout(&p.values, 1920.0);
        assert!(click(&p, l.code.control, 1920.0).interactions.is_empty());
    }

    fn code_values() -> Values {
        let code = "ABCD-EFGH-IJKL-MNOP-QRST-UVWX-YZ23-4567-ABCD-EFGH-IJKL-MNOP-QRST";
        let view = AccountView {
            code: Some(code.into()),
            local_server: Some("http://localhost:8080".into()),
            ..account()
        };
        Values {
            community: CommunityView::Available(view),
            ..sample_values()
        }
    }

    #[test]
    fn song_folders_and_community_draw_in_every_state_theme_width_and_text_size() {
        use neothesia_core::design::studio::with_text_scale;
        let empty = Values {
            folders: Vec::new(),
            built_in: Vec::new(),
            scan: ScanView::Idle { songs: None },
            ..sample_values()
        };
        let scanning = |done, total, folder: &str| Values {
            scan: ScanView::Running {
                done,
                total,
                folder: folder.into(),
            },
            ..sample_values()
        };
        let folder_states = [
            sample_values(),
            empty,
            scanning(312, 1040, "Practice pieces"),
            scanning(0, 0, ""),
        ];
        let community = |view| Values {
            community: view,
            ..sample_values()
        };
        let community_states = [
            community(CommunityView::Unavailable),
            community(CommunityView::Available(AccountView::default())),
            community(CommunityView::Available(account())),
            code_values(),
            link_values(),
        ];
        for pct in [100, 115, 130] {
            for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
                for window in [1920.0, 1440.0] {
                    for (section, states) in [
                        (SettingsSection::SongFolders, &folder_states[..]),
                        (SettingsSection::Community, &community_states[..]),
                    ] {
                        for values in states {
                            let p = Props {
                                values: values.clone(),
                                ..props(section, window)
                            };
                            let shapes = with_text_scale(pct, || draw_headless(&p, kind, window));
                            assert!(shapes > 30, "{section:?} {kind:?} {window} {pct}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_rows_of_both_sections_stay_inside_their_cards_with_44px_controls() {
        use neothesia_core::design::studio::with_text_scale;
        let inside = |inner: Rect, card: Rect, what: &str| {
            assert!(
                inner.x >= card.x
                    && inner.right() <= card.right()
                    && inner.y >= card.y
                    && inner.bottom() <= card.bottom(),
                "{what}: {inner:?} in {card:?}"
            );
        };
        for pct in [100, 130] {
            for window in [1920.0, 1440.0] {
                with_text_scale(pct, || {
                    let body = section_body(SettingsSection::SongFolders, window);
                    let v = sample_values();
                    let l = folders::layout(&v, body);
                    for row in &l.rows {
                        inside(piano_sound::remove_rect(*row), l.yours, "remove");
                        assert!(row.h >= 72.0);
                    }
                    inside(l.add, l.yours, "add");
                    for row in &l.also_rows {
                        inside(*row, l.also.unwrap(), "built in");
                    }
                    for scan in [
                        v.scan.clone(),
                        ScanView::Running {
                            done: 1,
                            total: 2,
                            folder: "A".into(),
                        },
                    ] {
                        let l = folders::layout(
                            &Values {
                                scan,
                                ..sample_values()
                            },
                            body,
                        );
                        match l.scan_body {
                            folders::ScanLayout::Idle { row, button } => {
                                inside(row, l.scan, "scan row");
                                inside(button, l.scan, "scan now");
                                assert!(button.h >= size::HIT_MIN);
                            }
                            folders::ScanLayout::Running {
                                title,
                                bar,
                                caption,
                                button,
                            } => {
                                for r in [title, bar, caption, button] {
                                    inside(r, l.scan, "scan progress");
                                }
                            }
                        }
                    }
                    let end = folders::layout(&v, body).scan.bottom() - body.y;
                    assert!((folders::height(&v, body.w) - end).abs() < 0.01);

                    let v = code_values();
                    let a = community_layout(&v, window);
                    for (placed, card) in [
                        (&a.account, 0),
                        (&a.sharing, 1),
                        (&a.code, 2),
                        (&a.restore, 2),
                        (&a.forget, 3),
                        (&a.delete, 3),
                    ] {
                        inside(placed.row, a.cards[card], "row");
                        inside(placed.control, placed.row, "control");
                        assert!(placed.control.h >= size::HIT_MIN);
                    }
                    let sp = a.space.as_ref().expect("the space cards");
                    for (row, slot) in [sp.sync, sp.places, sp.save, sp.delete]
                        .into_iter()
                        .chain(sp.devices.iter().copied())
                    {
                        inside(slot, row, "space control");
                        assert!(slot.h >= size::HIT_MIN);
                    }
                    for (rect, card) in [(sp.link, 1), (sp.sync.0, 0), (sp.delete.0, 2)] {
                        inside(rect, sp.cards[card], "space");
                    }
                    assert!(a.cards[0].bottom() <= sp.cards[0].y);
                    assert!(sp.cards[2].bottom() <= a.cards[1].y);
                    inside(
                        a.code_box.expect("the code is shown"),
                        a.code.row,
                        "code box",
                    );
                    let (field, button) = community::restore_parts(a.restore.control);
                    inside(field, a.restore.row, "field");
                    inside(button, a.restore.row, "restore");
                    assert!(field.right() <= button.x);
                    let body = section_body(SettingsSection::Community, window);
                    assert!(
                        (community::height(&v, body.w) - (a.cards[3].bottom() - body.y)).abs()
                            < 0.01
                    );
                });
            }
        }
    }

    /// One snapshot of the page: its file name, what it shows, the theme, and the confirm dialog
    /// open over it, if any.
    struct Shot {
        name: &'static str,
        props: Props,
        kind: ThemeKind,
        window: f32,
        confirm: Option<fn(&mut SettingsUi)>,
        /// How far the page is scrolled.
        scroll: f32,
        /// The Piano sound banks to draw, for the shots of that section.
        piano: Option<fn() -> piano_sound::PianoSound>,
    }

    fn shot(name: &'static str, section: SettingsSection, kind: ThemeKind, values: Values) -> Shot {
        Shot {
            name,
            props: Props {
                values,
                ..props(section, 1920.0)
            },
            kind,
            window: 1920.0,
            confirm: None,
            scroll: 0.0,
            piano: None,
        }
    }

    /// Local profiles with a child and a grown-up beside the player who plays.
    fn profile_values() -> Values {
        let card = |id: &str, name: &str, kids| crate::profiles::PlayerCard {
            id: id.into(),
            name: name.into(),
            level: None,
            kids,
        };
        Values {
            profiles: vec![
                card("default", "Default", false),
                card("noa", "Noa", true),
                card("alex", "Alex", false),
            ],
            ..sample_values()
        }
    }

    /// Devices at `window` wide, scrolled so the computer keyboard and the microphone fill the page.
    fn devices_computer_shot(
        name: &'static str,
        kind: ThemeKind,
        window: f32,
        values: Values,
    ) -> Shot {
        let body = section_body(SettingsSection::Devices, window);
        let computer = devices_layout(&values, window).cards[1];
        Shot {
            name,
            props: Props {
                values,
                ..props(SettingsSection::Devices, window)
            },
            kind,
            window,
            confirm: None,
            scroll: computer.y - body.y - 80.0,
            piano: None,
        }
    }

    fn devices_rail_shot(values: Values) -> Shot {
        devices_computer_shot(
            "settings-devices-rail-light.png",
            ThemeKind::Light,
            1440.0,
            values,
        )
    }

    /// Appearance scrolled to the Notes card, with solfège names everywhere.
    fn notes_shot(name: &'static str, kind: ThemeKind, window: f32, pct: u16) -> Shot {
        use neothesia_core::config::{KeyNames, NoteNaming};
        let values = Values {
            theme: kind,
            text_scale: pct,
            note_style: crate::note_style::NoteStyle {
                naming: NoteNaming::Solfege,
                ..Default::default()
            },
            key_names: KeyNames::All,
            note_labels: true,
            ..sample_values()
        };
        let body = section_body(SettingsSection::Appearance, window);
        let notes = neothesia_core::design::studio::with_text_scale(pct, || {
            appearance::layout(&values, body).cards[2]
        });
        Shot {
            name,
            props: Props {
                values,
                ..props(SettingsSection::Appearance, window)
            },
            kind,
            window,
            confirm: None,
            scroll: notes.y - body.y,
            piano: None,
        }
    }

    /// Community scrolled to the space card `card`.
    fn community_shot(name: &'static str, values: Values, card: usize) -> Shot {
        let body = section_body(SettingsSection::Community, 1920.0);
        let y = community_layout(&values, 1920.0)
            .space
            .expect("an account")
            .cards[card]
            .y;
        Shot {
            scroll: (y - body.y - 80.0).max(0.0),
            ..shot(name, SettingsSection::Community, ThemeKind::Dark, values)
        }
    }

    fn settings_shots() -> Vec<Shot> {
        let dark = sample_values();
        let light = Values {
            theme: ThemeKind::Light,
            ..sample_values()
        };
        let contrast = Values {
            theme: ThemeKind::HighContrast,
            reduce_motion: true,
            text_scale: 115,
            ..sample_values()
        };
        vec![
            shot(
                "settings-general-dark.png",
                SettingsSection::General,
                ThemeKind::Dark,
                dark.clone(),
            ),
            shot(
                "settings-appearance-light.png",
                SettingsSection::Appearance,
                ThemeKind::Light,
                light.clone(),
            ),
            notes_shot(
                "settings-appearance-notes-dark.png",
                ThemeKind::Dark,
                1920.0,
                100,
            ),
            shot(
                "settings-lumi-dark.png",
                SettingsSection::Devices,
                ThemeKind::Dark,
                lumi_values(),
            ),
            shot(
                "settings-accessibility-high_contrast.png",
                SettingsSection::Accessibility,
                ThemeKind::HighContrast,
                contrast,
            ),
            shot(
                "settings-about-light.png",
                SettingsSection::About,
                ThemeKind::Light,
                light.clone(),
            ),
            Shot {
                confirm: Some(SettingsUi::ask_reset),
                ..shot(
                    "settings-reset-confirm-dark.png",
                    SettingsSection::General,
                    ThemeKind::Dark,
                    dark.clone(),
                )
            },
            shot(
                "settings-profiles-dark.png",
                SettingsSection::Profiles,
                ThemeKind::Dark,
                profile_values(),
            ),
            shot(
                "settings-devices-dark.png",
                SettingsSection::Devices,
                ThemeKind::Dark,
                dark.clone(),
            ),
            devices_computer_shot(
                "settings-devices-azerty-dark.png",
                ThemeKind::Dark,
                1920.0,
                Values {
                    computer_choice: ComputerKeyboardChoice::Manual(ComputerKeyboardLayout::Azerty),
                    use_computer_keyboard: true,
                    ..sample_values()
                },
            ),
            devices_computer_shot(
                "settings-devices-match-qwertz-dark.png",
                ThemeKind::Dark,
                1920.0,
                Values {
                    detected_layout: Some(ComputerKeyboardLayout::Qwertz),
                    use_computer_keyboard: true,
                    ..sample_values()
                },
            ),
            devices_rail_shot(Values {
                theme: ThemeKind::Light,
                detected_layout: Some(ComputerKeyboardLayout::Qwertz),
                ..sample_values()
            }),
            shot(
                "settings-midi-light.png",
                SettingsSection::Midi,
                ThemeKind::Light,
                light,
            ),
            shot(
                "settings-audio-dark.png",
                SettingsSection::Audio,
                ThemeKind::Dark,
                dark.clone(),
            ),
            Shot {
                piano: Some(piano_sound::tests::sample),
                ..shot(
                    "settings-piano-sound-dark.png",
                    SettingsSection::PianoSound,
                    ThemeKind::Dark,
                    dark.clone(),
                )
            },
            Shot {
                name: "settings-piano-sound-rail-dark.png",
                props: Props {
                    rail: true,
                    values: dark.clone(),
                    ..props(SettingsSection::PianoSound, 1440.0)
                },
                window: 1440.0,
                piano: Some(piano_sound::tests::sample),
                ..shot(
                    "",
                    SettingsSection::PianoSound,
                    ThemeKind::Dark,
                    dark.clone(),
                )
            },
            shot(
                "settings-no-keyboards-dark.png",
                SettingsSection::Devices,
                ThemeKind::Dark,
                Values {
                    devices: Vec::new(),
                    ..dark.clone()
                },
            ),
            shot(
                "settings-folders-light.png",
                SettingsSection::SongFolders,
                ThemeKind::Light,
                Values {
                    theme: ThemeKind::Light,
                    ..sample_values()
                },
            ),
            Shot {
                scroll: 140.0,
                ..shot(
                    "settings-folders-scanning-dark.png",
                    SettingsSection::SongFolders,
                    ThemeKind::Dark,
                    Values {
                        scan: ScanView::Running {
                            done: 312,
                            total: 1040,
                            folder: "Practice pieces".into(),
                        },
                        ..sample_values()
                    },
                )
            },
            Shot {
                confirm: Some(|ui| ui.ask_remove_folder(1, "Practice pieces")),
                ..shot(
                    "settings-folders-remove-confirm-dark.png",
                    SettingsSection::SongFolders,
                    ThemeKind::Dark,
                    dark.clone(),
                )
            },
            shot(
                "settings-community-dark.png",
                SettingsSection::Community,
                ThemeKind::Dark,
                dark.clone(),
            ),
            community_shot("settings-community-space-dark.png", sample_values(), 0),
            community_shot("settings-community-link-dark.png", link_values(), 1),
            Shot {
                confirm: Some(|ui| ui.ask_delete_space()),
                ..community_shot(
                    "settings-community-delete-space-dark.png",
                    sample_values(),
                    2,
                )
            },
            Shot {
                confirm: Some(|ui| ui.ask_delete_account("moonlit_keys")),
                ..shot(
                    "settings-community-delete-confirm-dark.png",
                    SettingsSection::Community,
                    ThemeKind::Dark,
                    dark.clone(),
                )
            },
            shot(
                "settings-community-unavailable-dark.png",
                SettingsSection::Community,
                ThemeKind::Dark,
                Values {
                    community: CommunityView::Unavailable,
                    ..dark
                },
            ),
        ]
    }

    fn plugin_values(theme: ThemeKind) -> Values {
        use super::super::plugins::{KeyboardRow, Lit, PluginRow, PluginsView};
        let row = |key: &str, name: &str, by: Option<&str>| PluginRow {
            key: key.into(),
            name: name.into(),
            keyboard: name.into(),
            by: by.map(Into::into),
        };
        let keyboard = |name: &str, lit| KeyboardRow {
            id: DeviceId(name.into()),
            name: name.into(),
            lit,
        };
        Values {
            theme,
            plugins: Some(PluginsView {
                keyboards: vec![
                    keyboard("LUMI Keys", Lit::BuiltIn { ready: true }),
                    keyboard("Colour Keys 61", Lit::PlugIn(Some("colour-keys-61".into()))),
                ],
                plugins: vec![
                    row("colour-keys-61", "Colour Keys 61", None),
                    row("lina@red-light-keys", "Red Light Keys", Some("lina")),
                ],
                get_more: true,
            }),
            ..sample_values()
        }
    }

    /// `LIGHT_PNG_DIR=$PWD/design/studio-stage/light-plugins cargo test -p neothesia write_light_settings_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_light_settings_pngs() {
        let out = std::env::var_os("LIGHT_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set LIGHT_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        for (name, kind) in [
            ("settings-dark.png", ThemeKind::Dark),
            ("settings-high-contrast.png", ThemeKind::HighContrast),
        ] {
            let shot = shot(name, SettingsSection::Devices, kind, plugin_values(kind));
            render_png(&shot).save(out.join(name)).unwrap();
        }
    }

    #[test]
    fn the_light_plug_ins_page_opens_from_devices_and_escape_closes_it() {
        let p = props(SettingsSection::Devices, 1920.0);
        let body = section_body(SettingsSection::Devices, 1920.0);
        let devices::Layout::List(list) = devices::layout(&p.values, body) else {
            panic!("the list");
        };
        let row = list.lights_row;
        let open = Rect::new(row.right() - 60.0, row.y + row.h / 2.0 - 10.0, 40.0, 20.0);
        assert!(matches!(
            click(&p, open, 1920.0).interactions.as_slice(),
            [SettingsInteraction::ShowLightPlugins(true)]
        ));
        crate::ui::kit::reset();
        let page = with_values(
            SettingsSection::Devices,
            1920.0,
            plugin_values(ThemeKind::Dark),
        );
        let out = run(
            &mut SettingsUi::default(),
            &page,
            keys(&[KeyCode::Escape]),
            1920.0,
        );
        assert!(matches!(
            out.interactions.as_slice(),
            [SettingsInteraction::ShowLightPlugins(false)]
        ));
        crate::ui::kit::reset();
    }

    /// Every page state the snapshot writer draws, at every text size: no text is cut and none overlaps another.
    #[test]
    fn no_settings_text_is_cut_at_any_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_cut, texts_overlapping,
        };
        let mut problems = Vec::new();
        for mut shot in settings_shots() {
            for pct in [100, 115, 130] {
                let mut ui = SettingsUi::default();
                if let Some(piano) = shot.piano {
                    ui.piano = piano();
                }
                if let Some(ask) = shot.confirm {
                    ask(&mut ui);
                }
                shot.props.values.text_scale = pct;
                let props = &shot.props;
                let texts = crate::ui::theme::with_theme(shot.kind, || {
                    drawn_at_scale(pct, || {
                        crate::ui::kit::containers::scroll_start_at(
                            scroll_id(props.section),
                            shot.scroll,
                        );
                        draw(&mut ui, props, content(shot.window));
                    })
                });
                for p in texts_cut(&texts, &[])
                    .into_iter()
                    .chain(texts_overlapping(&texts))
                {
                    problems.push(format!(
                        "{} at {pct}%: {p}",
                        if shot.name.is_empty() {
                            "rail"
                        } else {
                            shot.name
                        }
                    ));
                }
            }
        }
        assert_no_problems("Settings", problems);
    }

    /// Every section at both page widths, in the states that change its content, at every text
    /// size: no text is cut and none overlaps another. (The snapshot shots above are mostly 1920 wide.)
    #[test]
    fn no_section_text_is_cut_at_either_width_and_any_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_cut, texts_overlapping,
        };
        let empty = Values {
            folders: Vec::new(),
            built_in: Vec::new(),
            scan: ScanView::Idle { songs: None },
            ..sample_values()
        };
        let scanning = Values {
            scan: ScanView::Running {
                done: 312,
                total: 1040,
                folder: "Practice pieces".into(),
            },
            ..sample_values()
        };
        let computer = Values {
            computer_choice: ComputerKeyboardChoice::Manual(ComputerKeyboardLayout::Azerty),
            use_computer_keyboard: true,
            detected_layout: Some(ComputerKeyboardLayout::Qwertz),
            ..sample_values()
        };
        let community = |view| Values {
            community: view,
            ..sample_values()
        };
        let states: Vec<(SettingsSection, Values)> = vec![
            (SettingsSection::General, sample_values()),
            (SettingsSection::Appearance, sample_values()),
            (SettingsSection::Devices, sample_values()),
            (SettingsSection::Devices, computer),
            (
                SettingsSection::Devices,
                Values {
                    devices: Vec::new(),
                    ..sample_values()
                },
            ),
            (SettingsSection::Devices, plugin_values(ThemeKind::Dark)),
            (SettingsSection::Midi, sample_values()),
            (SettingsSection::Audio, sample_values()),
            (SettingsSection::PianoSound, sample_values()),
            (SettingsSection::SongFolders, sample_values()),
            (SettingsSection::SongFolders, empty),
            (SettingsSection::SongFolders, scanning),
            (
                SettingsSection::Community,
                community(CommunityView::Unavailable),
            ),
            (
                SettingsSection::Community,
                community(CommunityView::Available(AccountView::default())),
            ),
            (SettingsSection::Community, sample_values()),
            (SettingsSection::Community, code_values()),
            (SettingsSection::Community, link_values()),
            (SettingsSection::Accessibility, sample_values()),
            (SettingsSection::About, sample_values()),
        ];
        let mut problems = Vec::new();
        for window in [1440.0, 1920.0] {
            for pct in [100, 115, 130] {
                for (section, values) in &states {
                    let mut ui = SettingsUi::default();
                    if *section == SettingsSection::PianoSound {
                        ui.piano = piano_sound::tests::sample();
                    }
                    let props = Props {
                        values: Values {
                            text_scale: pct,
                            ..values.clone()
                        },
                        ..props(*section, window)
                    };
                    let texts = drawn_at_scale(pct, || {
                        draw(&mut ui, &props, content(window));
                    });
                    for p in texts_cut(&texts, &[])
                        .into_iter()
                        .chain(texts_overlapping(&texts))
                    {
                        problems.push(format!("{section:?} at {window} / {pct}%: {p}"));
                    }
                }
            }
        }
        assert_no_problems("Settings sections", problems);
    }

    #[test]
    fn the_text_preview_wraps_its_detail_and_the_row_grows_with_it() {
        let height = |window: f32, pct: u16| {
            let mut v = sample_values();
            v.text_scale = pct;
            let body = section_body(SettingsSection::Accessibility, window);
            neothesia_core::design::studio::with_text_scale(pct, || {
                appearance::access_layout(&v, body).preview.h
            })
        };
        let line = neothesia_core::design::studio::with_text_scale(130, || {
            TextStyle::Body.spec().line_height
        });
        assert!(
            height(1440.0, 130) >= height(1920.0, 130) + line,
            "the narrow preview needs a second line of detail"
        );
    }

    /// The page in the shell, drawn offscreen.
    fn render_png(shot: &Shot) -> image::RgbaImage {
        use crate::gfx;
        use crate::ui::shell::{DeviceStatus, SidebarItem, shell_layout, sidebar};
        crate::ui::kit::reset();
        // Opening animations snap, so the dialog is fully shown in the first frames.
        crate::ui::theme::set_reduce_motion(true);
        let window = shot.window;
        let shell = shell_layout(window);
        let device = DeviceStatus {
            name: "Digital Piano".into(),
            detail: "USB MIDI \u{b7} ready".into(),
            connected: true,
        };
        let mut ui = SettingsUi::default();
        if let Some(piano) = shot.piano {
            ui.piano = piano();
        }
        if let Some(ask) = shot.confirm {
            ask(&mut ui);
        }
        crate::ui::kit::containers::scroll_start_at(scroll_id(shot.props.section), shot.scroll);
        let image = crate::ui::theme::with_theme(shot.kind, || {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(window, gfx::VIRTUAL_H))
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_ui(|egui_ui| {
                    let ctx = egui_ui.ctx().clone();
                    ctx.set_fonts(gfx::font_definitions());
                    gfx::begin_frame(&ctx);
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    let bg: gfx::Color = theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, window, gfx::VIRTUAL_H, bg);
                    sidebar(&shell, SidebarItem::Settings, &device, &Default::default());
                    draw(&mut ui, &shot.props, shell.content);
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::theme::set_reduce_motion(false);
        crate::ui::kit::reset();
        image
    }

    /// `SETTINGS_PNG_DIR=$PWD/design/studio-stage/5 cargo test -p neothesia write_settings_pngs -- --ignored`
    /// (an absolute path: tests run inside `neothesia/`).
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_settings_pngs() {
        let out = std::env::var_os("SETTINGS_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set SETTINGS_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        for shot in settings_shots() {
            render_png(&shot).save(out.join(shot.name)).unwrap();
        }
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let dark = sample_values();
        let contrast = Values {
            theme: ThemeKind::HighContrast,
            reduce_motion: true,
            text_scale: 130,
            ..sample_values()
        };
        let rail = |section, values: &Values| Shot {
            props: Props {
                rail: true,
                values: values.clone(),
                ..props(section, 1440.0)
            },
            window: 1440.0,
            ..shot("", section, ThemeKind::Dark, dark.clone())
        };
        let mut shots = vec![
            (
                "settings-general-130-dark.png",
                render_png(&shot(
                    "",
                    SettingsSection::General,
                    ThemeKind::Dark,
                    dark.clone(),
                )),
            ),
            (
                "settings-general-130-rail-dark.png",
                render_png(&rail(SettingsSection::General, &dark)),
            ),
            (
                "settings-devices-130-dark.png",
                render_png(&shot(
                    "",
                    SettingsSection::Devices,
                    ThemeKind::Dark,
                    dark.clone(),
                )),
            ),
            (
                "settings-devices-130-rail-dark.png",
                render_png(&rail(SettingsSection::Devices, &dark)),
            ),
            (
                "settings-accessibility-130-high_contrast.png",
                render_png(&shot(
                    "",
                    SettingsSection::Accessibility,
                    ThemeKind::HighContrast,
                    contrast,
                )),
            ),
            (
                "settings-appearance-130-rail-dark.png",
                render_png(&rail(SettingsSection::Appearance, &dark)),
            ),
            (
                "settings-accessibility-130-rail-dark.png",
                render_png(&rail(
                    SettingsSection::Accessibility,
                    &Values {
                        text_scale: 130,
                        ..dark.clone()
                    },
                )),
            ),
        ];
        // The other pages, to look at: the committed mockup shots at 130 %.
        for shot in settings_shots() {
            let name: &'static str = Box::leak(
                shot.name
                    .replace("settings-", "settings-all-130-")
                    .into_boxed_str(),
            );
            shots.push((name, render_png(&shot)));
        }
        shots
    }
}
