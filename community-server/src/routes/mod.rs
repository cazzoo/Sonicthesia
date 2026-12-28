use crate::AppState;
use axum::Router;
use axum::routing::{delete, get, post, put};

pub mod accounts;
pub mod credits;
pub mod follows;
pub mod items;
pub mod paddle;
pub mod players;
pub mod reports;
pub mod scores;
pub mod transcriptions;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/info", get(accounts::info))
        .route("/v1/accounts", post(accounts::create))
        .route("/v1/accounts/by-key/{key}", get(accounts::by_key))
        .route("/v1/accounts/me", delete(accounts::delete_me))
        .route("/v1/songs", get(items::list_songs).post(items::share_song))
        .route(
            "/v1/songs/{id}",
            get(items::get_song).delete(items::delete_song),
        )
        .route("/v1/songs/{id}/file", get(items::song_file))
        .route(
            "/v1/courses",
            get(items::list_courses).post(items::share_course),
        )
        .route(
            "/v1/courses/{nick}/{course}",
            get(items::get_course).delete(items::delete_course),
        )
        .route("/v1/courses/{nick}/{course}/file", get(items::course_file))
        .route(
            "/v1/kids-packs",
            get(items::list_kids_packs).post(items::share_kids_pack),
        )
        .route(
            "/v1/kids-packs/{nick}/{id}",
            get(items::get_kids_pack).delete(items::delete_kids_pack),
        )
        .route(
            "/v1/kids-packs/{nick}/{id}/file",
            get(items::kids_pack_file),
        )
        .route(
            "/v1/light-plugins",
            get(items::list_light_plugins).post(items::share_light_plugin),
        )
        .route(
            "/v1/light-plugins/{nick}/{id}",
            get(items::get_light_plugin).delete(items::delete_light_plugin),
        )
        .route(
            "/v1/light-plugins/{nick}/{id}/file",
            get(items::light_plugin_file),
        )
        .route("/v1/reports", post(reports::create))
        .route("/v1/scores", post(scores::submit))
        .route("/v1/scores/{song_id}", get(scores::board))
        .route("/v1/players/me/stats", put(scores::put_stats))
        .route("/v1/follows", get(follows::list))
        .route(
            "/v1/follows/{nickname}",
            post(follows::follow).delete(follows::unfollow),
        )
        .route("/v1/players", get(players::search))
        .route("/v1/players/{nickname}", get(players::profile))
        .route("/v1/feed", get(players::feed))
        .route("/v1/credits", get(credits::get))
        .route("/v1/credits/checkout", post(credits::checkout))
        .route("/v1/transcriptions", post(transcriptions::create))
        .route(
            "/v1/transcriptions/{id}",
            get(transcriptions::get).delete(transcriptions::cancel),
        )
        .route("/v1/paddle/webhook", post(paddle::webhook))
}
