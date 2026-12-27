mod common;
use axum::http::StatusCode;
use common::*;
use community_proto::api::{Board, PlayerStats, ScoreAck, ScoreSubmit};
use community_proto::auth::Identity;
use community_server::admin;

fn song() -> String {
    "ab".repeat(32)
}

fn sub(score: u64, played_at: i64) -> ScoreSubmit {
    ScoreSubmit {
        song_id: song(),
        score,
        accuracy: 0.5,
        stars: 3,
        max_streak: 5,
        notes_hit: 50,
        notes_total: 100,
        duration_secs: 60.0,
        played_at,
    }
}

async fn post(t: &TestApp, id: &Identity, s: &ScoreSubmit) -> (StatusCode, serde_json::Value) {
    t.json(
        "POST",
        "/v1/scores",
        Some(id),
        &serde_json::to_value(s).unwrap(),
    )
    .await
}

async fn ack(t: &TestApp, id: &Identity, s: &ScoreSubmit) -> ScoreAck {
    let (st, v) = post(t, id, s).await;
    assert_eq!(st, StatusCode::OK, "{v}");
    serde_json::from_value(v).unwrap()
}

async fn board(t: &TestApp, path: &str, id: Option<&Identity>) -> (StatusCode, Option<Board>) {
    let (s, b) = t.call("GET", path, id, vec![]).await;
    (s, serde_json::from_slice(&b).ok())
}

fn follow(t: &TestApp, a: &Identity, b: &Identity) {
    t.state
        .with_db(|c| {
            c.execute(
                "INSERT INTO follows(follower_key, followee_key, created_at) VALUES (?1, ?2, 0)",
                [a.public_hex(), b.public_hex()],
            )?;
            Ok(())
        })
        .unwrap();
}

#[tokio::test]
async fn submit_keeps_only_best() {
    let t = test_app();
    let a = t.account("alice").await;
    let first = ack(&t, &a, &sub(1000, t.now())).await;
    assert!(first.improved);
    assert_eq!(
        (first.rank, first.total_players, first.following_rank),
        (1, 1, None)
    );
    let lower = ack(&t, &a, &sub(500, t.now())).await;
    assert!(!lower.improved);
    assert_eq!(lower.rank, 1);
    let higher = ack(&t, &a, &sub(2000, t.now())).await;
    assert!(higher.improved);
    let (_, b) = board(&t, &format!("/v1/scores/{}", song()), None).await;
    let b = b.unwrap();
    assert_eq!(b.top.len(), 1);
    assert_eq!(b.top[0].score, 2000);
}

#[tokio::test]
async fn implausible_score_rejected() {
    let t = test_app();
    let a = t.account("alice").await;
    let mut s = sub(100 * 400 + 1, t.now());
    let (st, v) = post(&t, &a, &s).await;
    assert_eq!(
        (st, v["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("invalid_score"))
    );
    s = sub(10, t.now() + 301);
    assert_eq!(post(&t, &a, &s).await.1["code"], "invalid_score");
    s = sub(10, t.now());
    s.song_id = "nothex".into();
    assert_eq!(post(&t, &a, &s).await.1["code"], "invalid_score");
}

#[tokio::test]
async fn ties_share_rank_earliest_first() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let c = t.account("carol").await;
    ack(&t, &a, &sub(900, 2000)).await;
    ack(&t, &b, &sub(900, 1000)).await;
    let ac = ack(&t, &c, &sub(100, 1500)).await;
    assert_eq!(ac.rank, 3);
    let (_, bd) = board(&t, &format!("/v1/scores/{}", song()), None).await;
    let bd = bd.unwrap();
    let order: Vec<_> = bd
        .top
        .iter()
        .map(|e| (e.nickname.as_str(), e.rank))
        .collect();
    assert_eq!(order, vec![("bob", 1), ("alice", 1), ("carol", 3)]);
}

#[tokio::test]
async fn board_top_ten_and_me_outside_top() {
    let t = test_app();
    let me = t.account("me_player").await;
    ack(&t, &me, &sub(10, t.now())).await;
    for i in 0..11u64 {
        let p = t.account(&format!("player{i:02}")).await;
        ack(&t, &p, &sub(100 + i, t.now())).await;
    }
    let (_, bd) = board(&t, &format!("/v1/scores/{}", song()), Some(&me)).await;
    let bd = bd.unwrap();
    assert_eq!(bd.top.len(), 10);
    assert_eq!(bd.total_players, 12);
    let m = bd.me.unwrap();
    assert_eq!((m.nickname.as_str(), m.rank), ("me_player", 12));
    // Anonymous callers get no `me`.
    let (_, anon) = board(&t, &format!("/v1/scores/{}", song()), None).await;
    assert!(anon.unwrap().me.is_none());
}

#[tokio::test]
async fn following_scope_needs_signature_and_limits_to_followed() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let c = t.account("carol").await;
    ack(&t, &b, &sub(900, t.now())).await;
    ack(&t, &c, &sub(800, t.now())).await;
    let path = format!("/v1/scores/{}?scope=following", song());
    let (s, _) = t.call("GET", &path, None, vec![]).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    follow(&t, &a, &c);
    let a_ack = ack(&t, &a, &sub(850, t.now())).await;
    assert_eq!(a_ack.rank, 2);
    assert_eq!(a_ack.following_rank, Some(1));
    let (_, bd) = board(&t, &path, Some(&a)).await;
    let bd = bd.unwrap();
    let names: Vec<_> = bd.top.iter().map(|e| e.nickname.as_str()).collect();
    assert_eq!(names, vec!["alice", "carol"]);
    assert_eq!(bd.total_players, 2);
    assert_eq!(bd.me.unwrap().rank, 1);
}

