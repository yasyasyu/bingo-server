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
    /// 参加者の添字が範囲外
    GuestIndexOutOfRange { index: usize, count: usize },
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
            DomainError::GuestIndexOutOfRange { index, count } => write!(
                f,
                "参加者の番号が範囲外です (番号: {index}, 景品数: {count})"
            ),
        }
    }
}

impl std::error::Error for DomainError {}

/// `values` がちょうど `1..=n` の並べ替えになっているか
fn is_permutation_of_1_to_n(values: &[u8], n: usize) -> bool {
    if values.len() != n {
        return false;
    }
    let mut seen = vec![false; n + 1];
    for &v in values {
        let v = v as usize;
        if v == 0 || v > n || seen[v] {
            return false;
        }
        seen[v] = true;
    }
    true
}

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

    /// 保存しておいた状態からゲームを作り直す
    ///
    /// 内容が矛盾している場合 (景品番号が `1..=count` の並べ替えでない、
    /// 参加者の件数が違うなど) は `None` を返します。
    /// 乱数はシャッフル済みの景品番号を復元するので使いませんが、同じシードのものを渡してください。
    pub fn from_state(
        count: usize,
        guests: Vec<String>,
        prizes: Vec<u8>,
        rng: Box<dyn IRng>,
    ) -> Option<Self> {
        if guests.len() != count || !is_permutation_of_1_to_n(&prizes, count) {
            return None;
        }
        Some(Self {
            count,
            guests,
            prizes,
            rng,
        })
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

    /// 参加者1人分の名前を更新する
    ///
    /// 複数の端末 (PC とスマホなど) から同時に入力しても、
    /// ほかの参加者の名前を上書きしないようにするために使います。
    ///
    /// # Errors
    /// * 添字が範囲外の場合は `DomainError::GuestIndexOutOfRange`
    pub fn set_guest(&mut self, index: usize, name: String) -> Result<(), DomainError> {
        match self.guests.get_mut(index) {
            Some(slot) => {
                *slot = name;
                Ok(())
            }
            None => Err(DomainError::GuestIndexOutOfRange {
                index,
                count: self.count,
            }),
        }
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

    /// 数字の最大値
    pub fn max(&self) -> usize {
        self.count
    }

    /// 保存しておいた状態からゲームを作り直す
    ///
    /// `remaining` と `history` を合わせてちょうど `1..=count` にならない場合は `None` を返します。
    /// `remaining` は保存された順番のまま使います (次に引かれるのは末尾の数字)。
    /// 乱数はリセットするときに最初のシードへ戻すだけなので、同じシードで作り直したものを渡します。
    pub fn from_state(
        count: usize,
        remaining: Vec<u8>,
        history: Vec<u8>,
        rng: Box<dyn IRng>,
    ) -> Option<Self> {
        let all: Vec<u8> = remaining.iter().chain(&history).copied().collect();
        if !is_permutation_of_1_to_n(&all, count) {
            return None;
        }
        Some(Self {
            count,
            remaining_numbers: remaining,
            history,
            rng,
        })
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
    use crate::rng::MersenneTwister;
    use std::collections::HashSet;

    #[test]
    fn test_new_game_initialization() {
        let rng = Box::new(MersenneTwister::new(123));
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
        let rng = Box::new(MersenneTwister::new(123));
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
        let rng = Box::new(MersenneTwister::new(123));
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
        let rng = Box::new(MersenneTwister::new(123));
        let mut game = BingoGame::new(75, rng);
        game.get_next_number();
        game.get_next_number();

        assert_ne!(game.remaining_numbers.len(), 75);
        assert_ne!(game.history.len(), 0);

        game.reset();

        assert_eq!(game.remaining_numbers.len(), 75);
        assert_eq!(game.history.len(), 0);
    }

    #[test]
    fn test_reset_returns_to_first_order() {
        // 今の仕様: リセットすると同じシードで最初の並びに戻る
        let mut game = BingoGame::new(75, Box::new(MersenneTwister::new(123)));
        let first: Vec<u8> = (0..10).filter_map(|_| game.get_next_number()).collect();
        game.reset();
        let again: Vec<u8> = (0..10).filter_map(|_| game.get_next_number()).collect();
        assert_eq!(first, again);
    }

    #[test]
    fn test_same_seed_same_order() {
        let mut a = BingoGame::new(75, Box::new(MersenneTwister::new(7)));
        let mut b = BingoGame::new(75, Box::new(MersenneTwister::new(7)));
        for _ in 0..75 {
            assert_eq!(a.get_next_number(), b.get_next_number());
        }
    }

    #[test]
    fn test_bingo_from_state() {
        let mut game = BingoGame::new(75, Box::new(MersenneTwister::new(5)));
        game.get_next_number();
        game.get_next_number();
        let mut restored = BingoGame::from_state(
            75,
            game.remaining_numbers.clone(),
            game.history.clone(),
            Box::new(MersenneTwister::new(5)),
        )
        .unwrap();
        assert_eq!(restored.history, game.history);
        // 続きから同じ順番で引ける
        assert_eq!(restored.get_next_number(), game.get_next_number());
        // リセットも元のゲームと同じ並びに戻る
        restored.reset();
        game.reset();
        assert_eq!(restored.remaining_numbers, game.remaining_numbers);
    }

    #[test]
    fn test_bingo_from_state_rejects_inconsistent() {
        let rng = || Box::new(MersenneTwister::new(1)) as Box<dyn IRng>;
        // 数字が足りない
        assert!(BingoGame::from_state(3, vec![1, 2], vec![], rng()).is_none());
        // 重複
        assert!(BingoGame::from_state(3, vec![1, 2], vec![2], rng()).is_none());
        // 範囲外
        assert!(BingoGame::from_state(3, vec![1, 2], vec![4], rng()).is_none());
        assert!(BingoGame::from_state(3, vec![1, 3], vec![2], rng()).is_some());
    }

    fn amida(count: usize, seed: u32) -> AmidaGame {
        AmidaGame::new(count, Box::new(MersenneTwister::new(seed)))
    }

    #[test]
    fn test_amida_prizes_are_permutation() {
        for count in [2, 8, 11, 26] {
            let game = amida(count, 99);
            let mut prizes = game.prizes.clone();
            prizes.sort();
            assert_eq!(prizes, (1..=count as u8).collect::<Vec<_>>());
        }
    }

    #[test]
    fn test_amida_same_seed_same_result() {
        assert_eq!(amida(11, 3).prizes, amida(11, 3).prizes);
    }

    #[test]
    fn test_amida_update_checks_count() {
        let mut game = amida(3, 1);
        assert_eq!(
            game.update(vec!["a".into()]),
            Err(DomainError::GuestCountMismatch {
                expected: 3,
                actual: 1
            })
        );
        assert!(game.update(vec!["a".into(), "".into(), "c".into()]).is_ok());
    }

    #[test]
    fn test_amida_result_requires_all_guests() {
        let mut game = amida(3, 1);
        game.update(vec!["a".into(), " ".into(), "".into()])
            .unwrap();
        let err = game.get_result().unwrap_err();
        assert_eq!(err, DomainError::IncompleteGuests(vec![1, 2]));
        assert_eq!(err.to_string(), "未入力の参加者があります: B, C");

        game.update(vec!["a".into(), "b".into(), "c".into()])
            .unwrap();
        let pairs = game.get_result().unwrap();
        assert_eq!(pairs.len(), 3);
        for (pair, (guest, &prize)) in pairs.iter().zip(game.guests.iter().zip(&game.prizes)) {
            assert_eq!(&pair.guest, guest);
            assert_eq!(pair.prize, prize as u32);
        }
    }

    #[test]
    fn test_amida_set_guest() {
        let mut game = amida(3, 1);
        game.update(vec!["a".into(), "b".into(), "c".into()])
            .unwrap();
        game.set_guest(1, "B".into()).unwrap();
        assert_eq!(game.guests, vec!["a", "B", "c"]);
        assert_eq!(
            game.set_guest(3, "x".into()),
            Err(DomainError::GuestIndexOutOfRange { index: 3, count: 3 })
        );
    }

    #[test]
    fn test_amida_from_state() {
        let rng = || Box::new(MersenneTwister::new(1)) as Box<dyn IRng>;
        let guests = vec!["a".to_string(), "b".to_string()];
        let g = AmidaGame::from_state(2, guests.clone(), vec![2, 1], rng()).unwrap();
        assert_eq!(g.prizes, vec![2, 1]);
        assert!(AmidaGame::from_state(2, guests.clone(), vec![1, 1], rng()).is_none());
        assert!(AmidaGame::from_state(3, guests, vec![1, 2, 3], rng()).is_none());
    }
}
