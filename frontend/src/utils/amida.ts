/**
 * あみだくじの横線の段数
 *
 * 景品数が増えると横線が足りなくなり、結果が偏って見えるので、景品数に応じて増やす。
 * 景品数 8 以下は、これまでと同じ 16 段。
 */
export const amidaLevelCount = (prizeCount: number): number => Math.max(16, prizeCount * 2)
