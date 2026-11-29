import { ref } from 'vue'
import { useAudio } from './useAudio'
import { useNotice } from './useNotice'
import { useEffectsConfig } from './useEffectsConfig'
import { bingoApi, type DrawResponse } from '../services/bingoApi'

// Global State
const currentNumber = ref<number | null>(null)
const displayText = ref<string | number>('Merry Christmas!')
const history = ref<number[]>([])
const isSpinning = ref(false)
const seed = ref<string | null>(null)
const isSoundEnabled = ref(true)
// 数字の最大値 (config.toml の bingo.max_number)。サーバーから受け取るまでは 75
const maxNumber = ref(75)

const INITIAL_TEXT = 'Merry Christmas!'

export function useBingoGame() {
    const { playBeep, playWin, resumeAudioContext } = useAudio()
    const { notifyError } = useNotice()
    const { bingoSpinMs } = useEffectsConfig()

    /**
     * サーバーに残っている状態 (履歴・シード) を画面に反映する
     *
     * ブラウザを再読み込みしたり、サーバーを再起動したりしても、続きから表示できるようにします。
     * 演出中は何もしません。
     */
    const restoreState = async () => {
        if (isSpinning.value) return
        try {
            const data = await bingoApi.getState()
            if (isSpinning.value) return
            seed.value = data.seed
            history.value = data.history
            maxNumber.value = data.max_number ?? Math.max(maxNumber.value, ...data.history)
            const last = data.history[data.history.length - 1] ?? null
            currentNumber.value = last
            displayText.value = last ?? INITIAL_TEXT
        } catch (e) {
            console.error('Failed to restore bingo state:', e)
            notifyError(e)
        }
    }

    const resetGame = async () => {
        if (!confirm('本当にリセットしますか？')) return
        try {
            const data = await bingoApi.reset()
            seed.value = data.seed
            maxNumber.value = data.max_number ?? maxNumber.value
            currentNumber.value = null
            displayText.value = INITIAL_TEXT
            history.value = []
        } catch (e) {
            console.error('Failed to reset game:', e)
            notifyError(e)
        }
    }

    const spin = async () => {
        if (isSpinning.value) return
        // await の前にロックして、連続クリックで二重に抽選されないようにする
        isSpinning.value = true

        let data: DrawResponse
        try {
            await resumeAudioContext()
            // バックエンドから数字取得
            data = await bingoApi.draw()
        } catch (e) {
            // 演出中は isSpinning を true のままにするので、エラーのときだけ戻す
            console.error('Failed to draw next number:', e)
            isSpinning.value = false
            notifyError(e)
            return
        }

        seed.value = data.seed
        const targetNumber = data.number

        if (targetNumber === null) {
            displayText.value = "Finished!"
            isSpinning.value = false
            return
        }

        // ルーレット演出
        // 演出の長さは config.toml の effects.bingo_spin_ms で調整する
        const duration = bingoSpinMs.value
        const startTime = Date.now()

        const animate = () => {
            const elapsed = Date.now() - startTime
            const progress = Math.max(0.1, elapsed) / duration

            if (elapsed < duration) {
                // ランダムな数字を表示（履歴にない数字のみ）
                let randomNum
                do {
                    randomNum = Math.floor(Math.random() * maxNumber.value) + 1
                } while (history.value.includes(randomNum))
                displayText.value = randomNum
                if (isSoundEnabled.value) {
                    playBeep()
                }

                // イージング関数で徐々に減速（二次関数的な減速）
                const easeOut = 1 - Math.pow(1 - progress, 2)
                const speed = 10 + easeOut * 190 // 10ms → 200ms

                setTimeout(() => requestAnimationFrame(animate), speed)
            } else {
                // 停止前に少し待つ
                setTimeout(() => {
                    displayText.value = targetNumber
                    currentNumber.value = targetNumber
                    history.value = data.history
                    isSpinning.value = false
                    if (isSoundEnabled.value) {
                        playWin()
                    }
                }, 150)
            }
        }
        animate()
    }

    return {
        currentNumber,
        displayText,
        history,
        isSpinning,
        seed,
        spin,
        resetGame,
        restoreState,
        isSoundEnabled,
        maxNumber
    }
}
