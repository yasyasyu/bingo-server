import { request } from './http'

export interface AmidaResponse {
    /** 参加者名の一覧 (景品数と同じ件数) */
    guests: string[]
    prize_count: number
    /** シード (ゲストに見せる、入力した数字列。例: "123, 456, 789") */
    seed: string
    /** 内部で乱数の初期化に使うハッシュ (16 進数 64 桁)。確認用 */
    seed_hash?: string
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
    /** シード (ゲストに見せる、入力した数字列。例: "123, 456, 789") */
    seed: string
    /** 内部で乱数の初期化に使うハッシュ (16 進数 64 桁)。確認用 */
    seed_hash?: string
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
     * 参加者1人分の名前を更新します
     *
     * ほかの参加者の名前には触らないので、複数の端末から同時に入力しても上書きし合いません。
     * @param index - 参加者の添字 (0 始まり。A が 0)
     * @param name - 参加者名 (空文字で未入力に戻す)
     */
    updateGuest: (index: number, name: string) =>
        request<AmidaResponse>(`/amida/guests/${index}`, {
            method: 'PUT',
            body: JSON.stringify({ name }),
        }),

    /**
     * あみだくじの結果（ゲストと景品のペア）を取得します
     *
     * サーバー側でシャッフルされた結果が返されます。
     * 名前が未入力の参加者がいる場合は 409 になります。
     */
    fetchResults: () => request<AmidaResultResponse>('/amida/result'),
}
