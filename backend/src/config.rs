//! 設定ファイル (`config.toml`) の読み込み
//!
//! ```toml
//! port = 3000
//!
//! [bingo]
//! max_number = 75
//!
//! [amida]
//! prize_count = 8
//!
//! [seed]
//! file = "seeds.txt"
//! # value = 12345
//! ```
//!
//! どの項目も省略でき、省略した項目はデフォルト値になります。

use crate::seed::{normalize_number, Seed};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 設定ファイルの名前
pub const CONFIG_FILE_NAME: &str = "config.toml";

/// 旧形式の景品数ファイル (config.toml が無いときだけ読む)
const LEGACY_PRIZE_FILE_NAME: &str = "prize.txt";

/// 景品数 (あみだくじ) として使える範囲。縦線が2本以上必要で、ラベルは A〜Z
pub const PRIZE_COUNT_RANGE: std::ops::RangeInclusive<usize> = 2..=26;

/// ビンゴの最大数として使える範囲 (u8 で表せる範囲)
pub const MAX_NUMBER_RANGE: std::ops::RangeInclusive<usize> = 1..=255;

/// ビンゴの演出時間 (ミリ秒) として使える範囲
pub const BINGO_SPIN_MS_RANGE: std::ops::RangeInclusive<u32> = 500..=20_000;

/// あみだくじの線を1区間伸ばす時間 (ミリ秒) として使える範囲
pub const AMIDA_STEP_MS_RANGE: std::ops::RangeInclusive<u32> = 10..=1_000;

/// アプリケーションの設定
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// 待ち受けるポート番号
    pub port: u16,
    /// true なら、起動時の表示を読み込んだシードと警告・エラーだけにする (`--quiet` と同じ)
    pub quiet: bool,
    pub bingo: BingoConfig,
    pub amida: AmidaConfig,
    pub seed: SeedConfig,
    pub effects: EffectsConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BingoConfig {
    /// ビンゴの最大数 (1〜max_number の数字を抽選する)
    pub max_number: usize,
}

/// 演出の速さ (画面に渡す)
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct EffectsConfig {
    /// ビンゴで数字が回る演出の長さ (ミリ秒)。短いほど速い
    pub bingo_spin_ms: u32,
    /// あみだくじの線を1区間伸ばす時間 (ミリ秒)。短いほど速い
    /// (1本あたりの時間は、およそ 段数 × 2〜3 区間 × この値)
    pub amida_step_ms: u32,
}

