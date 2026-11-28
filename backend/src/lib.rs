//! Christmas Bingo System のバックエンド
//!
//! `main.rs` は起動処理だけを行い、ルーティングやロジックはこのクレートに置きます。
//! (ハンドラを `Router` ごとテストできるようにするため)

pub mod domain;
pub mod error;
pub mod handlers;
pub mod rng;
pub mod state;

use axum::{
    routing::{get, post},
    Router,
};
use handlers::{draw, get_amida, get_amida_result, get_bingo, health, put_amida, reset_game};
use state::AppState;

/// ルーティング設定
///
/// API はすべて `/api` の下に置きます (フロントの画面の URL と衝突しないようにするため)。
/// - `GET  /api/health`: 疎通確認
/// - `GET  /api/bingo`: ビンゴの現在の状態 (履歴・シード)
/// - `POST /api/bingo/draw`: ビンゴの次の数字を引く
/// - `POST /api/bingo/reset`: ビンゴをリセットする
/// - `GET  /api/amida`, `PUT /api/amida`: あみだくじの設定 (取得・更新)
/// - `GET  /api/amida/result`: あみだくじの結果 (誰がどの番号か)
pub fn build_router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/bingo", get(get_bingo))
        .route("/bingo/draw", post(draw))
        .route("/bingo/reset", post(reset_game))
        .route("/amida", get(get_amida).put(put_amida))
        .route("/amida/result", get(get_amida_result))
        .with_state(state);

    Router::new().nest("/api", api)
}
