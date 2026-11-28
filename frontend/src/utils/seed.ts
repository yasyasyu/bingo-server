/** 画面に出すシードの桁数 (16 進数) */
export const SEED_DISPLAY_LENGTH = 12

/**
 * シード (256 ビット、16 進数 64 桁) を画面に出す長さに縮める
 *
 * 全部 (64 桁) は長すぎるので、先頭だけを表示する。全体はマウスを乗せると見られるようにする。
 */
export const formatSeed = (seed: string): string =>
    seed.length > SEED_DISPLAY_LENGTH ? `${seed.slice(0, SEED_DISPLAY_LENGTH)}…` : seed
