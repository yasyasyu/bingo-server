use crate::config::EffectsConfig;
use crate::domain::AmidaPair;
use crate::error::ApiError;
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};

/// ビンゴの現在の状態
#[derive(Serialize)]
pub struct BingoStateResponse {
    /// これまでの抽選履歴 (古い順)
    pub history: Vec<u8>,
    /// 数字の最大値 (1〜max_number を抽選する)。画面の数字表に使う
    pub max_number: usize,
    /// シード (ゲストに見せる、入力した数字列。例: "123, 456, 789")
    pub seed: String,
    /// 内部で乱数の初期化に使うハッシュ (SHA-256、16 進数 64 桁)。確認用
    pub seed_hash: String,
}

/// ビンゴの抽選結果レスポンス
#[derive(Serialize)]
pub struct DrawResponse {
    /// 抽選された数字 (null の場合はすべて出し切った)
    pub number: Option<u8>,
    /// これまでの抽選履歴 (古い順)
    pub history: Vec<u8>,
    /// シード (ゲストに見せる、入力した数字列。例: "123, 456, 789")
    pub seed: String,
    /// 内部で乱数の初期化に使うハッシュ (SHA-256、16 進数 64 桁)。確認用
    pub seed_hash: String,
}

/// あみだくじ設定リクエスト
#[derive(Serialize, Deserialize)]
pub struct AmidaRequest {
    /// 参加者名のリスト (景品数と同じ件数)
    pub guests: Vec<String>,
}

/// あみだくじ設定レスポンス
#[derive(Serialize)]
pub struct AmidaResponse {
    /// 現在の参加者名リスト
    pub guests: Vec<String>,
    /// 景品の数
    pub prize_count: usize,
    /// シード (ゲストに見せる、入力した数字列。例: "123, 456, 789")
    pub seed: String,
    /// 内部で乱数の初期化に使うハッシュ (SHA-256、16 進数 64 桁)。確認用
    pub seed_hash: String,
}

/// 参加者1人分の更新リクエスト
#[derive(Serialize, Deserialize)]
pub struct GuestRequest {
    /// 参加者名 (空文字で未入力に戻す)
    pub name: String,
}

/// あみだくじ結果レスポンス
#[derive(Serialize)]
pub struct AmidaResultResponse {
    /// 参加者と景品番号の組のリスト
    pub pairs: Vec<AmidaPair>,
    /// シード (ゲストに見せる、入力した数字列。例: "123, 456, 789")
    pub seed: String,
    /// 内部で乱数の初期化に使うハッシュ (SHA-256、16 進数 64 桁)。確認用
    pub seed_hash: String,
}

/// 画面に渡す設定
#[derive(Serialize)]
pub struct ClientConfigResponse {
    /// 演出の速さ
    pub effects: EffectsConfig,
}

/// 画面に渡す設定を取得する `GET /api/config`
///
/// 演出の速さなど、config.toml で調整できる画面側の設定を返します。
pub async fn get_config(State(state): State<AppState>) -> Json<ClientConfigResponse> {
    Json(ClientConfigResponse {
        effects: state.effects.clone(),
    })
}

/// 疎通確認 `GET /api/health`
pub async fn health() -> &'static str {
    "ok"
}

/// ビンゴの現在の状態を取得する `GET /api/bingo`
///
/// ブラウザを再読み込みしたときに履歴を復元するために使います。
pub async fn get_bingo(State(state): State<AppState>) -> Json<BingoStateResponse> {
    let game = state.game.lock().unwrap();
    Json(BingoStateResponse {
        history: game.history.clone(),
        max_number: game.max(),
        seed: state.seed.display_text(),
        seed_hash: state.seed.to_hex(),
    })
}

/// 次のビンゴ番号を抽選する `POST /api/bingo/draw`
///
/// すべて出し切った場合は、異常ではないので 200 で `number: null` を返します。
pub async fn draw(State(state): State<AppState>) -> Json<DrawResponse> {
    let mut game = state.game.lock().unwrap();
    let number = game.get_next_number();
    if number.is_some() {
        state.save_bingo(&game);
    }
    Json(DrawResponse {
        number,
        history: game.history.clone(),
        seed: state.seed.display_text(),
        seed_hash: state.seed.to_hex(),
    })
}

/// ゲームをリセットする `POST /api/bingo/reset`
///
/// 乱数は最初のシードに戻るため、リセット後は毎回同じ並びで番号が出ます。
pub async fn reset_game(State(state): State<AppState>) -> Json<BingoStateResponse> {
    let mut game = state.game.lock().unwrap();
    game.reset();
    state.save_bingo(&game);
    Json(BingoStateResponse {
        history: game.history.clone(),
        max_number: game.max(),
        seed: state.seed.display_text(),
        seed_hash: state.seed.to_hex(),
    })
}

/// あみだくじの設定を取得する `GET /api/amida`
pub async fn get_amida(State(state): State<AppState>) -> Json<AmidaResponse> {
    let amida = state.amida.lock().unwrap();
    Json(AmidaResponse {
        guests: amida.guests.clone(),
        prize_count: amida.count,
        seed: state.seed.display_text(),
        seed_hash: state.seed.to_hex(),
    })
}

/// あみだくじの参加者名をまとめて更新する `PUT /api/amida`
///
/// 途中まで入力した状態も保存できるように空欄は許しますが、
/// 件数が景品数と違う場合は 400 を返します。
pub async fn put_amida(
    State(state): State<AppState>,
    Json(req): Json<AmidaRequest>,
) -> Result<Json<AmidaResponse>, ApiError> {
    let mut amida = state.amida.lock().unwrap();
    amida.update(req.guests)?;
    state.save_amida(&amida);
    Ok(Json(AmidaResponse {
        guests: amida.guests.clone(),
        prize_count: amida.count,
        seed: state.seed.display_text(),
        seed_hash: state.seed.to_hex(),
    }))
}

/// あみだくじの参加者1人分の名前を更新する `PUT /api/amida/guests/{index}`
///
/// ほかの参加者の名前には触らないので、PC とスマホなど複数の端末から同時に入力できます。
/// 添字 (0 始まり) が範囲外の場合は 400 を返します。
pub async fn put_guest(
    State(state): State<AppState>,
    Path(index): Path<usize>,
    Json(req): Json<GuestRequest>,
) -> Result<Json<AmidaResponse>, ApiError> {
    let mut amida = state.amida.lock().unwrap();
    amida.set_guest(index, req.name)?;
    state.save_amida(&amida);
    Ok(Json(AmidaResponse {
        guests: amida.guests.clone(),
        prize_count: amida.count,
        seed: state.seed.display_text(),
        seed_hash: state.seed.to_hex(),
    }))
}

/// あみだくじの結果を取得する `GET /api/amida/result`
///
/// サーバー側で決定された「参加者」と「景品番号」の組を返します。
/// あみだくじの線の形はクライアント側でランダムに生成されますが、
/// 最終的な結果はこのAPIのレスポンスに従います。
/// 名前が未入力の参加者がいる場合は 409 を返します。
pub async fn get_amida_result(
    State(state): State<AppState>,
) -> Result<Json<AmidaResultResponse>, ApiError> {
    let amida = state.amida.lock().unwrap();
    let pairs = amida.get_result()?;
    Ok(Json(AmidaResultResponse {
        pairs,
        seed: state.seed.display_text(),
        seed_hash: state.seed.to_hex(),
    }))
}
