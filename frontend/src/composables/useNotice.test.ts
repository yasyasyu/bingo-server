import { describe, it, expect, vi, afterEach } from 'vitest'
import { describeError, useNotice, NOTICE_DURATION_MS } from './useNotice'
import { ApiError } from '../services/http'

describe('describeError', () => {
    it('接続できないときは backend.exe の確認を促す', () => {
        expect(describeError(new ApiError(0, 'x'))).toBe(
            'サーバーに接続できません。backend.exe が起動しているか確認してください')
    })

    it('400 / 409 はサーバーの文言をそのまま使う', () => {
        expect(describeError(new ApiError(409, '未入力の参加者があります: C, F'))).toBe('未入力の参加者があります: C, F')
        expect(describeError(new ApiError(400, '件数が違います'))).toBe('件数が違います')
    })

    it('それ以外はステータス付きのサーバーエラー', () => {
        expect(describeError(new ApiError(500, 'Internal Server Error'))).toBe('サーバーエラーです (500)')
        expect(describeError(new Error('?'))).toBe('エラーが発生しました')
    })
})

describe('useNotice', () => {
    afterEach(() => vi.useRealTimers())

    it('通知は数秒で自動的に消え、同じ文言は重ねて出さない', () => {
        vi.useFakeTimers()
        const { notices, notify } = useNotice()
        notify('テスト')
        notify('テスト')
        expect(notices.value.filter(n => n.text === 'テスト')).toHaveLength(1)
        vi.advanceTimersByTime(NOTICE_DURATION_MS)
        expect(notices.value.filter(n => n.text === 'テスト')).toHaveLength(0)
    })

    it('dismiss で消せる', () => {
        const { notices, notify, dismiss } = useNotice()
        notify('消すテスト', 'info')
        const n = notices.value.find(n => n.text === '消すテスト')!
        expect(n.type).toBe('info')
        dismiss(n.id)
        expect(notices.value.some(n => n.text === '消すテスト')).toBe(false)
    })
})
