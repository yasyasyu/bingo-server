use crate::config::{Config, EffectsConfig};
use crate::domain::{AmidaGame, BingoGame};
use crate::persistence::{
    self, AmidaSnapshot, BingoSnapshot, Loaded, AMIDA_FILE_NAME, BINGO_FILE_NAME, SNAPSHOT_VERSION,
};
use crate::rng::MersenneTwister;
use crate::seed::{Seed, AMIDA_STREAM, BINGO_STREAM};
use std::path::{Path, PathBuf};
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
    /// 初期シード値（参照用・256 ビット）
    pub seed: Seed,
    /// 状態を保存するフォルダ (None なら保存しない)
    pub data_dir: Option<Arc<PathBuf>>,
    /// 演出の速さ (画面に渡す)
    pub effects: EffectsConfig,
}

fn bingo_rng(seed: &Seed) -> Box<MersenneTwister> {
    Box::new(MersenneTwister::from_key(&seed.rng_key(BINGO_STREAM)))
}

fn amida_rng(seed: &Seed) -> Box<MersenneTwister> {
    Box::new(MersenneTwister::from_key(&seed.rng_key(AMIDA_STREAM)))
}

fn new_bingo(config: &Config, seed: &Seed) -> BingoGame {
    BingoGame::new(config.bingo.max_number, bingo_rng(seed))
}

fn new_amida(config: &Config, seed: &Seed) -> AmidaGame {
    AmidaGame::new(config.amida.prize_count, amida_rng(seed))
}

impl AppState {
    /// 新しいアプリケーション状態を作成します (ファイルには保存しません)
    ///
    /// 設定 (ビンゴの最大数・景品数) と指定されたシード値を使用して、
    /// ビンゴとあみだくじのゲーム状態を初期化します。
    /// どちらも Mersenne Twister を 256 ビットのシードで初期化します。
    /// 同じ乱数の並びにならないよう、ビンゴとあみだくじでシードの後ろに付ける値を変えます。
    ///
    /// 設定値の範囲は事前に `Config::validate` でチェックしておいてください。
    pub fn new(config: &Config, seed: Seed) -> Self {
        Self {
            game: Arc::new(Mutex::new(new_bingo(config, &seed))),
            amida: Arc::new(Mutex::new(new_amida(config, &seed))),
            seed,
            data_dir: None,
            effects: config.effects.clone(),
        }
    }

    /// `data_dir` に保存された前回の状態があれば復元し、以後の変更をそこへ保存する状態を作ります
    ///
    /// 保存されたシード・最大数 (景品数) が今の設定と違う場合や、内容が矛盾している場合は、
    /// 古いファイルを `.bak-<UNIX時刻>` に名前を変えて残し、新しく始めます。
    ///
    /// # Returns
    /// * 作成した状態と、起動時にログへ出すメッセージ
    pub fn restore(config: &Config, seed: Seed, data_dir: PathBuf) -> (Self, Vec<String>) {
        let seed_hex = seed.to_hex();
        let mut notes = Vec::new();

        let bingo_path = data_dir.join(BINGO_FILE_NAME);
        let game = match persistence::load::<BingoSnapshot>(&bingo_path) {
            Loaded::Missing => new_bingo(config, &seed),
            Loaded::Ok(snap) => {
                let restored = (snap.version == SNAPSHOT_VERSION
                    && snap.seed == seed_hex
                    && snap.max == config.bingo.max_number)
                    .then(|| {
                        BingoGame::from_state(
                            snap.max,
                            snap.remaining,
                            snap.history,
                            bingo_rng(&seed),
                        )
                    })
                    .flatten();
                match restored {
                    Some(g) => {
                        notes.push(format!(
                            "前回のビンゴの状態を復元しました ({} 個抽選済み)",
                            g.history.len()
                        ));
                        g
                    }
                    None => {
                        notes.push(discard(
                            &bingo_path,
                            "シードや最大数が今の設定と違うか、内容が正しくありません",
                        ));
                        new_bingo(config, &seed)
                    }
                }
            }
            Loaded::Invalid(e) => {
                notes.push(discard(&bingo_path, &format!("読み込めません ({e})")));
                new_bingo(config, &seed)
            }
        };

        let amida_path = data_dir.join(AMIDA_FILE_NAME);
        let amida = match persistence::load::<AmidaSnapshot>(&amida_path) {
            Loaded::Missing => new_amida(config, &seed),
            Loaded::Ok(snap) => {
                let restored = (snap.version == SNAPSHOT_VERSION
                    && snap.seed == seed_hex
                    && snap.count == config.amida.prize_count)
                    .then(|| {
                        AmidaGame::from_state(
                            snap.count,
                            snap.guests,
                            snap.prizes,
                            amida_rng(&seed),
                        )
                    })
                    .flatten();
                match restored {
                    Some(g) => {
                        let filled = g.guests.iter().filter(|s| !s.trim().is_empty()).count();
                        notes.push(format!(
                            "前回のあみだくじの参加者名を復元しました ({filled} / {} 人入力済み)",
                            g.count
                        ));
                        g
                    }
                    None => {
                        notes.push(discard(
                            &amida_path,
                            "シードや景品数が今の設定と違うか、内容が正しくありません",
                        ));
                        new_amida(config, &seed)
                    }
                }
            }
            Loaded::Invalid(e) => {
                notes.push(discard(&amida_path, &format!("読み込めません ({e})")));
                new_amida(config, &seed)
            }
        };

        let state = Self {
            game: Arc::new(Mutex::new(game)),
            amida: Arc::new(Mutex::new(amida)),
            seed,
            data_dir: Some(Arc::new(data_dir)),
            effects: config.effects.clone(),
        };
        (state, notes)
    }

    /// ビンゴの状態を保存する (ロックを持ったまま呼ぶ)
    ///
    /// 保存に失敗しても抽選は止めず、ログに出すだけにします。
    pub fn save_bingo(&self, game: &BingoGame) {
        let Some(dir) = &self.data_dir else { return };
        let snap = BingoSnapshot {
            version: SNAPSHOT_VERSION,
            seed: self.seed.to_hex(),
            max: game.max(),
            remaining: game.remaining_numbers.clone(),
            history: game.history.clone(),
        };
        let path = dir.join(BINGO_FILE_NAME);
        if let Err(e) = persistence::save(&path, &snap) {
            eprintln!("警告: {} に保存できませんでした: {e}", path.display());
        }
    }

    /// あみだくじの状態を保存する (ロックを持ったまま呼ぶ)
    ///
    /// 保存に失敗しても処理は止めず、ログに出すだけにします。
    pub fn save_amida(&self, amida: &AmidaGame) {
        let Some(dir) = &self.data_dir else { return };
        let snap = AmidaSnapshot {
            version: SNAPSHOT_VERSION,
            seed: self.seed.to_hex(),
            count: amida.count,
            guests: amida.guests.clone(),
            prizes: amida.prizes.clone(),
        };
        let path = dir.join(AMIDA_FILE_NAME);
        if let Err(e) = persistence::save(&path, &snap) {
            eprintln!("警告: {} に保存できませんでした: {e}", path.display());
        }
    }
}

/// 使えない保存ファイルを退避して、ログ用のメッセージを返す
fn discard(path: &Path, reason: &str) -> String {
    match persistence::backup(path) {
        Ok(bak) => format!(
            "警告: {} は使えないため新しく始めます ({reason})。古いファイルは {} に残しました",
            path.display(),
            bak.display()
        ),
        Err(e) => format!(
            "警告: {} は使えないため新しく始めます ({reason})。退避にも失敗しました: {e}",
            path.display()
        ),
    }
}