impl Default for EffectsConfig {
    fn default() -> Self {
        Self {
            bingo_spin_ms: 3000,
            amida_step_ms: 60,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AmidaConfig {
    /// あみだくじの景品数 (参加者数)
    pub prize_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SeedConfig {
    /// シードを決めるファイル。各行の数 (0 を含む正の整数) を SHA-256 にかける。
    /// 相対パスは config.toml のあるフォルダ (無ければ exe のフォルダ) から探す
    pub file: Option<PathBuf>,
    /// シードを直接指定する場合の値 (指定すると file より優先する)。
    /// seeds.txt にこの数が1行だけ書いてあるのと同じ。桁の多い数は文字列 ("123…") で書く
    pub value: Option<SeedValue>,
}

/// `seed.value` の書き方 (TOML の整数は 64 ビットまでなので、桁の多い数は文字列でも書ける)
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum SeedValue {
    Int(i64),
    Str(String),
}

impl SeedValue {
    /// 0 を含む正の整数として読めれば、書いたとおりの文字列 (前後の空白は除く)。読めなければ元の値を Err で返す
    pub fn normalized(&self) -> Result<String, String> {
        match self {
            SeedValue::Int(n) if *n >= 0 => Ok(n.to_string()),
            SeedValue::Int(n) => Err(n.to_string()),
            SeedValue::Str(s) => normalize_number(s)
                .map(|_| s.trim().to_string())
                .ok_or_else(|| s.clone()),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: 3000,
            quiet: false,
            bingo: BingoConfig::default(),
            amida: AmidaConfig::default(),
            seed: SeedConfig::default(),
            effects: EffectsConfig::default(),
        }
    }
}

impl Default for BingoConfig {
    fn default() -> Self {
        Self { max_number: 75 }
    }
}

impl Default for AmidaConfig {
    fn default() -> Self {
        Self { prize_count: 8 }
    }
}

impl Default for SeedConfig {
    fn default() -> Self {
        Self {
            file: Some(PathBuf::from("seeds.txt")),
            value: None,
        }
    }
}

/// 読み込んだ設定と、どこから読んだかの情報
#[derive(Debug, Clone)]
pub struct LoadedConfig {
    pub config: Config,
    /// 読み込んだ config.toml のパス (見つからなかった場合は None)
    pub source: Option<PathBuf>,
    /// 相対パスの基準になるフォルダ
    pub base_dir: PathBuf,
    /// 起動時にログへ出すメッセージ (警告など)
    pub notes: Vec<String>,
}

/// シードの計算結果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedResult {
    pub seed: Seed,
    /// 起動時にログへ出すメッセージ (警告など)
    pub notes: Vec<String>,
}

/// exe のあるフォルダ
fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
}

impl Config {
    /// TOML の文字列から設定を作る
    pub fn from_toml(s: &str) -> Result<Self, String> {
        toml::from_str(s).map_err(|e| e.to_string())
    }

    /// config.toml を exe の隣 → カレントディレクトリ の順に探して読み込む
    ///
    /// 見つからなければデフォルト値を使います。
    /// その場合でも、旧形式の `prize.txt` があれば景品数はそこから読みます。
    /// 環境変数 `BINGO_PORT` があれば、ポート番号はそれで上書きします。
    pub fn load() -> Result<LoadedConfig, String> {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let exe_dir = exe_dir();
        let mut dirs: Vec<PathBuf> = exe_dir.iter().cloned().collect();
        dirs.push(cwd.clone());
        let mut loaded = Self::load_from_dirs(&dirs, exe_dir.unwrap_or(cwd))?;

        if let Ok(port) = std::env::var("BINGO_PORT") {
            let port = port
                .trim()
                .parse()
                .map_err(|_| format!("環境変数 BINGO_PORT の値が正しくありません: {port}"))?;
            loaded.config.port = port;
            loaded.notes.push(format!(
                "環境変数 BINGO_PORT でポートを {port} に上書きしました"
            ));
        }
        Ok(loaded)
    }

    /// 指定したフォルダの順に config.toml を探して読み込む
    ///
    /// `default_base` は config.toml が見つからなかったときの基準フォルダです。
    pub fn load_from_dirs(dirs: &[PathBuf], default_base: PathBuf) -> Result<LoadedConfig, String> {
        if let Some(path) = dirs
            .iter()
            .map(|d| d.join(CONFIG_FILE_NAME))
            .find(|p| p.is_file())
        {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("{} を読み込めません: {e}", path.display()))?;
            let config = Self::from_toml(&text)
                .map_err(|e| format!("{} の書き方が正しくありません:\n{e}", path.display()))?;
            let base_dir = path.parent().map(Path::to_path_buf).unwrap_or(default_base);
            return Ok(LoadedConfig {
                config,
                source: Some(path),
                base_dir,
                notes: Vec::new(),
            });
        }

        let mut config = Self::default();
        let mut notes = vec![format!(
            "{CONFIG_FILE_NAME} が見つからないため、デフォルトの設定を使います"
        )];

        // 旧形式の prize.txt (以前は カレントディレクトリ → ../ の順に読んでいた)
        let mut legacy_dirs: Vec<PathBuf> = dirs.to_vec();
        legacy_dirs.extend(dirs.last().and_then(|d| d.parent()).map(Path::to_path_buf));
        if let Some(path) = legacy_dirs
            .iter()
            .map(|d| d.join(LEGACY_PRIZE_FILE_NAME))
            .find(|p| p.is_file())
        {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            match text.trim().parse() {
                Ok(n) => {
                    config.amida.prize_count = n;
                    notes.push(format!(
                        "旧形式の {} から景品数 {n} を読み込みました ({CONFIG_FILE_NAME} への移行をおすすめします)",
                        path.display()
                    ));
                }
                Err(_) => notes.push(format!(
                    "警告: {} の内容を数値として読めません: [{}]",
                    path.display(),
                    text.trim()
                )),
            }
        }

        Ok(LoadedConfig {
            config,
            source: None,
            base_dir: default_base,
            notes,
        })
    }

    /// 値の範囲をチェックする
    pub fn validate(&self) -> Result<(), String> {
        let mut errors = Vec::new();
        if !PRIZE_COUNT_RANGE.contains(&self.amida.prize_count) {
            errors.push(format!(
                "amida.prize_count は {}〜{} の範囲で指定してください (今の値: {})",
                PRIZE_COUNT_RANGE.start(),
                PRIZE_COUNT_RANGE.end(),
                self.amida.prize_count
            ));
        }
        if !MAX_NUMBER_RANGE.contains(&self.bingo.max_number) {
            errors.push(format!(
                "bingo.max_number は {}〜{} の範囲で指定してください (今の値: {})",
                MAX_NUMBER_RANGE.start(),
                MAX_NUMBER_RANGE.end(),
                self.bingo.max_number
            ));
        }
        if !BINGO_SPIN_MS_RANGE.contains(&self.effects.bingo_spin_ms) {
            errors.push(format!(
                "effects.bingo_spin_ms は {}〜{} の範囲で指定してください (今の値: {})",
                BINGO_SPIN_MS_RANGE.start(),
                BINGO_SPIN_MS_RANGE.end(),
                self.effects.bingo_spin_ms
            ));
        }
        if !AMIDA_STEP_MS_RANGE.contains(&self.effects.amida_step_ms) {
            errors.push(format!(
                "effects.amida_step_ms は {}〜{} の範囲で指定してください (今の値: {})",
                AMIDA_STEP_MS_RANGE.start(),
                AMIDA_STEP_MS_RANGE.end(),
                self.effects.amida_step_ms
            ));
        }
        if let Some(value) = &self.seed.value {
            if let Err(v) = value.normalized() {
                errors.push(format!(
                    "seed.value は 0 以上の整数で指定してください (今の値: {v})"
                ));
            }
        }
        if self.port == 0 {
            errors.push("port は 1〜65535 の範囲で指定してください (今の値: 0)".to_string());
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("\n"))
        }
    }

