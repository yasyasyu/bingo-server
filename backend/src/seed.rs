//! 乱数のシード (256 ビット)
//!
//! seeds.txt の各行 (0 を含む、桁数の制限がない正の整数) を SHA-256 にかけて作ります。
//! - 以前の「各行の積 (32 ビット)」と違い、0 の行や大きな数でも情報が消えない
//! - 行の値・数・順番のどれかが変われば、シードも変わる
//! - 256 ビットなので、並び方のバリエーションが 32 ビット (約 43 億通り) に縮まない

use sha2::{Digest, Sha256};
use std::fmt;

/// ハッシュの前に付ける文字列。計算方法を変えたときに、古いシードと混ざらないようにする
const DOMAIN: &str = "bingo-server seed v1";

/// ビンゴ用の乱数を作るときに、シードの後ろに付ける値 ("bing")
pub const BINGO_STREAM: u32 = 0x6269_6e67;
/// あみだくじ用の乱数を作るときに、シードの後ろに付ける値 ("amid")
pub const AMIDA_STREAM: u32 = 0x616d_6964;

/// 画面に出す数字列の区切り
pub const DISPLAY_SEPARATOR: &str = ", ";

/// 数が1つも無いときに画面に出す文字列
pub const DISPLAY_EMPTY: &str = "なし";

/// 256 ビットのシード
///
/// 乱数の初期化には SHA-256 のハッシュ (`hash`) を使い、ゲストに見せるのは
/// 入力した数字列 (`numbers`) にする。
#[derive(Clone)]
pub struct Seed {
    hash: [u8; 32],
    /// 入力した数 (書いたとおり。前後の空白だけ取り除いてある)
    numbers: Vec<String>,
}

/// 同じシードかどうかはハッシュで決める (`007` と `7` は同じシード)
impl PartialEq for Seed {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
    }
}

impl Eq for Seed {}

impl Seed {
    /// 0 以上の整数の並び (10 進数の文字列) からシードを作る
    ///
    /// 画面には書いたとおりの文字列を出し、ハッシュは `normalize_number` で正規化した値で計算する
    /// (先頭の 0 を取るので、`007` と `7` は同じシードになる)。
    /// 数として読めない文字列は呼び出し側で取り除いておくこと。
    pub fn from_numbers<S: AsRef<str>>(numbers: &[S]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(DOMAIN.as_bytes());
        for n in numbers {
            let raw = n.as_ref().trim();
            let normalized = normalize_number(raw).unwrap_or_else(|| raw.to_string());
            // 区切りの改行を入れて、"12","3" と "1","23" を区別する
            hasher.update(b"\n");
            hasher.update(normalized.as_bytes());
        }
        Self {
            hash: hasher.finalize().into(),
            numbers: numbers
                .iter()
                .map(|n| n.as_ref().trim().to_string())
                .collect(),
        }
    }

    /// 正の整数1つからシードを作る (seeds.txt にその数が1行だけ書いてあるのと同じ)
    pub fn from_value(value: u64) -> Self {
        Self::from_numbers(&[value.to_string()])
    }

    /// 入力した数 (書いたとおり)
    pub fn numbers(&self) -> &[String] {
        &self.numbers
    }

    /// ゲストに見せるシード (入力した数字列。例: `123, 456, 789`)
    pub fn display_text(&self) -> String {
        if self.numbers.is_empty() {
            DISPLAY_EMPTY.to_string()
        } else {
            self.numbers.join(DISPLAY_SEPARATOR)
        }
    }

    /// 内部で使うハッシュ (16 進数 64 桁)。保存ファイルや確認用
    pub fn to_hex(&self) -> String {
        self.hash.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Mersenne Twister の init_by_array に渡す配列を作る
    ///
    /// シードの 8 個の 32 ビット値の後ろに `stream` を付ける。
    /// ビンゴとあみだくじで `stream` を変えて、同じ乱数の並びにならないようにする。
    pub fn rng_key(&self, stream: u32) -> Vec<u32> {
        let (words, _) = self.hash.as_chunks::<4>();
        let mut key: Vec<u32> = words.iter().map(|c| u32::from_le_bytes(*c)).collect();
        key.push(stream);
        key
    }
}

impl fmt::Display for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.display_text())
    }
}

