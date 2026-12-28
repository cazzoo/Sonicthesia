//! Upload validation: metadata, MIDI, course, kids pack and light plug-in files.

use crate::config::Limits;
use crate::error::{ApiFail, ApiResult};
use community_proto::api::{ApiErrorCode, ItemKind, ShareMeta};
use course_model::model::{Course, NoteSource};
use kids_pack::{Pack, PackKind, Picture};
use light_plugins::LightPlugin;

fn invalid(msg: impl Into<String>) -> ApiFail {
    ApiFail::new(ApiErrorCode::InvalidFile, msg)
}

/// Longest course description (the subtitle of a course).
pub const MAX_COURSE_SUBTITLE: usize = 200;

pub fn check_meta(meta: &ShareMeta, kind: ItemKind, l: &Limits) -> ApiResult<()> {
    // Nothing to check: a kids pack's metadata comes from its file (`kids_pack_meta`).
    if kind == ItemKind::KidsPack {
        return Ok(());
    }
    // Nothing to check: a light plug-in's metadata comes from its file (`light_plugin_meta`).
    if kind == ItemKind::LightPlugin {
        return Ok(());
    }
    if meta.title.trim().is_empty() || meta.title.chars().count() > l.max_title_chars {
        return Err(invalid(format!(
            "title must be 1-{} characters",
            l.max_title_chars
        )));
    }
    let max_sub = match kind {
        ItemKind::Song => l.max_title_chars,
        ItemKind::Course => MAX_COURSE_SUBTITLE,
        ItemKind::KidsPack => 0,
        ItemKind::LightPlugin => 0,
    };
    if meta.subtitle.chars().count() > max_sub {
        return Err(invalid(format!(
            "description is longer than {max_sub} characters"
        )));
    }
    if !(1..=5).contains(&meta.difficulty) {
        return Err(invalid("difficulty must be 1-5"));
    }
    if meta.tags.len() > l.max_tags
        || meta
            .tags
            .iter()
            .any(|t| t.trim().is_empty() || t.chars().count() > l.max_tag_chars)
    {
        return Err(invalid(format!(
            "at most {} tags of at most {} characters",
            l.max_tags, l.max_tag_chars
        )));
    }
    Ok(())
}

pub fn check_midi(bytes: &[u8], l: &Limits) -> ApiResult<()> {
    if bytes.len() > l.max_midi_bytes {
        return Err(ApiFail::new(
            ApiErrorCode::TooLarge,
            "MIDI file is too large",
        ));
    }
    midi_file::MidiFile::from_bytes("upload", bytes)
        .map(|_| ())
        .map_err(|e| invalid(format!("not a readable MIDI file: {e}")))
}

/// A parsed course plus the community songs it references.
pub struct CourseFile {
    pub course: Course,
    pub song_ids: Vec<String>,
}

pub fn check_course(bytes: &[u8], l: &Limits) -> ApiResult<CourseFile> {
    if bytes.len() > l.max_course_bytes {
        return Err(ApiFail::new(
            ApiErrorCode::TooLarge,
            "course file is too large",
        ));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| invalid("course is not UTF-8 text"))?;
    let course =
        course_model::parse_course(text).map_err(|e| invalid(format!("invalid course: {e}")))?;
    if !community_proto::ids::validate_course_id(&course.id) {
        return Err(invalid(
            "course id must be 1-64 characters of letters, digits, _ - or . and not start with a dot",
        ));
    }
    let mut song_ids: Vec<String> = Vec::new();
    for lesson in course.lessons() {
        match &lesson.source {
            NoteSource::SongFile { .. } => {
                return Err(invalid("courses may not use local song files"));
            }
            NoteSource::CommunitySong { id, .. } if !song_ids.contains(id) => {
                song_ids.push(id.clone());
            }
            _ => {}
        }
    }
    Ok(CourseFile { course, song_ids })
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
/// Parse and validate a kids pack; the size is checked before anything is parsed.
pub fn check_kids_pack(bytes: &[u8], l: &Limits) -> ApiResult<Pack> {
    if bytes.len() > kids_pack::MAX_BYTES {
        return Err(ApiFail::new(
            ApiErrorCode::TooLarge,
            "kids pack file is too large",
        ));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| invalid("pack is not UTF-8 text"))?;
    let pack = kids_pack::parse(text).map_err(|e| invalid(format!("invalid kids pack: {e}")))?;
    if pack.title.chars().count() > l.max_title_chars {
        return Err(invalid(format!(
            "title must be 1-{} characters",
            l.max_title_chars
        )));
    }
    Ok(pack)
}

/// The tag of a pack's kind, also the value of the list's `kind` filter.
pub fn kids_kind_tag(kind: PackKind) -> &'static str {
    match kind {
        PackKind::Game => "game",
        PackKind::Course => "course",
    }
}

fn picture_tag(picture: Picture) -> &'static str {
    match picture {
        Picture::Moon => "pic-moon",
        Picture::Star => "pic-star",
        Picture::Bell => "pic-bell",
        Picture::Boat => "pic-boat",
        Picture::House => "pic-house",
        Picture::Heart => "pic-heart",
        Picture::Fish => "pic-fish",
        Picture::Tree => "pic-tree",
    }
}

/// The metadata of a shared kids pack. Only the rights tick is the sender's: everything the list
/// shows comes from the file.
pub fn kids_pack_meta(pack: &Pack, rights_confirmed: bool) -> ShareMeta {
    let subtitle = match (pack.kind, pack.stones.len()) {
        (PackKind::Game, _) => "Game".to_string(),
        (PackKind::Course, 1) => "Course, 1 stone".to_string(),
        (PackKind::Course, n) => format!("Course, {n} stones"),
    };
    ShareMeta {
        title: pack.title.clone(),
        subtitle,
        // Not used for this kind; the column holds 1 to 5.
        difficulty: 1,
        tags: vec![
            kids_kind_tag(pack.kind).to_string(),
            format!("age-{}", pack.age),
            picture_tag(pack.picture).to_string(),
        ],
        rights_confirmed,
    }
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
/// Parse a light plug-in and run it once in the sandbox. CPU bound: call off the async workers.
pub fn check_light_plugin(bytes: &[u8], l: &Limits) -> ApiResult<LightPlugin> {
    if bytes.len() > l.max_light_plugin_bytes {
        return Err(ApiFail::new(
            ApiErrorCode::TooLarge,
            "light plug-in file is too large",
        ));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| invalid("plug-in is not UTF-8 text"))?;
    let plugin = LightPlugin::parse(text).map_err(invalid)?;
    light_plugins::check(&plugin).map_err(|e| invalid(e.to_string()))?;
    Ok(plugin)
}

/// The metadata of a shared light plug-in. Only the rights tick is the sender's: what the list
/// shows must be what the file does.
pub fn light_plugin_meta(plugin: &LightPlugin, rights_confirmed: bool) -> ShareMeta {
    let how = if plugin.is_code() { "code" } else { "blocks" };
    ShareMeta {
        title: plugin.name.trim().to_string(),
        subtitle: plugin.keyboard.clone(),
        difficulty: 1,
        tags: vec![how.to_string()],
        rights_confirmed,
    }
}
