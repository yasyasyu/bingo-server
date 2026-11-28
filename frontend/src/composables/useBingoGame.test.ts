import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { useBingoGame } from './useBingoGame'
import { bingoApi } from '../services/bingoApi'

// モックの定義
vi.mock('../services/bingoApi', () => ({
    bingoApi: {
        fetchNextNumber: vi.fn(),
        resetGame: vi.fn(),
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
// window.alert のモック
window.alert = vi.fn()

describe('useBingoGame', () => {
    beforeEach(() => {
        vi.clearAllMocks()
    })

    afterEach(() => {
        vi.useRealTimers()
        vi.unstubAllGlobals()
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
            message: 'Success',
            seed: 123456789,
        }
        vi.mocked(bingoApi.fetchNextNumber).mockResolvedValue(mockData)

        const { spin, isSpinning, currentNumber, history, displayText } = useBingoGame()

        // スピン開始
        spin()

        expect(isSpinning.value).toBe(true)

        // 演出 (5秒) + 停止前の待ち時間を進める
        await vi.advanceTimersByTimeAsync(6000)

        expect(bingoApi.fetchNextNumber).toHaveBeenCalledTimes(1)
        expect(isSpinning.value).toBe(false)
        expect(currentNumber.value).toBe(42)
        expect(displayText.value).toBe(42)
        expect(history.value).toEqual([1, 2, 42])
    })

    it('spinを連続で呼んでも抽選は1回だけ行われること', async () => {
        vi.useFakeTimers()
        vi.stubGlobal('requestAnimationFrame', (cb: FrameRequestCallback) => {
            return setTimeout(() => cb(Date.now()), 16)
        })
        vi.mocked(bingoApi.fetchNextNumber).mockResolvedValue({
            number: 7,
            history: [7],
            message: 'Success',
            seed: 1,
        })

        const { spin, isSpinning } = useBingoGame()
        spin()
        spin()

        await vi.advanceTimersByTimeAsync(6000)

        expect(bingoApi.fetchNextNumber).toHaveBeenCalledTimes(1)
        expect(isSpinning.value).toBe(false)
    })

    it('resetGameを実行すると状態が初期化されること', async () => {
        const { resetGame, currentNumber, displayText, history } = useBingoGame()

        // 状態を汚す
        currentNumber.value = 99
        displayText.value = 99
        history.value = [1, 2, 3]

        await resetGame()

        expect(bingoApi.resetGame).toHaveBeenCalled()
        expect(currentNumber.value).toBeNull()
        expect(displayText.value).toBe('Merry Christmas!')
        expect(history.value).toEqual([])
    })
})
