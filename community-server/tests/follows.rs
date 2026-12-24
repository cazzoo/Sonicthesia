mod common;
use axum::http::StatusCode;
use common::*;
use community_proto::api::{FeedItem, PlayerProfile, PlayerStats, PlayerSummary, ScoreSubmit};
use community_proto::auth::Identity;
use community_server::admin;

fn song(n: u8) -> String {
    format!("{n:02x}").repeat(32)
}

fn sub(song_id: String, score: u64, played_at: i64) -> serde_json::Value {
    serde_json::to_value(ScoreSubmit {
        song_id,
        score,
        accuracy: 0.5,
        stars: 3,
        max_streak: 5,
        notes_hit: 50,
        notes_total: 100,
        duration_secs: 60.0,
        played_at,
    })
    .unwrap()
}

async fn score(t: &TestApp, id: &Identity, song_id: String, score: u64, at: i64) {
    let (s, v) = t
        .json("POST", "/v1/scores", Some(id), &sub(song_id, score, at))
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
}

async fn get<T: serde::de::DeserializeOwned>(
    t: &TestApp,
    path: &str,
    id: Option<&Identity>,
) -> (StatusCode, Option<T>) {
    let (s, b) = t.call("GET", path, id, vec![]).await;
    (s, serde_json::from_slice(&b).ok())
}

async fn follow(t: &TestApp, id: &Identity, nick: &str) -> StatusCode {
    t.call("POST", &format!("/v1/follows/{nick}"), Some(id), vec![])
        .await
        .0
}

