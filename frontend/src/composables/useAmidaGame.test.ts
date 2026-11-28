import { describe, it, expect } from 'vitest'
import { useAmidaGame, type HorizontalLine } from './useAmidaGame'
import type { AmidaPair } from '../services/amidaApi'

/** 景品番号 (1 始まり) の縦線から横線を辿ってたどり着く位置を返す */
const trace = (lines: HorizontalLine[], start: number, levels: number) => {
    let x = start
    for (let level = 0; level < levels; level++) {
        const h = lines.find(l => l.level === level && (l.leftIndex === x || l.leftIndex === x - 1))
        if (h) x = h.leftIndex === x ? x + 1 : x - 1
    }
    return x
}

const pairsOf = (guests: string[], prizes: number[]): AmidaPair[] =>
    guests.map((guest, i) => ({ guest, prize: prizes[i]! }))

describe('useAmidaGame.calculatePrizes', () => {
    it('各参加者が「自分の景品番号から線を辿った先」に置かれる (横線を手で指定)', () => {
        const game = useAmidaGame()
        game.initGame(4)
        // level0: 0-1 を交換, level1: 1-2 を交換, level2: 2-3 を交換
        game.horizontalLines.value = [
            { level: 0, leftIndex: 0 },
            { level: 1, leftIndex: 1 },
            { level: 2, leftIndex: 2 },
        ]
        // 景品1 → 位置3, 景品2 → 位置0, 景品3 → 位置1, 景品4 → 位置2
        game.calculatePrizes(pairsOf(['A', 'B', 'C', 'D'], [1, 2, 3, 4]))
        expect(game.bottomPrizes.value).toEqual(['B', 'C', 'D', 'A'])
    })

    it('横線がなければ景品番号の真下に置かれる', () => {
        const game = useAmidaGame()
        game.initGame(3)
        game.horizontalLines.value = []
        game.calculatePrizes(pairsOf(['A', 'B', 'C'], [3, 1, 2]))
        expect(game.bottomPrizes.value).toEqual(['B', 'C', 'A'])
    })

    it('ランダムな横線でも、毎回すべての参加者が重複なく置かれる', () => {
        const guests = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K']
        const prizes = [5, 2, 9, 1, 11, 3, 7, 4, 10, 6, 8]
        for (let n = 0; n < 100; n++) {
            const game = useAmidaGame()
            game.initGame(guests.length)
            game.generateAmida()
            game.calculatePrizes(pairsOf(guests, prizes))

            const bottom = game.bottomPrizes.value
            expect([...bottom].sort()).toEqual([...guests].sort())
            // 各参加者は自分の景品番号の線を辿った先にいる
            guests.forEach((g, i) => {
                const end = trace(game.horizontalLines.value, prizes[i]! - 1, game.levelCount.value)
                expect(bottom[end]).toBe(g)
            })
        }
    })
})

describe('useAmidaGame.generateAmida', () => {
    it('同じ段に隣り合う横線がなく、leftIndex が範囲内に収まる', () => {
        for (let n = 0; n < 100; n++) {
            const game = useAmidaGame()
            const count = 8
            game.initGame(count)
            game.generateAmida()
            const lines = game.horizontalLines.value
            for (const l of lines) {
                expect(l.leftIndex).toBeGreaterThanOrEqual(0)
                expect(l.leftIndex).toBeLessThanOrEqual(count - 2)
                const sameLevel = lines.filter(o => o.level === l.level && o !== l)
                expect(sameLevel.some(o => Math.abs(o.leftIndex - l.leftIndex) <= 1)).toBe(false)
            }
        }
    })
})

describe('useAmidaGame の段数と小さい景品数', () => {
    it('横線の段数は景品数 8 以下で 16、それより多いと 2 倍', () => {
        const game = useAmidaGame()
        game.initGame(8)
        expect(game.levelCount.value).toBe(16)
        game.initGame(11)
        expect(game.levelCount.value).toBe(22)
    })

    it('縦線が1本以下なら横線を引かない', () => {
        const game = useAmidaGame()
        game.initGame(1)
        game.generateAmida()
        expect(game.horizontalLines.value).toEqual([])
    })
})
