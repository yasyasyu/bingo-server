import { describe, it, expect, vi, afterEach } from 'vitest'
import { request, ApiError, API_BASE } from './http'

const mockFetch = (impl: () => Promise<Response>) => {
    const fn = vi.fn(impl)
    vi.stubGlobal('fetch', fn)
    return fn
}

const json = (status: number, body: unknown) =>
    Promise.resolve(new Response(JSON.stringify(body), {
        status,
        headers: { 'Content-Type': 'application/json' },
    }))

/** 失敗するはずの Promise から ApiError を取り出す */
const failure = (p: Promise<unknown>): Promise<ApiError> =>
    p.then(() => { throw new Error('成功してしまった') }, (e: ApiError) => e)

describe('http.request', () => {
    afterEach(() => vi.unstubAllGlobals())

    it('既定では同じオリジンの /api を見に行く', () => {
        expect(API_BASE).toBe('/api')
    })

    it('200 のときは JSON を返す', async () => {
        const fetch = mockFetch(() => json(200, { history: [1], seed: '2' }))
        await expect(request('/bingo')).resolves.toEqual({ history: [1], seed: '2' })
        expect(fetch).toHaveBeenCalledWith('/api/bingo', expect.objectContaining({
            headers: expect.objectContaining({ 'Content-Type': 'application/json' }),
        }))
    })

    it('409 のときはサーバーの error を持つ ApiError を投げる', async () => {
        mockFetch(() => json(409, { error: '未入力の参加者があります: C' }))
        const err = await failure(request('/amida/result'))
        expect(err).toBeInstanceOf(ApiError)
        expect(err.status).toBe(409)
        expect(err.message).toBe('未入力の参加者があります: C')
    })

    it('本文が JSON でないエラーはステータスの文言を使う', async () => {
        mockFetch(() => Promise.resolve(new Response('oops', { status: 500, statusText: 'Internal Server Error' })))
        const err = await failure(request('/bingo'))
        expect(err.status).toBe(500)
        expect(err.message).toBe('Internal Server Error')
    })

    it('接続できないときは status 0 の ApiError を投げる', async () => {
        mockFetch(() => Promise.reject(new TypeError('Failed to fetch')))
        const err = await failure(request('/bingo'))
        expect(err).toBeInstanceOf(ApiError)
        expect(err.status).toBe(0)
        expect(err.message).toBe('サーバーに接続できません')
    })
})
