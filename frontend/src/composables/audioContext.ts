/**
 * アプリ全体で共有する AudioContext
 *
 * ブラウザは同時に作れる AudioContext の数に上限があるため、
 * ビンゴ・あみだくじの効果音はすべてこの1つを使う。
 */
let ctx: AudioContext | null = null

export function getAudioContext(): AudioContext {
    ctx ??= new (window.AudioContext || (window as any).webkitAudioContext)()
    return ctx
}

/** ブラウザの自動再生制限で止まっている場合に再開する */
export async function resumeAudio(): Promise<void> {
    const c = getAudioContext()
    if (c.state === 'suspended') await c.resume()
}
