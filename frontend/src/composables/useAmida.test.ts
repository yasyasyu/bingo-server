import { describe, it, expect, vi } from 'vitest'
import { ApiError } from '../services/http'

vi.mock('../services/amidaApi', () => ({
    amidaApi: {
        fetchSettings: vi.fn(),
        updateSettings: vi.fn(),
        fetchResults: vi.fn(),
    },
}))

import { useAmida } from './useAmida'
import { amidaApi } from '../services/amidaApi'

// useAmida はモジュール全体で状態を共有するので、テストの順番に意味がある
describe('useAmida', () => {
    it('読み込む前は景品数 0 で、仮の 8 を使わない', () => {
        const { prizeCount, items } = useAmida()
        expect(prizeCount.value).toBe(0)
        expect(items.value).toEqual([])
    })

    it('通信に失敗したら景品数は 0 のままで、エラーを持つ', async () => {
        vi.mocked(amidaApi.fetchSettings).mockRejectedValueOnce(new ApiError(0, 'サーバーに接続できません'))
        const { prizeCount, error, isLoading, fetchAmida } = useAmida()
        await fetchAmida()
        expect(prizeCount.value).toBe(0)
        expect(error.value).toBe('サーバーに接続できません。backend.exe が起動しているか確認してください')
        expect(isLoading.value).toBe(false)
    })

    it('サーバーの景品数をそのまま使う', async () => {
        vi.mocked(amidaApi.fetchSettings).mockResolvedValueOnce({
            guests: new Array(11).fill(''),
            prize_count: 11,
            seed: '1',
        })
        const { prizeCount, items, error, isConfigured, fetchAmida } = useAmida()
        await fetchAmida()
        expect(prizeCount.value).toBe(11)
        expect(items.value).toHaveLength(11)
        expect(error.value).toBeNull()
        expect(isConfigured.value).toBe(false)
    })

    it('結果の取得で 409 になったらサーバーのメッセージを error に入れる', async () => {
        vi.mocked(amidaApi.fetchResults).mockRejectedValueOnce(new ApiError(409, '未入力の参加者があります: C'))
        const { error, fetchResults } = useAmida()
        await expect(fetchResults()).resolves.toBeNull()
        expect(error.value).toBe('未入力の参加者があります: C')
    })
})
