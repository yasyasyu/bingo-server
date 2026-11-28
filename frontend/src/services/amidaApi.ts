import { request } from './http'

export interface AmidaResponse {
    /** 参加者名の一覧 (景品数と同じ件数) */
    guests: string[]
    prize_count: number
    seed: number
}

/** あみだくじの結果1件 */
export interface AmidaPair {
    /** 参加者名 */
    guest: string
    /** 景品番号 (1 始まり) */
    prize: number
}

export interface AmidaResultResponse {
    pairs: AmidaPair[]
    seed: number
}

/**
 * あみだくじに関するAPI呼び出しを行うサービス
 *
 * 失敗したときは ApiError を投げます。
 */
export const amidaApi = {
    /**
     * 現在のあみだくじの設定（参加者名の一覧と景品数）を取得します
     */
    fetchSettings: () => request<AmidaResponse>('/amida'),

    /**
     * あみだくじの参加者名の一覧をまとめて更新します
     *
     * 空欄は許されますが、件数が景品数と違う場合は 400 になります。
     * @param guests - 新しい参加者名の一覧
     */
    updateSettings: (guests: string[]) =>
        request<AmidaResponse>('/amida', {
            method: 'PUT',
            body: JSON.stringify({ guests }),
        }),

    /**
     * あみだくじの結果（ゲストと景品のペア）を取得します
     *
     * サーバー側でシャッフルされた結果が返されます。
     * 名前が未入力の参加者がいる場合は 409 になります。
     */
    fetchResults: () => request<AmidaResultResponse>('/amida/result'),
}