#[tokio::test]
async fn follow_unfollow_and_list() {
    let t = test_app();
    let a = t.account("alice").await;
    t.account("bob").await;
    assert_eq!(follow(&t, &a, "bob").await, StatusCode::OK);
    t.advance(1);
    assert_eq!(
        follow(&t, &a, "BOB").await,
        StatusCode::OK,
        "idempotent, case-insensitive"
    );
    let (_, l) = get::<Vec<PlayerSummary>>(&t, "/v1/follows", Some(&a)).await;
    assert_eq!(
        l.unwrap(),
        vec![PlayerSummary {
            nickname: "bob".into(),
            followed: true
        }]
    );
    let (s, _) = t.call("DELETE", "/v1/follows/bob", Some(&a), vec![]).await;
    assert_eq!(s, StatusCode::OK);
    t.advance(1);
    let (_, l) = get::<Vec<PlayerSummary>>(&t, "/v1/follows", Some(&a)).await;
    assert!(l.unwrap().is_empty());
    assert_eq!(follow(&t, &a, "nobody").await, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn cannot_follow_self() {
    let t = test_app();
    let a = t.account("alice").await;
    let (s, b) = t.call("POST", "/v1/follows/alice", Some(&a), vec![]).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert!(String::from_utf8_lossy(&b).contains("not_owner"));
}

#[tokio::test]
async fn follow_limit_500() {
    let t = test_app_with(|c| c.limits.requests_per_key_per_min = 10_000);
    let a = t.account("alice").await;
    t.account("bob").await;
    t.state
        .with_db(|c| {
            for i in 0..500 {
                c.execute(
                    "INSERT INTO accounts(public_key, nickname, created_at) VALUES (?1, ?2, 0)",
                    rusqlite::params![format!("k{i}"), format!("fake{i}")],
                )?;
                c.execute(
                    "INSERT INTO follows(follower_key, followee_key, created_at) VALUES (?1, ?2, 0)",
                    rusqlite::params![a.public_hex(), format!("k{i}")],
                )?;
            }
            Ok(())
        })
        .unwrap();
    let (s, b) = t.call("POST", "/v1/follows/bob", Some(&a), vec![]).await;
    assert_eq!(
        s,
        StatusCode::TOO_MANY_REQUESTS,
        "{}",
        String::from_utf8_lossy(&b)
    );
    // Re-following an existing follow is still fine at the limit.
    t.advance(1);
    assert_eq!(follow(&t, &a, "fake0").await, StatusCode::OK);
}

#[tokio::test]
async fn player_search_prefix_first() {
    let t = test_app();
    let a = t.account("alice").await;
    for n in ["bobby", "abob", "bob_x", "zed"] {
        t.account(n).await;
    }
    follow(&t, &a, "abob").await;
    let (_, r) = get::<Vec<PlayerSummary>>(&t, "/v1/players?q=bob", Some(&a)).await;
    let r = r.unwrap();
    let names: Vec<_> = r.iter().map(|p| p.nickname.as_str()).collect();
    assert_eq!(names, vec!["bob_x", "bobby", "abob"]);
    assert_eq!(
        r.iter().map(|p| p.followed).collect::<Vec<_>>(),
        vec![false, false, true]
    );
    let (_, r) = get::<Vec<PlayerSummary>>(&t, "/v1/players?q=bob", None).await;
    assert!(r.unwrap().iter().all(|p| !p.followed));
    // '_' is literal, not a wildcard.
    let (_, r) = get::<Vec<PlayerSummary>>(&t, "/v1/players?q=b_b", None).await;
    assert!(r.unwrap().is_empty());
}

#[tokio::test]
async fn profile_best_and_titles_for_shared_songs() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let (s, v) = t
        .share("songs", &a, &meta("Shared Tune", true), &midi(60))
        .await;
    assert_eq!(s, StatusCode::CREATED);
    let shared = v["id"].as_str().unwrap().to_string();
    score(&t, &a, shared.clone(), 300, t.now()).await;
    score(&t, &b, shared.clone(), 350, t.now()).await;
    for n in 1..=6u8 {
        score(&t, &a, song(n), 100 + n as u64, t.now()).await;
    }
    t.json(
        "PUT",
        "/v1/players/me/stats",
        Some(&a),
        &serde_json::to_value(PlayerStats {
            level: 7,
            current_streak: 2,
            best_streak: 9,
        })
        .unwrap(),
    )
    .await;
    follow(&t, &b, "alice").await;
    let (st, p) = get::<PlayerProfile>(&t, "/v1/players/alice", Some(&b)).await;
    assert_eq!(st, StatusCode::OK);
    let p = p.unwrap();
    assert_eq!((p.level, p.current_streak, p.best_streak), (7, 2, 9));
    assert_eq!((p.followers, p.following, p.followed), (1, 0, true));
    assert_eq!(p.best.len(), 5);
    assert_eq!(p.best[0].song_id, shared);
    assert_eq!(p.best[0].song_title.as_deref(), Some("Shared Tune"));
    assert_eq!(p.best[0].rank, 2);
    assert_eq!(p.best[1].song_title, None);
    assert_eq!(p.best[1].score, 106);
    // Defaults without pushed stats.
    let (_, pb) = get::<PlayerProfile>(&t, "/v1/players/bob", None).await;
    let pb = pb.unwrap();
    assert_eq!((pb.level, pb.best_streak, pb.followed), (0, 0, false));
    // A taken-down song loses its title.
    t.state
        .with_db(|c| Ok(c.execute("UPDATE items SET hidden = 1 WHERE id = ?1", [&shared])?))
        .unwrap();
    let (_, p) = get::<PlayerProfile>(&t, "/v1/players/alice", None).await;
    assert_eq!(p.unwrap().best[0].song_title, None);
    assert_eq!(
        get::<PlayerProfile>(&t, "/v1/players/ghost", None).await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn feed_only_followed_recent_newest_first() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let c = t.account("carol").await;
    t.account("dave").await;
    let day = 86_400;
    let now = t.now();
    score(&t, &b, song(1), 100, now - 3 * day).await;
    score(&t, &b, song(2), 200, now - 1 * day).await;
    score(&t, &b, song(3), 300, now - 15 * day).await;
    score(&t, &c, song(4), 400, now - 2 * day).await;
    let d = t.account("erin").await;
    score(&t, &d, song(5), 500, now - 1 * day).await;
    follow(&t, &a, "bob").await;
    follow(&t, &a, "carol").await;
    let (_, f) = get::<Vec<FeedItem>>(&t, "/v1/feed", Some(&a)).await;
    let f = f.unwrap();
    let got: Vec<_> = f.iter().map(|i| (i.nickname.as_str(), i.score)).collect();
    assert_eq!(got, vec![("bob", 200), ("carol", 400), ("bob", 100)]);
    assert_eq!(f[0].rank_at_time, 1);
    assert_eq!(
        get::<Vec<FeedItem>>(&t, "/v1/feed", None).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn deleted_account_drops_follows() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    score(&t, &b, song(1), 100, t.now()).await;
    follow(&t, &a, "bob").await;
    follow(&t, &b, "alice").await;
    let (s, _) = t.call("DELETE", "/v1/accounts/me", Some(&b), vec![]).await;
    assert_eq!(s, StatusCode::OK);
    let (_, l) = get::<Vec<PlayerSummary>>(&t, "/v1/follows", Some(&a)).await;
    assert!(l.unwrap().is_empty());
    t.advance(1);
    let (_, f) = get::<Vec<FeedItem>>(&t, "/v1/feed", Some(&a)).await;
    assert!(f.unwrap().is_empty());
    t.advance(1);
    let n: i64 = t
        .state
        .with_db(|c| Ok(c.query_row("SELECT count(*) FROM follows", [], |r| r.get(0))?))
        .unwrap();
    assert_eq!(n, 0, "follows dropped both ways");
    assert_eq!(follow(&t, &a, "bob").await, StatusCode::NOT_FOUND);
    t.advance(1);
    // After the reservation lapses the nickname is reusable and starts unfollowed.
    t.advance(31 * 86_400);
    let b2 = t.account("bob").await;
    let _ = b2;
    t.advance(1);
    let (_, l) = get::<Vec<PlayerSummary>>(&t, "/v1/follows", Some(&a)).await;
    assert!(l.unwrap().is_empty());
    t.advance(1);
    let (_, p) = get::<PlayerProfile>(&t, "/v1/players/bob", Some(&a)).await;
    assert!(!p.unwrap().followed);
}

#[tokio::test]
async fn admin_scores_remove() {
    let t = test_app();
    let a = t.account("alice").await;
    score(&t, &a, song(1), 100, t.now()).await;
    score(&t, &a, song(2), 200, t.now()).await;
    let rows = t
        .state
        .with_db(|c| Ok(admin::scores(c, "alice").unwrap()))
        .unwrap();
    assert_eq!(
        rows.iter().map(|r| r.score).collect::<Vec<_>>(),
        vec![200, 100]
    );
    let n = t
        .state
        .with_db(|c| Ok(admin::scores_remove(c, "alice", Some(&song(1))).unwrap()))
        .unwrap();
    assert_eq!(n, 1);
    let n = t
        .state
        .with_db(|c| Ok(admin::scores_remove(c, "alice", None).unwrap()))
        .unwrap();
    assert_eq!(n, 1);
    assert!(
        t.state
            .with_db(|c| Ok(admin::scores(c, "nobody").is_err()))
            .unwrap()
    );
}