    /// シード値を決める
    ///
    /// `seed.value` があればそれを、無ければ `seed.file` の各行の数 (0 を含む正の整数、桁数の制限なし) を
    /// SHA-256 にかけて、256 ビットのシードにします。
    /// ファイルが無い場合は、数が1つも無いものとして決まったシードになります。
    pub fn resolve_seed(&self, base_dir: &Path) -> SeedResult {
        if let Some(value) = &self.seed.value {
            // validate で確認済みだが、念のため読めない値は「数が無い」扱いにする
            let numbers: Vec<String> = value.normalized().ok().into_iter().collect();
            return SeedResult {
                seed: Seed::from_numbers(&numbers),
                notes: vec![format!(
                    "seed.value の値 {} をシードに使います",
                    numbers.first().map(String::as_str).unwrap_or("?")
                )],
            };
        }
        let Some(file) = &self.seed.file else {
            return SeedResult {
                seed: Seed::from_numbers::<&str>(&[]),
                notes: vec!["シードの指定が無いため、決まったシードを使います".to_string()],
            };
        };

        let candidates = [base_dir.join(file), file.clone()];
        let Some(path) = candidates.iter().find(|p| p.is_file()) else {
            return SeedResult {
                seed: Seed::from_numbers::<&str>(&[]),
                notes: vec![format!(
                    "警告: {} が見つからないため、決まったシードを使います",
                    file.display()
                )],
            };
        };
        match std::fs::read_to_string(path) {
            Ok(text) => {
                let mut result = seed_from_str(&text);
                result
                    .notes
                    .insert(0, format!("{} からシードを計算しました", path.display()));
                result
            }
            Err(e) => SeedResult {
                seed: Seed::from_numbers::<&str>(&[]),
                notes: vec![format!(
                    "警告: {} を読み込めません ({e})。決まったシードを使います",
                    path.display()
                )],
            },
        }
    }
}

