//! ゲームの状態をファイルに保存・復元する
//!
//! exe を閉じたり PC が再起動したりしても、続きから再開できるようにします。
//! ビンゴとあみだくじは別のファイルに保存します
//! (2つのロックを同時に取らずに済み、デッドロックの心配がないため)。

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// ファイル形式のバージョン
/// - 1: seed が 32 ビットの数
/// - 2: seed が 256 ビット (16 進数 64 桁の文字列)。バージョン 1 のファイルは復元しない
pub const SNAPSHOT_VERSION: u32 = 2;

/// ビンゴの状態を保存するファイル名
pub const BINGO_FILE_NAME: &str = "bingo-state.json";
/// あみだくじの状態を保存するファイル名
pub const AMIDA_FILE_NAME: &str = "amida-state.json";

/// ビンゴの保存内容
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BingoSnapshot {
    pub version: u32,
    /// シード (16 進数 64 桁)
    pub seed: String,
    pub max: usize,
    /// 残りの数字 (次に引かれるのは末尾)
    pub remaining: Vec<u8>,
    /// 抽選履歴 (古い順)
    pub history: Vec<u8>,
}

/// あみだくじの保存内容
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AmidaSnapshot {
    pub version: u32,
    /// シード (16 進数 64 桁)
    pub seed: String,
    pub count: usize,
    pub guests: Vec<String>,
    pub prizes: Vec<u8>,
}

/// JSON で保存する
///
/// 一時ファイルに書いてから名前を変えるので、書き込みの途中で落ちても壊れたファイルが残りません。
pub fn save<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    // Windows でも既存のファイルを上書きできる
    std::fs::rename(&tmp, path)
}

/// 読み込みの結果
#[derive(Debug)]
pub enum Loaded<T> {
    /// ファイルが無い
    Missing,
    /// 読み込めた
    Ok(T),
    /// ファイルはあるが、壊れている・形式が違う
    Invalid(String),
}

/// JSON を読み込む
pub fn load<T: DeserializeOwned>(path: &Path) -> Loaded<T> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Loaded::Missing,
        Err(e) => return Loaded::Invalid(e.to_string()),
    };
    let value: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => return Loaded::Invalid(e.to_string()),
    };
    // 形式のバージョンを先に確かめる (古い形式は中身の型が違うので、理由を分かりやすくする)
    match value.get("version").and_then(serde_json::Value::as_u64) {
        Some(v) if v == SNAPSHOT_VERSION as u64 => {}
        Some(v) => {
            return Loaded::Invalid(format!(
                "古い形式のファイルです (version {v}。今の形式は {SNAPSHOT_VERSION})"
            ))
        }
        None => return Loaded::Invalid("形式のバージョンが書かれていません".to_string()),
    }
    match serde_json::from_value(value) {
        Ok(v) => Loaded::Ok(v),
        Err(e) => Loaded::Invalid(e.to_string()),
    }
}

/// 使えないファイルを `<名前>.bak-<UNIX時刻>` に名前を変えて残す
///
/// 新しいファイルで上書きしてしまう前に、念のため中身を取っておくためです。
pub fn backup(path: &Path) -> std::io::Result<PathBuf> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".bak-{now}"));
    let bak = path.with_file_name(name);
    std::fs::rename(path, &bak)?;
    Ok(bak)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap() -> BingoSnapshot {
        BingoSnapshot {
            version: SNAPSHOT_VERSION,
            seed: "1".to_string(),
            max: 3,
            remaining: vec![3, 1],
            history: vec![2],
        }
    }

    #[test]
    fn save_then_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data").join(BINGO_FILE_NAME);
        save(&path, &snap()).unwrap();
        match load::<BingoSnapshot>(&path) {
            Loaded::Ok(s) => assert_eq!(s, snap()),
            other => panic!("{other:?}"),
        }
        // 一時ファイルは残らない
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn save_overwrites_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(BINGO_FILE_NAME);
        save(&path, &snap()).unwrap();
        let mut s2 = snap();
        s2.history = vec![2, 1];
        s2.remaining = vec![3];
        save(&path, &s2).unwrap();
        assert!(matches!(load::<BingoSnapshot>(&path), Loaded::Ok(s) if s == s2));
    }

    #[test]
    fn missing_and_broken_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(BINGO_FILE_NAME);
        assert!(matches!(load::<BingoSnapshot>(&path), Loaded::Missing));
        std::fs::write(&path, "{ broken").unwrap();
        assert!(matches!(load::<BingoSnapshot>(&path), Loaded::Invalid(_)));
    }

    #[test]
    fn old_version_is_invalid_with_reason() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(BINGO_FILE_NAME);
        // バージョン 1 (seed が 32 ビットの数) のファイル
        std::fs::write(
            &path,
            r#"{"version":1,"seed":1011,"max":3,"remaining":[1,3],"history":[2]}"#,
        )
        .unwrap();
        match load::<BingoSnapshot>(&path) {
            Loaded::Invalid(reason) => assert!(reason.contains("古い形式"), "{reason}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn backup_renames_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(BINGO_FILE_NAME);
        std::fs::write(&path, "x").unwrap();
        let bak = backup(&path).unwrap();
        assert!(!path.exists());
        assert!(bak.exists());
        assert!(bak
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("bingo-state.json.bak-"));
    }
}
