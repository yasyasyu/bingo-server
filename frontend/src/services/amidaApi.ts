const API_BASE = 'http://localhost:3000'

export interface AmidaResponse {
    /** 参加者名の一覧 (景品数と同じ件数) */
    guests: string[]
    prize_count: number
    message: string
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
    message: string
    seed: number
}

/**
 * あみだくじに関するAPI呼び出しを行うサービス
 */
export const amidaApi = {
    /**
     * 現在のあみだくじの設定（景品リストなど）を取得します
     */
    async fetchSettings(): Promise<AmidaResponse> {
        const res = await fetch(`${API_BASE}/amida`)
        if (!res.ok) throw new Error('Failed to fetch amida settings')
        return res.json()
    },

    /**
     * あみだくじの参加者名の一覧を更新します
     * @param guests - 新しい参加者名の一覧
     */
    async updateSettings(guests: string[]): Promise<AmidaResponse> {
        const res = await fetch(`${API_BASE}/amida`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json'
            },
            body: JSON.stringify({ guests })
        })
        if (!res.ok) throw new Error('Failed to update amida settings')
        return res.json()
    },

    /**
     * あみだくじの結果（ゲストと景品のペア）を取得します
     * サーバー側でシャッフルされた結果が返されます
     */
    async fetchResults(): Promise<AmidaResultResponse> {
        const res = await fetch(`${API_BASE}/amida/result`)
        if (!res.ok) throw new Error('Failed to fetch amida results')
        return res.json()
    }
}
