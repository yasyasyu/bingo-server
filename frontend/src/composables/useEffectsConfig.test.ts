import { describe, it, expect, vi } from 'vitest'

vi.mock('../services/configApi', () => ({
    configApi: { fetchConfig: vi.fn() },
}))

import { useEffectsConfig, loadEffectsConfig } from './useEffectsConfig'
import { configApi } from '../services/configApi'

// 状態はモジュール全体で共有するので、テストの順番に意味がある
describe('useEffectsConfig', () => {
    it('読み込めなかったときは予備の値 (config.example.toml と同じ) を使い、次回また試す', async () => {
        vi.spyOn(console, 'error').mockImplementation(() => {})
        vi.mocked(configApi.fetchConfig).mockRejectedValueOnce(new Error('network'))
        await loadEffectsConfig()
        const { bingoSpinMs, amidaStepMs } = useEffectsConfig()
        expect(bingoSpinMs.value).toBe(3000)
        expect(amidaStepMs.value).toBe(60)
    })

    it('サーバーの値を使い、通信は1回だけ', async () => {
        vi.mocked(configApi.fetchConfig).mockResolvedValue({ effects: { bingo_spin_ms: 1500, amida_step_ms: 30 } })
        await loadEffectsConfig()
        await loadEffectsConfig()
        const { bingoSpinMs, amidaStepMs } = useEffectsConfig()
        expect(bingoSpinMs.value).toBe(1500)
        expect(amidaStepMs.value).toBe(30)
        // 1回目 (失敗) + 2回目 (成功) の 2 回だけ
        expect(configApi.fetchConfig).toHaveBeenCalledTimes(2)
    })
})
