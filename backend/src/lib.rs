//! Christmas Bingo System のバックエンド
//!
//! `main.rs` は起動処理だけを行い、ルーティングやロジックはこのクレートに置きます。
//! (ハンドラを `Router` ごとテストできるようにするため)

pub mod config;
pub mod domain;
pub mod error;
pub mod handlers;
pub mod persistence;
pub mod rng;
pub mod seed;
pub mod state;

use axum::{
    http::StatusCode,
    routing::{get, post, put},
    Json, Router,
};
use handlers::{
    draw, get_amida, get_amida_result, get_bingo, get_config, health, put_amida, put_guest,
    reset_game,
};
use serde_json::json;
use state::AppState;
use std::path::{Path, PathBuf};
use tower_http::services::{ServeDir, ServeFile};

/// API のルーティング設定
///
/// API はすべて `/api` の下に置きます (フロントの画面の URL と衝突しないようにするため)。
/// - `GET  /api/health`: 疎通確認
/// - `GET  /api/config`: 画面に渡す設定 (演出の速さ)
/// - `GET  /api/bingo`: ビンゴの現在の状態 (履歴・シード)
/// - `POST /api/bingo/draw`: ビンゴの次の数字を引く
/// - `POST /api/bingo/reset`: ビンゴをリセットする
/// - `GET  /api/amida`, `PUT /api/amida`: あみだくじの設定 (取得・更新)
/// - `PUT  /api/amida/guests/{index}`: あみだくじの参加者1人分の名前を更新
/// - `GET  /api/amida/result`: あみだくじの結果 (誰がどの番号か)
pub fn build_router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/config", get(get_config))
        .route("/bingo", get(get_bingo))
        .route("/bingo/draw", post(draw))
        .route("/bingo/reset", post(reset_game))
        .route("/amida", get(get_amida).put(put_amida))
        .route("/amida/guests/:index", put(put_guest))
        .route("/amida/result", get(get_amida_result))
        // 存在しない API は画面 (index.html) ではなく 404 を返す
        .fallback(|| async {
            (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "API が見つかりません" })),
            )
        })
        .with_state(state);

    Router::new().nest("/api", api)
}

/// API に加えて、フロントエンド (`dist`) も配信する Router を作る
///
/// `dist` が `None` の場合は API だけを配信します (開発中は `npm run dev` を使う)。
/// どの画面の URL (`/amida/result` など) を直接開いても `index.html` を返すので、
/// 再読み込みしても画面が出ます (vue-router の `createWebHistory` 用)。
pub fn build_app(state: AppState, dist: Option<&Path>) -> Router {
    let app = build_router(state);
    match dist {
        Some(dist) => {
            // fallback を使うと、どの画面の URL でも index.html を 200 で返す
            // (not_found_service だとステータスが 404 になる)
            let spa = ServeDir::new(dist).fallback(ServeFile::new(dist.join("index.html")));
            app.fallback_service(spa)
        }
        None => app,
    }
}

/// フロントエンドのビルド結果 (`dist` フォルダ) を探す
///
/// exe の隣 → カレントディレクトリ → 開発中の `../frontend/dist` の順に探し、
/// `index.html` があるフォルダを返します。
pub fn find_dist_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    exe_dir
        .map(|d| d.join("dist"))
        .into_iter()
        .chain([PathBuf::from("dist"), PathBuf::from("../frontend/dist")])
        .find(|p| p.join("index.html").is_file())
}
