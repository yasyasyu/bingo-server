import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { nextTick } from 'vue'

const amidaState = vi.hoisted(() => ({ count: 8 }))

vi.mock('../services/amidaApi', () => ({
    amidaApi: {
        fetchSettings: vi.fn(async () => ({
            guests: new Array(amidaState.count).fill(''),
            prize_count: amidaState.count,
            seed: '1',
        })),
        updateSettings: vi.fn(),
        fetchResults: vi.fn(),
    },
}))

vi.mock('../services/bingoApi', () => ({
    bingoApi: {
        getState: vi.fn(async () => ({ history: [], seed: '1' })),
        draw: vi.fn(),
        reset: vi.fn(),
    },
}))

vi.mock('../composables/useAudio', () => ({
    useAudio: () => ({ playBeep: vi.fn(), playWin: vi.fn(), resumeAudioContext: vi.fn() }),
}))

import BingoView from './BingoView.vue'

const labelsOf = (wrapper: ReturnType<typeof mount>, side: 'left' | 'right') =>
    wrapper.findAll(`.side-panel.${side} label`).map(l => l.text())

describe('BingoView の参加者入力パネル', () => {
    beforeEach(() => vi.clearAllMocks())

    it.each([
        [8, ['A', 'B', 'C', 'D'], ['E', 'F', 'G', 'H']],
        [11, ['A', 'B', 'C', 'D', 'E', 'F'], ['G', 'H', 'I', 'J', 'K']],
        [2, ['A'], ['B']],
        [1, ['A'], []],
    ])('景品数 %i のとき左右のラベルが A から抜けなく並ぶ', async (count, left, right) => {
        amidaState.count = count
        const wrapper = mount(BingoView)
        await flushPromises()
        await wrapper.find('.settings-toggle').trigger('click')
        await nextTick()

        expect(labelsOf(wrapper, 'left')).toEqual(left)
        expect(labelsOf(wrapper, 'right')).toEqual(right)
        wrapper.unmount()
    })
})
