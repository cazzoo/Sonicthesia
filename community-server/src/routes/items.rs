use crate::AppState;
use crate::auth::{Signed, client_ip_hash};
use crate::db;
use crate::error::{ApiFail, ApiResult};
use crate::limits::{DAY, Daily};
use crate::routes::reports::kind_str;
use crate::validate;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use community_proto::api::{
    ApiErrorCode, ItemKind, ItemSummary, ListPage, ListQuery, ShareMeta, Sort,
};
use community_proto::ids::{course_server_id, song_id};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Deserialize;
use serde::de::DeserializeOwned;

pub const PAGE_SIZE: u32 = 20;

/// Live items only. A course is live only while every song it references is live too; this is
/// computed per query, so un-hiding a song brings its courses back.
pub(crate) const VISIBLE: &str = "i.hidden = 0 AND i.owner_deleted = 0 AND i.taken_down_at IS NULL \
     AND a.deleted_at IS NULL \
     AND NOT EXISTS (SELECT 1 FROM course_songs cs \
         JOIN items s ON s.kind = 'song' AND s.id = cs.song_id \
         JOIN accounts sa ON sa.public_key = s.uploader_key \
         WHERE i.kind = 'course' AND cs.course_id = i.id \
           AND (s.hidden = 1 OR s.owner_deleted = 1 OR s.taken_down_at IS NOT NULL \
                OR sa.deleted_at IS NOT NULL))";
const SUMMARY_COLS: &str = "i.kind, i.id, i.title, i.subtitle, i.difficulty, i.tags_json, \
     a.nickname, i.downloads, i.uploaded_at, i.version";

/// An unknown kind is an error, never silently another kind.
fn kind_of(s: &str) -> rusqlite::Result<ItemKind> {
    match s {
        "song" => Ok(ItemKind::Song),
        "course" => Ok(ItemKind::Course),
        "kids_pack" => Ok(ItemKind::KidsPack),
        "light_plugin" => Ok(ItemKind::LightPlugin),
        other => Err(rusqlite::Error::FromSqlConversionFailure(
            0,
            rusqlite::types::Type::Text,
            format!("unknown item kind '{other}'").into(),
        )),
    }
}

fn summary(r: &Row) -> rusqlite::Result<ItemSummary> {
    let kind: String = r.get(0)?;
    let tags_json: String = r.get(5)?;
    Ok(ItemSummary {
        kind: kind_of(&kind)?,
        id: r.get(1)?,
        title: r.get(2)?,
        subtitle: r.get(3)?,
        difficulty: r.get::<_, i64>(4)? as u8,
        tags: serde_json::from_str(&tags_json).unwrap_or_default(),
        uploader: r.get(6)?,
        downloads: r.get::<_, i64>(7)? as u64,
        uploaded_at: r.get(8)?,
        version: r.get::<_, i64>(9)? as u32,
    })
}

fn find_visible(c: &Connection, kind: ItemKind, id: &str) -> ApiResult<ItemSummary> {
    c.query_row(
        &format!(
            "SELECT {SUMMARY_COLS} FROM items i JOIN accounts a ON a.public_key = i.uploader_key
             WHERE i.kind = ?1 AND i.id = ?2 AND {VISIBLE}"
        ),
        params![kind_str(kind), id],
        summary,
    )
    .optional()?
    .ok_or_else(ApiFail::not_found)
}

/// Who shares these bytes as a catalogue song that can be seen now, if anyone.
pub(crate) fn catalogue_uploader(c: &Connection, sha: &str) -> rusqlite::Result<Option<String>> {
    c.query_row(
        &format!(
            "SELECT a.nickname FROM items i JOIN accounts a ON a.public_key = i.uploader_key
             WHERE i.kind = 'song' AND i.file_sha = ?1 AND {VISIBLE}"
        ),
        params![sha],
        |r| r.get(0),
    )
    .optional()
}

fn like_pattern(q: &str) -> String {
    let mut s = String::from("%");
    for ch in q.trim().chars() {
        if matches!(ch, '%' | '_' | '\\') {
            s.push('\\');
        }
        s.push(ch);
    }
    s.push('%');
    s
}

