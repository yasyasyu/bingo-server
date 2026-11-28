import { ref } from 'vue'
import { amidaApi } from '../services/amidaApi'
import { describeError, useNotice } from './useNotice'

// Global State
// 景品数はバックエンドの設定 (config.toml) だけで決める。読み込むまでは 0 (入力欄を出さない)
const items = ref<string[]>([])
const prizeCount = ref(0)
const isConfigured = ref(false)
const isLoading = ref(false)
const error = ref<string | null>(null)
const seed = ref<number | null>(null)

export function useAmida() {
    const { notifyError } = useNotice()
    const fetchAmida = async () => {
        isLoading.value = true
        error.value = null
        try {
            const data = await amidaApi.fetchSettings()
            prizeCount.value = data.prize_count

            let fetchedItems = data.guests
            // Resize to match prizeCount
            if (fetchedItems.length < prizeCount.value) {
                fetchedItems = [...fetchedItems, ...new Array(prizeCount.value - fetchedItems.length).fill('')]
            } else if (fetchedItems.length > prizeCount.value) {
                fetchedItems = fetchedItems.slice(0, prizeCount.value)
            }

            // Check if items are actually set (not all empty)
            const hasContent = fetchedItems.some(item => item.trim() !== '')
            if (hasContent) {
                items.value = fetchedItems
                isConfigured.value = true
            } else {
                items.value = new Array(prizeCount.value).fill('')
                isConfigured.value = false
            }
            seed.value = data.seed
        } catch (e) {
            error.value = describeError(e)
        } finally {
            isLoading.value = false
        }
    }

    const setupAmida = async (newItems: string[]) => {
        isLoading.value = true
        error.value = null
        try {
            const data = await amidaApi.updateSettings(newItems)
            items.value = data.guests
            prizeCount.value = data.prize_count
            isConfigured.value = true
        } catch (e) {
            error.value = describeError(e)
            // 名前の保存に失敗したことは、その場で知らせる
            notifyError(e)
        } finally {
            isLoading.value = false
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
        setupAmida,
        fetchResults
    }
}
