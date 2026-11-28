import { onMounted, onUnmounted, ref } from 'vue'
import { API_BASE } from '../services/http'

/** 接続確認の間隔 (ミリ秒) */
export const HEALTH_CHECK_INTERVAL_MS = 10_000

/**
 * サーバーとの接続状態を定期的に確認する
 *
 * `GET /api/health` を一定間隔で呼び、失敗したら `isConnected` を false にします。
 * 当日に「サーバーが落ちている」ことにすぐ気づけるようにするためです。
 */
export function useConnection() {
    const isConnected = ref(true)
    let timer: ReturnType<typeof setInterval> | null = null

    const check = async () => {
        try {
            const res = await fetch(`${API_BASE}/health`)
            isConnected.value = res.ok
        } catch {
            isConnected.value = false
        }
    }

    onMounted(() => {
        check()
        timer = setInterval(check, HEALTH_CHECK_INTERVAL_MS)
    })

    onUnmounted(() => {
        if (timer) clearInterval(timer)
    })

    return { isConnected, check }
}
