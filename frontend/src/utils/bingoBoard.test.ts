import { describe, it, expect } from 'vitest'
import { boardLayout } from './bingoBoard'

describe('boardLayout', () => {
    // BingoHistory と同じ広さ
    const W = 1200
    const H = 330
    const MAX = 84

    it('75 個は 15 列 × 5 行', () => {
        expect(boardLayout(75, W, H, MAX)).toEqual({ columns: 15, rows: 5, cell: 66 })
    })

    it('15 個以下は1行に並べる', () => {
        expect(boardLayout(10, W, H, MAX)).toEqual({ columns: 10, rows: 1, cell: 84 })
        expect(boardLayout(1, W, H, MAX)).toEqual({ columns: 1, rows: 1, cell: 84 })
    })

    it.each([16, 30, 75, 90, 100, 255])('%i 個でも広さに収まる', (n) => {
        const { columns, rows, cell } = boardLayout(n, W, H, MAX)
        expect(columns * rows).toBeGreaterThanOrEqual(n)
        expect(columns % 5).toBe(0)
        expect(columns * cell).toBeLessThanOrEqual(W)
        expect(rows * cell).toBeLessThanOrEqual(H)
        expect(cell).toBeGreaterThan(0)
    })
})
