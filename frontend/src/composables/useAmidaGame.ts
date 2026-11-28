import { computed, ref } from 'vue'
import { amidaLevelCount } from '../utils/amida'
import type { AmidaPair } from '../services/amidaApi'

export interface HorizontalLine {
    level: number
    leftIndex: number
}

export function useAmidaGame() {
    // initGame(count) で必ず設定される
    const prizeCount = ref(0)
    /** 横線の段数 (景品数に応じて増やす) */
    const levelCount = computed(() => amidaLevelCount(prizeCount.value))
    const horizontalLines = ref<HorizontalLine[]>([])
    const bottomPrizes = ref<string[]>([])

    const initGame = (count: number) => {
        prizeCount.value = count
        if (bottomPrizes.value.length !== count) {
            bottomPrizes.value = new Array(count).fill('???')
        }
    }

    /**
     * あみだくじの線をランダムに生成する
     * 
     * 各レベル（高さ）に対して、ランダムな位置に横線を配置します。
     * 隣接する線が重ならないように制御されます。
     */
    const generateAmida = () => {
        const lines: HorizontalLine[] = []
        const count = prizeCount.value
        const gaps = count - 1
        // 縦線が1本以下なら横線は引けない
        if (gaps < 1) {
            horizontalLines.value = lines
            return
        }
        // Generate random horizontal lines
        // Ensure no overlapping lines at same level
        for (let level = 0; level < levelCount.value; level++) {
            // Try to place a few lines at each level
            const usedIndices = new Set<number>()
            // Attempt to place 1-3 lines per level
            const numLines = Math.floor(Math.random() * 3) + 1

            for (let k = 0; k < numLines; k++) {
                // Random position 0 to gaps-1
                const leftIndex = Math.floor(Math.random() * gaps)

                // Check if this index or adjacent ones are already used in this level
                if (!usedIndices.has(leftIndex) && !usedIndices.has(leftIndex - 1) && !usedIndices.has(leftIndex + 1)) {
                    lines.push({ level, leftIndex })
                    usedIndices.add(leftIndex)
                }
            }
        }
        horizontalLines.value = lines
    }

    /**
     * あみだくじの結果（ゴール地点のゲスト）を計算する
     * 
     * サーバーから取得した結果に基づいて、あみだくじのゴール地点（下部）に表示するゲスト名を決定します。
     * あみだくじのパスをシミュレーションし、上部の番号（景品）に対応するゴール地点に
     * 正しいゲスト名が配置されるようにします。
     * 
     * @param pairs - サーバーが決めた「参加者と景品番号」の組の一覧
     */
    const calculatePrizes = (pairs: AmidaPair[]) => {
        // 景品番号 -> 参加者名 のマップを作成
        // 例: 1 -> "Guest A"
        const prizeMap = new Map(pairs.map(p => [p.prize, p.guest]))

        const count = prizeCount.value
        const newBottomPrizes = new Array(count).fill('???')

        // 上部（1〜countの番号）からスタートして、あみだくじを辿ります
        for (let i = 0; i < count; i++) {
            // パスをシミュレーション
            let currentX = i
            for (let level = 0; level < levelCount.value; level++) {
                // 現在のレベル・位置に横線があるかチェック
                const hLine = horizontalLines.value.find(l => l.level === level && (l.leftIndex === currentX || l.leftIndex === currentX - 1))
                if (hLine) {
                    // 横線があれば移動
                    if (hLine.leftIndex === currentX) currentX++
                    else currentX--
                }
            }

            // ゴール地点 (currentX) に、その番号に対応するゲストを配置
            const guest = prizeMap.get(i + 1)
            if (guest !== undefined) {
                newBottomPrizes[currentX] = guest
            }
        }
        bottomPrizes.value = newBottomPrizes
    }

    return {
        levelCount,
        horizontalLines,
        bottomPrizes,
        prizeCount,
        initGame,
        generateAmida,
        calculatePrizes
    }
}
