/**
 * あみだくじの横線の段数
 *
 * 景品数が増えると横線が足りなくなり、結果が偏って見えるので、景品数に応じて増やす。
 * 景品数 8 以下は、これまでと同じ 16 段。
 */
export const amidaLevelCount = (prizeCount: number): number => Math.max(16, prizeCount * 2)

/** 文字の幅を、フォントサイズに対する比でおおまかに見積もる (全角は 1、半角は 0.6) */
const charWidthRatio = (ch: string): number => ((ch.codePointAt(0) ?? 0) > 0xff ? 1 : 0.6)

/**
 * 名前が欄の幅に収まるフォントサイズ (px) を返す
 *
 * 改行は姓と名の間などの空白で入るので、空白で区切った一番長い部分が1行に収まる大きさにする。
 * 空白の無い長い名前は、収まらなければ最小サイズにして、欄の中で折り返す。
 *
 * @param name - 表示する名前
 * @param widthPx - 欄の幅 (px)
 * @param maxPx - 最大のフォントサイズ (これまでの表示と同じ 40px = 2.5rem)
 * @param minPx - 最小のフォントサイズ
 */
export function fitNameFontSize(name: string, widthPx: number, maxPx = 40, minPx = 16): number {
    const segments = name.trim().split(/\s+/).filter(s => s !== '')
    if (segments.length === 0) return maxPx
    const widest = Math.max(...segments.map(s => [...s].reduce((sum, ch) => sum + charWidthRatio(ch), 0)))
    const size = Math.floor(widthPx / widest)
    return Math.max(minPx, Math.min(maxPx, size))
}
