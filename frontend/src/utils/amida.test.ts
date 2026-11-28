import { describe, it, expect } from 'vitest'
import { fitNameFontSize } from './amida'

describe('fitNameFontSize', () => {
    it('短い名前はこれまでどおり 40px', () => {
        expect(fitNameFontSize('渡邊 泰隆', 110)).toBe(40)
        expect(fitNameFontSize('???', 110)).toBe(40)
    })

    it('空白で区切った一番長い部分が欄に収まる大きさにする', () => {
        // 「虎太郎」(全角3文字) を 110px に収める → 36px
        expect(fitNameFontSize('福永 虎太郎', 110)).toBe(36)
        expect(fitNameFontSize('福永 虎太郎', 110) * 3).toBeLessThanOrEqual(110)
    })

    it('半角は全角より細いとみなす', () => {
        expect(fitNameFontSize('aaaaa', 110)).toBe(36)   // 5 * 0.6 = 3 文字分
    })

    it('空白の無い長い名前は最小サイズまでしか小さくしない', () => {
        expect(fitNameFontSize('寿限無寿限無五劫の擦り切れ', 110)).toBe(16)
    })
})
