import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'

const server = vi.hoisted(() => ({ guests: ['', 'bob', ''] }))

vi.mock('../services/amidaApi', () => ({
    amidaApi: {
        fetchSettings: vi.fn(async () => ({ guests: [...server.guests], prize_count: 3, seed: '1' })),
        updateSettings: vi.fn(),
        updateGuest: vi.fn(async (index: number, name: string) => {
            server.guests[index] = name
            return { guests: [...server.guests], prize_count: 3, seed: '1' }
        }),
        fetchResults: vi.fn(),
    },
}))

import EntryView from './EntryView.vue'
import { amidaApi } from '../services/amidaApi'
import { useAmida } from '../composables/useAmida'

describe('EntryView (スマホ用の名前入力)', () => {
    beforeEach(() => {
        server.guests = ['', 'bob', '']
        vi.clearAllMocks()
    })

    it('入力した1人分だけを保存し、入力済みの人数を表示する', async () => {
        const wrapper = mount(EntryView)
        await flushPromises()
        expect(wrapper.find('.progress').text()).toBe('1 / 3 人 入力済み')

        const input = wrapper.findAll('input')[2]!
        await input.trigger('focus')
        await input.setValue('  carol ')
        await input.trigger('blur')
        await flushPromises()

        expect(amidaApi.updateGuest).toHaveBeenCalledTimes(1)
        expect(amidaApi.updateGuest).toHaveBeenCalledWith(2, 'carol')
        expect(amidaApi.updateSettings).not.toHaveBeenCalled()
        expect(wrapper.find('.progress').text()).toBe('2 / 3 人 入力済み')
        expect(wrapper.findAll('.status')[2]!.text()).toBe('✓ 保存済み')
        wrapper.unmount()
    })

    it('変更していない欄は保存しない', async () => {
        const wrapper = mount(EntryView)
        await flushPromises()
        const input = wrapper.findAll('input')[1]!
        await input.trigger('focus')
        await input.trigger('blur')
        await flushPromises()
        expect(amidaApi.updateGuest).not.toHaveBeenCalled()
        wrapper.unmount()
    })

    it('日本語入力の変換を確定する Enter では次の欄に移らない', async () => {
        const wrapper = mount(EntryView, { attachTo: document.body })
        await flushPromises()
        const inputs = wrapper.findAll('input')
        ;(inputs[0]!.element as HTMLInputElement).focus()

        await inputs[0]!.trigger('keydown', { key: 'Enter', isComposing: true })
        expect(document.activeElement).toBe(inputs[0]!.element)

        await inputs[0]!.trigger('keydown', { key: 'Enter' })
        expect(document.activeElement).toBe(inputs[1]!.element)
        wrapper.unmount()
    })

    it('ほかの端末の入力を取り込んでも、入力中の欄は書き換えない', async () => {
        const wrapper = mount(EntryView)
        await flushPromises()
        const inputs = wrapper.findAll('input')
        await inputs[0]!.trigger('focus')
        await inputs[0]!.setValue('入力中')

        // PC で C が入力された
        server.guests = ['', 'bob', 'from-pc']
        await useAmida().refreshAmida()
        await flushPromises()

        expect((inputs[0]!.element as HTMLInputElement).value).toBe('入力中')
        expect((inputs[2]!.element as HTMLInputElement).value).toBe('from-pc')
        wrapper.unmount()
    })
})
