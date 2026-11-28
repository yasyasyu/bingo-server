import { ref } from 'vue'
import { ApiError } from '../services/http'

export type NoticeType = 'error' | 'info'

export interface Notice {
    id: number
    type: NoticeType
    text: string
}

/** 通知が自動で消えるまでの時間 (ミリ秒) */
export const NOTICE_DURATION_MS = 5000

// アプリ全体で共有する通知の一覧 (NoticeToast.vue が表示する)
const notices = ref<Notice[]>([])
let nextId = 1

/**
 * エラーを画面に出す文言にする
 *
 * - 接続できない: 「サーバーに接続できません。…」
 * - 400 / 409: サーバーが返した文言をそのまま
 * - それ以外: 「サーバーエラーです (ステータス)」
 */
export function describeError(e: unknown): string {
    if (e instanceof ApiError) {
        if (e.status === 0) {
            return 'サーバーに接続できません。backend.exe が起動しているか確認してください'
        }
        if (e.status === 400 || e.status === 409) {
            return e.message
        }
        return `サーバーエラーです (${e.status})`
    }
    return 'エラーが発生しました'
}

export function useNotice() {
    const dismiss = (id: number) => {
        notices.value = notices.value.filter(n => n.id !== id)
    }

    /** 通知を出す。数秒で自動的に消える */
    const notify = (text: string, type: NoticeType = 'error') => {
        // 同じ文言が出ている間は重ねて出さない
        if (notices.value.some(n => n.text === text && n.type === type)) return
        const id = nextId++
        notices.value = [...notices.value, { id, type, text }]
        setTimeout(() => dismiss(id), NOTICE_DURATION_MS)
    }

    /** エラーを通知する (文言は describeError で決める) */
    const notifyError = (e: unknown) => notify(describeError(e), 'error')

    return { notices, notify, notifyError, dismiss }
}