impl fmt::Debug for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Seed([{}] {})", self.display_text(), self.to_hex())
    }
}

/// 0 を含む正の整数 (10 進数) として正規化する
///
/// 前後の空白と先頭の 0 を取り除く (`"007"` → `"7"`、`"000"` → `"0"`)。
/// 数字以外を含む場合 (負の数・小数・空文字など) は `None`。
pub fn normalize_number(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let trimmed = s.trim_start_matches('0');
    Some(if trimmed.is_empty() { "0" } else { trimmed }.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize() {
        assert_eq!(normalize_number(" 007 ").as_deref(), Some("7"));
        assert_eq!(normalize_number("0").as_deref(), Some("0"));
        assert_eq!(normalize_number("000").as_deref(), Some("0"));
        let big = "123456789012345678901234567890123456789012345678901234567890";
        assert_eq!(normalize_number(big).as_deref(), Some(big));
        for ng in ["", " ", "-5", "1.5", "+3", "1_000", "abc", "１２"] {
            assert_eq!(normalize_number(ng), None, "{ng}");
        }
    }

    #[test]
    fn same_numbers_same_seed() {
        assert_eq!(
            Seed::from_numbers(&["1", "2"]),
            Seed::from_numbers(&["1", "2"])
        );
        assert_eq!(Seed::from_value(12345), Seed::from_numbers(&["12345"]));
    }

    #[test]
    fn zero_and_order_and_count_matter() {
        let base = Seed::from_numbers(&["10", "20"]);
        // 0 の行があっても全体が 0 にならず、ちゃんと別のシードになる
        assert_ne!(base, Seed::from_numbers(&["10", "20", "0"]));
        assert_ne!(Seed::from_numbers(&["0"]), Seed::from_numbers(&["0", "0"]));
        // 順番
        assert_ne!(base, Seed::from_numbers(&["20", "10"]));
        // 区切り
        assert_ne!(
            Seed::from_numbers(&["12", "3"]),
            Seed::from_numbers(&["1", "23"])
        );
        // 以前の積の計算で 0 になってしまった例 (65536 * 65536 mod 2^32 = 0)
        assert_ne!(
            Seed::from_numbers(&["65536", "65536"]),
            Seed::from_numbers(&["0"])
        );
    }

    #[test]
    fn display_text_is_input_numbers() {
        assert_eq!(
            Seed::from_numbers(&["123", "0", "789"]).display_text(),
            "123, 0, 789"
        );
        assert_eq!(Seed::from_value(42).display_text(), "42");
        // 画面には書いたとおりに出すが、007 と 7 は同じシード
        assert_eq!(Seed::from_numbers(&["007"]).display_text(), "007");
        assert_eq!(Seed::from_numbers(&["007"]), Seed::from_numbers(&["7"]));
        assert_eq!(
            Seed::from_numbers(&["007"]).to_hex(),
            Seed::from_numbers(&["7"]).to_hex()
        );
        assert_eq!(Seed::from_numbers::<&str>(&[]).display_text(), "なし");
        assert_eq!(Seed::from_value(42).to_string(), "42");
    }

    #[test]
    fn hex_and_key() {
        let s = Seed::from_value(1);
        assert_eq!(s.to_hex().len(), 64);
        assert!(s.to_hex().bytes().all(|b| b.is_ascii_hexdigit()));
        let k = s.rng_key(BINGO_STREAM);
        assert_eq!(k.len(), 9);
        assert_eq!(k[8], BINGO_STREAM);
        assert_ne!(s.rng_key(BINGO_STREAM), s.rng_key(AMIDA_STREAM));
    }
}
