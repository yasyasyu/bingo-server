import { request } from './http'

/** 演出の速さ (config.toml の [effects]) */
export interface EffectsConfig {
    /** ビンゴで数字が回る演出の長さ (ミリ秒) */
    bingo_spin_ms: number
    /** あみだくじの線を1区間伸ばす時間 (ミリ秒) */
    amida_step_ms: number
}

export interface ClientConfig {
    effects: EffectsConfig
}

/**
 * 画面に渡す設定を取得するサービス
 *
 * 失敗したときは ApiError を投げます。
 */
export const configApi = {
    fetchConfig: () => request<ClientConfig>('/config'),
}
