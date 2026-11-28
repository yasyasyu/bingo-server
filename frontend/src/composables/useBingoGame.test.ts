import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { useBingoGame } from './useBingoGame'
import { bingoApi } from '../services/bingoApi'
import { ApiError } from '../services/http'
import { useNotice } from './useNotice'
import { useEffectsConfig } from './useEffectsConfig'

// モックの定義
vi.mock('../services/bingoApi', () => ({
    bingoApi: {
        getState: vi.fn(),
        draw: vi.fn(),
        reset: vi.fn(),
    },
}))

vi.mock('./useAudio', () => ({
    useAudio: () => ({
        playBeep: vi.fn(),
        playWin: vi.fn(),
        resumeAudioContext: vi.fn(),
    }),
}))

// window.confirm のモック
window.confirm = vi.fn(() => true)

describe('useBingoGame', () => {
    beforeEach(() => {
        vi.clearAllMocks()
    })

    afterEach(() => {
        vi.useRealTimers()
        vi.unstubAllGlobals()
        vi.restoreAllMocks()
    })

    it('初期状態が正しいこと', () => {
        const { currentNumber, displayText, history, isSpinning } = useBingoGame()

        expect(currentNumber.value).toBeNull()
        expect(displayText.value).toBe('Merry Christmas!')
        expect(history.value).toEqual([])
        expect(isSpinning.value).toBe(false)
    })

    it('spinを実行するとAPIから数字を取得して状態が更新されること', async () => {
        // タイマーをモックして時間を進められるようにする
        vi.useFakeTimers()
        // requestAnimationFrame はフェイクタイマーで進められるように、spin() の前に差し替える
        vi.stubGlobal('requestAnimationFrame', (cb: FrameRequestCallback) => {
            return setTimeout(() => cb(Date.now()), 16)
        })

        const mockData = {
            number: 42,
            history: [1, 2, 42],
            seed: '123456789',
        }
        vi.mocked(bingoApi.draw).mockResolvedValue(mockData)

        const { spin, isSpinning, currentNumber, history, displayText } = useBingoGame()

        // スピン開始
        spin()

        expect(isSpinning.value).toBe(true)

        // 演出 (5秒) + 停止前の待ち時間を進める
        await vi.advanceTimersByTimeAsync(6000)

        expect(bingoApi.draw).toHaveBeenCalledTimes(1)
        expect(isSpinning.value).toBe(false)
        expect(currentNumber.value).toBe(42)
        expect(displayText.value).toBe(42)
        expect(history.value).toEqual([1, 2, 42])
    })

    it('演出の長さは設定 (bingoSpinMs) に従うこと', async () => {
        vi.useFakeTimers()
        vi.stubGlobal('requestAnimationFrame', (cb: FrameRequestCallback) => {
            return setTimeout(() => cb(Date.now()), 16)
        })
        vi.mocked(bingoApi.draw).mockResolvedValue({ number: 5, history: [5], seed: '1' })
        const { bingoSpinMs } = useEffectsConfig()
        bingoSpinMs.value = 1000

        const { spin, isSpinning } = useBingoGame()
        spin()
        await vi.advanceTimersByTimeAsync(800)
        expect(isSpinning.value).toBe(true)
        await vi.advanceTimersByTimeAsync(800)
        expect(isSpinning.value).toBe(false)
        bingoSpinMs.value = 3000
    })

    it('spinを連続で呼んでも抽選は1回だけ行われること', async () => {
        vi.useFakeTimers()
        vi.stubGlobal('requestAnimationFrame', (cb: FrameRequestCallback) => {
            return setTimeout(() => cb(Date.now()), 16)
        })
        vi.mocked(bingoApi.draw).mockResolvedValue({
            number: 7,
            history: [7],
            seed: '1',
        })

        const { spin, isSpinning } = useBingoGame()
        spin()
        spin()

        await vi.advanceTimersByTimeAsync(6000)

        expect(bingoApi.draw).toHaveBeenCalledTimes(1)
        expect(isSpinning.value).toBe(false)
    })

    it('抽選APIが失敗したらロックを解除してエラーを知らせること', async () => {
        vi.mocked(bingoApi.draw).mockRejectedValue(new ApiError(0, 'サーバーに接続できません'))
        vi.spyOn(console, 'error').mockImplementation(() => {})

        const { spin, isSpinning } = useBingoGame()
        await spin()

        expect(isSpinning.value).toBe(false)
        // alert で画面を止めず、通知で知らせる
        const { notices } = useNotice()
        expect(notices.value.map(n => n.text)).toContain(
            'サーバーに接続できません。backend.exe が起動しているか確認してください')
    })

    it('restoreStateでサーバーの履歴と最後の番号を表示すること', async () => {
        vi.mocked(bingoApi.getState).mockResolvedValue({ history: [3, 9, 27], seed: '5' })
        const { restoreState, history, currentNumber, displayText, seed } = useBingoGame()
        await restoreState()
        expect(history.value).toEqual([3, 9, 27])
        expect(currentNumber.value).toBe(27)
        expect(displayText.value).toBe(27)
        expect(seed.value).toBe('5')
    })

    it('restoreStateで履歴が空なら初期表示にすること', async () => {
        vi.mocked(bingoApi.getState).mockResolvedValue({ history: [], seed: '5' })
        const { restoreState, currentNumber, displayText } = useBingoGame()
        await restoreState()
        expect(currentNumber.value).toBeNull()
        expect(displayText.value).toBe('Merry Christmas!')
    })

    it('resetGameを実行すると状態が初期化されること', async () => {
        vi.mocked(bingoApi.reset).mockResolvedValue({ history: [], seed: '1' })
        const { resetGame, currentNumber, displayText, history } = useBingoGame()

        // 状態を汚す
        currentNumber.value = 99
        displayText.value = 99
        history.value = [1, 2, 3]

        await resetGame()

        expect(bingoApi.reset).toHaveBeenCalled()
        expect(currentNumber.value).toBeNull()
        expect(displayText.value).toBe('Merry Christmas!')
        expect(history.value).toEqual([])
    })
})
