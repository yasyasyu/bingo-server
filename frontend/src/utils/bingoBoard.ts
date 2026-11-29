/** 数字表の並べ方 */
export interface BoardLayout {
    /** 列の数 */
    columns: number
    /** 行の数 */
    rows: number
    /** 1マスの大きさ (px、マスの間のすき間を含む) */
    cell: number
}

/**
 * 1〜count の数字表を、width × height の中に並べるときの列数とマスの大きさを決める
 *
 * マスができるだけ大きくなる列数を選ぶ。列数は 5 の倍数 (5, 10, 15, …) にして、
 * 何番がどこにあるか探しやすくする (75 個なら 15 列 × 5 行)。
 * 15 個以下なら1行に並べる。同じ大きさなら、行の少ないほう → 列の少ないほうを選ぶ。
 */
export function boardLayout(count: number, width: number, height: number, maxCell: number): BoardLayout {
    const n = Math.max(1, Math.floor(count))
    const candidates = n <= 15
        ? [n]
        : Array.from({ length: 12 }, (_, i) => (i + 1) * 5).filter(c => c < n + 5)

    let best: BoardLayout | null = null
    for (const columns of candidates) {
        const rows = Math.ceil(n / columns)
        const cell = Math.floor(Math.min(maxCell, width / columns, height / rows))
        if (!best || cell > best.cell || (cell === best.cell && rows < best.rows)) {
            best = { columns, rows, cell }
        }
    }
    return best!
}
