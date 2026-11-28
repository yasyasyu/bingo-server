use crate::config::Config;
use crate::domain::{AmidaGame, BingoGame};
use crate::rng::{MersenneTwister, XorShift};
use std::sync::{Arc, Mutex};

/// アプリケーション全体の状態を管理する構造体
///
/// ビンゴゲームとあみだくじの状態をスレッドセーフに保持します。
/// Axumの状態共有機能を通じて、各ハンドラからアクセスされます。
#[derive(Clone)]
pub struct AppState {
    /// ビンゴゲームの状態（排他制御あり）
    pub game: Arc<Mutex<BingoGame>>,
    /// あみだくじの状態（排他制御あり）
    pub amida: Arc<Mutex<AmidaGame>>,
    /// 初期シード値（参照用）
    pub seed: u32,
}

impl AppState {
    /// 新しいアプリケーション状態を作成します
    ///
    /// 設定 (ビンゴの最大数・景品数) と指定されたシード値を使用して、
    /// ビンゴとあみだくじのゲーム状態を初期化します。
    /// ビンゴは XorShift、あみだくじは Mersenne Twister と、別の乱数生成器を使います。
    ///
    /// 設定値の範囲は事前に `Config::validate` でチェックしておいてください。
    pub fn new(config: &Config, seed: u32) -> Self {
        Self {
            game: Arc::new(Mutex::new(BingoGame::new(
                config.bingo.max_number,
                Box::new(XorShift::new(seed)),
            ))),
            amida: Arc::new(Mutex::new(AmidaGame::new(
                config.amida.prize_count,
                Box::new(MersenneTwister::new(seed)),
            ))),
            seed,
        }
    }
}
