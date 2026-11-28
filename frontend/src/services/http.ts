/** API の基準 URL */
export const API_BASE = 'http://localhost:3000/api'

/**
 * API 呼び出しのエラー
 *
 * - `status === 0`: サーバーに接続できなかった
 * - それ以外: サーバーが返した HTTP ステータス。`message` はサーバーの `error` の文言
 */
export class ApiError extends Error {
    // tsconfig の erasableSyntaxOnly が有効なので、constructor の引数で
    // フィールドを宣言する書き方 (public status など) は使えない
    status: number
    constructor(status: number, message: string) {
        super(message)
        this.name = 'ApiError'
        this.status = status
    }
}

/**
 * API を呼び出して JSON を返す
 *
 * 失敗したときは必ず `ApiError` を投げる。
 */
export async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
    let res: Response
    try {
        res = await fetch(`${API_BASE}${path}`, {
            ...init,
            headers: { 'Content-Type': 'application/json', ...init.headers },
        })
    } catch {
        throw new ApiError(0, 'サーバーに接続できません')
    }
    if (!res.ok) {
        const body = await res.json().catch(() => null)
        throw new ApiError(res.status, body?.error ?? res.statusText)
    }
    return res.json() as Promise<T>
}
