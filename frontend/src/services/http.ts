/**
 * API の基準 URL
 *
 * 普段は画面と同じサーバーの `/api` を使う (開発中は vite の proxy がバックエンドに転送する)。
 * どうしても別のホストを見に行きたいときだけ、環境変数 VITE_API_BASE で上書きする。
 */
export const API_BASE: string = import.meta.env.VITE_API_BASE ?? '/api'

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
