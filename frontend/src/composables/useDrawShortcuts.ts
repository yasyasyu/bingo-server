import { onMounted, onUnmounted } from 'vue'

/**
 * 抽選に使うキー
 *
 * - スペース・Enter
 * - プレゼン用のリモコン (多くは PageDown か → を送る)
 * - マウスのドライバーで「進む」がキーに割り当てられている場合 (BrowserForward)
 */
const DRAW_KEYS = new Set([' ', 'Enter', 'PageDown', 'ArrowRight', 'BrowserForward'])

/**
 * 押しても何もしないキー (マウスのドライバーで「戻る」がキーに割り当てられている場合)
 * ブラウザが前のページに戻って、ビンゴ画面から離れないようにする
 */
const BLOCKED_KEYS = new Set(['BrowserBack'])

/** マウスのサイドボタン「戻る」 (MouseEvent.button の値) */
export const MOUSE_BACK_BUTTON = 3
/** マウスのサイドボタン「進む」 (MouseEvent.button の値) */
export const MOUSE_FORWARD_BUTTON = 4

const isTextField = (target: EventTarget | null) =>
    target instanceof HTMLElement &&
    (target.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName))

const isSideButton = (e: MouseEvent) =>
    e.button === MOUSE_BACK_BUTTON || e.button === MOUSE_FORWARD_BUTTON

/**
 * キーボードとマウスの「進む」ボタンで抽選できるようにする
 *
 * - マウスの「進む」で抽選する。「戻る」は何もしない (うっかり押してもビンゴ画面から離れない)
 * - スペースは、ボタン (Sound など) にフォーカスがあっても抽選する
 *   (クリックしたボタンにフォーカスが残り、スペースでそのボタンが押されてしまうのを防ぐ)
 * - Enter は、ボタンにフォーカスがあるときはそのボタンを押す操作のまま
 * - 名前の入力欄で文字を打っているときは反応しない
 *
 * 画面を表示している間だけ有効。演出中に押しても、二重に抽選されることはない (spin の中でロックしている)。
 */
export function useDrawShortcuts(onDraw: () => void) {
    const onKeydown = (e: KeyboardEvent) => {
        if (e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return
        if (isTextField(e.target)) return
        if (BLOCKED_KEYS.has(e.key)) {
            e.preventDefault()
            return
        }
        if (!DRAW_KEYS.has(e.key)) return
        // ボタンにフォーカスがあるときの Enter は、そのボタンを押す操作として残す
        if (e.key === 'Enter' && e.target instanceof HTMLButtonElement) return
        // スペースでボタンが押されないようにする (押しっぱなしのときも)
        e.preventDefault()
        if (e.repeat || e.isComposing) return
        onDraw()
    }

    // ボタンはスペースを離したときに押されるので、離したときも止める
    const onKeyup = (e: KeyboardEvent) => {
        if (e.key === ' ' && e.target instanceof HTMLButtonElement) e.preventDefault()
    }

    // サイドボタンで、ブラウザが前・次のページへ移らないようにする
    const blockSideButton = (e: MouseEvent) => {
        if (isSideButton(e)) e.preventDefault()
    }

    const onMouseup = (e: MouseEvent) => {
        blockSideButton(e)
        if (e.button === MOUSE_FORWARD_BUTTON) onDraw()
    }

    onMounted(() => {
        window.addEventListener('keydown', onKeydown)
        window.addEventListener('keyup', onKeyup)
        window.addEventListener('mousedown', blockSideButton)
        window.addEventListener('mouseup', onMouseup)
        window.addEventListener('auxclick', blockSideButton)
    })

    onUnmounted(() => {
        window.removeEventListener('keydown', onKeydown)
        window.removeEventListener('keyup', onKeyup)
        window.removeEventListener('mousedown', blockSideButton)
        window.removeEventListener('mouseup', onMouseup)
        window.removeEventListener('auxclick', blockSideButton)
    })
}
