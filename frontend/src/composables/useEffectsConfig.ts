import { ref } from 'vue'
import { configApi } from '../services/configApi'

/**
 * 演出の速さ
 *
 * 値を決めるのはバックエンドの config.toml の [effects] だけ。
 * ここの初期値は、サーバーから読み込めなかったとき (古いバックエンドなど) に使う予備の値で、
 * config.example.toml のデフォルト値と同じにしてある。
 */
const bingoSpinMs = ref(3000)
const amidaStepMs = ref(60)

let loading: Promise<void> | null = null

/** サーバーから演出の速さを読み込む (何度呼んでも通信は1回だけ) */
export function loadEffectsConfig(): Promise<void> {
    loading ??= configApi.fetchConfig()
        .then(({ effects }) => {
            bingoSpinMs.value = effects.bingo_spin_ms
            amidaStepMs.value = effects.amida_step_ms
        })
        .catch((e) => {
            console.error('Failed to load effects config (using defaults):', e)
            // 次に呼ばれたときにもう一度試す
            loading = null
        })
    return loading
}

export function useEffectsConfig() {
    return { bingoSpinMs, amidaStepMs, loadEffectsConfig }
}
