/// 乱数生成器のインターフェース
///
/// 乱数の生成、シャッフル、状態のリセットなどの機能を提供します。
/// スレッドセーフ（Send + Sync）である必要があります。
pub trait IRng: Send + Sync {
    /// 次の32ビット乱数を生成します
    fn next(&mut self) -> u32;
    /// バイト列をシャッフルします
    fn shuffle(&mut self, slice: &mut [u8]) {
        // Fisher-Yates shuffle
        let len = slice.len();
        if len < 2 {
            return;
        }

        for i in (1..len).rev() {
            // 0..=i の範囲のランダムなインデックスを取得
            let j = (self.next() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }

    /// 乱数生成器の状態を初期化します
    fn reset(&mut self);
}

/// 初期化の方法 (リセットするときに同じ方法で初期化し直すために覚えておく)
#[derive(Clone, Debug, PartialEq, Eq)]
enum Init {
    /// 32 ビットの数1つで初期化する (mt19937ar.c の init_genrand)
    Seed(u32),
    /// 任意の長さの配列で初期化する (mt19937ar.c の init_by_array)
    Key(Vec<u32>),
}

/// Mersenne Twister (MT19937) 擬似乱数生成器
///
/// 周期が 2^19937-1 と非常に長く、統計的品質の高い乱数生成器です。
/// 内部状態が 19937 ビットあるので、`from_key` で 256 ビットなどの大きなシードを
/// そのまま使えます (シードのバリエーションが 32 ビットに縮まない)。
#[derive(Clone)]
pub struct MersenneTwister {
    init: Init,
    mt: [u32; 624],
    index: usize,
}

impl MersenneTwister {
    const N: usize = 624;
    const M: usize = 397;
    const MATRIX_A: u32 = 0x9908b0df;
    const UPPER_MASK: u32 = 0x80000000;
    const LOWER_MASK: u32 = 0x7fffffff;

    /// 32 ビットの数1つで初期化する (mt19937ar.c の `init_genrand`)
    pub fn new(seed: u32) -> Self {
        let mut rng = Self {
            init: Init::Seed(seed),
            mt: [0; 624],
            index: Self::N,
        };
        rng.reset();
        rng
    }

    /// 任意の長さの配列で初期化する (mt19937ar.c の `init_by_array`)
    ///
    /// 256 ビットのシードなら、32 ビットずつに分けた 8 個の配列を渡します。
    pub fn from_key(key: &[u32]) -> Self {
        let mut rng = Self {
            init: Init::Key(key.to_vec()),
            mt: [0; 624],
            index: Self::N,
        };
        rng.reset();
        rng
    }

    fn init_genrand(&mut self, seed: u32) {
        self.mt[0] = seed;
        for i in 1..Self::N {
            self.mt[i] = 1812433253u32
                .wrapping_mul(self.mt[i - 1] ^ (self.mt[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        self.index = Self::N;
    }

    fn init_by_array(&mut self, key: &[u32]) {
        self.init_genrand(19650218);
        let n = Self::N;
        let mut i = 1;
        let mut j = 0;
        // 空の配列は、0 が1つだけの配列として扱う (元の C 実装は長さ 0 を想定していない)
        let key: &[u32] = if key.is_empty() { &[0] } else { key };

        for _ in 0..n.max(key.len()) {
            self.mt[i] = (self.mt[i]
                ^ (self.mt[i - 1] ^ (self.mt[i - 1] >> 30)).wrapping_mul(1664525))
            .wrapping_add(key[j])
            .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= n {
                self.mt[0] = self.mt[n - 1];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
        }
        for _ in 0..n - 1 {
            self.mt[i] = (self.mt[i]
                ^ (self.mt[i - 1] ^ (self.mt[i - 1] >> 30)).wrapping_mul(1566083941))
            .wrapping_sub(i as u32);
            i += 1;
            if i >= n {
                self.mt[0] = self.mt[n - 1];
                i = 1;
            }
        }
        // 最上位ビットを 1 にして、状態がすべて 0 にならないようにする
        self.mt[0] = 0x80000000;
        self.index = n;
    }

    fn twist(&mut self) {
        for i in 0..Self::N {
            let x =
                (self.mt[i] & Self::UPPER_MASK) | (self.mt[(i + 1) % Self::N] & Self::LOWER_MASK);
            let mut x_a = x >> 1;
            if x & 1 != 0 {
                x_a ^= Self::MATRIX_A;
            }
            self.mt[i] = self.mt[(i + Self::M) % Self::N] ^ x_a;
        }
        self.index = 0;
    }
}

impl IRng for MersenneTwister {
    fn next(&mut self) -> u32 {
        if self.index >= Self::N {
            self.twist();
        }

        let mut y = self.mt[self.index];
        self.index += 1;

        // Tempering
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c5680;
        y ^= (y << 15) & 0xefc60000;
        y ^= y >> 18;

        y
    }

    fn reset(&mut self) {
        match self.init.clone() {
            Init::Seed(seed) => self.init_genrand(seed),
            Init::Key(key) => self.init_by_array(&key),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mersenne_twister_correctness() {
        // Test with default seed 5489
        // Expected values from standard MT19937 implementation (mt19937ar.c)
        let mut rng = MersenneTwister::new(5489);

        assert_eq!(rng.next(), 3499211612);
        assert_eq!(rng.next(), 581869302);
        assert_eq!(rng.next(), 3890346734);
        assert_eq!(rng.next(), 3586334585);
        assert_eq!(rng.next(), 545404204);
    }

    #[test]
    fn test_init_by_array_matches_reference() {
        // mt19937ar.c の main() と同じ初期化 (init_by_array({0x123, 0x234, 0x345, 0x456}))
        // 期待値は公式の出力 mt19937ar.out の先頭
        let mut rng = MersenneTwister::from_key(&[0x123, 0x234, 0x345, 0x456]);
        let expected = [
            1067595299, 955945823, 477289528, 4107218783, 4228976476, 3344332714, 3355579695,
            227628506, 810200273, 2591290167,
        ];
        for e in expected {
            assert_eq!(rng.next(), e);
        }
    }

    #[test]
    fn test_reset_returns_to_first_value() {
        for mut rng in [
            MersenneTwister::new(42),
            MersenneTwister::from_key(&[1, 2, 3, 4, 5, 6, 7, 8]),
        ] {
            let first: Vec<u32> = (0..700).map(|_| rng.next()).collect();
            rng.reset();
            let again: Vec<u32> = (0..700).map(|_| rng.next()).collect();
            assert_eq!(first, again);
        }
    }

    #[test]
    fn test_different_keys_give_different_values() {
        let mut a = MersenneTwister::from_key(&[1, 2, 3, 4, 5, 6, 7, 8]);
        let mut b = MersenneTwister::from_key(&[1, 2, 3, 4, 5, 6, 7, 9]);
        let va: Vec<u32> = (0..10).map(|_| a.next()).collect();
        let vb: Vec<u32> = (0..10).map(|_| b.next()).collect();
        assert_ne!(va, vb);
    }

    #[test]
    fn test_seed_zero_is_valid() {
        // XorShift と違い、0 でも乱数が出る
        let mut rng = MersenneTwister::new(0);
        assert_ne!(rng.next(), rng.next());
    }
}
