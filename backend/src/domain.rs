use crate::rng::IRng;
use serde::Serialize;
use std::fmt;

/// あみだくじの結果1件 (参加者と、その参加者が受け取る景品番号)
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AmidaPair {
    /// 参加者名
    pub guest: String,
    /// 景品番号 (1 始まり)
    pub prize: u32,
}

/// ドメインロジックのエラー
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    /// 参加者の人数が景品数と一致しない
    GuestCountMismatch { expected: usize, actual: usize },
    /// 名前が未入力の参加者がいる (値は参加者の添字)
    IncompleteGuests(Vec<usize>),
}

/// 添字 (0 始まり) を画面と同じ A, B, C, ... のラベルに変換する
fn label(index: usize) -> String {
    match u8::try_from(index) {
        Ok(i) if i < 26 => char::from(b'A' + i).to_string(),
        _ => (index + 1).to_string(),
    }
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomainError::GuestCountMismatch { expected, actual } => write!(
                f,
                "参加者の人数が景品数と一致しません (景品数: {expected}, 参加者: {actual})"
            ),
            DomainError::IncompleteGuests(indices) => {
                let labels: Vec<String> = indices.iter().map(|&i| label(i)).collect();
                write!(f, "未入力の参加者があります: {}", labels.join(", "))
            }
        }
    }
}

impl std::error::Error for DomainError {}

/// あみだくじゲームのドメインロジック
pub struct AmidaGame {
    /// 参加者数
    pub count: usize,
    /// 参加者名リスト
    pub guests: Vec<String>,
    /// 景品番号リスト (内部でシャッフルされる)
    pub prizes: Vec<u8>,
    /// 乱数生成器
    rng: Box<dyn IRng>,
}

impl fmt::Debug for AmidaGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AmidaGame")
            .field("guests", &self.guests)
            .finish()
    }
}

impl AmidaGame {
    /// 新しいあみだくじゲームを作成する
    ///
    /// # Arguments
    /// * `count` - 参加者数
    /// * `rng` - 乱数生成器
    pub fn new(count: usize, rng: Box<dyn IRng>) -> Self {
        let mut game = Self {
            count,
            // 最初は全員未入力 (件数だけ景品数にそろえておく)
            guests: vec![String::new(); count],
            prizes: (1..=count as u8).collect(),
            rng,
        };
        game.shuffle();
        game
    }

    /// 景品番号をシャッフルする
    fn shuffle(&mut self) {
        self.rng.shuffle(&mut self.prizes);
    }

    /// 参加者リストを更新する
    ///
    /// 途中まで入力した状態も保存できるように、空欄は許します (件数だけチェックします)。
    ///
    /// # Arguments
    /// * `guests` - 新しい参加者リスト
    ///
    /// # Errors
    /// * 件数が景品数と一致しない場合は `DomainError::GuestCountMismatch`
    pub fn update(&mut self, guests: Vec<String>) -> Result<(), DomainError> {
        if guests.len() != self.count {
            return Err(DomainError::GuestCountMismatch {
                expected: self.count,
                actual: guests.len(),
            });
        }
        self.guests = guests;
        Ok(())
    }

    /// 結果を取得する
    ///
    /// # Returns
    /// * 参加者と景品番号の組のリスト (参加者の入力順)
    ///
    /// # Errors
    /// * 参加者数が景品数と一致しない場合は `DomainError::GuestCountMismatch`
    /// * 名前が未入力の参加者がいる場合は `DomainError::IncompleteGuests`
    pub fn get_result(&self) -> Result<Vec<AmidaPair>, DomainError> {
        if self.guests.len() != self.count {
            return Err(DomainError::GuestCountMismatch {
                expected: self.count,
                actual: self.guests.len(),
            });
        }
        let empty: Vec<usize> = self
            .guests
            .iter()
            .enumerate()
            .filter(|(_, g)| g.trim().is_empty())
            .map(|(i, _)| i)
            .collect();
        if !empty.is_empty() {
            return Err(DomainError::IncompleteGuests(empty));
        }

        Ok(self
            .guests
            .iter()
            .zip(&self.prizes)
            .map(|(guest, &prize)| AmidaPair {
                guest: guest.clone(),
                prize: prize as u32,
            })
            .collect())
    }
}

