/** 添字 (0 始まり) を A, B, C, ... のラベルに変換する */
export const getLabel = (index: number): string => String.fromCharCode(65 + index)
