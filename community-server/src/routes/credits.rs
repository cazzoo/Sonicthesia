use crate::AppState;
use crate::auth::Signed;
use crate::credits;
use crate::error::{ApiFail, ApiResult};
use crate::payments::CustomData;
use crate::routes::scores::live_account;
use axum::Json;
use axum::extract::State;
use community_proto::api::ApiErrorCode;
use community_proto::credits::{Checkout, CheckoutReq, Credits, Pack};

pub async fn get(State(state): State<AppState>, s: Signed) -> ApiResult<Json<Credits>> {
    let now = state.now();
    let free = i64::from(state.config.free_minutes) * 60;
    let balance = state.with_db(|c| {
        live_account(c, &s.key)?;
        credits::grant_free_once(c, &s.key, free, now)?;
        Ok(credits::balance(c, &s.key)?)
    })?;
    let packs = state
        .config
        .packs
        .iter()
        .map(|p| Pack {
            id: p.id.clone(),
            minutes: p.minutes,
            price_label: p.price_label.clone(),
        })
        .collect();
    Ok(Json(Credits {
        balance_secs: balance,
        packs,
        transcription_available: state.transcription_available(),
    }))
}

pub async fn checkout(State(state): State<AppState>, s: Signed) -> ApiResult<Json<Checkout>> {
    let req: CheckoutReq = serde_json::from_slice(&s.body)
        .map_err(|_| ApiFail::new(ApiErrorCode::NotFound, "expected {\"pack_id\": ...}"))?;
    let pack = state
        .config
        .packs
        .iter()
        .find(|p| p.id == req.pack_id)
        .ok_or_else(|| ApiFail::new(ApiErrorCode::NotFound, "no such pack"))?
        .clone();
    state.with_db(|c| live_account(c, &s.key))?;
    let payments = state.payments().ok_or_else(|| {
        ApiFail::new(
            ApiErrorCode::TranscriptionUnavailable,
            "purchases are not available",
        )
    })?;
    let custom = CustomData {
        player_key: s.key.clone(),
        pack_id: pack.id.clone(),
    };
    let pack_id = pack.id.clone();
    // The provider call blocks, so it runs off the async runtime.
    let created = tokio::task::spawn_blocking(move || {
        payments.create_checkout(&pack.paddle_price_id, &custom)
    })
    .await
    .map_err(|_| ApiFail::new(ApiErrorCode::Unknown, "internal error"))?
    .map_err(|e| {
        log::error!("checkout failed: {e}");
        ApiFail::new(
            ApiErrorCode::Unknown,
            "could not start the checkout, try again later",
        )
    })?;
    // Only transactions recorded here are ever credited by the webhook.
    let now = state.now();
    state.with_db(|c| {
        credits::record_checkout(c, &created.txn_id, &s.key, &pack_id, now)?;
        Ok(())
    })?;
    Ok(Json(Checkout {
        checkout_url: created.url,
    }))
}
