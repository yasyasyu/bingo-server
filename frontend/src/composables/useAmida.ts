import { onMounted, onUnmounted, ref } from 'vue'
import { amidaApi, type AmidaResponse } from '../services/amidaApi'
import { describeError, useNotice } from './useNotice'

/** ほかの端末 (スマホなど) で入力された名前を取り込む間隔 (ミリ秒) */
export const AMIDA_REFRESH_INTERVAL_MS = 3000

// Global State
// 景品数はバックエンドの設定 (config.toml) だけで決める。読み込むまでは 0 (入力欄を出さない)
const items = ref<string[]>([])
const prizeCount = ref(0)
const isConfigured = ref(false)
const isLoading = ref(false)
const error = ref<string | null>(null)
const seed = ref<string | null>(null)

// この端末から名前を更新した回数。自動更新の応答が、更新より前の古い内容で
// 上書きしてしまわないように使う
let localUpdateCount = 0

/** サーバーから受け取った設定を画面の状態に反映する */
function applySettings(data: AmidaResponse) {
    prizeCount.value = data.prize_count

    let fetchedItems = data.guests
    // Resize to match prizeCount
    if (fetchedItems.length < prizeCount.value) {
        fetchedItems = [...fetchedItems, ...new Array(prizeCount.value - fetchedItems.length).fill('')]
    } else if (fetchedItems.length > prizeCount.value) {
        fetchedItems = fetchedItems.slice(0, prizeCount.value)
    }

    items.value = fetchedItems
    // 1人でも入力されていれば「設定済み」とする
    isConfigured.value = fetchedItems.some(item => item.trim() !== '')
    seed.value = data.seed
}

export function useAmida() {
    const { notifyError } = useNotice()

    const fetchAmida = async () => {
        isLoading.value = true
        error.value = null
        try {
            applySettings(await amidaApi.fetchSettings())
        } catch (e) {
            error.value = describeError(e)
        } finally {
            isLoading.value = false
        }
    }

    /**
     * 画面を止めずにサーバーの最新の名前を取り込む (自動更新用)
     *
     * 失敗しても通知は出さない (接続状態はナビゲーションバーの「● 未接続」で分かる)。
     */
    const refreshAmida = async () => {
        const before = localUpdateCount
        try {
            const data = await amidaApi.fetchSettings()
            // 取得中にこの端末で更新していたら、古い内容なので捨てる
            if (before !== localUpdateCount) return
            applySettings(data)
            error.value = null
        } catch {
            // 何もしない
        }
    }

    /** 参加者全員分の名前をまとめて保存する */
    const setupAmida = async (newItems: string[]) => {
        localUpdateCount++
        isLoading.value = true
        error.value = null
        try {
            applySettings(await amidaApi.updateSettings(newItems))
        } catch (e) {
            error.value = describeError(e)
            // 名前の保存に失敗したことは、その場で知らせる
            notifyError(e)
        } finally {
            isLoading.value = false
        }
    }

    /**
     * 参加者1人分の名前を保存する
     *
     * ほかの参加者の名前には触らないので、PC とスマホから同時に入力しても上書きし合わない。
     * @returns 保存できたら true
     */
    const updateGuest = async (index: number, name: string): Promise<boolean> => {
        localUpdateCount++
        try {
            applySettings(await amidaApi.updateGuest(index, name))
            return true
        } catch (e) {
            error.value = describeError(e)
            notifyError(e)
            return false
        }
    }

    const fetchResults = async () => {
        isLoading.value = true
        error.value = null
        try {
            const data = await amidaApi.fetchResults()
            return data.pairs
        } catch (e) {
            error.value = describeError(e)
            return null
        } finally {
            isLoading.value = false
        }
    }

    return {
        items,
        prizeCount,
        isConfigured,
        isLoading,
        error,
        seed,
        fetchAmida,
        refreshAmida,
        setupAmida,
        updateGuest,
        fetchResults
    }
}

/**
 * 画面を表示している間、ほかの端末で入力された名前を定期的に取り込む
 *
 * @param enabled - false を返す間は取り込まない (結果画面など)
 */
export function useAmidaAutoRefresh(enabled: () => boolean = () => true) {
    const { refreshAmida } = useAmida()
    let timer: ReturnType<typeof setInterval> | null = null

    onMounted(() => {
        timer = setInterval(() => {
            if (enabled()) refreshAmida()
        }, AMIDA_REFRESH_INTERVAL_MS)
    })

    onUnmounted(() => {
        if (timer) clearInterval(timer)
    })
}
