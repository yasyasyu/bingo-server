import { onMounted, onUnmounted } from 'vue'

/**
 * 抽選に使うキー
 *
 * - スペース・Enter
 * - プレゼン用のリモコン (多くは PageDown か → を送る)
 * - マウスのドライバーで「進む」がキーに割り当てられている場合 (BrowserForward)
 */
const DRAW_KEYS = new Set([' ', 'Enter', 'PageDown', 'ArrowRight', 'BrowserForward'])

/** マウスのサイドボタン「進む」 (MouseEvent.button の値。「戻る」は 3) */
export const MOUSE_FORWARD_BUTTON = 4

const isTextField = (target: EventTarget | null) =>
    target instanceof HTMLElement &&
    (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName))

/**
 * キーボードとマウスの「進む」ボタンで抽選できるようにする
 *
 * 画面を表示している間だけ有効。名前の入力欄で文字を打っているときは反応しない。
 * 演出中に押しても、二重に抽選されることはない (spin の中でロックしている)。
 */
export function useDrawShortcuts(onDraw: () => void) {
    const onKeydown = (e: KeyboardEvent) => {
        if (e.repeat || e.isComposing || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return
        if (!DRAW_KEYS.has(e.key)) return
        if (isTextField(e.target)) return
        // ボタンにフォーカスがあるときのスペース・Enter は、そのボタンを押す操作として残す
        // (数字の丸にフォーカスがあるときは、丸を押したことになって抽選される)
        if ((e.key === ' ' || e.key === 'Enter') && e.target instanceof HTMLButtonElement) return
        e.preventDefault()
        onDraw()
    }

    // 「進む」ボタンで、ブラウザが次のページへ進まないようにする
    const blockForward = (e: MouseEvent) => {
        if (e.button === MOUSE_FORWARD_BUTTON) e.preventDefault()
    }

    const onMouseup = (e: MouseEvent) => {
        if (e.button !== MOUSE_FORWARD_BUTTON) return
        e.preventDefault()
        onDraw()
    }

    onMounted(() => {
        window.addEventListener('keydown', onKeydown)
        window.addEventListener('mousedown', blockForward)
        window.addEventListener('mouseup', onMouseup)
        window.addEventListener('auxclick', blockForward)
    })

    onUnmounted(() => {
        window.removeEventListener('keydown', onKeydown)
        window.removeEventListener('mousedown', blockForward)
        window.removeEventListener('mouseup', onMouseup)
        window.removeEventListener('auxclick', blockForward)
    })
}
