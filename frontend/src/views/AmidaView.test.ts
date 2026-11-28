import { describe, it, expect, vi } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createRouter, createMemoryHistory } from 'vue-router'
import { ApiError } from '../services/http'

vi.mock('../services/amidaApi', () => ({
    amidaApi: {
        fetchSettings: vi.fn(async () => ({ guests: ['a', '', 'c'], prize_count: 3, seed: '1' })),
        updateSettings: vi.fn(async (guests: string[]) => ({ guests, prize_count: 3, seed: '1' })),
        updateGuest: vi.fn(async (index: number, name: string) => {
            const guests = ['a', '', 'c']
            guests[index] = name
            return { guests, prize_count: 3, seed: '1' }
        }),
        fetchResults: vi.fn(),
    },
}))

// AmidaBoard は canvas と音声を使うので、このテストでは描画しない
vi.mock('../components/AmidaBoard.vue', () => ({ default: { template: '<div class="board-stub" />' } }))

import AmidaView from './AmidaView.vue'
import { amidaApi } from '../services/amidaApi'
import { useNotice } from '../composables/useNotice'

const makeRouter = () => createRouter({
    history: createMemoryHistory(),
    routes: [
        { path: '/amida', component: AmidaView },
        { path: '/amida/result', component: AmidaView },
        { path: '/entry', component: { template: '<div />' } },
    ],
})

describe('AmidaView', () => {
    it('未入力の参加者がいると、開始せずにサーバーのメッセージを通知する', async () => {
        vi.mocked(amidaApi.fetchResults).mockRejectedValue(new ApiError(409, '未入力の参加者があります: B'))
        const router = makeRouter()
        router.push('/amida')
        await router.isReady()
        const wrapper = mount(AmidaView, { global: { plugins: [router] } })
        await flushPromises()

        expect(wrapper.findAll('.input-group label').map(l => l.text())).toEqual(['A', 'B', 'C'])
        await wrapper.find('.start-btn').trigger('click')
        await flushPromises()

        expect(router.currentRoute.value.path).toBe('/amida')
        const { notices } = useNotice()
        expect(notices.value.map(n => n.text)).toContain('未入力の参加者があります: B')
        wrapper.unmount()
    })

    it('入力欄を離れると、その1人分だけを保存する (スマホの入力を上書きしない)', async () => {
        const router = makeRouter()
        router.push('/amida')
        await router.isReady()
        const wrapper = mount(AmidaView, { global: { plugins: [router] } })
        await flushPromises()

        const input = wrapper.findAll('.input-group input')[1]!
        await input.trigger('focus')
        await input.setValue('bob')
        await input.trigger('blur')
        await flushPromises()

        expect(amidaApi.updateGuest).toHaveBeenCalledWith(1, 'bob')
        expect(amidaApi.updateSettings).not.toHaveBeenCalled()
        wrapper.unmount()
    })

    it('全員入力済みなら結果画面に進む', async () => {
        vi.mocked(amidaApi.fetchResults).mockResolvedValue({
            pairs: [{ guest: 'a', prize: 2 }, { guest: 'b', prize: 3 }, { guest: 'c', prize: 1 }],
            seed: '1',
        })
        const router = makeRouter()
        router.push('/amida')
        await router.isReady()
        const wrapper = mount(AmidaView, { global: { plugins: [router] } })
        await flushPromises()

        await wrapper.find('.start-btn').trigger('click')
        await flushPromises()

        expect(router.currentRoute.value.path).toBe('/amida/result')
        wrapper.unmount()
    })
})