/// `tags`: the item must have each of these as a whole tag.
fn list(
    state: &AppState,
    kind: ItemKind,
    q: ListQuery,
    tags: [Option<String>; 2],
) -> ApiResult<Json<ListPage>> {
    let pattern =
        q.q.as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(like_pattern);
    let order = match q.sort {
        Sort::New => "i.uploaded_at DESC, i.rowid DESC",
        Sort::Popular => "i.downloads DESC, i.uploaded_at DESC, i.rowid DESC",
    };
    let sql = format!(
        "SELECT {SUMMARY_COLS} FROM items i JOIN accounts a ON a.public_key = i.uploader_key
         WHERE i.kind = ?1 AND {VISIBLE}
           AND (?2 IS NULL OR i.title LIKE ?2 ESCAPE '\\' OR i.subtitle LIKE ?2 ESCAPE '\\'
                OR i.tags_json LIKE ?2 ESCAPE '\\' OR a.nickname LIKE ?2 ESCAPE '\\')
           AND (?5 IS NULL OR EXISTS (SELECT 1 FROM json_each(i.tags_json) WHERE value = ?5))
           AND (?6 IS NULL OR EXISTS (SELECT 1 FROM json_each(i.tags_json) WHERE value = ?6))
         ORDER BY {order} LIMIT ?3 OFFSET ?4"
    );
    let mut items = state.with_db(|c| {
        let mut st = c.prepare(&sql)?;
        let rows = st.query_map(
            params![
                kind_str(kind),
                pattern,
                PAGE_SIZE + 1,
                q.page as i64 * PAGE_SIZE as i64,
                tags[0],
                tags[1]
            ],
            summary,
        )?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    })?;
    let has_more = items.len() > PAGE_SIZE as usize;
    items.truncate(PAGE_SIZE as usize);
    Ok(Json(ListPage {
        items,
        page: q.page,
        has_more,
    }))
}

