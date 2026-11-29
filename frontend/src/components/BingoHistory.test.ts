import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import BingoHistory from './BingoHistory.vue'

describe('BingoHistory (数字表)', () => {
    it('1〜maxNumber をすべて並べ、出た数字と最後の数字に印を付ける', () => {
        const wrapper = mount(BingoHistory, { props: { history: [12, 3, 40], maxNumber: 75 } })
        const items = wrapper.findAll('.history-item')
        expect(items.map(i => i.text())).toEqual(Array.from({ length: 75 }, (_, i) => String(i + 1)))
        expect(wrapper.findAll('.history-item.drawn').map(i => i.text())).toEqual(['3', '12', '40'])
        expect(wrapper.findAll('.history-item.latest').map(i => i.text())).toEqual(['40'])
        expect(wrapper.find('.count').text()).toBe('3 / 75')
    })

    it('まだ出ていないときは印がない', () => {
        const wrapper = mount(BingoHistory, { props: { history: [], maxNumber: 30 } })
        expect(wrapper.findAll('.history-item')).toHaveLength(30)
        expect(wrapper.findAll('.history-item.drawn')).toHaveLength(0)
        expect(wrapper.find('.count').text()).toBe('0 / 30')
    })
})
