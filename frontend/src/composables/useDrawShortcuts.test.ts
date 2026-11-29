import { describe, it, expect, vi, afterEach } from 'vitest'
import { mount } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import { useDrawShortcuts, MOUSE_BACK_BUTTON, MOUSE_FORWARD_BUTTON } from './useDrawShortcuts'

const mountWith = (onDraw: () => void) =>
    mount(defineComponent({
        setup() {
            useDrawShortcuts(onDraw)
            return () => h('div', [h('input', { class: 'name' }), h('button', { class: 'btn' }, 'x')])
        },
    }), { attachTo: document.body })

const key = (target: EventTarget, k: string, init: KeyboardEventInit = {}, type = 'keydown') => {
    const e = new KeyboardEvent(type, { key: k, bubbles: true, cancelable: true, ...init })
    target.dispatchEvent(e)
    return e
}

describe('useDrawShortcuts', () => {
    let wrapper: ReturnType<typeof mountWith> | null = null
    afterEach(() => {
        wrapper?.unmount()
        wrapper = null
    })

    it.each([' ', 'Enter', 'PageDown', 'ArrowRight', 'BrowserForward'])('「%s」キーで抽選する', (k) => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        const e = key(document.body, k)
        expect(onDraw).toHaveBeenCalledTimes(1)
        expect(e.defaultPrevented).toBe(true)
    })

    it('ほかのキー・押しっぱなし・修飾キー付きでは抽選しない', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        key(document.body, 'a')
        key(document.body, ' ', { repeat: true })
        key(document.body, 'Enter', { ctrlKey: true })
        key(document.body, 'ArrowRight', { shiftKey: true })
        expect(onDraw).not.toHaveBeenCalled()
    })

    it('入力欄で文字を打っているときは抽選しない', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        const input = wrapper.find('.name').element
        key(input, ' ')
        key(input, 'Enter')
        key(input, 'ArrowRight')
        expect(onDraw).not.toHaveBeenCalled()
    })

    it('ボタンにフォーカスがあっても、スペースは抽選し、ボタンは押されない', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        const button = wrapper.find('.btn').element
        const down = key(button, ' ')
        const up = key(button, ' ', {}, 'keyup')
        expect(onDraw).toHaveBeenCalledTimes(1)
        // ボタンが押されないように、押したときも離したときも止める
        expect(down.defaultPrevented).toBe(true)
        expect(up.defaultPrevented).toBe(true)
        // PageDown も抽選する
        key(button, 'PageDown')
        expect(onDraw).toHaveBeenCalledTimes(2)
    })

    it('ボタンにフォーカスがあるときの Enter は、ボタンの操作に任せる', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        const e = key(wrapper.find('.btn').element, 'Enter')
        expect(onDraw).not.toHaveBeenCalled()
        expect(e.defaultPrevented).toBe(false)
    })

    it('スペースを押しっぱなしにしても、1回しか抽選しない', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        key(document.body, ' ')
        const held = key(document.body, ' ', { repeat: true })
        expect(onDraw).toHaveBeenCalledTimes(1)
        expect(held.defaultPrevented).toBe(true)
    })

    it('入力欄では、スペースを離したときも止めない', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        const up = key(wrapper.find('.name').element, ' ', {}, 'keyup')
        expect(up.defaultPrevented).toBe(false)
    })

    it('マウスの「進む」ボタンで抽選し、ブラウザの「進む」を止める', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        const down = new MouseEvent('mousedown', { button: MOUSE_FORWARD_BUTTON, bubbles: true, cancelable: true })
        const up = new MouseEvent('mouseup', { button: MOUSE_FORWARD_BUTTON, bubbles: true, cancelable: true })
        document.body.dispatchEvent(down)
        document.body.dispatchEvent(up)
        expect(onDraw).toHaveBeenCalledTimes(1)
        expect(down.defaultPrevented).toBe(true)
        expect(up.defaultPrevented).toBe(true)
    })

    it('マウスの「戻る」ボタンは何もしない (ブラウザの「戻る」も止める)', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        const events = ['mousedown', 'mouseup', 'auxclick'].map(type =>
            new MouseEvent(type, { button: MOUSE_BACK_BUTTON, bubbles: true, cancelable: true }))
        for (const e of events) document.body.dispatchEvent(e)
        expect(onDraw).not.toHaveBeenCalled()
        expect(events.map(e => e.defaultPrevented)).toEqual([true, true, true])
    })

    it('「戻る」が割り当てられたキー (BrowserBack) も何もしない', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        const e = key(document.body, 'BrowserBack')
        expect(onDraw).not.toHaveBeenCalled()
        expect(e.defaultPrevented).toBe(true)
    })

    it('ほかのマウスボタンでは抽選しない', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        for (const button of [0, 1, 2, 3]) {
            document.body.dispatchEvent(new MouseEvent('mouseup', { button, bubbles: true }))
        }
        expect(onDraw).not.toHaveBeenCalled()
    })

    it('画面を離れたら反応しない', () => {
        const onDraw = vi.fn()
        wrapper = mountWith(onDraw)
        wrapper.unmount()
        wrapper = null
        key(document.body, ' ')
        document.body.dispatchEvent(new MouseEvent('mouseup', { button: MOUSE_FORWARD_BUTTON, bubbles: true }))
        expect(onDraw).not.toHaveBeenCalled()
    })
})