#[tokio::test]
async fn banned_player_hidden_and_refused() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    ack(&t, &a, &sub(900, t.now())).await;
    ack(&t, &b, &sub(800, t.now())).await;
    t.state
        .with_db(|c| Ok(admin::set_banned(c, "alice", true).unwrap()))
        .unwrap();
    let (st, v) = post(&t, &a, &sub(950, t.now())).await;
    assert_eq!(
        (st, v["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("banned"))
    );
    let (_, bd) = board(&t, &format!("/v1/scores/{}", song()), None).await;
    let bd = bd.unwrap();
    assert_eq!(bd.top.len(), 1);
    assert_eq!(bd.top[0].rank, 1);
    // Unbanning brings the score back.
    t.state
        .with_db(|c| Ok(admin::set_banned(c, "alice", false).unwrap()))
        .unwrap();
    let (_, bd) = board(&t, &format!("/v1/scores/{}", song()), None).await;
    assert_eq!(bd.unwrap().top.len(), 2);
}

#[tokio::test]
async fn deleted_account_scores_hidden() {
    let t = test_app();
    let a = t.account("alice").await;
    ack(&t, &a, &sub(900, t.now())).await;
    let (s, _) = t.call("DELETE", "/v1/accounts/me", Some(&a), vec![]).await;
    assert_eq!(s, StatusCode::OK);
    let (_, bd) = board(&t, &format!("/v1/scores/{}", song()), None).await;
    let bd = bd.unwrap();
    assert!(bd.top.is_empty());
    assert_eq!(bd.total_players, 0);
    let (st, _) = post(&t, &a, &sub(10, t.now())).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn score_rate_limit_30_per_hour() {
    let t = test_app_with(|c| c.limits.requests_per_key_per_min = 1000);
    let a = t.account("alice").await;
    for i in 0..30 {
        t.advance(1);
        let (s, v) = post(&t, &a, &sub(i, t.now())).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    t.advance(1);
    let (s, v) = post(&t, &a, &sub(99, t.now())).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::TOO_MANY_REQUESTS, Some("rate_limited"))
    );
    t.advance(3600);
    let (s, _) = post(&t, &a, &sub(99, t.now())).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn stats_upsert() {
    let t = test_app();
    let a = t.account("alice").await;
    let put = |level| {
        serde_json::to_value(PlayerStats {
            level,
            current_streak: 2,
            best_streak: 4,
        })
        .unwrap()
    };
    let (s, _) = t
        .json("PUT", "/v1/players/me/stats", Some(&a), &put(3))
        .await;
    assert_eq!(s, StatusCode::OK);
    t.advance(1);
    t.json("PUT", "/v1/players/me/stats", Some(&a), &put(5))
        .await;
    let (n, level): (i64, i64) = t
        .state
        .with_db(|c| {
            Ok(
                c.query_row("SELECT count(*), max(level) FROM player_stats", [], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?,
            )
        })
        .unwrap();
    assert_eq!((n, level), (1, 5));
    let (s, _) = t.json("PUT", "/v1/players/me/stats", None, &put(5)).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}