/// シードファイルの中身からシードを計算する
///
/// 各行の数 (0 を含む正の整数、桁数の制限なし) を、書いてある順に SHA-256 にかけます。
/// 数として読めない行 (負の数・小数・文字など) は飛ばし、警告を出します。空の行は無視します。
pub fn seed_from_str(text: &str) -> SeedResult {
    let mut numbers = Vec::new();
    let mut notes = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match normalize_number(trimmed) {
            // 画面に出すため、書いたとおりの文字列を渡す (ハッシュは Seed が正規化して計算する)
            Some(_) => numbers.push(trimmed.to_string()),
            None => notes.push(format!(
                "警告: シードファイルの {} 行目は 0 以上の整数として読めないため飛ばしました: [{trimmed}]",
                i + 1
            )),
        }
    }
    if numbers.is_empty() {
        notes.push("警告: シードファイルに数が1つも無いため、決まったシードを使います".to_string());
    } else {
        notes.push(format!("{} 個の数からシードを計算しました", numbers.len()));
    }
    SeedResult {
        seed: Seed::from_numbers(&numbers),
        notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_values() {
        let c = Config::default();
        assert_eq!(c.port, 3000);
        assert_eq!(c.bingo.max_number, 75);
        assert_eq!(c.amida.prize_count, 8);
        assert_eq!(c.seed.file, Some(PathBuf::from("seeds.txt")));
        assert_eq!(c.seed.value, None);
        assert!(c.validate().is_ok());
    }

    #[test]
    fn empty_toml_is_default() {
        assert_eq!(Config::from_toml("").unwrap(), Config::default());
    }

    #[test]
    fn partial_toml_keeps_other_defaults() {
        let c = Config::from_toml("[amida]\nprize_count = 11\n").unwrap();
        assert_eq!(c.amida.prize_count, 11);
        assert_eq!(c.port, 3000);
        assert_eq!(c.bingo.max_number, 75);
    }

    #[test]
    fn example_file_is_valid() {
        let text = include_str!("../config.example.toml");
        let c = Config::from_toml(text).unwrap();
        assert_eq!(c, Config::default());
    }

    #[test]
    fn quiet_option() {
        assert!(!Config::default().quiet);
        assert!(Config::from_toml("quiet = true\n").unwrap().quiet);
    }

    #[test]
    fn unknown_key_is_error() {
        assert!(Config::from_toml("[amida]\nprize = 3\n").is_err());
    }

    #[test]
    fn validate_ranges() {
        let mut c = Config::default();
        for ok in [2, 26] {
            c.amida.prize_count = ok;
            assert!(c.validate().is_ok(), "{ok}");
        }
        for ng in [0, 1, 27, 256] {
            c.amida.prize_count = ng;
            assert!(c.validate().is_err(), "{ng}");
        }
        c.amida.prize_count = 8;
        for ok in [1, 75, 255] {
            c.bingo.max_number = ok;
            assert!(c.validate().is_ok(), "{ok}");
        }
        for ng in [0, 256] {
            c.bingo.max_number = ng;
            assert!(c.validate().is_err(), "{ng}");
        }
    }

    #[test]
    fn effects_defaults_and_ranges() {
        let c = Config::from_toml(
            "[effects]
bingo_spin_ms = 1500
",
        )
        .unwrap();
        assert_eq!(c.effects.bingo_spin_ms, 1500);
        assert_eq!(c.effects.amida_step_ms, 60);
        assert!(c.validate().is_ok());

        let mut c = Config::default();
        c.effects.bingo_spin_ms = 100;
        assert!(c.validate().unwrap_err().contains("effects.bingo_spin_ms"));
        let mut c = Config::default();
        c.effects.amida_step_ms = 5000;
        assert!(c.validate().unwrap_err().contains("effects.amida_step_ms"));
    }

    #[test]
    fn seed_uses_all_lines_in_order() {
        let r = seed_from_str("123\n456\n\n789\n");
        assert_eq!(r.seed, Seed::from_numbers(&["123", "456", "789"]));
        assert!(r.notes.iter().all(|n| !n.contains("警告")), "{:?}", r.notes);
    }

    #[test]
    fn seed_skips_invalid_lines_with_warning() {
        let r = seed_from_str("10\nabc\n-3\n 007 \n");
        assert_eq!(r.seed, Seed::from_numbers(&["10", "7"]));
        assert_eq!(r.notes.iter().filter(|n| n.contains("警告")).count(), 2);
        assert!(r.notes[0].contains("2 行目"));
    }

    #[test]
    fn seed_accepts_zero_and_huge_numbers() {
        // 以前は 0 の行があると全体が 0 になり、u32 を超える数は読めなかった
        let huge = "340282366920938463463374607431768211456"; // 2^128
        let r = seed_from_str(&format!("0\n{huge}\n"));
        assert_eq!(r.seed, Seed::from_numbers(&["0", huge]));
        assert!(r.notes.iter().all(|n| !n.contains("警告")), "{:?}", r.notes);
        assert_ne!(r.seed, seed_from_str(huge).seed);
    }

    #[test]
    fn empty_seed_file_warns() {
        let r = seed_from_str("\n\n");
        assert_eq!(r.seed, Seed::from_numbers::<&str>(&[]));
        assert!(r.notes.iter().any(|n| n.contains("1つも無い")));
    }

    #[test]
    fn seed_value_has_priority() {
        let c = Config::from_toml("[seed]\nvalue = 42\n").unwrap();
        assert_eq!(c.resolve_seed(Path::new(".")).seed, Seed::from_value(42));
        // 桁の多い数は文字列で書ける。seeds.txt に1行書いたのと同じ
        let c = Config::from_toml("[seed]\nvalue = \"98765432109876543210\"\n").unwrap();
        assert!(c.validate().is_ok());
        assert_eq!(
            c.resolve_seed(Path::new(".")).seed,
            seed_from_str("98765432109876543210").seed
        );
    }

    #[test]
    fn seed_value_must_be_non_negative_integer() {
        for toml in ["[seed]\nvalue = -1\n", "[seed]\nvalue = \"12a\"\n"] {
            let c = Config::from_toml(toml).unwrap();
            assert!(c.validate().unwrap_err().contains("seed.value"), "{toml}");
        }
    }

    #[test]
    fn seed_file_relative_to_base_dir() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("seeds.txt"), "6\n7\n").unwrap();
        let r = Config::default().resolve_seed(dir.path());
        assert_eq!(r.seed, Seed::from_numbers(&["6", "7"]));
    }

    #[test]
    fn missing_seed_file_uses_fixed_seed() {
        let dir = tempfile::tempdir().unwrap();
        let mut c = Config::default();
        c.seed.file = Some(PathBuf::from("no-such-seeds-file.txt"));
        let r = c.resolve_seed(dir.path());
        assert_eq!(r.seed, Seed::from_numbers::<&str>(&[]));
        assert!(r.notes[0].contains("見つからない"));
    }

    #[test]
    fn load_prefers_first_dir() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        std::fs::write(a.path().join(CONFIG_FILE_NAME), "port = 4000\n").unwrap();
        std::fs::write(b.path().join(CONFIG_FILE_NAME), "port = 5000\n").unwrap();
        let loaded = Config::load_from_dirs(
            &[a.path().to_path_buf(), b.path().to_path_buf()],
            PathBuf::from("."),
        )
        .unwrap();
        assert_eq!(loaded.config.port, 4000);
        assert_eq!(loaded.base_dir, a.path());
    }

    #[test]
    fn load_without_config_uses_legacy_prize_txt() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("prize.txt"), "11\n").unwrap();
        let loaded =
            Config::load_from_dirs(&[dir.path().to_path_buf()], dir.path().to_path_buf()).unwrap();
        assert!(loaded.source.is_none());
        assert_eq!(loaded.config.amida.prize_count, 11);
    }

    #[test]
    fn load_reports_broken_toml() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(CONFIG_FILE_NAME), "port = \"abc\"\n").unwrap();
        let err =
            Config::load_from_dirs(&[dir.path().to_path_buf()], PathBuf::from(".")).unwrap_err();
        assert!(err.contains("書き方が正しくありません"));
    }
}
