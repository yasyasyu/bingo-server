import { request } from './http'

/** ビンゴの現在の状態 */
export interface BingoState {
    /** これまでの抽選履歴 (古い順) */
    history: number[]
    /** 数字の最大値 (1〜max_number を抽選する)。古いバックエンドでは無い */
    max_number?: number
    /** シード (ゲストに見せる、入力した数字列。例: "123, 456, 789") */
    seed: string
    /** 内部で乱数の初期化に使うハッシュ (16 進数 64 桁)。確認用 */
    seed_hash?: string
}

/** 抽選結果 */
export interface DrawResponse extends BingoState {
    /** 抽選された数字。すべて出し切った場合は null */
    number: number | null
}

/**
 * ビンゴゲームに関するAPI呼び出しを行うサービス
 *
 * 失敗したときは ApiError を投げます。
 */
export const bingoApi = {
    /**
     * 今の状態 (履歴・シード) を取得します
     *
     * ブラウザを再読み込みしたときの復元に使います。
     */
    getState: () => request<BingoState>('/bingo'),

    /**
     * 次のビンゴ番号を引きます
     *
     * サーバー側で乱数生成を行い、新しい番号とこれまでの履歴を返します。
     * すべての番号が出尽くした場合は number が null になります。
     */
    draw: () => request<DrawResponse>('/bingo/draw', { method: 'POST' }),

    /**
     * ビンゴゲームをリセットします
     *
     * 履歴をクリアします。シード値は変わらないため、最初と同じ並びに戻ります。
     */
    reset: () => request<BingoState>('/bingo/reset', { method: 'POST' }),
}