pub async fn list_songs(
    State(s): State<AppState>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<ListPage>> {
    list(&s, ItemKind::Song, q, [None, None])
}

pub async fn list_courses(
    State(s): State<AppState>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<ListPage>> {
    list(&s, ItemKind::Course, q, [None, None])
}

/// The list of kids packs also filters by `kind` and `age`.
#[derive(Debug, Deserialize)]
pub struct KidsQuery {
    #[serde(default)]
    q: Option<String>,
    #[serde(default)]
    sort: Sort,
    #[serde(default)]
    page: u32,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    age: Option<String>,
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
/// The tags to require: both filters are closed sets, anything else is refused.
fn kids_tags(q: &KidsQuery) -> ApiResult<[Option<String>; 2]> {
    let bad = |m: &str| ApiFail::new(ApiErrorCode::InvalidFile, m);
    let kind = match q.kind.as_deref() {
        None => None,
        Some(k @ ("game" | "course")) => Some(k.to_string()),
        Some(_) => return Err(bad("kind must be game or course")),
    };
    let age = match q.age.as_deref() {
        None => None,
        Some(a @ ("3" | "4" | "5" | "6")) => Some(format!("age-{a}")),
        Some(_) => return Err(bad("age must be 3, 4, 5 or 6")),
    };
    Ok([kind, age])
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn list_kids_packs(
    State(s): State<AppState>,
    Query(q): Query<KidsQuery>,
) -> ApiResult<Json<ListPage>> {
    let tags = kids_tags(&q)?;
    let query = ListQuery {
        q: q.q,
        sort: q.sort,
        page: q.page,
    };
    list(&s, ItemKind::KidsPack, query, tags)
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn list_light_plugins(
    State(s): State<AppState>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<ListPage>> {
    list(&s, ItemKind::LightPlugin, q, [None, None])
}

fn song_path_id(id: String) -> String {
    id.to_ascii_lowercase()
}

fn course_path_id(nick: &str, course: &str) -> String {
    course_server_id(&nick.to_ascii_lowercase(), course)
}

/// Kids packs are namespaced by uploader, like courses.
fn kids_path_id(nick: &str, pack: &str) -> String {
    course_server_id(&nick.to_ascii_lowercase(), pack)
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn get_kids_pack(
    State(s): State<AppState>,
    Path((nick, pack)): Path<(String, String)>,
) -> ApiResult<Json<ItemSummary>> {
    let id = kids_path_id(&nick, &pack);
    s.with_db(|c| find_visible(c, ItemKind::KidsPack, &id))
        .map(Json)
}

/// Light plug-ins are namespaced by uploader, like courses.
fn light_plugin_path_id(nick: &str, plugin: &str) -> String {
    course_server_id(&nick.to_ascii_lowercase(), plugin)
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn get_light_plugin(
    State(s): State<AppState>,
    Path((nick, plugin)): Path<(String, String)>,
) -> ApiResult<Json<ItemSummary>> {
    let id = light_plugin_path_id(&nick, &plugin);
    s.with_db(|c| find_visible(c, ItemKind::LightPlugin, &id))
        .map(Json)
}

pub async fn get_song(
    State(s): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<ItemSummary>> {
    let id = song_path_id(id);
    s.with_db(|c| find_visible(c, ItemKind::Song, &id))
        .map(Json)
}

pub async fn get_course(
    State(s): State<AppState>,
    Path((nick, course)): Path<(String, String)>,
) -> ApiResult<Json<ItemSummary>> {
    let id = course_path_id(&nick, &course);
    s.with_db(|c| find_visible(c, ItemKind::Course, &id))
        .map(Json)
}

async fn download(
    state: &AppState,
    parts: &Parts,
    kind: ItemKind,
    id: &str,
) -> ApiResult<Response> {
    // Dedupe by salted IP hash only: a client-chosen key would let anyone inflate the counter.
    let who = client_ip_hash(state, parts);
    let day = state.now().div_euclid(DAY);
    let sha = state.with_db(|c| {
        find_visible(c, kind, id)?;
        let sha: String = c.query_row(
            "SELECT file_sha FROM items WHERE kind = ?1 AND id = ?2",
            params![kind_str(kind), id],
            |r| r.get(0),
        )?;
        c.execute(
            "DELETE FROM download_marks WHERE day < ?1",
            params![day - 1],
        )?;
        let fresh = c.execute(
            "INSERT OR IGNORE INTO download_marks(kind, item_id, who, day) VALUES (?1, ?2, ?3, ?4)",
            params![kind_str(kind), id, who, day],
        )?;
        if fresh > 0 {
            c.execute(
                "UPDATE items SET downloads = downloads + 1 WHERE kind = ?1 AND id = ?2",
                params![kind_str(kind), id],
            )?;
        }
        Ok(sha)
    })?;
    let bytes = match tokio::fs::read(state.file_path(&sha)).await {
        Ok(b) => b,
        // Deleted since the check.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(ApiFail::not_found()),
        Err(e) => return Err(e.into()),
    };
    let ct = match kind {
        ItemKind::Song => "audio/midi",
        ItemKind::Course | ItemKind::KidsPack | ItemKind::LightPlugin => {
            "text/plain; charset=utf-8"
        }
    };
    Ok(([(CONTENT_TYPE, ct)], bytes).into_response())
}

pub async fn song_file(
    State(s): State<AppState>,
    parts: Parts,
    Path(id): Path<String>,
) -> ApiResult<Response> {
    download(&s, &parts, ItemKind::Song, &song_path_id(id)).await
}

pub async fn course_file(
    State(s): State<AppState>,
    parts: Parts,
    Path((nick, course)): Path<(String, String)>,
) -> ApiResult<Response> {
    download(
        &s,
        &parts,
        ItemKind::Course,
        &course_path_id(&nick, &course),
    )
    .await
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn kids_pack_file(
    State(s): State<AppState>,
    parts: Parts,
    Path((nick, pack)): Path<(String, String)>,
) -> ApiResult<Response> {
    download(&s, &parts, ItemKind::KidsPack, &kids_path_id(&nick, &pack)).await
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn light_plugin_file(
    State(s): State<AppState>,
    parts: Parts,
    Path((nick, plugin)): Path<(String, String)>,
) -> ApiResult<Response> {
    download(
        &s,
        &parts,
        ItemKind::LightPlugin,
        &light_plugin_path_id(&nick, &plugin),
    )
    .await
}

/// Split a signed multipart body into its `meta` JSON and `file` bytes.
pub(crate) async fn read_multipart<M: DeserializeOwned>(s: &Signed) -> ApiResult<(M, Vec<u8>)> {
    let bad = |m: &str| ApiFail::new(ApiErrorCode::InvalidFile, m.to_string());
    let boundary = s
        .content_type
        .as_deref()
        .and_then(|ct| multer::parse_boundary(ct).ok())
        .ok_or_else(|| bad("expected a multipart upload"))?;
    let stream =
        futures_util::stream::once(std::future::ready(Ok::<_, std::io::Error>(s.body.clone())));
    let mut mp = multer::Multipart::new(stream, boundary);
    let (mut meta, mut file) = (None, None);
    while let Some(field) = mp
        .next_field()
        .await
        .map_err(|_| bad("malformed multipart body"))?
    {
        let name = field.name().unwrap_or("").to_string();
        let data = field
            .bytes()
            .await
            .map_err(|_| bad("malformed multipart body"))?;
        match name.as_str() {
            "meta" => meta = Some(data),
            "file" => file = Some(data.to_vec()),
            _ => {}
        }
    }
    let meta = meta.ok_or_else(|| bad("missing meta part"))?;
    let meta: M = serde_json::from_slice(&meta).map_err(|_| bad("malformed meta"))?;
    Ok((meta, file.ok_or_else(|| bad("missing file part"))?))
}

/// Delete the file of `sha` unless an item or a personal space still needs it. An item whose
/// owner deleted it, or whose account is gone, needs nothing: sharing it again writes the file
/// again. Call with the database locked.
pub(crate) fn remove_file_if_unused(state: &AppState, c: &Connection, sha: &str) {
    let used: bool = c
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM items i
                     LEFT JOIN accounts a ON a.public_key = i.uploader_key
                     WHERE i.file_sha = ?1 AND i.taken_down_at IS NULL AND i.owner_deleted = 0
                       AND a.deleted_at IS NULL)
                 OR EXISTS(SELECT 1 FROM space_songs WHERE sha = ?1)",
            params![sha],
            |r| r.get(0),
        )
        .unwrap_or(true);
    if !used {
        let _ = std::fs::remove_file(state.file_path(sha));
    }
}

/// A parsed upload.
enum Checked {
    Song,
    Course(validate::CourseFile),
    KidsPack(kids_pack::Pack),
    LightPlugin(light_plugins::LightPlugin),
}

async fn share(state: AppState, kind: ItemKind, s: Signed) -> ApiResult<Response> {
    let now = state.now();
    let limits = &state.config.limits;

    // 1. banned (checked by the extractor) or upload-blocked; the account must exist.
    let acct = state.with_db(|c| Ok(db::account_by_key(c, &s.key)?))?;
    let acct = match acct {
        Some(a) if a.deleted_at.is_none() => a,
        _ => {
            return Err(ApiFail::new(
                ApiErrorCode::NotFound,
                "create an account first",
            ));
        }
    };
    if acct.upload_blocked {
        return Err(ApiFail::new(
            ApiErrorCode::UploadBlocked,
            "uploads are blocked for this account after repeated copyright takedowns",
        ));
    }
    // The daily limit, before any work on the file. Checked again when the row is written.
    let max_uploads = limits.uploads_per_key_per_day;
    // Reserved here and given back on any failure below.
    let slot = state
        .reserve(Daily::Upload, &s.key, max_uploads)
        .ok_or_else(daily_limit)?;
    let (mut meta, bytes) = read_multipart::<ShareMeta>(&s).await?;
    // 2. rights
    if !meta.rights_confirmed {
        return Err(ApiFail::new(
            ApiErrorCode::RightsRequired,
            "confirm you have the right to share this",
        ));
    }
    validate::check_meta(&meta, kind, limits)?;
    // 3 + 4. size and parse
    // Parsing is CPU work: keep it off the async workers.
    let (limits_owned, bytes) = (limits.clone(), bytes);
    // The permit goes with the thread, which runs on even if the request is dropped.
    let permit = match kind {
        ItemKind::LightPlugin => Some(
            state
                .plugin_checks()
                .acquire_owned()
                .await
                .map_err(|_| ApiFail::new(ApiErrorCode::Unknown, "internal error"))?,
        ),
        ItemKind::Song | ItemKind::Course | ItemKind::KidsPack => None,
    };
    let (checked, bytes) = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let r = match kind {
            ItemKind::Song => validate::check_midi(&bytes, &limits_owned).map(|_| Checked::Song),
            ItemKind::Course => validate::check_course(&bytes, &limits_owned).map(Checked::Course),
            ItemKind::KidsPack => {
                validate::check_kids_pack(&bytes, &limits_owned).map(Checked::KidsPack)
            }
            ItemKind::LightPlugin => {
                validate::check_light_plugin(&bytes, &limits_owned).map(Checked::LightPlugin)
            }
        };
        (r, bytes)
    })
    .await
    .map_err(|_| ApiFail::new(ApiErrorCode::Unknown, "internal error"))?;
    let (sha, item_id, song_ids) = match checked? {
        Checked::Song => {
            let sha = song_id(&bytes);
            (sha.clone(), sha, Vec::new())
        }
        Checked::Course(cf) => (
            song_id(&bytes),
            course_server_id(&acct.nickname, &cf.course.id),
            cf.song_ids,
        ),
        Checked::KidsPack(pack) => {
            meta = validate::kids_pack_meta(&pack, meta.rights_confirmed);
            (
                song_id(&bytes),
                course_server_id(&acct.nickname, &pack.id),
                Vec::new(),
            )
        }
        Checked::LightPlugin(plugin) => {
            meta = validate::light_plugin_meta(&plugin, meta.rights_confirmed);
            (
                song_id(&bytes),
                course_server_id(&acct.nickname, &plugin.id),
                Vec::new(),
            )
        }
    };
    let tags_json = serde_json::to_string(&meta.tags).unwrap_or_else(|_| "[]".into());
    let key = s.key.clone();

    let (summary, created) = state.with_db(|c| {
        let tx = c.unchecked_transaction()?;
        // Songs referenced by a course must exist and be live (downloadable).
        for sid in &song_ids {
            let live: Option<bool> = tx
                .query_row(
                    "SELECT s.taken_down_at IS NULL AND s.hidden = 0 AND s.owner_deleted = 0
                            AND a.deleted_at IS NULL
                     FROM items s JOIN accounts a ON a.public_key = s.uploader_key
                     WHERE s.kind = 'song' AND s.id = ?1",
                    params![sid],
                    |r| r.get(0),
                )
                .optional()?;
            let struck: bool = tx.query_row(
                "SELECT count(*) > 0 FROM struck WHERE file_sha = ?1",
                params![sid],
                |r| r.get(0),
            )?;
            if struck {
                return Err(ApiFail::new(
                    ApiErrorCode::Struck,
                    format!("song {sid} was removed after a takedown"),
                ));
            }
            match live {
                Some(true) => {}
                None => {
                    return Err(ApiFail::new(ApiErrorCode::NotFound, format!("song {sid} is not shared")));
                }
                Some(false) => {
                    return Err(ApiFail::new(
                        ApiErrorCode::NotFound,
                        format!("song {sid} is no longer available"),
                    ));
                }
            }
        }
        // 5. struck file
        let struck: bool = tx.query_row(
            "SELECT count(*) > 0 FROM struck WHERE file_sha = ?1",
            params![sha],
            |r| r.get(0),
        )?;
        if struck {
            return Err(ApiFail::new(ApiErrorCode::Struck, "this file was removed after a takedown"));
        }
        // The same pack file live under another account is that account's: no copy of it.
        if kind == ItemKind::KidsPack {
            let other: Option<(String, bool)> = tx
                .query_row(
                    "SELECT i.id, i.hidden FROM items i
                     JOIN accounts a ON a.public_key = i.uploader_key
                     WHERE i.kind = 'kids_pack' AND i.file_sha = ?1 AND i.uploader_key <> ?2
                       AND i.owner_deleted = 0 AND i.taken_down_at IS NULL
                       AND a.deleted_at IS NULL
                     ORDER BY i.hidden LIMIT 1",
                    params![sha, key],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            match other {
                Some((id, false)) => {
                    let ex = tx.query_row(
                        &format!(
                            "SELECT {SUMMARY_COLS} FROM items i JOIN accounts a ON a.public_key = i.uploader_key
                             WHERE i.kind = 'kids_pack' AND i.id = ?1"
                        ),
                        params![id],
                        summary,
                    )?;
                    return Err(ApiFail::already_shared(ex));
                }
                // Moderator-hidden: refuse, but reveal nothing about the item.
                Some((_, true)) => {
                    return Err(ApiFail::new(ApiErrorCode::AlreadyShared, "this file is already shared"));
                }
                None => {}
            }
        }
        // (uploader, taken down, version, sha, moderator-hidden, owner-deleted, uploader deleted)
        type Existing = (String, Option<i64>, i64, String, bool, bool, bool);
        let existing: Option<Existing> = tx
            .query_row(
                "SELECT i.uploader_key, i.taken_down_at, i.version, i.file_sha, i.hidden,
                        i.owner_deleted, a.deleted_at IS NOT NULL
                 FROM items i LEFT JOIN accounts a ON a.public_key = i.uploader_key
                 WHERE i.kind = ?1 AND i.id = ?2",
                params![kind_str(kind), item_id],
                |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?))
                },
            )
            .optional()?;
        let mut old_sha = None;
        let created = match (&existing, kind) {
            (Some((_, Some(_), ..)), ItemKind::Song) => {
                return Err(ApiFail::new(ApiErrorCode::Struck, "this file was removed after a takedown"));
            }
            // Moderator-hidden: refuse, but reveal nothing about the item.
            (Some((_, _, _, _, true, ..)), ItemKind::Song) => {
                return Err(ApiFail::new(ApiErrorCode::AlreadyShared, "this file is already shared"));
            }
            // 6. same MIDI already live
            (Some((_, _, _, _, _, false, false)), ItemKind::Song) => {
                let ex = tx.query_row(
                    &format!(
                        "SELECT {SUMMARY_COLS} FROM items i JOIN accounts a ON a.public_key = i.uploader_key
                         WHERE i.kind = 'song' AND i.id = ?1"
                    ),
                    params![item_id],
                    summary,
                )?;
                return Err(ApiFail::already_shared(ex));
            }
            // Held only by a deleted item: the row is reassigned to this uploader.
            (Some((_, _, _, prev, ..)), ItemKind::Song) => {
                old_sha = Some(prev.clone());
                false
            }
            // 7. course, kids pack or light plug-in owned by someone else
            (Some((owner, ..)), ItemKind::Course | ItemKind::KidsPack | ItemKind::LightPlugin)
                if *owner != key =>
            {
                return Err(ApiFail::new(
                    ApiErrorCode::NotOwner,
                    format!("this {} id belongs to another account", noun(kind)),
                ));
            }
            (Some((_, Some(_), ..)), _) => {
                return Err(ApiFail::new(ApiErrorCode::Struck, format!("this {} was taken down", noun(kind))));
            }
            (Some((_, _, _, _, true, ..)), _) => {
                return Err(ApiFail::new(
                    ApiErrorCode::Struck,
                    format!("this {} was hidden by a moderator", noun(kind)),
                ));
            }
            (Some((_, _, _, prev, ..)), _) => {
                old_sha = Some(prev.clone());
                false
            }
            (None, _) => true,
        };
        if created {
            tx.execute(
                "INSERT INTO items(kind, id, title, subtitle, difficulty, tags_json, uploader_key,
                    file_sha, version, downloads, uploaded_at, rights_confirmed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, 0, ?9, ?9)",
                params![
                    kind_str(kind), item_id, meta.title.trim(), meta.subtitle, meta.difficulty,
                    tags_json, key, sha, now
                ],
            )?;
        } else {
            tx.execute(
                "UPDATE items SET title = ?3, subtitle = ?4, difficulty = ?5, tags_json = ?6,
                    file_sha = ?7, version = version + 1, uploaded_at = ?8, rights_confirmed_at = ?8,
                    uploader_key = ?9, owner_deleted = 0
                 WHERE kind = ?1 AND id = ?2",
                params![
                    kind_str(kind), item_id, meta.title.trim(), meta.subtitle, meta.difficulty,
                    tags_json, sha, now, key
                ],
            )?;
        }
        if kind == ItemKind::Course {
            tx.execute("DELETE FROM course_songs WHERE course_id = ?1", params![item_id])?;
            for sid in &song_ids {
                tx.execute(
                    "INSERT INTO course_songs(course_id, song_id) VALUES (?1, ?2)",
                    params![item_id, sid],
                )?;
            }
        }
        // The file lands before the row commits; an orphan file is harmless.
        state.write_file(&sha, &bytes)?;
        tx.commit()?;
        if let Some(old) = old_sha
            && old != sha
        {
            remove_file_if_unused(&state, c, &old);
        }
        let sum = c.query_row(
            &format!(
                "SELECT {SUMMARY_COLS} FROM items i JOIN accounts a ON a.public_key = i.uploader_key
                 WHERE i.kind = ?1 AND i.id = ?2"
            ),
            params![kind_str(kind), item_id],
            summary,
        )?;
        Ok((sum, created))
    })?;
    slot.keep();
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(summary)).into_response())
}

fn daily_limit() -> ApiFail {
    ApiFail::new(ApiErrorCode::RateLimited, "daily upload limit reached")
}

fn noun(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Song => "song",
        ItemKind::Course => "course",
        ItemKind::KidsPack => "kids pack",
        ItemKind::LightPlugin => "light plug-in",
    }
}

pub async fn share_song(State(state): State<AppState>, s: Signed) -> ApiResult<Response> {
    share(state, ItemKind::Song, s).await
}

pub async fn share_course(State(state): State<AppState>, s: Signed) -> ApiResult<Response> {
    share(state, ItemKind::Course, s).await
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn share_kids_pack(State(state): State<AppState>, s: Signed) -> ApiResult<Response> {
    share(state, ItemKind::KidsPack, s).await
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn share_light_plugin(State(state): State<AppState>, s: Signed) -> ApiResult<Response> {
    share(state, ItemKind::LightPlugin, s).await
}

fn owner_delete(state: &AppState, key: &str, kind: ItemKind, id: &str) -> ApiResult<Json<()>> {
    state.with_db(|c| {
        let owner: Option<(String, String)> = c
            .query_row(
                "SELECT uploader_key, file_sha FROM items WHERE kind = ?1 AND id = ?2",
                params![kind_str(kind), id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match owner {
            None => Err(ApiFail::not_found()),
            Some((o, _)) if o != key => Err(ApiFail::new(ApiErrorCode::NotOwner, "not your item")),
            Some((_, sha)) => {
                c.execute(
                    "UPDATE items SET owner_deleted = 1 WHERE kind = ?1 AND id = ?2",
                    params![kind_str(kind), id],
                )?;
                remove_file_if_unused(state, c, &sha);
                Ok(Json(()))
            }
        }
    })
}

pub async fn delete_song(
    State(state): State<AppState>,
    Path(id): Path<String>,
    s: Signed,
) -> ApiResult<Json<()>> {
    owner_delete(&state, &s.key, ItemKind::Song, &song_path_id(id))
}

pub async fn delete_course(
    State(state): State<AppState>,
    Path((nick, course)): Path<(String, String)>,
    s: Signed,
) -> ApiResult<Json<()>> {
    owner_delete(
        &state,
        &s.key,
        ItemKind::Course,
        &course_path_id(&nick, &course),
    )
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn delete_kids_pack(
    State(state): State<AppState>,
    Path((nick, pack)): Path<(String, String)>,
    s: Signed,
) -> ApiResult<Json<()>> {
    owner_delete(
        &state,
        &s.key,
        ItemKind::KidsPack,
        &kids_path_id(&nick, &pack),
    )
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers
pub async fn delete_light_plugin(
    State(state): State<AppState>,
    Path((nick, plugin)): Path<(String, String)>,
    s: Signed,
) -> ApiResult<Json<()>> {
    owner_delete(
        &state,
        &s.key,
        ItemKind::LightPlugin,
        &light_plugin_path_id(&nick, &plugin),
    )
}