/// ビンゴゲームのドメインロジック
pub struct BingoGame {
    /// 数字の最大値
    count: usize,
    /// 残りの数字リスト
    pub remaining_numbers: Vec<u8>,
    /// 抽選履歴
    pub history: Vec<u8>,
    /// 乱数生成器
    rng: Box<dyn IRng>,
}

impl fmt::Debug for BingoGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BingoGame")
            .field("remaining_numbers", &self.remaining_numbers)
            .field("history", &self.history)
            .finish()
    }
}

impl BingoGame {
    /// 新しいビンゴゲームを作成する
    ///
    /// # Arguments
    /// * `count` - 数字の最大値 (例: 75)
    /// * `rng` - 乱数生成器
    pub fn new(count: usize, rng: Box<dyn IRng>) -> Self {
        let mut game = Self {
            count,
            remaining_numbers: (1..=count as u8).collect(),
            history: Vec::new(),
            rng,
        };
        game.shuffle();
        game
    }

    /// 数字をシャッフルする
    fn shuffle(&mut self) {
        self.rng.shuffle(&mut self.remaining_numbers);
    }

    /// 次の数字を抽選する
    ///
    /// # Returns
    /// * `Option<u8>` - 抽選された数字。全て出尽くした場合はNone
    pub fn get_next_number(&mut self) -> Option<u8> {
        if let Some(num) = self.remaining_numbers.pop() {
            self.history.push(num);
            Some(num)
        } else {
            None
        }
    }

    /// ゲームをリセットする
    ///
    /// 数字を全て戻し、再度シャッフルする
    pub fn reset(&mut self) {
        self.remaining_numbers = (1..=self.count as u8).collect();
        self.history.clear();
        self.rng.reset();
        self.shuffle();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::XorShift;
    use std::collections::HashSet;

    #[test]
    fn test_new_game_initialization() {
        let rng = Box::new(XorShift::new(123));
        let game = BingoGame::new(75, rng);
        assert_eq!(game.remaining_numbers.len(), 75);
        assert_eq!(game.history.len(), 0);

        // 1から75までの数字が全て含まれているか確認
        let set: HashSet<u8> = game.remaining_numbers.iter().cloned().collect();
        assert_eq!(set.len(), 75);
        assert!(set.contains(&1));
        assert!(set.contains(&75));
    }

    #[test]
    fn test_draw_number() {
        let rng = Box::new(XorShift::new(123));
        let mut game = BingoGame::new(75, rng);
        let initial_len = game.remaining_numbers.len();

        // 1回引く
        let num = game.get_next_number();
        assert!(num.is_some());
        assert_eq!(game.remaining_numbers.len(), initial_len - 1);
        assert_eq!(game.history.len(), 1);
        assert_eq!(game.history[0], num.unwrap());

        // 引いた数字が履歴に含まれているか
        assert!(game.history.contains(&num.unwrap()));
        // 引いた数字が残りの数字に含まれていないか
        assert!(!game.remaining_numbers.contains(&num.unwrap()));
    }

    #[test]
    fn test_draw_all_numbers() {
        let rng = Box::new(XorShift::new(123));
        let mut game = BingoGame::new(75, rng);

        // 75回引く
        for _ in 0..75 {
            assert!(game.get_next_number().is_some());
        }

        assert_eq!(game.remaining_numbers.len(), 0);
        assert_eq!(game.history.len(), 75);

        // 76回目はNoneになるはず
        assert!(game.get_next_number().is_none());
    }

    #[test]
    fn test_reset() {
        let rng = Box::new(XorShift::new(123));
        let mut game = BingoGame::new(75, rng);
        game.get_next_number();
        game.get_next_number();

        assert_ne!(game.remaining_numbers.len(), 75);
        assert_ne!(game.history.len(), 0);

        game.reset();

        assert_eq!(game.remaining_numbers.len(), 75);
        assert_eq!(game.history.len(), 0);
    }
}
