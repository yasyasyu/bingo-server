//! API 全体のテスト (Router に直接リクエストを送る)

use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use backend::{build_router, config::Config, seed::Seed, state::AppState};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

fn app() -> Router {
    build_router(AppState::new(&Config::default(), Seed::from_value(12345)))
}

async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(v) => {
            req = req.header("content-type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let value = serde_json::from_slice(&bytes)
        .unwrap_or(Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    (status, value)
}

#[tokio::test]
async fn health_returns_ok() {
    let (status, body) = send(&app(), "GET", "/api/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!("ok"));
}

#[tokio::test]
async fn draw_updates_history_and_state() {
    let app = app();
    let (status, first) = send(&app, "POST", "/api/bingo/draw", None).await;
    assert_eq!(status, StatusCode::OK);
    let n = first["number"].as_u64().unwrap();
    assert!((1..=75).contains(&n));
    assert_eq!(first["history"], json!([n]));
    // ゲストに見せるのは入力した数字列、内部のハッシュは seed_hash
    assert_eq!(first["seed"], json!("12345"));
    assert_eq!(first["seed_hash"], json!(Seed::from_value(12345).to_hex()));

    let (_, state) = send(&app, "GET", "/api/bingo", None).await;
    assert_eq!(state["history"], json!([n]));
    // 画面の数字表のために、数字の最大値も返す
    assert_eq!(state["max_number"], json!(75));
}

#[tokio::test]
async fn bingo_state_has_configured_max_number() {
    let mut config = Config::default();
    config.bingo.max_number = 30;
    let app = build_router(AppState::new(&config, Seed::from_value(1)));
    let (_, state) = send(&app, "GET", "/api/bingo", None).await;
    assert_eq!(state["max_number"], json!(30));
    let (_, reset) = send(&app, "POST", "/api/bingo/reset", None).await;
    assert_eq!(reset["max_number"], json!(30));
}

#[tokio::test]
async fn draw_is_not_allowed_with_get() {
    let (status, _) = send(&app(), "GET", "/api/bingo/draw", None).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn reset_restores_same_order() {
    let app = app();
    let (_, a) = send(&app, "POST", "/api/bingo/draw", None).await;
    let (_, reset) = send(&app, "POST", "/api/bingo/reset", None).await;
    assert_eq!(reset["history"], json!([]));
    let (_, b) = send(&app, "POST", "/api/bingo/draw", None).await;
    // リセットすると同じシードで最初の並びに戻る (今の仕様)
    assert_eq!(a["number"], b["number"]);
}

#[tokio::test]
async fn draw_all_numbers_then_null() {
    let app = app();
    for _ in 0..75 {
        let (_, r) = send(&app, "POST", "/api/bingo/draw", None).await;
        assert!(r["number"].is_u64());
    }
    let (status, r) = send(&app, "POST", "/api/bingo/draw", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(r["number"].is_null());
    assert_eq!(r["history"].as_array().unwrap().len(), 75);
}

async fn prize_count(app: &Router) -> usize {
    let (_, r) = send(app, "GET", "/api/amida", None).await;
    r["prize_count"].as_u64().unwrap() as usize
}

#[tokio::test]
async fn amida_initial_guests_are_empty_and_result_conflicts() {
    let app = app();
    let n = prize_count(&app).await;
    let (_, r) = send(&app, "GET", "/api/amida", None).await;
    assert_eq!(r["guests"], json!(vec![""; n]));

    let (status, r) = send(&app, "GET", "/api/amida/result", None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(r["error"]
        .as_str()
        .unwrap()
        .contains("未入力の参加者があります"));
}

#[tokio::test]
async fn amida_put_with_wrong_count_is_bad_request() {
    let app = app();
    let (status, r) = send(&app, "PUT", "/api/amida", Some(json!({ "guests": ["a"] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(r["error"].is_string());
}

#[tokio::test]
async fn amida_put_partial_is_saved_and_result_lists_missing() {
    let app = app();
    let n = prize_count(&app).await;
    let mut guests: Vec<String> = (0..n).map(|i| format!("guest{i}")).collect();
    guests[2] = String::new();
    guests[n - 1] = "  ".into();

    let (status, r) = send(&app, "PUT", "/api/amida", Some(json!({ "guests": guests }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["guests"], json!(guests));

    let (status, r) = send(&app, "GET", "/api/amida/result", None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let last = char::from(b'A' + (n - 1) as u8);
    assert_eq!(
        r["error"],
        json!(format!("未入力の参加者があります: C, {last}"))
    );
}

#[tokio::test]
async fn amida_result_is_permutation() {
    let app = app();
    let n = prize_count(&app).await;
    let guests: Vec<String> = (0..n).map(|i| format!("guest{i}")).collect();
    send(&app, "PUT", "/api/amida", Some(json!({ "guests": guests }))).await;

    let (status, r) = send(&app, "GET", "/api/amida/result", None).await;
    assert_eq!(status, StatusCode::OK);
    let pairs = r["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), n);
    let mut prizes: Vec<u64> = pairs.iter().map(|p| p["prize"].as_u64().unwrap()).collect();
    prizes.sort();
    assert_eq!(prizes, (1..=n as u64).collect::<Vec<_>>());
    for (i, p) in pairs.iter().enumerate() {
        assert_eq!(p["guest"], json!(guests[i]));
    }
}

// ---- フロントエンド (dist) の配信 ----

fn app_with_dist() -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<html>index</html>").unwrap();
    std::fs::create_dir(dir.path().join("assets")).unwrap();
    std::fs::write(dir.path().join("assets/app.js"), "console.log(1)").unwrap();
    let app = backend::build_app(
        AppState::new(&Config::default(), Seed::from_value(1)),
        Some(dir.path()),
    );
    (dir, app)
}

#[tokio::test]
async fn serves_index_and_assets() {
    let (_dir, app) = app_with_dist();
    let (status, body) = send(&app, "GET", "/", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!("<html>index</html>"));

    let (status, body) = send(&app, "GET", "/assets/app.js", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!("console.log(1)"));
}

#[tokio::test]
async fn spa_routes_return_index_with_200() {
    let (_dir, app) = app_with_dist();
    for path in ["/amida", "/amida/result"] {
        let (status, body) = send(&app, "GET", path, None).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(body, json!("<html>index</html>"), "{path}");
    }
}

#[tokio::test]
async fn api_still_works_with_dist_and_unknown_api_is_404() {
    let (_dir, app) = app_with_dist();
    let (status, _) = send(&app, "GET", "/api/amida", None).await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = send(&app, "GET", "/api/unknown", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body["error"].is_string());
}

// ---- 状態の保存と復元 ----

#[tokio::test]
async fn state_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let config = Config::default();

    let (state, notes) = AppState::restore(&config, Seed::from_value(77), data.clone());
    assert!(notes.is_empty());
    let app = build_router(state);
    let (_, a) = send(&app, "POST", "/api/bingo/draw", None).await;
    let (_, b) = send(&app, "POST", "/api/bingo/draw", None).await;
    let guests: Vec<String> = (0..config.amida.prize_count)
        .map(|i| format!("g{i}"))
        .collect();
    send(&app, "PUT", "/api/amida", Some(json!({ "guests": guests }))).await;
    let (_, result_before) = send(&app, "GET", "/api/amida/result", None).await;

    // 再起動
    let (state, notes) = AppState::restore(&config, Seed::from_value(77), data.clone());
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(notes[0].contains("2 個抽選済み"));
    let app = build_router(state);
    let (_, st) = send(&app, "GET", "/api/bingo", None).await;
    assert_eq!(st["history"], json!([a["number"], b["number"]]));
    let (_, amida) = send(&app, "GET", "/api/amida", None).await;
    assert_eq!(amida["guests"], json!(guests));
    let (_, result_after) = send(&app, "GET", "/api/amida/result", None).await;
    assert_eq!(result_before, result_after);

    // 続きは、再起動しなかった場合と同じ順番で出る
    let reference = build_router(AppState::new(&config, Seed::from_value(77)));
    for _ in 0..3 {
        send(&reference, "POST", "/api/bingo/draw", None).await;
    }
    let (_, next) = send(&app, "POST", "/api/bingo/draw", None).await;
    let (_, st_ref) = send(&reference, "GET", "/api/bingo", None).await;
    assert_eq!(next["history"], st_ref["history"]);
}

#[tokio::test]
async fn state_with_other_seed_is_not_restored() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let config = Config::default();

    let (state, _) = AppState::restore(&config, Seed::from_value(1), data.clone());
    send(&build_router(state), "POST", "/api/bingo/draw", None).await;

    let (state, notes) = AppState::restore(&config, Seed::from_value(2), data.clone());
    assert!(
        notes.iter().any(|n| n.contains("新しく始めます")),
        "{notes:?}"
    );
    let (_, st) = send(&build_router(state), "GET", "/api/bingo", None).await;
    assert_eq!(st["history"], json!([]));
    // 古いファイルは .bak として残る
    let baks = std::fs::read_dir(&data)
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains(".bak-")
        })
        .count();
    assert_eq!(baks, 1);
}

#[tokio::test]
async fn broken_state_file_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("bingo-state.json"), "{ broken").unwrap();

    let (state, notes) = AppState::restore(&Config::default(), Seed::from_value(1), data);
    assert!(
        notes.iter().any(|n| n.contains("読み込めません")),
        "{notes:?}"
    );
    let (status, st) = send(&build_router(state), "GET", "/api/bingo", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(st["history"], json!([]));
}

#[tokio::test]
async fn put_single_guest_keeps_others() {
    let app = app();
    let n = prize_count(&app).await;
    // PC とスマホが別々の参加者を入力しても、互いに上書きしない
    let (status, _) = send(
        &app,
        "PUT",
        "/api/amida/guests/0",
        Some(json!({ "name": "pc" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, r) = send(
        &app,
        "PUT",
        "/api/amida/guests/2",
        Some(json!({ "name": "phone" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let mut expected = vec![String::new(); n];
    expected[0] = "pc".into();
    expected[2] = "phone".into();
    assert_eq!(r["guests"], json!(expected));
}

#[tokio::test]
async fn put_single_guest_out_of_range_is_bad_request() {
    let app = app();
    let n = prize_count(&app).await;
    let uri = format!("/api/amida/guests/{n}");
    let (status, r) = send(&app, "PUT", &uri, Some(json!({ "name": "x" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(r["error"].as_str().unwrap().contains("範囲外"));
}

#[tokio::test]
async fn config_returns_effects() {
    let mut config = Config::default();
    config.effects.bingo_spin_ms = 1234;
    let app = build_router(AppState::new(&config, Seed::from_value(1)));
    let (status, r) = send(&app, "GET", "/api/config", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["effects"]["bingo_spin_ms"], json!(1234));
    assert_eq!(r["effects"]["amida_step_ms"], json!(60));
}
